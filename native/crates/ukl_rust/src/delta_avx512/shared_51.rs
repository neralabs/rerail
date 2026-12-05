//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie22936a25dbab53c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		iea38c2eeb85bb777(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v11 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 144);
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v20);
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

/// `drop_parts_drop_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2bc2298378658df(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2f10969ae95e549(cx: Cx) {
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
	ie9d059097ac3d74b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie30541e962af6413(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v23: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = ic2776bae7043fc29(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = ic2776bae7043fc29(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie32344dd46d2d16e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v54);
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
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			ibd58b3390a360c94(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
			v115 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			ia698202e575b341e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i904f1d1403e2a1e6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v115, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i67ce1c624f6591c3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie32f3db5701a1b64(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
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
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: R<1>;
	let mut v164: u32;
	let mut v168: R<1>;
	let mut v170: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v10, v93);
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
		v104 = and_r(v10, v103);
		v105 = bic_r(v10, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i23c5ff05234d88b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v119, v125, v122, v86, v126, 5u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = (cx.fp as u64).wrapping_add(22272);
				i94b3c83de56f43d4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
				v149 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 48);
				core::ptr::copy((v147 as u64) as *const u8, (v136 as u64) as *mut u8, 48);
				v153 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v153);
				v156 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v156);
				v158 = (((v123 as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v158);
				v160 = (((v137 as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v160);
				v162 = i74b8d98bda15a5f8(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v119, v154, v157, v159, v161, v136, v122, v86, v127, 5u32, 0u64, 0u32);
				v164 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), v86), splat(3u32 as u32))));
				v170 = add64(splat64(v122 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v168); stj_u32(v132, orr_r(splat(1342177280u32 as u32), v162), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie33d8259c906257b(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v35: u32;
	let mut v33: u32;
	let mut v37: u64;
	let mut v43: u32;
	let mut v41: u32;
	let mut v45: u64;
	let mut v51: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v59: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v75: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v83: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v91: u32;
	let mut v89: u32;
	let mut v93: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v27 = (cx.fp as u64).wrapping_add(7680);
		core::ptr::copy((a0 as u64) as *const u8, (v27 as u64) as *mut u8, 176);
		v29 = (cx.fp as u64).wrapping_add(7856);
		if ((v12 == 18446744073709551615u64)) {
			v35 = 4294967295u32;
			break 'b3;
		} else {
			v33 = (v12 as u32);
			v35 = v33;
			break 'b3;
		}
	}
	'b6: {
		(((v29 as u64)) as *mut u32).write_unaligned(v35);
		v37 = (cx.fp as u64).wrapping_add(7860);
		if ((v14 == 18446744073709551615u64)) {
			v43 = 4294967295u32;
			break 'b6;
		} else {
			v41 = (v14 as u32);
			v43 = v41;
			break 'b6;
		}
	}
	'b9: {
		(((v37 as u64)) as *mut u32).write_unaligned(v43);
		v45 = (cx.fp as u64).wrapping_add(7864);
		if ((v16 == 18446744073709551615u64)) {
			v51 = 4294967295u32;
			break 'b9;
		} else {
			v49 = (v16 as u32);
			v51 = v49;
			break 'b9;
		}
	}
	'b12: {
		(((v45 as u64)) as *mut u32).write_unaligned(v51);
		v53 = (cx.fp as u64).wrapping_add(7868);
		if ((v18 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b12;
		} else {
			v57 = (v18 as u32);
			v59 = v57;
			break 'b12;
		}
	}
	'b15: {
		(((v53 as u64)) as *mut u32).write_unaligned(v59);
		v61 = (cx.fp as u64).wrapping_add(7872);
		if ((v20 == 18446744073709551615u64)) {
			v67 = 4294967295u32;
			break 'b15;
		} else {
			v65 = (v20 as u32);
			v67 = v65;
			break 'b15;
		}
	}
	'b18: {
		(((v61 as u64)) as *mut u32).write_unaligned(v67);
		v69 = (cx.fp as u64).wrapping_add(7876);
		if ((v22 == 18446744073709551615u64)) {
			v75 = 4294967295u32;
			break 'b18;
		} else {
			v73 = (v22 as u32);
			v75 = v73;
			break 'b18;
		}
	}
	'b21: {
		(((v69 as u64)) as *mut u32).write_unaligned(v75);
		v77 = (cx.fp as u64).wrapping_add(7880);
		if ((v24 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v24 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		(((v77 as u64)) as *mut u32).write_unaligned(v83);
		v85 = (cx.fp as u64).wrapping_add(7884);
		if ((v26 == 18446744073709551615u64)) {
			v91 = 4294967295u32;
			break 'b24;
		} else {
			v89 = (v26 as u32);
			v91 = v89;
			break 'b24;
		}
	}
	(((v85 as u64)) as *mut u32).write_unaligned(v91);
	v93 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v27 as u64) as *const u8, (v93 as u64) as *mut u8, 208);
	return ;
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie35c19eb5bd63cde(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v46: u32;
	let mut v60: bool;
	let mut v66: i32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v125: R<1>;
	let mut v122: u32;
	let mut v123: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: u32;
	let mut v138: R<1>;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v142: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v139: R<1>;
	let mut v160: u32;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v181: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v192: u64;
	let mut v193: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v425: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: i64;
	let mut v435: i64;
	let mut v433: i64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v437: u64;
	let mut v439: R<1>;
	let mut v442: u64;
	let mut v445: u64;
	let mut v241: u32;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v242: R<2>;
	let mut v244: u64;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: R<2>;
	let mut v320: u32;
	let mut v260: u32;
	let mut v268: u32;
	let mut v321: bool;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: u64;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v287: u32;
	let mut v295: u32;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v332: u32;
	let mut v297: u64;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v344: R<2>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v376: R<1>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v394: R<1>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v403: R<1>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v310: u32;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v417: u32;
	v14 = k;
	v46 = 0u32;
	v60 = false;
	v66 = 0i32;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (cx.fp as u64).wrapping_add(8704);
	v74 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v76 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v79 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, a29);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v83 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v71) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v99 = a29.wrapping_sub(v83);
			v101 = ceq_r(a30, splat(0u32 as u32));
			v102 = and_r(v14, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v105 = a27.wrapping_add(0u64);
					v110 = (((v97.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v111 = (v99 >= v110);
					if v111 {
						v125 = splat(if v111 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v122 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v123 = (v122 != 0u32);
							if v123 {
								v138 = splat(if v123 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v134 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v136 = bsl_r(v102, splat(if ((v134 != 0u32)) { u32::MAX } else { 0 }), splat(if v123 { u32::MAX } else { 0 }));
								v138 = v136;
								break 'b13;
							}
						}
						v139 = bsl_r(v102, v138, splat(if v111 { u32::MAX } else { 0 }));
						v125 = v139;
						break 'b8;
					}
				}
				v126 = v125;
				v127 = bic_r(v102, v126);
				v129 = (words1(bsl_r(v127, splat(0u32 as u32), splat(1u32 as u32)))[first(&v102) & 15] as u32);
				(((v105 as u64)) as *mut u32).write_unaligned(v129);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v116 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v117 = (v116 != 0u32);
		if v117 {
			return ;
		} else {
			'b16: {
				v142 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v90 as u64) as *const u8, (v142 as u64) as *mut u8, 24);
				v145 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v73, v145);
				v148 = (((v87.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v73, v148);
				v150 = (((v142 as u64)) as *const u64).read_unaligned();
				v151 = (v150 as u32);
				v153 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v155 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v153 < v155)) {
					v160 = v153;
					break 'b16;
				} else {
					v160 = v155;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v160)) {
					(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172) = (0u32, splat(v66 as u32), splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v46 as u32), splat(v46 as u32), 4294967295u32, splat(v46 as u32), 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v173 = add_r(splat(v163 as u32), a30);
							v174 = clt_r(v173, splat(v160 as u32));
							v175 = v174;
							v176 = and_r(v14, v175);
							v177 = any(&v176);
							if v177 {
								v192 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v193 = mul_r(splat(4u32 as u32), v173);
								v198 = ld_u32((0u64.wrapping_add((v192 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v176, v193), 1);
								v199 = bsl_r(v176, v198, v164);
								v201 = bsl_r(v176, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v199.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v174);
								(v204, v205) = (v201, v199);
								break 'b25;
							} else {
								(v204, v205) = (v174, v164);
								break 'b25;
							}
						}
						'b33: {
							v206 = v204;
							v207 = and_r(v14, v206);
							v208 = any(&v207);
							if v208 {
								'b35: {
									v210 = (cx.fp as u64).wrapping_add(21004);
									v211 = (((v210 as u64)) as *const u32).read_unaligned();
									v212 = fla((cx.fp as u64).wrapping_add(24064), 12);
									v213 = fla((cx.fp as u64).wrapping_add(27648), 176);
									cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v73 as u64); 16], &v207, 176);
									if v208 {
										v241 = 0u32;
										'l34: loop {
											v242 = fla((cx.fp as u64).wrapping_add(34560), 32);
											v244 = ((v241 as u64)).wrapping_mul(8u64);
											v245 = add64(v242, splat64(v244 as u64));
											v247 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v146, v173, v211.wrapping_add(v241));
											{ let i = words1(iota(0)); stj_u64(v207, v247, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v244 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v208 {
												v260 = v241.wrapping_add(1u32);
												if v208 {
													if ((v260 < 4u32)) {
														v241 = v260;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v250 = fla((cx.fp as u64).wrapping_add(34560), 32);
									v251 = ic779f5d251082cb9(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v213, v151, v250, v212);
									v252 = bsl_r(v207, v251, splat(if false { u32::MAX } else { 0 }));
									v253 = (cx.fp as u64).wrapping_add(21008);
									v254 = (((v253 as u64)) as *const u32).read_unaligned();
									v255 = fla((cx.fp as u64).wrapping_add(24576), 12);
									cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v73 as u64); 16], &v207, 176);
									if v208 {
										v268 = 0u32;
										'l45: loop {
											v270 = ((v268 as u64)).wrapping_mul(8u64);
											v271 = add64(v250, splat64(v270 as u64));
											v273 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v146, v173, v254.wrapping_add(v268));
											{ let i = words1(iota(0)); stj_u64(v207, v273, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v270 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v208 {
												v287 = v268.wrapping_add(1u32);
												if v208 {
													if ((v287 < 4u32)) {
														v268 = v287;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v276 = ic779f5d251082cb9(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v213, v151, v250, v255);
									v277 = bsl_r(v207, v276, v165);
									v279 = bsl_r(v207, and_r(v277, v252), splat(if false { u32::MAX } else { 0 }));
									v280 = (cx.fp as u64).wrapping_add(21012);
									v281 = (((v280 as u64)) as *const u32).read_unaligned();
									v282 = fla((cx.fp as u64).wrapping_add(25088), 12);
									cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v73 as u64); 16], &v207, 176);
									if v208 {
										v295 = 0u32;
										'l58: loop {
											v297 = ((v295 as u64)).wrapping_mul(8u64);
											v298 = add64(v250, splat64(v297 as u64));
											v300 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v146, v173, v281.wrapping_add(v295));
											{ let i = words1(iota(0)); stj_u64(v207, v300, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v297 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v208 {
												v310 = v295.wrapping_add(1u32);
												if v208 {
													if ((v310 < 4u32)) {
														v295 = v310;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v303 = ic779f5d251082cb9(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v213, v151, v250, v282);
								v304 = bsl_r(v207, v303, v166);
								v306 = bsl_r(v207, and_r(v304, v279), splat(if false { u32::MAX } else { 0 }));
								(v217, v218, v219) = (v306, v277, v304);
								break 'b33;
							} else {
								(v217, v218, v219) = (splat(if false { u32::MAX } else { 0 }), v165, v166);
								break 'b33;
							}
						}
						'b42: {
							v220 = fla((cx.fp as u64).wrapping_add(26112), 8);
							v221 = v217;
							v222 = and_r(v14, v221);
							v223 = bic_r(v14, v221);
							v225 = bsl_r(v223, splat(0u32 as u32), bsl_r(v222, splat(1u32 as u32), v167));
							v226 = fla((cx.fp as u64).wrapping_add(26368), 8);
							iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v225, a30, a31, a27);
							v228 = fla((cx.fp as u64).wrapping_add(30720), 8);
							cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(26368), &v14, 8);
							v233 = and_r(v204, ceq_r(v217, R([vdupq_n_u32(0); 1])));
							v234 = and_r(v14, v233);
							v235 = bic_r(v14, v233);
							v237 = bsl_r(v235, splat(4294967295u32 as u32), bsl_r(v234, v173, v168));
							v238 = i12e423f13418d94d(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v237, a30, a31, a27);
							if ((v238 < v169)) {
								v320 = v238;
								break 'b42;
							} else {
								v320 = v169;
								break 'b42;
							}
						}
						'b55: {
							v321 = any(&v222);
							if v321 {
								v323 = fla((cx.fp as u64).wrapping_add(25096), 12);
								v324 = ld_u32(((cx.fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v326 = bsl_r(v222, R(core::array::from_fn(|r| vshlq_u32(v324.0[r], vdupq_n_s32(-3)))), v170);
								v329 = v326;
								break 'b55;
							} else {
								v329 = v170;
								break 'b55;
							}
						}
						'b66: {
							v330 = bsl_r(v223, splat(0u32 as u32), v329);
							v331 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v330, a30, a31, a27);
							v332 = v171.wrapping_add(v331);
							if v321 {
								v334 = ld_u32(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v336 = mul_r(splat(8u32 as u32), add_r(v172, v334));
								v339 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(0u32 as u32))));
								v341 = add64(splat64(v149 as u64), cat_w(v339, R([vdupq_n_u32(0); 1])));
								v342 = (cx.fp as u64).wrapping_add(21000);
								v343 = (((v342 as u64)) as *const u32).read_unaligned();
								v344 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v222, v146, v173, v343);
								{ let i = words1(v339); stj_u64(v222, v344, |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(1u32 as u32))));
								v351 = add64(splat64(v149 as u64), cat_w(v349, R([vdupq_n_u32(0); 1])));
								v352 = fla((cx.fp as u64).wrapping_add(24064), 12);
								v353 = ld_u32(((cx.fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words1(v349); stj_u64(v222, cat_w(v353, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(2u32 as u32))));
								v360 = add64(splat64(v149 as u64), cat_w(v358, R([vdupq_n_u32(0); 1])));
								v361 = fla((cx.fp as u64).wrapping_add(24576), 12);
								v362 = ld_u32(((cx.fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words1(v358); stj_u64(v222, cat_w(v362, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(3u32 as u32))));
								v369 = add64(splat64(v149 as u64), cat_w(v367, R([vdupq_n_u32(0); 1])));
								v370 = fla((cx.fp as u64).wrapping_add(25088), 12);
								v371 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words1(v367); stj_u64(v222, cat_w(v371, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(4u32 as u32))));
								v378 = add64(splat64(v149 as u64), cat_w(v376, R([vdupq_n_u32(0); 1])));
								v379 = fla((cx.fp as u64).wrapping_add(24068), 12);
								v380 = ld_u32(((cx.fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words1(v376); stj_u64(v222, cat_w(v380, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(5u32 as u32))));
								v387 = add64(splat64(v149 as u64), cat_w(v385, R([vdupq_n_u32(0); 1])));
								v388 = fla((cx.fp as u64).wrapping_add(24072), 12);
								v389 = ld_u32(((cx.fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words1(v385); stj_u64(v222, cat_w(v389, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v394 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(6u32 as u32))));
								v396 = add64(splat64(v149 as u64), cat_w(v394, R([vdupq_n_u32(0); 1])));
								v397 = fla((cx.fp as u64).wrapping_add(24580), 12);
								v398 = ld_u32(((cx.fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words1(v394); stj_u64(v222, cat_w(v398, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v403 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(7u32 as u32))));
								v405 = add64(splat64(v149 as u64), cat_w(v403, R([vdupq_n_u32(0); 1])));
								v406 = fla((cx.fp as u64).wrapping_add(24584), 12);
								v407 = ld_u32(((cx.fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words1(v403); stj_u64(v222, cat_w(v407, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v412 = fla((cx.fp as u64).wrapping_add(26116), 8);
						v413 = ld_u32(((cx.fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v414 = add_r(v172, v413);
						v415 = any(&v14);
						if v415 {
							v417 = v163.wrapping_add(a31);
							if v415 {
								if ((v417 < v160)) {
									(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172) = (v417, v205, v218, v219, v225, v237, v320, v330, v332, v414);
									continue 'l19;
								} else {
									(v179, v180, v181) = (v320, v414, v332);
									break 'b20;
								}
							} else {
								(v179, v180, v181) = (v320, v414, v332);
								break 'b20;
							}
						} else {
							(v179, v180, v181) = (v320, v414, v332);
							break 'b20;
						}
					}
				} else {
					(v179, v180, v181) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v184 = cne_r(a30, splat(0u32 as u32));
			v185 = and_r(v14, v184);
			v186 = bic_r(v14, v185);
			v187 = any(&v186);
			if v187 {
				'b30: {
					v425 = v149.wrapping_add(336u64);
					if ((v179 != 4294967295u32)) {
						v429 = (cx.fp as u64).wrapping_add(21000);
						v430 = (((v429 as u64)) as *const u32).read_unaligned();
						v431 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v186, v146, v179, v430);
						v435 = v431;
						break 'b30;
					} else {
						v433 = (9223372036854775808u64 as i64);
						v435 = v433;
						break 'b30;
					}
				}
				(((v425 as u64)) as *mut i64).write_unaligned(v435);
				v437 = v149.wrapping_add(320u64);
				v439 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v180));
				(((v437 as u64)) as *mut u64).write_unaligned((l64(cat_w(v439, R([vdupq_n_u32(0); 1])))[last(&v186)] as u64));
				v442 = v149.wrapping_add(328u64);
				(((v442 as u64)) as *mut u64).write_unaligned((l64(cat_w(v180, R([vdupq_n_u32(0); 1])))[last(&v186)] as u64));
				v445 = v149.wrapping_add(344u64);
				(((v445 as u64)) as *mut u64).write_unaligned(((v181 as u64)));
				(((v98.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words1(v439)[last(&v186)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3ed2b84866f6447(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i99ba1bb13c68c243(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = iead37aa538402a8f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = ie30541e962af6413(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, a1);
			v31 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43f0ca3111f43ba(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie44c73a2d1fb6cbc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4cbd945c990af4b(cx: Cx) {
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
	ie9be220adc27e105(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `xctx`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie542bfb0eb21f330(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18688), 280);
	v16 = lda_u64(a0, v2);
	{ let i = words1(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18696), 280);
	{ let i = words1(iota(0)); stj_u64(v2, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18704), 280);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18704)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18708), 280);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18708)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18712), 280);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18712)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18716), 280);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18716)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18720), 280);
	v38 = lda_u32(a1, v2);
	{ let i = words1(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18720)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18724), 280);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v49 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v43), 1);
	{ let i = words1(iota(0)); stj_u32(v2, (lo::<1, 2>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18724)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18688).wrapping_add(40u64), iota(0), 280), l64(add64(a1, splat64(232u64 as u64))), &v2, 240);
	v58 = fla((cx.fp as u64).wrapping_add(27648), 280);
	cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(18688), &v2, 280);
	return ;
}

/// `enc_cost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie556e1cbada3e71a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie557c113e6e97871(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: u8;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v55: u32;
	let mut v58: u32;
	'b4: {
		v1 = k;
		v5 = 0u32;
		v6 = R([vdupq_n_u32(0); 1]);
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20, v21) = (v1, 0u32, splat(v5 as u32), a1, splat(v5 as u32), v6);
			'l3: loop {
				v23 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
				v26 = (((base_on(&v16, (a0.wrapping_add(((v23 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
				v27 = bsl_r(v16, splat(v26 as u32), v18);
				v28 = ceq_r(v27, splat(32u32 as u32));
				v29 = v28;
				v30 = and_r(v16, v29);
				v32 = bsl_r(v30, sub_r(v19, splat(1u32 as u32)), v19);
				v35 = bsl_r(v30, ceq_r(v19, splat(0u32 as u32)), v28);
				v36 = and_r(v16, v35);
				v40 = (((base_on(&v36, (a0.wrapping_add(((v23.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v42 = bsl_r(v36, splat(((v40 as u32)) as u32), v20);
				v43 = orr_r(v21, v36);
				v44 = bic_r(v16, v43);
				v45 = any(&v44);
				if v45 {
					v55 = v17.wrapping_add(1u32);
					if v45 {
						v58 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v55 < v58)) {
							(v16, v17, v18, v19, v20, v21) = (v44, v55, v27, v32, v42, v43);
							continue 'l3;
						} else {
							(v47, v48, v49) = (v43, v32, v42);
							break 'b4;
						}
					} else {
						(v47, v48, v49) = (v43, v32, v42);
						break 'b4;
					}
				} else {
					(v47, v48, v49) = (v43, v32, v42);
					break 'b4;
				}
			}
		} else {
			(v47, v48, v49) = (v6, a1, splat(v5 as u32));
			break 'b4;
		}
	}
	v50 = bic_r(v1, v47);
	return bsl_r(v50, v48, v49);
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie55b9f34c22082bc(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: i64;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5978937455a7d8a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5b8ac75b876f5f8(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, splat64(a5 as u64));
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				icb56f7f5b4b3d4c8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5ddab360a8996c5(cx: Cx) {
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
	ib0ed0619f83627ae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie652a7b2529efb4b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(14080);
		ibd99d4745754a7b9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v17 = (((v12.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64).wrapping_add(20736);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v20);
		v22 = (cx.fp as u64).wrapping_add(22784);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v21, v17);
		v24 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v40.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie693d01c9889d9f6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v65: u32;
	let mut v70: u32;
	let mut v72: u64;
	let mut v76: u32;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v101: u32;
	v3 = k;
	v9 = 0u64;
	v16 = and_r(a1, splat(15));
	v17 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
	v18 = a2.checked_div(16u32).unwrap_or(0);
	(v20, v21) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v22 = id2959aa9ba3f16ed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v20, v21);
			v24 = cge_r(v16, splat(v21 as u32));
			v25 = and_r(v3, v24);
			v27 = bsl_w(v25, add64(v20, v22), v20);
			v28 = any(&v3);
			if v28 {
				v35 = v21.wrapping_shl(1u32 as u32);
				if v28 {
					if ((v35 < 16u32)) {
						(v20, v21) = (v27, v35);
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
		'b11: {
			v31 = ceq_r(v16, splat(15u32 as u32));
			v32 = and_r(v3, v31);
			v33 = any(&v32);
			if v33 {
				v43 = mul_r(splat(2u32 as u32), v17);
				v46 = add64(splat64(a3 as u64), mul64(cat_w(v43, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v43); stj_u32(v32, (lo::<1, 2>(v27)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v49 = add_r(v43, splat(1u32 as u32));
				v52 = add64(splat64(a3 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v49); stj_u32(v32, (lo::<1, 2>(shr64(v27, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v18)) {
				(v61, v62, v63, v64) = (0u32, splat64(v9 as u64), splat64(0u64 as u64), 0u64);
				'l14: loop {
					v65 = 2u32.wrapping_mul(v61);
					v70 = (((a3.wrapping_add((((v65.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v72 = ((v70 as u64)).wrapping_shl(32u64 as u32);
					v76 = (((a3.wrapping_add((((v65 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v78 = (v72 | ((v76 as u64)));
					v80 = clt_r(splat(v61 as u32), v17);
					v81 = and_r(v3, v80);
					v82 = bic_r(v3, v80);
					v84 = bsl_w(v82, splat64(0u64 as u64), bsl_w(v81, splat64(v78 as u64), v62));
					v85 = add64(v63, v84);
					v86 = v64.wrapping_add(v78);
					if v28 {
						v101 = v61.wrapping_add(1u32);
						if v28 {
							if ((v101 < v18)) {
								(v61, v62, v63, v64) = (v101, v84, v85, v86);
								continue 'l14;
							} else {
								(v88, v89) = (v85, v86);
								break 'b15;
							}
						} else {
							(v88, v89) = (v85, v86);
							break 'b15;
						}
					} else {
						(v88, v89) = (v85, v86);
						break 'b15;
					}
				}
			} else {
				(v88, v89) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v92 = sub64(add64(v88, v27), a0);
		v93 = fla((cx.fp as u64).wrapping_add(3072), 16);
		{ let i = words1(iota(0)); stj_u64(v3, v92, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, splat64(v89 as u64), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		return ;
	}
}

/// `wv_map_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6a9868caaa656e5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v54: R<1>;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v66: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v108: R<1>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v114: bool;
	let mut v94: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v141: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v25 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v28 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = add64(a2, splat64(8u64 as u64));
			v33 = lda_u64(v32, v29);
			v34 = mul_r(splat(8u32 as u32), v25);
			v40 = lda_u32(add64(v33, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			v47 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			v48 = lda_u64(v32, v29);
			v54 = lda_u32(add64(v48, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			(v62, v63, v64, v65) = (v29, 0u32, splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v66 = any(&v62);
					if v66 {
						v75 = clt_r(splat(v63 as u32), a6);
						v76 = and_r(v62, v75);
						v77 = any(&v76);
						if v77 {
							v80 = i020178b9713046f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v76, a0, a1, v40, v47, v54, splat(v63 as u32));
							v84 = lda_u64(add64(a5, splat64((((v63 as u64)).wrapping_mul(8u64)) as u64)), v76);
							v86 = ne64(v80, v84);
							v87 = and_r(v76, v86);
							v88 = bsl_r(v87, splat(if false { u32::MAX } else { 0 }), v64);
							v89 = orr_r(v65, v87);
							v90 = bic_r(v76, v89);
							v91 = any(&v90);
							if v91 {
								v94 = v63.wrapping_add(1u32);
								(v62, v63, v64, v65) = (v90, v94, v88, v89);
								continue 'l3;
							} else {
								(v68, v69) = (v89, v88);
								break 'b11;
							}
						} else {
							(v68, v69) = (v65, v64);
							break 'b11;
						}
					} else {
						(v68, v69) = (v65, v64);
						break 'b11;
					}
				}
				v70 = bic_r(v29, v68);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v69);
				v72 = orr_r(v68, v70);
				(v57, v58) = (v72, v71);
				break 'b4;
			}
		} else {
			(v57, v58) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v59 = bic_r(v2, v57);
		v60 = any(&v59);
		if v60 {
			v97 = lda_u64(a2, v59);
			v99 = lda_u32(add64(a2, splat64(24u64 as u64)), v59);
			v104 = lda_u32(add64(v97, mul64(cat_w(add_r(v99, a3), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
			v105 = ic59ec7a5fd4ec438(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v59, a0, v104);
			(v110, v111, v112, v113) = (v59, 0u32, v58, v57);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(splat(v111 as u32), a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v123, v105, v25, splat(v111 as u32));
							v131 = lda_u64(add64(a5, splat64((((v111 as u64)).wrapping_mul(8u64)) as u64)), v123);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v141 = v111.wrapping_add(1u32);
								(v110, v111, v112, v113) = (v137, v141, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v59, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v58;
			break 'b13;
		}
	}
	return v108;
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7094d0f511f38a0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v24: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v24 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v31 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v24, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
		v32 = i10a3085794c25439(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v31, splat(a4 as u32));
		v34 = add64(a0, cat_w(v32, R([vdupq_n_u32(0); 1])));
		v35 = lda_u32(v34, v2);
		v36 = ceq_r(v35, splat(6u32 as u32));
		v40 = ceq_r(orr_r(v36, ceq_r(v35, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
		v41 = and_r(v2, v40);
		v42 = bic_r(v2, v41);
		v43 = any(&v42);
		if v43 {
			v45 = lda_u32(v34, v42);
			v47 = ceq_r(v45, splat(8u32 as u32));
			v48 = and_r(v42, v47);
			v49 = bsl_r(v48, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v50 = orr_r(v41, v48);
			v51 = bic_r(v42, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = ia1ff9040af5c485e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v51, a0, v31);
					v59 = ceq_r(v57, splat(0u32 as u32));
					v60 = and_r(v51, v59);
					v61 = bic_r(v51, v59);
					v62 = any(&v60);
					if v62 {
						v66 = lda_u32(add64(a0, splat64(488u64 as u64)), v60);
						v71 = lda_u32(add64(a0, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v60);
						v75 = lda_u32(add64(a0, cat_w(add_r(v71, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v60);
						v78 = v75;
						break 'b8;
					} else {
						v78 = splat(v12 as u32);
						break 'b8;
					}
				}
				'b13: {
					v79 = any(&v61);
					if v79 {
						'b14: {
							v84 = lda_u32(add64(a0, cat_w(add_r(v32, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v61);
							v85 = i570f05e496b968e7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, v84);
							v86 = bsl_r(v61, v85, splat(4294967295u32 as u32));
							v87 = ceq_r(v86, splat(4294967295u32 as u32));
							v88 = v87;
							v89 = bic_r(v61, v88);
							v90 = any(&v89);
							if v90 {
								v106 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v89);
								v108 = bsl_r(v89, ceq_r(v106, splat(4294967295u32 as u32)), v87);
								v111 = v108;
								break 'b14;
							} else {
								v111 = v87;
								break 'b14;
							}
						}
						v112 = v111;
						v113 = and_r(v61, v112);
						v114 = bsl_r(v113, splat(4294967293u32 as u32), v49);
						v115 = orr_r(v50, v113);
						v116 = bic_r(v61, v115);
						v117 = any(&v116);
						if v117 {
							v125 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v116);
							v126 = bsl_r(v116, v125, v78);
							(v93, v94, v95, v96) = (v115, v126, v114, v86);
							break 'b13;
						} else {
							(v93, v94, v95, v96) = (v115, v78, v114, v86);
							break 'b13;
						}
					} else {
						(v93, v94, v95, v96) = (v50, v78, v49, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v97 = bic_r(v51, v93);
				v98 = any(&v97);
				if v98 {
					v129 = ceq_r(v94, splat(4294967295u32 as u32));
					v130 = v129;
					v131 = bic_r(v97, v130);
					v135 = orr_r(v129, cne_r(R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v136 = and_r(v97, v135);
					v137 = bsl_r(v136, splat(4294967295u32 as u32), v95);
					v138 = orr_r(v93, v136);
					v139 = bic_r(v97, v138);
					v140 = any(&v139);
					if v140 {
						'b23: {
							v143 = cne_r(v96, splat(4294967295u32 as u32));
							v144 = v143;
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								v152 = lda_u32(add64(a0, cat_w(add_r(v32, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v145);
								v155 = bsl_r(v145, cne_r(and_r(v152, splat(16777216u32 as u32)), splat(0u32 as u32)), v143);
								v158 = v155;
								break 'b23;
							} else {
								v158 = v143;
								break 'b23;
							}
						}
						'b28: {
							v159 = v158;
							v160 = and_r(v139, v159);
							v161 = any(&v160);
							if v161 {
								'b29: {
									v169 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v96), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v160);
									v171 = ceq_r(v169, splat(4294967295u32 as u32));
									v172 = bic_r(v160, v171);
									v173 = any(&v172);
									if v173 {
										v187 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v172);
										v188 = bsl_r(v172, v187, splat(4294967295u32 as u32));
										v191 = v188;
										break 'b29;
									} else {
										v191 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v192 = ceq_r(v191, splat(4294967295u32 as u32));
								v193 = v192;
								v194 = bic_r(v160, v193);
								v198 = orr_r(v192, cne_r(R(core::array::from_fn(|r| vshlq_u32(v191.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v199 = and_r(v160, v198);
								v200 = bsl_r(v199, splat(4294967292u32 as u32), v137);
								v201 = orr_r(v138, v199);
								(v176, v177) = (v201, v200);
								break 'b28;
							} else {
								(v176, v177) = (v138, v137);
								break 'b28;
							}
						}
						v178 = bic_r(v139, v176);
						v179 = any(&v178);
						if v179 {
							v204 = bsl_r(v178, and_r(v94, splat(7)), v177);
							v55 = v204;
							break 'b5;
						} else {
							v55 = v177;
							break 'b5;
						}
					} else {
						v55 = v137;
						break 'b5;
					}
				} else {
					v55 = v95;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie715373b7b966c29(cx: Cx) {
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
	i36dc22aeffa3e74e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie730fe2d3e71e2a2(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v16: R<1>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v122: u64;
	let mut v123: bool;
	let mut v126: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v81: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v86: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	v16 = k;
	v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
	v38 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
	v40 = (((v37.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v40 == 810440018u32)) {
		'b7: {
			v44 = (((v37.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v45 = (v44 == 809911634u32);
			if v45 {
				v66 = (((v37.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v67 = (v66 > 0u32);
				v70 = v67;
				break 'b7;
			} else {
				v70 = v45;
				break 'b7;
			}
		}
		'b13: {
			if v70 {
				v73 = (((v37.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v76 = v73;
				break 'b13;
			} else {
				v76 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v77 = i180934606acd710e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, v76);
			v79 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v81 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v79 < v81)) {
				v86 = v79;
				break 'b19;
			} else {
				v86 = v81;
				break 'b19;
			}
		}
		v87 = v77.wrapping_add(v86);
		v88 = v37.wrapping_add(344u64);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		v91 = (((v37.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v92 = v88.wrapping_add(48u64);
		v93 = (cx.fp as u64).wrapping_add(8704);
		(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v92);
		(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v93.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v93.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v93.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v87);
		(((v93.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v76);
		(((v93.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v89);
		(((v93.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v91);
		(((v93.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v93.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	} else {
		'b8: {
			v48 = (((v37.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v50 = v37.wrapping_add(((v48 as u64)));
			v52 = (((v37.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v54 = v37.wrapping_add(((v52 as u64)));
			v56 = (((v37.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v58 = v37.wrapping_add(((v56 as u64)));
			v60 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v62 = (((v37.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v63 = (v62 != 0u32);
			if v63 {
				v122 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v123 = (v122 != 0u64);
				v126 = v123;
				break 'b8;
			} else {
				v126 = v63;
				break 'b8;
			}
		}
		'b14: {
			if v126 {
				v129 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v131 = v37.wrapping_add(((v129 as u64)));
				v134 = v131;
				break 'b14;
			} else {
				v134 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v135 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, v37);
			v137 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v137 & 64u32)) != 0u32)) {
				v142 = (((v50.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v145 = v142;
				break 'b20;
			} else {
				v145 = 4294967295u32;
				break 'b20;
			}
		}
		v146 = v37.wrapping_add(432u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v149 = (((v37.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v150 = v146.wrapping_add(48u64);
		v151 = (cx.fp as u64).wrapping_add(8704);
		(((v151.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v50);
		(((v151.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v54);
		(((v151.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v58);
		(((v151.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v150);
		(((v151.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v134);
		(((v151.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v62);
		(((v151.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v60);
		(((v151.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v135);
		(((v151.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v145);
		(((v151.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v151.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v151.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v151.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	}
}

/// `cache_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie74f866316a18164(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v61: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v90: u32;
	'b3: {
		v4 = k;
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
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v61 = v34.wrapping_add(1u32);
				if v48 {
					if ((v61 < 4u32)) {
						v34 = v61;
						continue 'l4;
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
		'b15: {
			v50 = (((v40 as u64)) as *const u32).read_unaligned();
			v51 = i9a88bce65e9e1bb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
			v52 = v25.wrapping_sub(1u32);
			v53 = (v51 & v52);
			v58 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v53)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 != 0u32)) {
				v69 = v53;
				'l14: loop {
					v71 = (v69.wrapping_add(1u32) & v52);
					if v48 {
						v90 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v71)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v90 != 0u32)) {
							v69 = v71;
							continue 'l14;
						} else {
							v73 = v71;
							break 'b15;
						}
					} else {
						v73 = v71;
						break 'b15;
					}
				}
			} else {
				v73 = v53;
				break 'b15;
			}
		}
		(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v73)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
		v79 = a0.wrapping_add(368u64);
		v80 = (((v79 as u64)) as *const u64).read_unaligned();
		(((v79 as u64)) as *mut u64).write_unaligned(v80.wrapping_add(1u64));
		return ;
	}
}

/// `merge_sketch_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie79958cb72c8b5f1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(56320);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 15] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v123 = fla((cx.fp as u64).wrapping_add(27648), 208);
			ibd58b3390a360c94(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(58880), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(58880), &v7, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27648).wrapping_add(204u64)) as *const u8, iota(0), 208);
			v130 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(42496), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(42496), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v53, v139);
			v142 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v53, v142);
			i7d00b482acae2823(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v122, v140, v143, v79, a30, a31, a27, a28, v78);
			return ;
		}
	}
}


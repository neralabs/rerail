//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e89d160311dec5b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v156: R<1>;
	let mut v162: R<2>;
	let mut v164: u64;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v176: u32;
	let mut v186: R<1>;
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
				v119 = i657411a913e56bb5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla(cx.fp as u64 + 27136, 136);
				zro(at((cx.fp as u64 + 27136), iota(0), 136), &v103, 136);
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
				v134 = i9bfbe31c76ed9124(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, splat(v136 as u32));
				v138 = fla(cx.fp as u64 + 33792, 176);
				cpy(at((cx.fp as u64 + 33792), iota(0), 176), [(v56 as u64); 8], &v103, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v103, v138, splat(((v140 as u32)) as u32));
				v144 = (((v70.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v145 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, splat(v144 as u32));
				v147 = lda_u64(add64(v142, splat64(328u64 as u64)), v103);
				v148 = lo::<1, 2>(v147);
				if v104 {
					(v151, v152) = (splat(v40 as u32), 0u32);
					'l13: loop {
						v156 = bsl_r(v103, add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v148, splat(1u32 as u32)))), v151);
						v162 = add64(v137, cat_w(add_r(v156, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(v152 as u32)))), R([vdupq_n_u32(0); 1])));
						v164 = ((v152 as u64)).wrapping_mul(4u64);
						v166 = ld_u32(((cx.fp as u64 + 27136).wrapping_add((v164 as u64))) as *const u8, iota(0), 136);
						sta_u32(v162, v103, v166);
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
				sta_u32(add64(v137, cat_w(add_r(v186, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v171, splat(4294967295u32 as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `room_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e9e6957aa2e7c8f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	v0 = k;
	v12 = (l64(a2)[first(&v0)] as u64);
	v14 = eq64(a2, splat64(v12 as u64));
	v15 = bic_r(v0, v14);
	v16 = any(&v15);
	if v16 {
		v18 = (cx.fp as u64 + 2560);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 16);
		(((v18 as u64)) as *mut u32).write_unaligned(0u32);
		v21 = (cx.fp as u64 + 2564);
		(((v21 as u64)) as *mut u32).write_unaligned(0u32);
		v23 = (cx.fp as u64 + 2568);
		(((v23 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (cx.fp as u64 + 2572);
		(((v25 as u64)) as *mut u32).write_unaligned(0u32);
		v27 = if3fbb86de4713342(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, 0u32, v18);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v0, v29);
		v31 = bic_r(v0, v30);
		v32 = any(&v31);
		if v32 {
			v36 = add_r(v27, splat(24u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v36), 1);
			(v42, v43) = (v31, splat(0u32 as u32));
			'l5: loop {
				v44 = any(&v42);
				if v44 {
					v46 = clt_r(v43, v39);
					v49 = and_r(v46, clt_r(v43, splat(8u32 as u32)));
					v50 = and_r(v42, v49);
					v51 = any(&v50);
					if v51 {
						v56 = add64(a2, mul64(cat_w(v43, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v57 = add_r(v27, splat(32u32 as u32));
						v59 = add_r(v57, mul_r(splat(4u32 as u32), v43));
						v62 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v50, v59), 1);
						v63 = lda_u32(v56, v50);
						sta_u32(v56, v50, add_r(v63, v62));
						v66 = bic_r(v50, v30);
						v67 = any(&v66);
						if v67 {
							v71 = bsl_r(v66, add_r(v43, splat(1u32 as u32)), v43);
							(v42, v43) = (v66, v71);
							continue 'l5;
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
		i34d19735d012765a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, a0, a1, v12);
		return ;
	}
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eb414132d7ef110(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i8db36e3aa46b1a2e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `fx_wants`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eb6d5c3fc8c54c4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ee822c52d47905c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 47104);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v54);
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
			v107 = fla(cx.fp as u64 + 19968, 144);
			v108 = fla(cx.fp as u64 + 24576, 144);
			ia35c59efc77474bb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v62, v65);
			v110 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v95, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v95, 144);
			v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, splat(v114 as u32));
			v116 = add64(v115, splat64(352u64 as u64));
			v117 = fla(cx.fp as u64 + 20096, 144);
			v118 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
			sta_u64(v116, v95, cat_w(sub_r(v118, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])));
			v122 = fla(cx.fp as u64 + 20084, 144);
			v123 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
			v124 = (l64(v115)[first(&v95)] as u64);
			v125 = (((cx.fp as u64 + 20084).wrapping_add(first(&v95) as u64 * 144)) as *const u32).read_unaligned();
			i1d32b5c3c6475f80(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v124, v125);
			return ;
		} else {
			return ;
		}
	}
}

/// `order_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eee20faeaa4ffb1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: u32;
	v4 = k;
	v41 = (l64(a3)[first(&v4)] as u64);
	v43 = eq64(a3, splat64(v41 as u64));
	v44 = bic_r(v4, v43);
	v45 = any(&v44);
	if v45 {
		v47 = (cx.fp as u64 + 7936);
		v48 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v50 = (cx.fp as u64 + 47104);
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 176); }
		{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 176); }
		v53 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
		v55 = ceq_r(v53, splat(4294967295u32 as u32));
		v56 = and_r(v4, v55);
		v57 = bic_r(v4, v56);
		v58 = any(&v57);
		if v58 {
			'b7: {
				v62 = (words1(v53)[first(&v57)] as u32);
				v63 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v57, a5, a3, v62);
				v65 = lda_u32(add64(a3, splat64(12u64 as u64)), v57);
				v70 = bsl_w(v57, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v53, v65), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v72 = lda_u32(add64(a3, splat64(16u64 as u64)), v57);
				v76 = bsl_w(v57, add64(splat64(a2 as u64), cat_w(mul_r(v53, v72), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v82 = mul64(cat_w(mul_r(v53, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v84 = bsl_w(v57, add64(splat64(a4 as u64), v82), splat64(a4 as u64));
				v86 = bsl_w(v57, add64(splat64(a5 as u64), v82), splat64(a5 as u64));
				v89 = add_r(mul_r(sub_r(splat(a27 as u32), v63), splat(8u32 as u32)), a28);
				v90 = lda_u32(a3, v57);
				v95 = lda_u32(add64(v84, mul64(cat_w(add_r(splat(0u32 as u32), v90), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57);
				v96 = cge_r(v89, v95);
				v97 = v96;
				v98 = bic_r(v57, v97);
				v99 = any(&v98);
				if v99 {
					v103 = lda_u32(add64(v86, splat64(360u64 as u64)), v98);
					v104 = cne_r(v103, splat(0u32 as u32));
					v105 = v104;
					v106 = bic_r(v98, v105);
					v108 = lda_u32(add64(v86, splat64(364u64 as u64)), v106);
					v111 = bsl_r(v98, orr_r(v104, cne_r(v108, splat(0u32 as u32))), v96);
					v114 = v111;
					break 'b7;
				} else {
					v114 = v96;
					break 'b7;
				}
			}
			v115 = v114;
			v116 = and_r(v57, v115);
			v117 = orr_r(v56, v116);
			v118 = bic_r(v57, v117);
			v119 = any(&v118);
			if v119 {
				v121 = fla(cx.fp as u64 + 19968, 144);
				v122 = fla(cx.fp as u64 + 24576, 144);
				v123 = (l64(v70)[first(&v118)] as u64);
				v124 = (l64(v76)[first(&v118)] as u64);
				ia35c59efc77474bb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v47, v123, v124);
				v126 = fla(cx.fp as u64 + 44544, 144);
				cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v118, 144);
				cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v118, 144);
				v130 = lda_u32(add64(v70, splat64(4u64 as u64)), v118);
				v131 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v47, v130);
				v132 = fla(cx.fp as u64 + 20096, 144);
				v133 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
				v134 = i938172af81e7d368(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v121);
				v135 = i782668641e8b231d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v121);
				v136 = fla(cx.fp as u64 + 20076, 144);
				v137 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				v138 = (l64(v131)[first(&v118)] as u64);
				v139 = (((cx.fp as u64 + 20096).wrapping_add(first(&v118) as u64 * 144)) as *const u32).read_unaligned();
				v140 = (words1(v134)[first(&v118)] as u32);
				v141 = (words1(v135)[first(&v118)] as u32);
				v142 = (((cx.fp as u64 + 20076).wrapping_add(first(&v118) as u64 * 144)) as *const u32).read_unaligned();
				i19616e6b3d621d00(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v118, v121, v138, v139, v138, v140, v141, v142, v89);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i505e2cd5e5a90941(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, a2, v41, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f0a9172e6b97c24(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: u64;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v191: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v95, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v115 as u32));
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v120 = (l64(v116)[first(&v95)] as u64);
				v122 = eq64(v116, splat64(v120 as u64));
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v128 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v120, v118);
					v132 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v95, 64);
				v136 = (((v114 as u64)) as *const u32).read_unaligned();
				v137 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v136 as u32));
				v138 = fla(cx.fp as u64 + 37632, 104);
				v140 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v140 as u32));
				v142 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v95, 64);
				v144 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v95);
				v147 = fla(cx.fp as u64 + 40960, 104);
				v148 = (l64(v141)[first(&v95)] as u64);
				v150 = eq64(v141, splat64(v148 as u64));
				v151 = bic_r(v95, v150);
				v152 = (l64(v107)[first(&v95)] as u64);
				v154 = eq64(v107, splat64(v152 as u64));
				v155 = bic_r(v95, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v141, v107, v146);
					v160 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v148, v152, v146);
					v164 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v95, 104);
				v168 = fla(cx.fp as u64 + 44288, 352);
				v169 = (l64(v113)[first(&v95)] as u64);
				v171 = eq64(v113, splat64(v169 as u64));
				v172 = bic_r(v95, v171);
				v173 = orr_r(v155, v172);
				v174 = (l64(v137)[first(&v95)] as u64);
				v176 = eq64(v137, splat64(v174 as u64));
				v177 = bic_r(v95, v176);
				v178 = orr_r(v173, v177);
				v179 = (l64(v138)[first(&v95)] as u64);
				v181 = eq64(v138, splat64(v179 as u64));
				v182 = bic_r(v95, v181);
				v183 = orr_r(v178, v182);
				v184 = any(&v183);
				if v184 {
					i169ceccb3de1df44(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, v137, v138);
					v187 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				} else {
					i904e0b2934816f58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v152, v169, v174, v179);
					v191 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				}
			}
			ib467306062206081(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v168, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f2007b8cf7a9b1f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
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
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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

/// `wv_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f678e1e782d4798(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v105: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v398: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: u32;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v259: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v366: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v373: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v19 = 0i64;
	v32 = false;
	v33 = 0u64;
	v34 = (((a3 as u64)) as *const u64).read_unaligned();
	v36 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v37 = a4.wrapping_add(324u64);
	v38 = (((v37 as u64)) as *const u32).read_unaligned();
	v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a5), splat(0u32 as u32))));
	v45 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v42), 1);
	v47 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v49 = add_r(splat(v47 as u32), mul_r(splat(4u32 as u32), v45));
	v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v49), 1);
	v53 = add_r(v52, splat(24u32 as u32));
	v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v53), 1);
	v57 = fla(cx.fp as u64 + 8704, 256);
	v58 = fla(cx.fp as u64 + 35840, 256);
	cpy(at((cx.fp as u64 + 35840), iota(0), 256), [(a0 as u64); 8], &v5, 176);
	v60 = fla(cx.fp as u64 + 36016, 256);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a1 as u64), |j| (((cx.fp as u64 + 36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 36024, 256);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a2 as u64), |j| (((cx.fp as u64 + 36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 36032, 256);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a4 as u64), |j| (((cx.fp as u64 + 36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 36040, 256);
	{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64 + 36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	cpy(at((cx.fp as u64 + 35840).wrapping_add(208u64), iota(0), 256), [(a3 as u64); 8], &v5, 48);
	v70 = fla(cx.fp as u64 + 44032, 256);
	cpy(at((cx.fp as u64 + 44032), iota(0), 256), at((cx.fp as u64 + 35840), iota(0), 256), &v5, 256);
	v72 = fla(cx.fp as u64 + 16896, 256);
	cpy(at((cx.fp as u64 + 16896), iota(0), 256), at((cx.fp as u64 + 44032), iota(0), 256), &v5, 256);
	cpy(at((cx.fp as u64 + 8704), iota(0), 256), at((cx.fp as u64 + 16896), iota(0), 256), &v5, 256);
	(v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v103 = any(&v76);
			if v103 {
				v109 = clt_r(v77, v56);
				v110 = and_r(v76, v109);
				v111 = any(&v110);
				if v111 {
					'b11: {
						v114 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v110, splat64(a1 as u64), v45, v77);
						v116 = add64(splat64(a1 as u64), cat_w(v114, R([vdupq_n_u32(0); 1])));
						v117 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v110, v114), 1);
						v118 = bsl_r(v110, v117, v78);
						v119 = ceq_r(v118, splat(6u32 as u32));
						v122 = bsl_r(v110, orr_r(v119, ceq_r(v118, splat(8u32 as u32))), v79);
						v123 = v122;
						v124 = and_r(v110, v123);
						v125 = orr_r(v80, v124);
						v126 = bic_r(v110, v125);
						v127 = any(&v126);
						if v127 {
							'b12: {
								v130 = add_r(v114, splat(24u32 as u32));
								v132 = add64(splat64(a1 as u64), cat_w(v130, R([vdupq_n_u32(0); 1])));
								v133 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v126, v130), 1);
								v134 = bsl_r(v126, v133, v81);
								v135 = ceq_r(v134, splat(4294967295u32 as u32));
								v136 = v135;
								v137 = bic_r(v126, v136);
								v138 = any(&v137);
								if v138 {
									v164 = add_r(v114, splat(12u32 as u32));
									v167 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v137, v164), 1);
									v169 = bsl_r(v137, and_r(v167, splat(255u32 as u32)), v82);
									v171 = bsl_r(v137, cne_r(v169, splat(255u32 as u32)), v135);
									(v174, v175) = (v171, v169);
									break 'b12;
								} else {
									(v174, v175) = (v135, v82);
									break 'b12;
								}
							}
							'b17: {
								v176 = v174;
								v177 = bic_r(v126, v176);
								v178 = any(&v177);
								if v178 {
									v180 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v177, v114), 1);
									v181 = bsl_r(v177, v180, v83);
									v183 = bsl_r(v177, ceq_r(v181, splat(7u32 as u32)), v174);
									(v186, v187) = (v183, v181);
									break 'b17;
								} else {
									(v186, v187) = (v174, v83);
									break 'b17;
								}
							}
							v188 = v186;
							v189 = and_r(v126, v188);
							v190 = bic_r(v126, v189);
							v191 = any(&v190);
							if v191 {
								'b22: {
									v193 = add_r(v114, splat(4u32 as u32));
									v196 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v190, v193), 1);
									v197 = bsl_r(v190, v196, v84);
									v198 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v190, splat64(a2 as u64), v197);
									v199 = ceq_r(v198, splat(4294967295u32 as u32));
									v200 = v199;
									v201 = bic_r(v190, v200);
									v202 = any(&v201);
									if v202 {
										v208 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(4u32 as u32))));
										v211 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v201, v208), 1);
										v212 = bsl_r(v201, v211, v85);
										v214 = bsl_r(v201, ceq_r(v212, splat(4294967295u32 as u32)), v199);
										(v217, v218) = (v214, v212);
										break 'b22;
									} else {
										(v217, v218) = (v199, v85);
										break 'b22;
									}
								}
								'b25: {
									v219 = v217;
									v220 = bic_r(v190, v219);
									v221 = any(&v220);
									if v221 {
										v226 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(4u32 as u32))));
										v229 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v220, v226), 1);
										v230 = bsl_r(v220, v229, v86);
										v232 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v235 = add_r(add_r(splat(v232 as u32), mul_r(splat(128u32 as u32), v230)), splat(8u32 as u32));
										v238 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v220, v235), 1);
										v240 = bsl_r(v220, cne_r(v238, splat(0u32 as u32)), v87);
										v242 = bsl_r(v220, ceq_r(v240, R([vdupq_n_u32(0); 1])), v217);
										(v245, v246, v247) = (v242, v230, v240);
										break 'b25;
									} else {
										(v245, v246, v247) = (v217, v86, v87);
										break 'b25;
									}
								}
								v248 = v245;
								v249 = and_r(v190, v248);
								v250 = orr_r(v189, v249);
								v251 = bic_r(v190, v125);
								v252 = bic_r(v251, v250);
								v253 = any(&v252);
								if v253 {
									'b30: {
										v255 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v130), 1);
										v256 = bsl_r(v252, v255, v88);
										v257 = add_r(splat(4u32 as u32), v256);
										v258 = (((v37 as u64)) as *const u32).read_unaligned();
										v259 = bsl_r(v252, splat(v258 as u32), v89);
										v264 = bsl_r(v252, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v259, a5), v257))), v90);
										v267 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v252, v264), 1);
										v268 = add_r(v114, splat(12u32 as u32));
										v270 = add64(splat64(a1 as u64), cat_w(v268, R([vdupq_n_u32(0); 1])));
										v271 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v268), 1);
										v274 = bsl_r(v252, and_r(R(core::array::from_fn(|r| vshlq_u32(v271.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v91);
										v276 = ceq_r(v274, splat(2u32 as u32));
										v277 = and_r(v252, v276);
										v278 = bic_r(v252, v276);
										v279 = any(&v277);
										if v279 {
											v282 = id453c3419d3622a6(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v277, splat64(a2 as u64), splat64(a3 as u64), v198);
											v283 = bsl_r(v277, v282, v92);
											v286 = v283;
											break 'b30;
										} else {
											v286 = v92;
											break 'b30;
										}
									}
									'b33: {
										v287 = bsl_r(v278, splat(4294967295u32 as u32), v286);
										v288 = ceq_r(v287, splat(4294967295u32 as u32));
										v291 = and_r(v288, cne_r(and_r(v267, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v292 = v291;
										v293 = and_r(v252, v292);
										v294 = any(&v293);
										if v294 {
											v296 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v293, splat64(a2 as u64), splat64(a3 as u64), v198);
											v298 = bsl_r(v293, cne_r(v296, splat(4294967295u32 as u32)), v291);
											v301 = v298;
											break 'b33;
										} else {
											v301 = v291;
											break 'b33;
										}
									}
									'b36: {
										v302 = v301;
										v303 = and_r(v252, v302);
										v304 = bic_r(v252, v302);
										v305 = any(&v303);
										if v305 {
											v307 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, splat64(a2 as u64), splat64(a3 as u64), v198);
											v308 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, splat64(a2 as u64), splat64(a3 as u64), v198);
											v309 = add_r(splat(v36 as u32), v308);
											v313 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v303, v309), 4);
											v314 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v303, a0, v313);
											v315 = bsl_w(v303, v314, v93);
											v317 = lda_u32(add64(v315, splat64(344u64 as u64)), v303);
											v318 = bsl_r(v303, v317, v94);
											v320 = ia8ec64c0e5ff0367(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, a0, a3, v307, v267, sub_r(v318, splat(1u32 as u32)));
											v321 = bsl_w(v303, v320, v95);
											(v324, v325, v326) = (v321, v315, v318);
											break 'b36;
										} else {
											(v324, v325, v326) = (v95, v93, v94);
											break 'b36;
										}
									}
									'b41: {
										v327 = any(&v304);
										if v327 {
											'b42: {
												v330 = cne_r(v287, splat(4294967295u32 as u32));
												v331 = and_r(v304, v330);
												v332 = bic_r(v304, v330);
												v333 = any(&v331);
												if v333 {
													v348 = add_r(splat(v36 as u32), v287);
													v352 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v331, v348), 4);
													v353 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v331, a0, v352);
													v354 = bsl_w(v331, v353, v96);
													v356 = lda_u32(add64(v354, splat64(344u64 as u64)), v331);
													v357 = bsl_r(v331, v356, v97);
													v359 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v331, v354, v267, sub_r(v357, splat(1u32 as u32)));
													v360 = bsl_w(v331, v359, v324);
													(v363, v364, v365) = (v360, v354, v357);
													break 'b42;
												} else {
													(v363, v364, v365) = (v324, v96, v97);
													break 'b42;
												}
											}
											v366 = any(&v332);
											if v366 {
												v368 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v332, v268), 1);
												v371 = bsl_r(v332, and_r(R(core::array::from_fn(|r| vshlq_u32(v368.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v98);
												v372 = (((v37 as u64)) as *const u32).read_unaligned();
												v373 = bsl_r(v332, splat(v372 as u32), v99);
												v378 = bsl_r(v332, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v373, a5), splat(2u32 as u32)))), v100);
												v381 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v332, v378), 1);
												v383 = idf895e984c1884a5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v332, v57, v198, v371, v381);
												v387 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(1u32 as u32))));
												v390 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v332, v387), 1);
												v391 = bsl_r(v332, v390, v101);
												v393 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v332, a0, v383, v267, sub_r(v391, splat(1u32 as u32)));
												v394 = bsl_w(v332, v393, v363);
												(v336, v337, v338, v339, v340, v341, v342) = (v394, v364, v365, v371, v373, v378, v391);
												break 'b41;
											} else {
												(v336, v337, v338, v339, v340, v341, v342) = (v363, v364, v365, v98, v99, v100, v101);
												break 'b41;
											}
										} else {
											(v336, v337, v338, v339, v340, v341, v342) = (v324, v96, v97, v98, v99, v100, v101);
											break 'b41;
										}
									}
									v344 = lt64s(v102, v336);
									v345 = and_r(v252, v344);
									v346 = bsl_w(v345, v336, v102);
									(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v197, v218, v246, v247, v256, v259, v264, v274, v287, v325, v326, v336, v337, v338, v339, v340, v341, v342, v346);
									break 'b11;
								} else {
									(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v197, v218, v246, v247, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b11;
								}
							} else {
								(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b11;
							}
						} else {
							(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
							break 'b11;
						}
					}
					if v127 {
						v398 = bsl_r(v126, add_r(v77, splat(1u32 as u32)), v77);
						(v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v126, v398, v118, v122, v125, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162);
						continue 'l1;
					} else {
						v105 = v162;
						break 'b6;
					}
				} else {
					v105 = v102;
					break 'b6;
				}
			} else {
				v105 = v102;
				break 'b6;
			}
		}
		return add64(v105, splat64((1i64 as i64) as u64));
	}
}

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f6f11ba864d3804(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, true);
		v11 = fla(cx.fp as u64 + 54272, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 54272), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, splat(v16 as u32));
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v21 = (l64(v17)[first(&v2)] as u64);
		v23 = eq64(v17, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v17, v19);
			v28 = fla(cx.fp as u64 + 37888, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 37888), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v21, v19);
			v32 = fla(cx.fp as u64 + 37888, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 37888), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v36 = (((v15 as u64)) as *const u32).read_unaligned();
		v37 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, splat(v36 as u32));
		v38 = fla(cx.fp as u64 + 34816, 64);
		cpy(at((cx.fp as u64 + 34816), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v40 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 64);
		v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v2);
		v44 = cne_r(v42, splat(0u32 as u32));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			'b9: {
				v48 = fla(cx.fp as u64 + 25088, 280);
				v49 = (l64(v8)[first(&v45)] as u64);
				v51 = eq64(v8, splat64(v49 as u64));
				v52 = bic_r(v45, v51);
				v53 = (l64(v37)[first(&v45)] as u64);
				v55 = eq64(v37, splat64(v53 as u64));
				v56 = bic_r(v45, v55);
				v57 = orr_r(v52, v56);
				v58 = any(&v57);
				if v58 {
					ic630c8e3785f8995(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v45, v8, v37);
					v64 = fla(cx.fp as u64 + 58880, 280);
					cpy(at((cx.fp as u64 + 25088), iota(0), 280), at((cx.fp as u64 + 58880), iota(0), 280), &v45, 280);
					break 'b9;
				} else {
					i64b4208a05b778aa(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v45, v49, v53);
					v68 = fla(cx.fp as u64 + 58880, 280);
					cpy(at((cx.fp as u64 + 25088), iota(0), 280), at((cx.fp as u64 + 58880), iota(0), 280), &v45, 280);
					break 'b9;
				}
			}
			v71 = fla(cx.fp as u64 + 34816, 280);
			cpy(at((cx.fp as u64 + 34816), iota(0), 280), at((cx.fp as u64 + 25088), iota(0), 280), &v45, 280);
			v73 = fla(cx.fp as u64 + 34828, 280);
			v74 = ld_u32(((cx.fp as u64 + 34828)) as *const u8, iota(0), 280);
			v75 = fla(cx.fp as u64 + 34840, 280);
			v76 = ld_u32(((cx.fp as u64 + 34840)) as *const u8, iota(0), 280);
			v77 = mul_r(v74, v76);
			v78 = fla(cx.fp as u64 + 34832, 280);
			v79 = ld_u32(((cx.fp as u64 + 34832)) as *const u8, iota(0), 280);
			v80 = fla(cx.fp as u64 + 34844, 280);
			v81 = ld_u32(((cx.fp as u64 + 34844)) as *const u8, iota(0), 280);
			v83 = add_r(v77, mul_r(v79, v81));
			v84 = fla(cx.fp as u64 + 34836, 280);
			v85 = ld_u32(((cx.fp as u64 + 34836)) as *const u8, iota(0), 280);
			v86 = fla(cx.fp as u64 + 34848, 280);
			v87 = ld_u32(((cx.fp as u64 + 34848)) as *const u8, iota(0), 280);
			v90 = bsl_r(v45, add_r(v83, mul_r(v85, v87)), splat(0u32 as u32));
			v61 = v90;
			break 'b8;
		} else {
			v61 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v61;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f9fc8ac75cf5e29(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fac0fbcf16674f2(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: R<2>;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v41: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: bool;
	let mut v46: R<1>;
	let mut v50: bool;
	let mut v116: bool;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v108: u32;
	let mut v64: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v66: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v136: bool;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v104: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v174: u32;
	let mut v175: u32;
	let mut v171: R<1>;
	let mut v180: u32;
	let mut v181: u32;
	let mut v225: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v229: u32;
	let mut v230: u32;
	let mut v231: u32;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v239: u32;
	let mut v217: u32;
	let mut v233: u32;
	let mut v234: bool;
	let mut v279: u32;
	let mut v250: u32;
	let mut v251: u32;
	let mut v253: bool;
	let mut v256: bool;
	let mut v257: u32;
	let mut v282: R<2>;
	let mut v259: u32;
	let mut v263: u32;
	let mut v261: u32;
	let mut v264: R<1>;
	let mut v269: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = fla(cx.fp as u64 + 6656, 216);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31, v32) = (0u32, v8, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v37 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					v38 = if any(&v4) { v37 } else { v31 };
					if ((v38 != 8u32)) {
						v46 = v32;
						break 'b9;
					} else {
						v50 = any(&v4);
						if v50 {
							v52 = add64(v22, splat64(56u64 as u64));
							v53 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
							v57 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, splat64(v21 as u64), v30, add64(v52, mul64(cat_w(v53, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
							v58 = ceq_r(v57, splat(v25 as u32));
							(v61, v62, v63) = (v4, splat(0u32 as u32), v58);
							'l16: loop {
								'b28: {
									v64 = any(&v61);
									if v64 {
										v86 = and_r(clt_r(v62, v57), v63);
										v87 = and_r(v61, v86);
										v88 = any(&v87);
										if v88 {
											v91 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
											v94 = add64(v52, mul64(cat_w(v91, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v98 = lda_u32(add64(v94, mul64(cat_w(v62, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v87);
											v100 = bsl_r(v87, ceq_r(v98, v62), v63);
											if v88 {
												v104 = bsl_r(v87, add_r(v62, splat(1u32 as u32)), v62);
												(v61, v62, v63) = (v87, v104, v100);
												continue 'l16;
											} else {
												v66 = v100;
												break 'b28;
											}
										} else {
											v66 = v63;
											break 'b28;
										}
									} else {
										v66 = v63;
										break 'b28;
									}
								}
								v68 = bsl_r(v4, orr_r(v32, v66), v32);
								v69 = add64(v22, splat64(36u64 as u64));
								v70 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v69, mul64(cat_w(v70, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4, splat(8u32 as u32));
								v75 = add64(v22, splat64(16u64 as u64));
								v76 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v4, add_r(v76, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v75, mul64(cat_w(v76, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4, v57);
								v46 = v68;
								break 'b9;
							}
						} else {
							v46 = v32;
							break 'b9;
						}
					}
				}
				v47 = any(&v4);
				if v47 {
					v108 = if any(&v4) { v30.wrapping_add(1u32) } else { v30 };
					if v47 {
						if ((v108 < v27)) {
							(v30, v31, v32) = (v108, v38, v46);
							continue 'l3;
						} else {
							v41 = v46;
							break 'b4;
						}
					} else {
						v41 = v46;
						break 'b4;
					}
				} else {
					v41 = v46;
					break 'b4;
				}
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	v42 = any(&v4);
	if v42 {
		'b17: {
			v116 = (v25 <= 8u32);
			if v116 {
				v120 = bsl_r(v4, ceq_r(v41, R([vdupq_n_u32(0); 1])), splat(if v116 { u32::MAX } else { 0 }));
				v123 = v120;
				break 'b17;
			} else {
				v123 = splat(if v116 { u32::MAX } else { 0 });
				break 'b17;
			}
		}
		'b30: {
			v124 = v123;
			v125 = and_r(v4, v124);
			v126 = any(&v125);
			if v126 {
				(v134, v135) = (v125, splat(0u32 as u32));
				'l29: loop {
					'b39: {
						v136 = any(&v134);
						if v136 {
							v154 = clt_r(v135, splat(v25 as u32));
							v155 = and_r(v134, v154);
							v156 = any(&v155);
							if v156 {
								v159 = add64(v22, splat64(56u64 as u64));
								v160 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v163 = add64(v159, mul64(cat_w(v160, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v163, mul64(cat_w(v135, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v155, v135);
								if v156 {
									v171 = bsl_r(v155, add_r(v135, splat(1u32 as u32)), v135);
									(v134, v135) = (v155, v171);
									continue 'l29;
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						} else {
							break 'b39;
						}
					}
					v138 = add64(v22, splat64(36u64 as u64));
					v139 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
					sta_u32(add64(v138, mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v125, splat(8u32 as u32));
					v144 = add64(v22, splat64(16u64 as u64));
					v145 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v125, add_r(v145, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v144, mul64(cat_w(v145, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v125, splat(v25 as u32));
					break 'b30;
				}
			} else {
				break 'b30;
			}
		}
		'b42: {
			v130 = fla(cx.fp as u64 + 6660, 216);
			v131 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
			{ let i = words1(iota(0)); stj_u32(v4, v131, |j| (((cx.fp as u64 + 6660)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			if v42 {
				if v28 {
					(v174, v175) = (0u32, v8);
					'l45: loop {
						'b52: {
							v180 = (((v21.wrapping_add(((64u32.wrapping_add(v174.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v181 = if any(&v4) { v180 } else { v175 };
							if ((((v181 & 1u32)) == 0u32)) {
								break 'b52;
							} else {
								if v42 {
									v193 = add64(v22, splat64(36u64 as u64));
									v194 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
									sta_u32(add64(v193, mul64(cat_w(v194, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4, splat(v181 as u32));
									v199 = add64(v22, splat64(16u64 as u64));
									v200 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
									v203 = add64(v199, mul64(cat_w(v200, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v204 = add64(v22, splat64(56u64 as u64));
									v205 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
									v209 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, splat64(v21 as u64), v174, add64(v204, mul64(cat_w(v205, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
									sta_u32(v203, v4, v209);
									v211 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
									{ let i = words1(iota(0)); stj_u32(v4, add_r(v211, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
									break 'b52;
								} else {
									break 'b52;
								}
							}
						}
						if v42 {
							v217 = if any(&v4) { v174.wrapping_add(1u32) } else { v174 };
							if v42 {
								if ((v217 < v27)) {
									(v174, v175) = (v217, v181);
									continue 'l45;
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
				} else {
					break 'b42;
				}
			} else {
				break 'b42;
			}
		}
		if v42 {
			'b57: {
				v225 = fla(cx.fp as u64 + 6668, 216);
				{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				if v42 {
					if v28 {
						(v229, v230, v231) = (0u32, v8, v8);
						'l60: loop {
							'b70: {
								v233 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v234 = (v233 != 0u32);
								if v234 {
									v250 = (((v21.wrapping_add(((64u32.wrapping_add(v229.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v251 = if any(&v4) { v250 } else { v230 };
									v253 = if any(&v4) { ((v251 == 32u32)) } else { v234 };
									(v256, v257) = (v253, v251);
									break 'b70;
								} else {
									(v256, v257) = (v234, v230);
									break 'b70;
								}
							}
							'b73: {
								if v256 {
									v259 = if any(&v4) { 1u32 } else { v231 };
									v263 = v259;
									break 'b73;
								} else {
									v261 = if any(&v4) { 0u32 } else { v231 };
									v263 = v261;
									break 'b73;
								}
							}
							v264 = ld_u32(((cx.fp as u64 + 6668)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v4, add_r(v264, splat(v263 as u32)), |j| (((cx.fp as u64 + 6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v42 {
								v269 = if any(&v4) { v229.wrapping_add(1u32) } else { v229 };
								if v42 {
									if ((v269 < v27)) {
										(v229, v230, v231) = (v269, v257, v263);
										continue 'l60;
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
				} else {
					break 'b57;
				}
			}
			'b67: {
				v236 = fla(cx.fp as u64 + 6664, 216);
				v237 = ld_u32(((cx.fp as u64 + 6668)) as *const u8, iota(0), 216);
				v239 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v239 == 3u32)) {
					v279 = v25;
					break 'b67;
				} else {
					v279 = 0u32;
					break 'b67;
				}
			}
			{ let i = words1(iota(0)); stj_u32(v4, add_r(v237, splat(v279 as u32)), |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v282 = fla(cx.fp as u64 + 15360, 216);
			cpy(at((cx.fp as u64 + 15360), iota(0), 216), at((cx.fp as u64 + 6656), iota(0), 216), &v4, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc5354a578e16a8(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return v12;
}

/// `clif_f17_length`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fd1d81778e9e6a5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i7f02f10b1be4c7ca(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i9b7286ca680a3402(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 2u32, 3u32, a3);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i6e77752e9a789246(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fd7d3a525e61e6d(cx: Cx) {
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
	i3d9c6cdbf862f405(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_alive`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i400254d01123e9e7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 1]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = id361c4f06d74fd9e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = if0a3fd1da431a65b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, v35, v27);
						v38 = bsl_r(v31, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v29);
						v41 = v38;
						break 'b8;
					} else {
						v41 = v29;
						break 'b8;
					}
				}
				v42 = bsl_r(v18, v41, splat(if true { u32::MAX } else { 0 }));
				v23 = v42;
				break 'b5;
			} else {
				v23 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v21 = id3d4437db440b77e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `ukl_atomic_add_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4005fef1796bd02a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		v4 = (l64(a0)[first(&v0)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = any(&v7);
		if v8 {
			v12 = { let a = l64(add64(a0, a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 8]; let b = bits(&v0); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v16 = v12;
			break 'b3;
		} else {
			v14 = i5bbf7ee7d3712829(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v4, a1, a2);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `wave_gate_lowest_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4017d789b8e546f9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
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
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ide121a1c743e5a3c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5ba87d3bb84a0e74(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `member_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4030376529f85f7a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v86: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = i0fe660e174367771(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), splat(1u32 as u32), 0u64);
			v32 = lo::<1, 2>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i1e6ecc623586b89d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i3273add54b1f5b3e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla(cx.fp as u64 + 8448, 352);
				v54 = fla(cx.fp as u64 + 19712, 352);
				i70b422a15a59a495(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a0, splat(v22 as u32), v20, a2, splat(v24 as u32));
				v56 = fla(cx.fp as u64 + 50688, 352);
				cpy(at((cx.fp as u64 + 19712), iota(0), 352), at((cx.fp as u64 + 50688), iota(0), 352), &v50, 352);
				cpy(at((cx.fp as u64 + 8448), iota(0), 352), at((cx.fp as u64 + 19712), iota(0), 352), &v50, 352);
				v59 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											v97 = and_r(clt_r(v82, splat(v24 as u32)), v83);
											v98 = and_r(v81, v97);
											v99 = any(&v98);
											if v99 {
												v103 = i6c52d004f45be985(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v98, add64(v53, splat64(184u64 as u64)), v63, v82);
												v104 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v98, v20, a2, v82);
												v106 = bsl_r(v98, eq64(v103, v104), v83);
												v107 = bic_r(v98, v64);
												v108 = any(&v107);
												if v108 {
													v112 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
													(v81, v82, v83) = (v107, v112, v106);
													continue 'l15;
												} else {
													v86 = v106;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v115 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v92, v53);
										v116 = bsl_r(v92, v115, v63);
										(v62, v63, v64, v65) = (v92, v116, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `wv_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40409016b43e81e4(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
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

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i409b5f9c9863f9d1(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	'b3: {
		v3 = k;
		v6 = 0u32;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, splat(v10 as u32));
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(340u64);
			v21 = cgt_r(v12, splat(v10 as u32));
			v22 = bic_r(v16, v21);
			{ let a = [(v19 as u64); 8]; let xs = words1(sub_r(v13, bsl_r(v22, splat(v10 as u32), v12))); let ys = [0; 8]; let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v7, v6);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `drop_parts_drop_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40aa78320067803c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		idb76df812e0d5f0a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_docs_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40adec6857c6afa0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a3)[first(&v1)] as u64);
		v14 = eq64(a3, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (((a2 as u64)) as *const u64).read_unaligned();
			v21 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, a0, splat(((v19 as u32)) as u32));
			v23 = lda_u64(add64(v21, splat64(328u64 as u64)), v1);
			v24 = lo::<1, 2>(v23);
			v28 = v24;
			break 'b3;
		} else {
			v26 = icb72e2b7b5f21c8c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1, a2, v12, a4, a5);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `src_diff`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41142543181a6fe8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v88: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i32;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v2);
				v20 = ne64(v18, splat64(0u64 as u64));
				v21 = and_r(v2, v20);
				v22 = any(&v21);
				if v22 {
					v28 = lda_u64(v17, v21);
					v30 = lda_u64(add64(v28, splat64(600u64 as u64)), v21);
					v36 = lda_u32(add64(v28, add64(v30, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
					(v39, v40) = (v21, v36);
					break 'b6;
				} else {
					(v39, v40) = (v5, splat(v8 as u32));
					break 'b6;
				}
			}
			v41 = bic_r(v2, v39);
			v42 = any(&v41);
			if v42 {
				'b11: {
					v44 = fla(cx.fp as u64 + 7424, 80);
					v45 = fla(cx.fp as u64 + 6912, 4);
					v46 = fla(cx.fp as u64 + 7168, 1);
					v47 = fla(cx.fp as u64 + 9984, 80);
					v48 = (l64(a0)[first(&v41)] as u64);
					v50 = eq64(a0, splat64(v48 as u64));
					v51 = bic_r(v41, v50);
					v52 = (l64(v45)[first(&v41)] as u64);
					v54 = eq64(v45, splat64(v52 as u64));
					v55 = bic_r(v41, v54);
					v56 = orr_r(v51, v55);
					v57 = (l64(v46)[first(&v41)] as u64);
					v59 = eq64(v46, splat64(v57 as u64));
					v60 = bic_r(v41, v59);
					v61 = orr_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						i662d257d1eb65ff1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, a0, a1, v45, v46);
						v66 = fla(cx.fp as u64 + 29184, 80);
						cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v41, 80);
						break 'b11;
					} else {
						i3c726220571abb19(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, v48, a1, v52, v57);
						v70 = fla(cx.fp as u64 + 29184, 80);
						cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v41, 80);
						break 'b11;
					}
				}
				'b16: {
					cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 9984), iota(0), 80), &v41, 80);
					v74 = cne_r(ld_u8(((cx.fp as u64 + 7168)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
					v75 = v74;
					v76 = bic_r(v41, v75);
					v77 = any(&v76);
					if v77 {
						'b17: {
							v79 = fla(cx.fp as u64 + 7488, 80);
							v80 = cne_r(ld_u8(((cx.fp as u64 + 7488)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
							v81 = v80;
							v82 = and_r(v76, v81);
							v83 = bic_r(v76, v81);
							v84 = any(&v82);
							if v84 {
								v90 = ld_u64(((cx.fp as u64 + 7424)) as *const u8, iota(0), 80);
								v91 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 6912)) as *const u32).add(8 * r))));
								v92 = fla(cx.fp as u64 + 7468, 80);
								v93 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
								v94 = sub_r(v91, v93);
								v96 = lda_u64(add64(v90, splat64(600u64 as u64)), v82);
								v102 = lda_u32(add64(v90, add64(v96, cat_w(mul_r(splat(4u32 as u32), v94), R([vdupq_n_u32(0); 1])))), v82);
								v105 = v102;
								break 'b17;
							} else {
								v105 = splat(v8 as u32);
								break 'b17;
							}
						}
						v107 = bsl_r(v76, bsl_r(v83, splat((1i64 as i32) as u32), v105), splat((-1i64 as i32) as u32));
						v87 = v107;
						break 'b16;
					} else {
						v87 = splat((-1i64 as i32) as u32);
						break 'b16;
					}
				}
				v88 = bsl_r(v41, v87, v40);
				v26 = v88;
				break 'b5;
			} else {
				v26 = v40;
				break 'b5;
			}
		} else {
			v24 = i5f4d284bcf83b1fb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}


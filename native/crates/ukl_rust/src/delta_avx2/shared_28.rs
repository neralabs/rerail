//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_join_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70d262dc109dd174(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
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
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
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
						v151 = (words1(v150)[first(&v58) & 7] as u32);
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

/// `wave_join_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70e2bda8b187507f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71121a69e5d81317(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	'b3: {
		v2 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v12 = fla((cx.fp as u64).wrapping_add(14080), 208);
		ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, false);
		v14 = fla((cx.fp as u64).wrapping_add(80896), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(80896), &v2, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
		v17 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v23 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(64512), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(64512), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(61440), 64);
		cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(20736), &v2, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(61440)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v2);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v2, v36);
		v38 = any(&v37);
		if v38 {
			cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(61440)) as *const u8, iota(0), 64);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v37);
			v44 = fla((cx.fp as u64).wrapping_add(25088), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v11);
			v46 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(76800), &v37, 216);
			v48 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 216);
			v49 = fla((cx.fp as u64).wrapping_add(32000), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(76800), &v37, 216);
			v53 = ld_u32(((cx.fp as u64).wrapping_add(32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v54 = add_r(v48, v53);
			cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v56 = ld_u64(((cx.fp as u64).wrapping_add(61440)) as *const u8, iota(0), 64);
			v58 = lda_u32(add64(v56, splat64(4u64 as u64)), v37);
			v59 = mul_r(v54, v58);
			v61 = cgt_r(v43, v59);
			v62 = bic_r(v37, v61);
			v63 = bsl_r(v62, v59, v43);
			v64 = fla((cx.fp as u64).wrapping_add(38912), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(76800), &v37, 216);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 216);
			v68 = fla((cx.fp as u64).wrapping_add(45824), 472);
			if77d13bb46ff945c(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v11, splat64(v29 as u64));
			v70 = fla((cx.fp as u64).wrapping_add(98304), 472);
			cpyb((cx.fp as u64).wrapping_add(45824), (cx.fp as u64).wrapping_add(98304), &v37, 472);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(45824).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v75 = mul_r(v67, add_r(v73, splat(1u32 as u32)));
			v77 = cgt_r(v63, v75);
			v78 = bic_r(v37, v77);
			v79 = bsl_r(v78, v75, v63);
			v80 = fla((cx.fp as u64).wrapping_add(7608), 208);
			v81 = ld_u64(((cx.fp as u64).wrapping_add(7608)) as *const u8, iota(0), 208);
			v82 = i4b5bdd0e41f4cd70(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v81);
			cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v84 = ld_u64(((cx.fp as u64).wrapping_add(61440)) as *const u8, iota(0), 64);
			v86 = lda_u32(add64(v84, splat64(4u64 as u64)), v37);
			v87 = mul_r(v82, v86);
			v89 = cgt_r(v79, v87);
			v90 = bic_r(v37, v89);
			v92 = bsl_r(v37, bsl_r(v90, v87, v79), splat(0u32 as u32));
			v95 = v92;
			break 'b3;
		} else {
			v95 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v95;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i712603e53455799e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v208: u32;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v219: u32;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v204: R<1>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v225: u32;
	let mut v230: u64;
	let mut v231: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v243: u64;
	let mut v244: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v369: u64;
	let mut v370: R<2>;
	let mut v371: u64;
	let mut v374: u64;
	let mut v375: R<2>;
	let mut v376: u64;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v326: R<1>;
	let mut v328: R<2>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v339: bool;
	let mut v358: R<1>;
	let mut v341: u32;
	let mut v342: R<1>;
	let mut v347: R<1>;
	let mut v349: R<2>;
	let mut v354: R<1>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				v132 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v132);
				v135 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v135);
				v138 = (((v136.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v140 = (((v133.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v141 = 4u32.wrapping_add(v140);
				v142 = (((v81 as u64)) as *const u32).read_unaligned();
				(v145, v146, v147, v148, v149, v150, v151) = (v127, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v152 = any(&v145);
						if v152 {
							v159 = clt_r(v146, splat(v138 as u32));
							v160 = and_r(v145, v159);
							v161 = any(&v160);
							if v161 {
								'b23: {
									v165 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v160, splat(v165 as u32), v147);
									v171 = bsl_r(v160, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v146), splat(3u32 as u32)))), v148);
									v174 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v160, v171), 1);
									v177 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v178 = and_r(v160, v177);
									v179 = bic_r(v160, v178);
									v180 = bic_r(v179, v126);
									v181 = any(&v180);
									if v181 {
										v184 = ia86dc7a7b639edb3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v180, splat64(v133 as u64), splat64(v136 as u64), v146, v142);
										v185 = v184;
										v186 = and_r(v180, v185);
										v187 = bic_r(v180, v185);
										v188 = and_r(v174, splat(268435455u32 as u32));
										v190 = bsl_r(v186, add_r(v149, v188), v149);
										v192 = bsl_r(v187, add_r(v150, v188), v150);
										v194 = bsl_r(v187, add_r(v151, splat(1u32 as u32)), v151);
										(v197, v198, v199) = (v190, v192, v194);
										break 'b23;
									} else {
										(v197, v198, v199) = (v149, v150, v151);
										break 'b23;
									}
								}
								v200 = bic_r(v160, v126);
								v201 = any(&v200);
								if v201 {
									v204 = bsl_r(v200, add_r(v146, splat(1u32 as u32)), v146);
									(v145, v146, v147, v148, v149, v150, v151) = (v200, v204, v166, v171, v197, v198, v199);
									continue 'l13;
								} else {
									(v154, v155, v156) = (v198, v197, v199);
									break 'b18;
								}
							} else {
								(v154, v155, v156) = (v150, v149, v151);
								break 'b18;
							}
						} else {
							(v154, v155, v156) = (v150, v149, v151);
							break 'b18;
						}
					}
					if v128 {
						'b28: {
							v208 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v208 != 0u32)) {
								v219 = 0u32;
								break 'b28;
							} else {
								v214 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v214);
								v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v219 = v217;
								break 'b28;
							}
						}
						v220 = v78.wrapping_add(28u64);
						v221 = (((v220 as u64)) as *const u32).read_unaligned();
						v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v221);
						v224 = (((v222.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v225 = 4u32.wrapping_mul(v141);
						v230 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v219 as u32), v154))), R([vdupq_n_u32(0); 1])))[first(&v127) & 7] as u64);
						v231 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v89, 4u32, v230);
						v233 = splat(if ((!v231)) { u32::MAX } else { 0 });
						v234 = and_r(v127, v233);
						v235 = orr_r(v126, v234);
						v236 = bic_r(v127, v235);
						v237 = any(&v236);
						if v237 {
							v243 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v224 as u32), v155))), R([vdupq_n_u32(0); 1])))[first(&v236) & 7] as u64);
							v244 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v236, v89, 7u32, v243);
							v246 = splat(if ((!v244)) { u32::MAX } else { 0 });
							v247 = and_r(v236, v246);
							v248 = orr_r(v235, v247);
							v249 = bic_r(v236, v248);
							v250 = any(&v249);
							if v250 {
								v254 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v255 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v254);
								v256 = (((v220 as u64)) as *const u32).read_unaligned();
								v257 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v256);
								v259 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v260 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v259);
								(v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v249, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v224 as u32), splat(v43 as u32), splat(v43 as u32), splat(v219 as u32));
								'l33: loop {
									'b38: {
										v273 = any(&v263);
										if v273 {
											v279 = clt_r(v264, splat(v138 as u32));
											v280 = and_r(v263, v279);
											v281 = any(&v280);
											if v281 {
												'b45: {
													v284 = v136.wrapping_add(324u64);
													v285 = (((v284 as u64)) as *const u32).read_unaligned();
													v286 = bsl_r(v280, splat(v285 as u32), v265);
													v291 = bsl_r(v280, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, v264), splat(3u32 as u32)))), v266);
													v294 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v280, v291), 1);
													v297 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
													v298 = and_r(v280, v297);
													v299 = bic_r(v280, v298);
													v300 = bic_r(v299, v248);
													v301 = any(&v300);
													if v301 {
														'b46: {
															v304 = ia86dc7a7b639edb3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v300, splat64(v133 as u64), splat64(v136 as u64), v264, v142);
															v305 = v304;
															v306 = and_r(v300, v305);
															v307 = bic_r(v300, v305);
															v308 = any(&v306);
															if v308 {
																v320 = (((v284 as u64)) as *const u32).read_unaligned();
																v321 = bsl_r(v306, splat(v320 as u32), v267);
																v326 = bsl_r(v306, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v321, v264), splat(3u32 as u32)))), v268);
																v328 = add64(splat64(v136 as u64), cat_w(v326, R([vdupq_n_u32(0); 1])));
																{ let i = words1(v326); stj_u32(v306, orr_r(splat(536870912u32 as u32), v269), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v333 = bsl_r(v306, add_r(v269, and_r(v294, splat(268435455u32 as u32))), v269);
																(v336, v337, v338) = (v321, v326, v333);
																break 'b46;
															} else {
																(v336, v337, v338) = (v267, v268, v269);
																break 'b46;
															}
														}
														v339 = any(&v307);
														if v339 {
															v341 = (((v284 as u64)) as *const u32).read_unaligned();
															v342 = bsl_r(v307, splat(v341 as u32), v270);
															v347 = bsl_r(v307, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v342, v264), splat(3u32 as u32)))), v271);
															v349 = add64(splat64(v136 as u64), cat_w(v347, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v347); stj_u32(v307, orr_r(splat(536870912u32 as u32), v272), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v354 = bsl_r(v307, add_r(v272, and_r(v294, splat(268435455u32 as u32))), v272);
															(v311, v312, v313, v314, v315, v316) = (v336, v337, v338, v342, v347, v354);
															break 'b45;
														} else {
															(v311, v312, v313, v314, v315, v316) = (v336, v337, v338, v270, v271, v272);
															break 'b45;
														}
													} else {
														(v311, v312, v313, v314, v315, v316) = (v267, v268, v269, v270, v271, v272);
														break 'b45;
													}
												}
												v317 = bic_r(v280, v248);
												v318 = any(&v317);
												if v318 {
													v358 = bsl_r(v317, add_r(v264, splat(1u32 as u32)), v264);
													(v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v317, v358, v286, v291, v311, v312, v313, v314, v315, v316);
													continue 'l33;
												} else {
													(v275, v276) = (v316, v313);
													break 'b38;
												}
											} else {
												(v275, v276) = (v272, v269);
												break 'b38;
											}
										} else {
											(v275, v276) = (v272, v269);
											break 'b38;
										}
									}
									if v250 {
										(((v255.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v275)[last(&v249)] as u32));
										(((v255.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										(((v257.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v276)[last(&v249)] as u32));
										(((v257.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										v369 = v260.wrapping_add(336u64);
										v370 = cat_w(v156, R([vdupq_n_u32(0); 1]));
										v371 = (((v369 as u64)) as *const u64).read_unaligned();
										(((v369 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v371 as u64), v370))[last(&v249)] as u64));
										v374 = v260.wrapping_add(328u64);
										v375 = cat_w(v154, R([vdupq_n_u32(0); 1]));
										v376 = (((v374 as u64)) as *const u64).read_unaligned();
										(((v374 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v376 as u64), v375))[last(&v249)] as u64));
										return ;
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
		} else {
			return ;
		}
	}
}

/// `order_rank_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i712994a79d3c717d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(7424), 144);
	v7 = fla((cx.fp as u64).wrapping_add(12032), 144);
	i7d8623f87fb9e900(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v9 = fla((cx.fp as u64).wrapping_add(31744), 144);
	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(31744), &v0, 144);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(12032), &v0, 144);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
	v15 = fla((cx.fp as u64).wrapping_add(7560), 144);
	v16 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = bic_r(v0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7532), 144);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7532)) as *const u8, iota(0), 144);
	return bsl_r(v18, v20, splat(0u32 as u32));
}

/// `unheld_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71341cbf144ff4c5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v15: i64;
	let mut v20: i32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: R<1>;
	let mut v129: R<2>;
	let mut v130: i32;
	let mut v115: R<1>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v139: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v15 = 0i64;
		v20 = 0i32;
		v22 = icb5a2839cca2f240(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v24 = ceq_r(v22, R([vdupq_n_u32(0); 1]));
		v25 = and_r(v4, v24);
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, a1, a2);
				v30 = fla((cx.fp as u64).wrapping_add(15616), 80);
				i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, v29);
				v32 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v26, 80);
				v34 = i06d8e9a095c818d0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, v30, a2, splat(a5 as u32));
				v36 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v36 < v38)) {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v36 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				} else {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v38 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v53 = any(&v46);
					if v53 {
						v59 = clt_r(v47, v48);
						v60 = and_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v65 = R(core::array::from_fn(|r| vshlq_u32(add_r(v47, v48).0[r], vdupq_n_s32(-1))));
								v66 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v60, splat64(a3 as u64), v65, splat(0u32 as u32));
								v68 = eq64(v66, v34);
								v69 = and_r(v60, v68);
								v70 = any(&v69);
								if v70 {
									v74 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v75 = mul_r(splat(4u32 as u32), v65);
									v80 = ld_u32((0u64.wrapping_add((v74 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v69, v75), 1);
									v81 = bsl_r(v69, v80, v49);
									v83 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v84 = and_r(v69, v83);
									v85 = bsl_r(v84, splat(0u32 as u32), v50);
									v86 = orr_r(v51, v84);
									v87 = bic_r(v69, v52);
									v88 = bic_r(v87, v86);
									v89 = orr_r(v52, v88);
									(v92, v93, v94, v95) = (v89, v86, v81, v85);
									break 'b16;
								} else {
									(v92, v93, v94, v95) = (v52, v51, v49, v50);
									break 'b16;
								}
							}
							v96 = bic_r(v60, v92);
							v97 = bic_r(v96, v93);
							v99 = lt64s(v66, v34);
							v100 = and_r(v97, v99);
							v101 = bic_r(v97, v99);
							v103 = bsl_r(v100, add_r(v65, splat(1u32 as u32)), v47);
							v104 = bsl_r(v101, v65, v48);
							(v46, v47, v48, v49, v50, v51, v52) = (v97, v103, v104, v94, v95, v93, v92);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v55 = bic_r(v26, v51);
				v56 = any(&v55);
				if v56 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v56 {
									if ((0u32 < a4)) {
										(v113, v114) = (0u32, splat64(v15 as u64));
										'l25: loop {
											v115 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, a1, a2);
											i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, v115);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v55, 80);
											v118 = i06d8e9a095c818d0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, v30, a2, splat(v113 as u32));
											v119 = bsl_w(v55, v118, v114);
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v55, splat64(a6 as u64), a7, splat(v113 as u32), v119);
											if v56 {
												v139 = v113.wrapping_add(1u32);
												if v56 {
													if ((v139 < a4)) {
														(v113, v114) = (v139, v119);
														continue 'l25;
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
								} else {
									break 'b24;
								}
							}
							v122 = ((-1i64 as i32) as u32);
							v124 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v125 = mul_r(splat(4u32 as u32), a7);
							v129 = add64(splat64(a6 as u64), add64(splat64(v124 as u64), cat_w(v125, R([vdupq_n_u32(0); 1]))));
							v130 = (v122 as i32);
							{ let i = words1(v125); stj_u32(v55, splat(v130 as u32), |j| ((0u64.wrapping_add((v124 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i9a439e4c79bd41c1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a6, a7, v130);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v111 = bsl_r(v55, splat(1u32 as u32), v50);
					v42 = v111;
					break 'b5;
				} else {
					v42 = v50;
					break 'b5;
				}
			}
		} else {
			v42 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v42;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71401cd1b73964a2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v49: u32;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v101: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v106: u32;
	let mut v110: u32;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<2>;
	let mut v180: R<1>;
	let mut v183: u64;
	let mut v190: u64;
	let mut v188: u64;
	'b3: {
		v5 = k;
		v13 = 0u32;
		v15 = 0u64;
		v25 = 4u32.wrapping_mul(a3);
		v31 = (((a1.wrapping_add((((44u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add((((60u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v39 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v40 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, v39, 4u32);
		v41 = lo::<1, 2>(v40);
		v43 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, add_r(v39, splat(4u32 as u32)), 4u32);
		v44 = lo::<1, 2>(v43);
		v49 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v52 = sub_r(splat(v49.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v39);
		v54 = clt_r(splat(4u32 as u32), v52);
		v55 = bic_r(v5, v54);
		v56 = bsl_r(v55, v52, splat(4u32 as u32));
		v58 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v60 = ceq_r(v58, splat(0u32 as u32));
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			v66 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v58, splat(1u32 as u32))));
			v68 = clt_r(v66, v44);
			v69 = bic_r(v61, v68);
			v71 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v61, a0, v31, bsl_r(v69, v44, v66), 2u32);
			v73 = bsl_r(v61, (lo::<1, 2>(v71)), splat(0u32 as u32));
			v76 = v73;
			break 'b3;
		} else {
			v76 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v78 = add_r(v41, mul_r(splat(2u32 as u32), v58));
	v80 = clt_r(v78, v44);
	v81 = bic_r(v5, v80);
	v83 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v81, v44, v78), 2u32);
	v84 = lo::<1, 2>(v83);
	v86 = add_r(v41, mul_r(splat(2u32 as u32), v56));
	v89 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
	(v91, v92, v93, v94, v95, v96, v97, v98) = (v5, v76, splat(v13 as u32), splat(v13 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v13 as u32), v76);
	'l4: loop {
		'b9: {
			v99 = any(&v91);
			if v99 {
				v131 = clt_r(v92, v84);
				v132 = and_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add_r(v86, v92);
					v138 = clt_r(v136, v44);
					v139 = and_r(v132, v138);
					v140 = bic_r(v132, v138);
					v142 = bsl_r(v140, v44, bsl_r(v139, v136, v93));
					v143 = bsl_r(v132, v142, v94);
					v144 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v132, splat64(a0 as u64), splat(v31 as u32), v143, 8u32);
					v145 = bsl_w(v132, v144, v95);
					v146 = orr_r(v145, splat64(9259542123273814144u64 as u64));
					v149 = sub64(v146, and_r(v89, splat64(((!9259542123273814144u64)) as u64)));
					v151 = and_r(mvn_r(v145), v89);
					v153 = mvn_r(eor_r(v145, v89));
					v157 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v151, and_r(v153, mvn_r(v149))));
					v158 = sub_r(v84, v92);
					v160 = cge_r(v158, splat(8u32 as u32));
					v161 = and_r(v132, v160);
					v162 = bic_r(v132, v160);
					v163 = bsl_w(v161, v157, v96);
					v169 = bsl_w(v162, and_r(v157, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v158), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v163);
					v171 = v169;
					v172 = { let w0 = l64(v171); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v174 = bsl_r(v132, (lo::<1, 2>(v172)), v97);
					v176 = bsl_r(v132, add_r(v98, v174), v98);
					if v133 {
						v180 = bsl_r(v132, add_r(v92, splat(8u32 as u32)), v92);
						(v91, v92, v93, v94, v95, v96, v97, v98) = (v132, v180, v142, v143, v145, v169, v174, v176);
						continue 'l4;
					} else {
						v101 = v176;
						break 'b9;
					}
				} else {
					v101 = v98;
					break 'b9;
				}
			} else {
				v101 = v98;
				break 'b9;
			}
		}
		'b14: {
			v106 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = (v106.wrapping_shr(((v25.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v113 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v115 = clt_r(v113, v44);
			v116 = bic_r(v5, v115);
			v118 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v116, v44, v113), 2u32);
			v120 = add_r(v86, (lo::<1, 2>(v118)));
			v122 = add_r(v120, mul_r(v101, splat(v110 as u32)));
			v124 = clt_r(v122, v44);
			v125 = bic_r(v5, v124);
			v127 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v125, v44, v122), 8u32);
			if ((v110 >= 8u32)) {
				v183 = (!0u64);
				v190 = v183;
				break 'b14;
			} else {
				v188 = 1u64.wrapping_shl(((v110.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v190 = v188;
				break 'b14;
			}
		}
		return and_r(v127, splat64(v190 as u64));
	}
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i715083557e0aa4ff(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = if5905a162296b0ce(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i5eefe1268527d1d8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i329adc3f9a760a2a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), a1, v17);
						v48 = bsl_r(v34, v47, v17);
						(v16, v17, v18, v19) = (v34, v48, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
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

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i715e15ce7201b5c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `wave_gate_pick`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7171013c2d638050(cx: Cx) {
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
	i1212b8c5cc6b2f76(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_reaches`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7188d1705309eff1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v41: bool;
	let mut v42: bool;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v49: bool;
	let mut v50: bool;
	let mut v33: u32;
	let mut v70: bool;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: bool;
	let mut v63: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v94: u32;
	let mut v96: bool;
	let mut v99: bool;
	let mut v100: bool;
	let mut v224: bool;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: bool;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v229: bool;
	let mut v230: u32;
	let mut v210: u32;
	let mut v116: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v232: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v247: u32;
	let mut v252: u32;
	let mut v256: u32;
	let mut v257: u32;
	let mut v264: u32;
	let mut v265: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v131: u32;
	let mut v132: u32;
	let mut v261: bool;
	let mut v266: u32;
	let mut v267: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v273: u32;
	let mut v155: u32;
	let mut v157: bool;
	let mut v160: bool;
	let mut v161: bool;
	let mut v145: u32;
	let mut v146: u32;
	let mut v167: u32;
	let mut v172: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v183: u32;
	let mut v184: u32;
	let mut v148: u32;
	let mut v201: u32;
	let mut v149: bool;
	let mut v193: u32;
	let mut v194: u32;
	let mut v197: bool;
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
							(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
							break 'b4;
						}
					} else {
						(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
						break 'b4;
					}
				} else {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
					break 'b4;
				}
			}
		} else {
			(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v49 = if any(&v2) { false } else { v41 };
			v50 = any(&v2);
			if v50 {
				if v17 {
					(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (0u32, v42, v43, v44, v45, v46, v47, v48, v49);
					'l16: loop {
						'b24: {
							v63 = 1200u32.wrapping_add(16u32.wrapping_mul(v53));
							v67 = (((a0.wrapping_add(((v63.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v68 = (v67 == 0u32);
							if v68 {
								v94 = (((a0.wrapping_add(((v63.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v96 = if any(&v2) { ((v94 > 0u32)) } else { v68 };
								v99 = v96;
								break 'b24;
							} else {
								v99 = v68;
								break 'b24;
							}
						}
						'b32: {
							v100 = if any(&v2) { v99 } else { v54 };
							if ((!v100)) {
								(v83, v84, v85, v86, v87, v88, v89) = (v55, v56, v57, v58, v59, v60, v61);
								break 'b32;
							} else {
								v106 = a0.wrapping_add(((v63.wrapping_add(8u32) as u64)));
								v107 = (((v106 as u64)) as *const u32).read_unaligned();
								v108 = if any(&v2) { v107 } else { v55 };
								if ((((v108 & 4u32)) != 0u32)) {
									(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
									break 'b32;
								} else {
									if v50 {
										v116 = (((a0.wrapping_add(((v63 as u64))) as u64)) as *const u32).read_unaligned();
										v121 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *const u32).read_unaligned();
										v125 = (((a0.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v126 = if any(&v2) { v125 } else { v56 };
										if v50 {
											if v17 {
												(v129, v130, v131, v132) = (0u32, v57, v58, v59);
												'l55: loop {
													'b62: {
														v134 = 1200u32.wrapping_add(16u32.wrapping_mul(v129));
														v138 = (((a0.wrapping_add(((v134.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v138 == 0u32);
														if v139 {
															v155 = (((a0.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v157 = if any(&v2) { ((v155 > 0u32)) } else { v139 };
															v160 = v157;
															break 'b62;
														} else {
															v160 = v139;
															break 'b62;
														}
													}
													'b67: {
														v161 = if any(&v2) { v160 } else { v130 };
														if ((!v161)) {
															(v145, v146) = (v131, v132);
															break 'b67;
														} else {
															'b74: {
																v167 = (((a0.wrapping_add(((v134 as u64))) as u64)) as *const u32).read_unaligned();
																v172 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v167)) as u64))) as u64)) as *const u32).read_unaligned();
																v176 = (((a0.wrapping_add(((v172.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v177 = if any(&v2) { v176 } else { v131 };
																if ((v177 != a3)) {
																	v183 = (((a0.wrapping_add(((v134.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v184 = if any(&v2) { v183 } else { v132 };
																	if ((((v184 & 4u32)) == 0u32)) {
																		(v145, v146) = (v177, v184);
																		break 'b67;
																	} else {
																		v148 = v184;
																		break 'b74;
																	}
																} else {
																	v148 = v132;
																	break 'b74;
																}
															}
															v149 = ieb3d7e637b5912d1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v129, v126);
															if ((!v149)) {
																(v145, v146) = (v177, v148);
																break 'b67;
															} else {
																if v50 {
																	v193 = (((v106 as u64)) as *const u32).read_unaligned();
																	v194 = if any(&v2) { v193 } else { v60 };
																	(((v106 as u64)) as *mut u32).write_unaligned(((v194 | 4u32)));
																	v197 = if any(&v2) { true } else { v61 };
																	(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v177, v148, v194, v197);
																	break 'b32;
																} else {
																	(v145, v146) = (v177, v148);
																	break 'b67;
																}
															}
														}
													}
													if v50 {
														v201 = if any(&v2) { v129.wrapping_add(1u32) } else { v129 };
														if v50 {
															if ((v201 < a1)) {
																(v129, v130, v131, v132) = (v201, v161, v145, v146);
																continue 'l55;
															} else {
																(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
																break 'b32;
															}
														} else {
															(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
															break 'b32;
														}
													} else {
														(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
														break 'b32;
													}
												}
											} else {
												(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
												break 'b32;
											}
										} else {
											(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
											break 'b32;
										}
									} else {
										(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
										break 'b32;
									}
								}
							}
						}
						if v50 {
							v210 = if any(&v2) { v53.wrapping_add(1u32) } else { v53 };
							if v50 {
								if ((v210 < a1)) {
									(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (v210, v100, v83, v84, v85, v86, v87, v88, v89);
									continue 'l16;
								} else {
									(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
									break 'b13;
								}
							} else {
								(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
								break 'b13;
							}
						} else {
							(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
							break 'b13;
						}
					}
				} else {
					(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
					break 'b13;
				}
			} else {
				(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
				break 'b13;
			}
		}
		'b23: {
			if v50 {
				if v70 {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (v70, v71, v72, v73, v74, v75, v76, v77);
					continue 'l4;
				} else {
					break 'b23;
				}
			} else {
				break 'b23;
			}
		}
		'b31: {
			if v50 {
				if v50 {
					if v17 {
						(v226, v227, v228, v229, v230) = (0u32, v9, v9, false, v9);
						'l41: loop {
							'b54: {
								v232 = 1200u32.wrapping_add(16u32.wrapping_mul(v226));
								v235 = a0.wrapping_add(((v232.wrapping_add(8u32) as u64)));
								v236 = (((v235 as u64)) as *const u32).read_unaligned();
								v237 = if any(&v2) { v236 } else { v227 };
								if ((((v237 & 4u32)) != 0u32)) {
									v247 = (((a0.wrapping_add(((v232 as u64))) as u64)) as *const u32).read_unaligned();
									v252 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v247)) as u64))) as u64)) as *const u32).read_unaligned();
									v256 = (((a0.wrapping_add(((v252.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v257 = if any(&v2) { v256 } else { v228 };
									if ((v257 == a4)) {
										v261 = if any(&v2) { true } else { v229 };
										(v264, v265) = (v257, v261);
										break 'b54;
									} else {
										(v264, v265) = (v257, v229);
										break 'b54;
									}
								} else {
									(v264, v265) = (v228, v229);
									break 'b54;
								}
							}
							v266 = (((v235 as u64)) as *const u32).read_unaligned();
							v267 = if any(&v2) { v266 } else { v230 };
							(((v235 as u64)) as *mut u32).write_unaligned(((v267 & ((!4u32)))));
							if v50 {
								v273 = if any(&v2) { v226.wrapping_add(1u32) } else { v226 };
								if v50 {
									if ((v273 < a1)) {
										(v226, v227, v228, v229, v230) = (v273, v237, v264, v265, v267);
										continue 'l41;
									} else {
										v224 = v265;
										break 'b31;
									}
								} else {
									v224 = v265;
									break 'b31;
								}
							} else {
								v224 = v265;
								break 'b31;
							}
						}
					} else {
						v224 = false;
						break 'b31;
					}
				} else {
					v224 = false;
					break 'b31;
				}
			} else {
				v224 = v15;
				break 'b31;
			}
		}
		return v224;
	}
}

/// `sk_label_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71b53ae5793a6ca2(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: u64;
	let mut v69: u64;
	v4 = k;
	v15 = ge64s(a1, splat64((0i64 as i64) as u64));
	v20 = ceq_r(and_r(v15, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
	v21 = and_r(v4, v20);
	v22 = bic_r(v4, v21);
	v23 = any(&v22);
	if v23 {
		v25 = i96d60e46d3ad1276(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v22, a0, a1);
		v26 = a0.wrapping_add(18768u64);
		v29 = add64(splat64(v26 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
		v30 = add64(v29, splat64(8u64 as u64));
		v31 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v22, v25), 16);
		v32 = v31;
		v34 = lt64(splat64(a2 as u64), v32);
		v35 = bic_r(v22, v34);
		v37 = bsl_w(v22, bsl_w(v35, v32, splat64(a2 as u64)), splat64(a2 as u64));
		v39 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v22, v25), 16);
		v40 = ne64(v39, a1);
		v43 = orr_r(v40, eq64(v37, splat64(0u64 as u64)));
		v44 = and_r(v22, v43);
		v45 = orr_r(v21, v44);
		v46 = bic_r(v22, v45);
		v47 = any(&v46);
		if v47 {
			v50 = a0.wrapping_add(64u64);
			v52 = mul64(mul64(splat64(2u64 as u64), v32), v37);
			v54 = sub64(v52, mul64(v37, v37));
			v55 = (((v50 as u64)) as *const u64).read_unaligned();
			(((v50 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v55 as u64), v54))[last(&v46)] as u64));
			v58 = v37;
			v59 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v46, v25), 16);
			{ let i = words1(v25); stj_u64(v46, sub64(v59, v58), |j| ((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v63 = eq64(v32, v37);
			v64 = and_r(v46, v63);
			v65 = any(&v64);
			if v65 {
				v68 = a0.wrapping_add(72u64);
				v69 = (((v68 as u64)) as *const u64).read_unaligned();
				(((v68 as u64)) as *mut u64).write_unaligned(v69.wrapping_add(1u64));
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
}

/// `sk_page_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71caa7a7f439dc51(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v68: R<1>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<1, 2>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
				v41 = cat_w(v40, R([vdupq_n_u32(0); 1]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
			{ let i = words1(v29); stj_u32(v33, add_r(v65, splat(v64 as u32)), |j| ((0u64.wrapping_add((v36 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72264cdc097c5a02(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v16 = (l64(a0)[first(&v0) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla((cx.fp as u64).wrapping_add(9728), 48);
					cpy(at((cx.fp as u64).wrapping_add(9728), iota(0), 48), l64(v54), &v51, 48);
					v57 = fla((cx.fp as u64).wrapping_add(9760), 48);
					v58 = ld_u32(((cx.fp as u64).wrapping_add(9760)) as *const u8, iota(0), 48);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla((cx.fp as u64).wrapping_add(9764), 48);
					v63 = ld_u32(((cx.fp as u64).wrapping_add(9764)) as *const u8, iota(0), 48);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = ifb87148c53538764(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = i414828bd64bcc494(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `clif_f16_end_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i723f1172a2fb65a8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0) & 7] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ia82047d65a4d5644(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = i198c7da6b842dc8b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
			v25 = add_r(v22, (lo::<1, 2>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = ifd5e5730173b4521(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, v15, a3);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7263ed3df6df4c6d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72acc777bfc2597a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72e7cd192f7e22ea(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	'b5: {
		v3 = k;
		v26 = (l64(a0)[first(&v3) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = (l64(a1)[first(&v3) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v3, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a2)[first(&v3) & 7] as u64);
		v37 = eq64(a2, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v48 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
				v49 = sub_r(v48, splat(1u32 as u32));
				v51 = lda_u32(add64(a2, splat64(44u64 as u64)), v3);
				v52 = ceq_r(v51, splat(4u32 as u32));
				v53 = v52;
				v54 = and_r(v3, v53);
				v56 = lda_u32(add64(a2, splat64(36u64 as u64)), v54);
				v58 = and_r(v52, ceq_r(v56, splat(1u32 as u32)));
				v59 = v58;
				v60 = and_r(v3, v59);
				v61 = any(&v60);
				if v61 {
					v67 = iff51a796db42d77a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v60, a0, a1, a3, a5, a6, v49);
					v69 = lda_u32(add64(a2, splat64(40u64 as u64)), v60);
					v72 = bsl_r(v60, ge64s(v67, cat_w(v69, R([vdupq_n_u32(0); 1]))), v58);
					v75 = v72;
					break 'b6;
				} else {
					v75 = v58;
					break 'b6;
				}
			}
			v76 = v75;
			v77 = and_r(v3, v76);
			v78 = bic_r(v3, v77);
			v79 = any(&v78);
			if v79 {
				(v83, v84) = (v78, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v85 = any(&v83);
						if v85 {
							v101 = clt_r(v84, v49);
							v102 = and_r(v83, v101);
							v103 = any(&v102);
							if v103 {
								v106 = fla((cx.fp as u64).wrapping_add(8960), 128);
								v109 = add64(v106, mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
								v110 = iff51a796db42d77a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v102, a0, a1, a3, a5, a6, v84);
								sta_u64(v109, v102, v110);
								v112 = bic_r(v102, v77);
								v113 = any(&v112);
								if v113 {
									v117 = bsl_r(v112, add_r(v84, splat(1u32 as u32)), v84);
									(v83, v84) = (v112, v117);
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
					v87 = fla((cx.fp as u64).wrapping_add(8960), 128);
					v88 = ib646d06ed57c55aa(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a0, a1, a2, a4, v87, v49);
					v89 = ceq_r(v88, splat(0u32 as u32));
					v93 = orr_r(v89, cne_r(and_r(v88, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v94 = and_r(v78, v93);
					v95 = bsl_r(v94, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v96 = orr_r(v77, v94);
					v97 = bic_r(v78, v96);
					v98 = any(&v97);
					if v98 {
						'b21: {
							v121 = sub_r(and_r(v88, splat(268435455u32 as u32)), splat(1u32 as u32));
							v122 = a7;
							v123 = and_r(v97, v122);
							v124 = any(&v123);
							if v124 {
								v128 = lda_u64(add64(a2, splat64(8u64 as u64)), v123);
								v133 = lda_u32(add64(v128, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v123);
								v135 = bsl_r(v123, cge_r(v121, v133), a7);
								v138 = v135;
								break 'b21;
							} else {
								v138 = a7;
								break 'b21;
							}
						}
						'b24: {
							v139 = v138;
							v140 = and_r(v97, v139);
							v141 = any(&v140);
							if v141 {
								v144 = lda_u64(add64(a2, splat64(8u64 as u64)), v140);
								v150 = lda_u32(add64(v144, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v140);
								v152 = bsl_r(v140, clt_r(v121, v150), v138);
								v155 = v152;
								break 'b24;
							} else {
								v155 = v138;
								break 'b24;
							}
						}
						'b27: {
							v156 = v155;
							v157 = and_r(v97, v156);
							v158 = any(&v157);
							if v158 {
								v160 = lda_u64(a2, v157);
								v162 = lda_u32(add64(a2, splat64(24u64 as u64)), v157);
								v167 = lda_u32(add64(v160, mul64(cat_w(add_r(v162, a4), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v157);
								v168 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v157, a0, v167);
								v170 = lda_u64(add64(v168, splat64(600u64 as u64)), v157);
								v176 = lda_u32(add64(v168, add64(v170, cat_w(mul_r(splat(4u32 as u32), v121), R([vdupq_n_u32(0); 1])))), v157);
								v178 = bsl_r(v157, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v176.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v155);
								v181 = v178;
								break 'b27;
							} else {
								v181 = v155;
								break 'b27;
							}
						}
						v182 = bsl_r(v97, v181, v95);
						v65 = v182;
						break 'b5;
					} else {
						v65 = v95;
						break 'b5;
					}
				}
			} else {
				v65 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v63 = i9182da51edd9cac5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v26, v30, v35, a3, a4, a5, a6, a7);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72fa4d7fc6540853(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v50: R<1>;
	let mut v56: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, splat(0u32 as u32));
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(v34, v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v50 = lda_u8(add64(a0, cat_w(add_r(splat(v23.wrapping_add(8u32) as u32), v34), R([vdupq_n_u32(0); 1]))), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v56 = bsl_r(v39, add_r(v34, splat(1u32 as u32)), v34);
							(v33, v34) = (v39, v56);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = iea442454eaee5492(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7364dc855d453b95(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	'b3: {
		v3 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v11 = fla((cx.fp as u64).wrapping_add(14080), 208);
		ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
		v13 = fla((cx.fp as u64).wrapping_add(58880), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(58880), &v3, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v3, 208);
		v16 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v22 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(42496), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(42496), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v3, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(39424), 64);
		cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v3, 64);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
		v33 = lda_u32(add64(v31, splat64(8u64 as u64)), v3);
		v35 = cne_r(v33, splat(0u32 as u32));
		v36 = bic_r(v3, v35);
		v37 = any(&v36);
		if v37 {
			v39 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
			v41 = lda_u32(add64(v39, splat64(20u64 as u64)), v36);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v36, 64);
			v43 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
			v45 = lda_u32(add64(v43, splat64(0u64 as u64)), v36);
			v47 = cgt_r(v41, v45);
			v48 = bic_r(v36, v47);
			v49 = bsl_r(v48, v45, v41);
			v50 = fla((cx.fp as u64).wrapping_add(25088), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v10);
			v52 = fla((cx.fp as u64).wrapping_add(54784), 216);
			cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(54784), &v36, 216);
			v54 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 216);
			v55 = fla((cx.fp as u64).wrapping_add(32000), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v10);
			cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(54784), &v36, 216);
			v59 = ld_u32(((cx.fp as u64).wrapping_add(32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v60 = add_r(v54, v59);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v36, 64);
			v62 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
			v64 = lda_u32(add64(v62, splat64(4u64 as u64)), v36);
			v65 = mul_r(v60, v64);
			v67 = cgt_r(v49, v65);
			v68 = bic_r(v36, v67);
			v70 = bsl_r(v36, bsl_r(v68, v65, v49), splat(0u32 as u32));
			v73 = v70;
			break 'b3;
		} else {
			v73 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v73;
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7397e3eb9971aa65(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = i2140d444a501ecd2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v17 = ceq_r(cne_r(and_r(v14, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v26 = add64(a0, splat64(8u64 as u64));
				v27 = lda_u64(v26, v19);
				v28 = add64(a0, splat64(32u64 as u64));
				v29 = lda_u64(v26, v19);
				v30 = i3ec4ff4da605ce8f(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v19, v27, v28, v29, a1);
				v32 = bsl_r(v19, ceq_r(v30, splat(4294967295u32 as u32)), v17);
				v24 = v32;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = i57e927c077508eef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `wv_given`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73bc3a67d4907903(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v193: R<1>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v28 = (l64(a0)[first(&v4) & 7] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v4, v30);
		v32 = (l64(a1)[first(&v4) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v4, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = add64(a0, splat64(184u64 as u64));
				v40 = lda_u64(v39, v4);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v4);
				v46 = lda_u32(add64(v42, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v47 = i1d72faa53618a710(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v40, v46);
				v48 = ceq_r(v47, splat(4294967295u32 as u32));
				v49 = v48;
				v50 = bic_r(v4, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a0, splat64(192u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = lda_u64(v57, v50);
					v61 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
					v63 = lda_u32(add64(v59, splat64(324u64 as u64)), v50);
					v70 = lda_u32(add64(v58, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, v61), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v77 = lda_u32(add64(a1, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v70), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v79 = bsl_r(v50, cne_r(v77, v47), v48);
					v82 = v79;
					break 'b6;
				} else {
					v82 = v48;
					break 'b6;
				}
			}
			'b9: {
				v83 = v82;
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = add64(a0, splat64(192u64 as u64));
					v89 = lda_u64(v88, v84);
					v90 = lda_u64(v88, v84);
					v92 = lda_u32(add64(a0, splat64(200u64 as u64)), v84);
					v94 = lda_u32(add64(v90, splat64(324u64 as u64)), v84);
					v101 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v94, v92), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v84);
					v102 = if37d2a7319e61dc6(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v84, v87, v101);
					v104 = bsl_r(v84, ceq_r(v102, R([vdupq_n_u32(0); 1])), v82);
					v107 = v104;
					break 'b9;
				} else {
					v107 = v82;
					break 'b9;
				}
			}
			v108 = v107;
			v109 = and_r(v4, v108);
			v110 = bic_r(v4, v109);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(v39, v110);
				v120 = lda_u32(add64(v113, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v47), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v121 = add64(a0, splat64(192u64 as u64));
				v122 = lda_u64(v121, v110);
				v123 = lda_u64(v121, v110);
				v125 = lda_u32(add64(a0, splat64(200u64 as u64)), v110);
				v127 = lda_u32(add64(v123, splat64(324u64 as u64)), v110);
				v134 = lda_u32(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v127, v125), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v136 = ceq_r(v120, splat(4294967295u32 as u32));
				v137 = and_r(v110, v136);
				v138 = orr_r(v109, v137);
				v139 = bic_r(v110, v138);
				v140 = any(&v139);
				if v140 {
					(v145, v146, v147, v148, v149, v150, v151) = (v139, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v138, splat64(v27 as u64));
					'l14: loop {
						'b19: {
							v152 = any(&v145);
							if v152 {
								v159 = lda_u64(v41, v145);
								v163 = lda_u32(add64(v159, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v145);
								v164 = bsl_r(v145, v163, v147);
								v166 = clt_r(v146, v164);
								v167 = and_r(v145, v166);
								v168 = any(&v167);
								if v168 {
									'b22: {
										v175 = bsl_r(v167, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146)))), v148);
										v176 = lda_u64(v41, v167);
										v179 = lda_u32(add64(v176, cat_w(v175, R([vdupq_n_u32(0); 1]))), v167);
										v180 = ceq_r(v179, splat(3u32 as u32));
										v181 = v180;
										v182 = and_r(v167, v181);
										v183 = any(&v182);
										if v183 {
											v186 = lda_u64(v39, v182);
											v187 = iff51a796db42d77a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v186, v47, v120, v134, v146);
											v188 = lda_u64(v39, v182);
											v189 = lda_u64(v41, v182);
											v193 = lda_u32(add64(v189, cat_w(add_r(v175, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v182);
											v196 = iff51a796db42d77a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v188, v47, v120, v134, and_r(R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v198 = bsl_r(v182, ne64(v187, v196), v180);
											v201 = v198;
											break 'b22;
										} else {
											v201 = v180;
											break 'b22;
										}
									}
									'b27: {
										v202 = v201;
										v203 = and_r(v167, v202);
										v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v149);
										v205 = orr_r(v150, v203);
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											'b28: {
												v209 = ceq_r(v179, splat(4u32 as u32));
												v211 = orr_r(v209, ceq_r(v179, splat(5u32 as u32)));
												v212 = v211;
												v213 = and_r(v206, v212);
												v214 = any(&v213);
												if v214 {
													v223 = lda_u64(v39, v213);
													v224 = iff51a796db42d77a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v213, a0, v223, v47, v120, v134, v146);
													v225 = lda_u64(v41, v213);
													v229 = lda_u32(add64(v225, cat_w(add_r(v175, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v230 = cat_w(v229, R([vdupq_n_u32(0); 1]));
													v234 = lda_u32(add64(v225, cat_w(add_r(v175, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v239 = bsl_w(v213, orr_r(v230, shl64(cat_w(v234, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v151);
													v241 = bsl_r(v213, ne64(v224, v239), v211);
													(v244, v245) = (v241, v239);
													break 'b28;
												} else {
													(v244, v245) = (v211, v151);
													break 'b28;
												}
											}
											v246 = v244;
											v247 = and_r(v206, v246);
											v248 = bsl_r(v247, splat(if false { u32::MAX } else { 0 }), v204);
											v249 = orr_r(v205, v247);
											(v217, v218, v219) = (v249, v248, v245);
											break 'b27;
										} else {
											(v217, v218, v219) = (v205, v204, v151);
											break 'b27;
										}
									}
									v220 = bic_r(v167, v217);
									v221 = any(&v220);
									if v221 {
										v252 = bsl_r(v220, add_r(v146, splat(1u32 as u32)), v146);
										(v145, v146, v147, v148, v149, v150, v151) = (v220, v252, v164, v175, v218, v217, v219);
										continue 'l14;
									} else {
										(v154, v155) = (v217, v218);
										break 'b19;
									}
								} else {
									(v154, v155) = (v150, v149);
									break 'b19;
								}
							} else {
								(v154, v155) = (v150, v149);
								break 'b19;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = bsl_r(v156, splat(if true { u32::MAX } else { 0 }), v155);
						v55 = v157;
						break 'b5;
					}
				} else {
					v55 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = id7fba0aebd57475c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v28, v32, a2);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}


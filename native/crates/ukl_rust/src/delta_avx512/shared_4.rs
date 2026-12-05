//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05aa3486bcadfe65(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v77: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v79: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: u64;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v123: R<1>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a2)[first(&v3) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a3)[first(&v3) & 15] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			'b6: {
				v34 = fla((cx.fp as u64).wrapping_add(6400), 368);
				v36 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
				v37 = fla((cx.fp as u64).wrapping_add(18176), 368);
				v38 = any(&v21);
				if v38 {
					ia0e48d72cd9c74c7(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, a0, a1, 0u32, v36);
					v45 = fla((cx.fp as u64).wrapping_add(61440), 368);
					cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v3, 368);
					break 'b6;
				} else {
					i21434e4925b358ad(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v18, a1, 0u32, v36);
					v49 = fla((cx.fp as u64).wrapping_add(61440), 368);
					cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v3, 368);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v3, 368);
			v53 = i0edfe9d46ff43d6c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v34);
			(v55, v56, v57, v58) = (v3, v53, v8, splat(if v17 { u32::MAX } else { 0 }));
			'l7: loop {
				'b12: {
					v59 = any(&v55);
					if v59 {
						v67 = cne_r(v56, splat(4294967295u32 as u32));
						v68 = and_r(v55, v67);
						v69 = any(&v68);
						if v69 {
							(v74, v75, v76) = (v68, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l13: loop {
								'b18: {
									v77 = any(&v74);
									if v77 {
										v90 = and_r(clt_r(v75, splat(4u32 as u32)), v76);
										v91 = and_r(v74, v90);
										v92 = any(&v91);
										if v92 {
											'b23: {
												v95 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v91, a0, a1, v56);
												v96 = fla((cx.fp as u64).wrapping_add(37632), 80);
												v97 = (l64(a0)[first(&v91) & 15] as u64);
												v99 = eq64(a0, splat64(v97 as u64));
												v100 = bic_r(v91, v99);
												v101 = any(&v100);
												if v101 {
													i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v91, a0, v95);
													v105 = fla((cx.fp as u64).wrapping_add(49664), 80);
													cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v91, 80);
													break 'b23;
												} else {
													ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v91, v97, v95);
													v109 = fla((cx.fp as u64).wrapping_add(49664), 80);
													cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v91, 80);
													break 'b23;
												}
											}
											v112 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v91, v96, v56, v75);
											v116 = lda_u64(add64(a2, mul64(cat_w(v75, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v91);
											v118 = bsl_r(v91, eq64(v112, v116), v76);
											v119 = bic_r(v91, v57);
											v120 = any(&v119);
											if v120 {
												v123 = bsl_r(v119, add_r(v75, splat(1u32 as u32)), v75);
												(v74, v75, v76) = (v119, v123, v118);
												continue 'l13;
											} else {
												v79 = v118;
												break 'b18;
											}
										} else {
											v79 = v76;
											break 'b18;
										}
									} else {
										v79 = v76;
										break 'b18;
									}
								}
								'b26: {
									v80 = bic_r(v68, v57);
									v82 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
									v83 = and_r(v80, v82);
									v84 = bic_r(v80, v83);
									v85 = bic_r(v84, v57);
									v86 = any(&v85);
									if v86 {
										'b29: {
											v126 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, a0, a1, v56);
											v127 = fla((cx.fp as u64).wrapping_add(37632), 80);
											v128 = (l64(a0)[first(&v85) & 15] as u64);
											v130 = eq64(a0, splat64(v128 as u64));
											v131 = bic_r(v85, v130);
											v132 = any(&v131);
											if v132 {
												i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, a0, v126);
												v141 = fla((cx.fp as u64).wrapping_add(49664), 80);
												cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v85, 80);
												break 'b29;
											} else {
												ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, v128, v126);
												v145 = fla((cx.fp as u64).wrapping_add(49664), 80);
												cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v85, 80);
												break 'b29;
											}
										}
										'b34: {
											v148 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, v127, v56, splat(4u32 as u32));
											sta_u32(a3, v85, (lo::<1, 2>(v148)));
											v151 = add64(a3, splat64(4u64 as u64));
											v152 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, a0, a1, v56);
											if v132 {
												i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, a0, v152);
												v155 = fla((cx.fp as u64).wrapping_add(49664), 80);
												cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v85, 80);
												break 'b34;
											} else {
												ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, v128, v152);
												v159 = fla((cx.fp as u64).wrapping_add(49664), 80);
												cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v85, 80);
												break 'b34;
											}
										}
										'b37: {
											v162 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, v127, v56, splat(5u32 as u32));
											sta_u32(v151, v85, (lo::<1, 2>(v162)));
											v165 = add64(a3, splat64(8u64 as u64));
											v166 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, a0, a1, v56);
											if v132 {
												i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, a0, v166);
												v169 = fla((cx.fp as u64).wrapping_add(49664), 80);
												cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v85, 80);
												break 'b37;
											} else {
												ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, v128, v166);
												v173 = fla((cx.fp as u64).wrapping_add(49664), 80);
												cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v85, 80);
												break 'b37;
											}
										}
										v176 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v85, v127, v56, splat(6u32 as u32));
										sta_u32(v165, v85, (lo::<1, 2>(v176)));
										v179 = bsl_r(v85, splat(if true { u32::MAX } else { 0 }), v58);
										v180 = orr_r(v57, v85);
										(v135, v136) = (v180, v179);
										break 'b26;
									} else {
										(v135, v136) = (v57, v58);
										break 'b26;
									}
								}
								v137 = bic_r(v68, v135);
								v138 = any(&v137);
								if v138 {
									v182 = i0edfe9d46ff43d6c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v137, v34);
									v183 = bsl_r(v137, v182, v56);
									(v55, v56, v57, v58) = (v137, v183, v135, v136);
									continue 'l7;
								} else {
									(v61, v62) = (v135, v136);
									break 'b12;
								}
							}
						} else {
							(v61, v62) = (v57, v58);
							break 'b12;
						}
					} else {
						(v61, v62) = (v57, v58);
						break 'b12;
					}
				}
				v63 = bic_r(v3, v61);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v62);
				v42 = v64;
				break 'b5;
			}
		} else {
			v40 = i0f50e757afb37faa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, v22, v27);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `replace_rows_replace_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05b707a727cedafc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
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
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 15] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v123);
			v125 = (cx.fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v130);
			ic41f6bb1e293d9d0(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05c15bc9a2fc9588(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
			v108 = cne_r(v76, splat(0u32 as u32));
			v109 = and_r(v95, v108);
			v110 = orr_r(v94, v109);
			v111 = bic_r(v95, v110);
			v112 = any(&v111);
			if v112 {
				v115 = (cx.fp as u64).wrapping_add(19968);
				v116 = (cx.fp as u64).wrapping_add(26880);
				i9313bbfd2b2e72d8(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v48, v62, v65, false);
				v118 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
				core::ptr::copy((v116 as u64) as *const u8, (v115 as u64) as *mut u8, 216);
				v121 = (cx.fp as u64).wrapping_add(33792);
				v122 = v62.wrapping_add(4u64);
				v123 = (((v122 as u64)) as *const u32).read_unaligned();
				v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v48, v123);
				v125 = (cx.fp as u64).wrapping_add(20180);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				v127 = (cx.fp as u64).wrapping_add(35840);
				i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v124, v126);
				v129 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v129 as u64) as *const u8, (v127 as u64) as *mut u8, 64);
				core::ptr::copy((v127 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
				v132 = (((v122 as u64)) as *const u32).read_unaligned();
				v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v48, v132);
				v134 = (cx.fp as u64).wrapping_add(38144);
				v136 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v48, v136);
				v138 = (cx.fp as u64).wrapping_add(56832);
				core::ptr::copy((v121 as u64) as *const u8, (v138 as u64) as *mut u8, 64);
				v140 = (((v138 as u64)) as *const u64).read_unaligned();
				v142 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v143 = (cx.fp as u64).wrapping_add(41472);
				i3bd932060bbf28fe(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v137, v115, v142);
				v145 = (cx.fp as u64).wrapping_add(82944);
				core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 104);
				core::ptr::copy((v143 as u64) as *const u8, (v134 as u64) as *mut u8, 104);
				v148 = (cx.fp as u64).wrapping_add(44800);
				i05784c3cc2c7c810(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v115, v121, v133, v134);
				v150 = (cx.fp as u64).wrapping_add(89088);
				core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 360);
				i2964c44302afab77(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v111, v148, v133, v73);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_gone`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05d267c84874eba2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	'b3: {
		v2 = k;
		v15 = lda_u64(a1, v2);
		v16 = lda_u64(a1, v2);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
		v22 = lda_u32(add64(v16, splat64(28u64 as u64)), v2);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v2, v24);
		v26 = bsl_r(v25, v18, v20);
		v31 = lda_u32(add64(v15, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v2);
		v32 = fla((cx.fp as u64).wrapping_add(9728), 24);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v31);
		v40 = lda_u32(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 1]))), v2);
		v41 = fla((cx.fp as u64).wrapping_add(10496), 24);
		v42 = (l64(a1)[first(&v2) & 15] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			ide4e30d68286616e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, a1, v40);
			v49 = fla((cx.fp as u64).wrapping_add(15360), 24);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		} else {
			i5919c260bc70b9f1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v42, v40);
			v53 = fla((cx.fp as u64).wrapping_add(15360), 24);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(10496), &v2, 24);
	v57 = ld_u32(((cx.fp as u64).wrapping_add(9728)) as *const u8, iota(0), 24);
	v58 = sub_r(a3, v57);
	v59 = fla((cx.fp as u64).wrapping_add(9744), 24);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(9744)) as *const u8, iota(0), 24);
	v62 = cge_r(v58, v60);
	v63 = and_r(v2, v62);
	v64 = bic_r(v2, v63);
	v65 = any(&v64);
	if v65 {
		v67 = add64(a2, splat64(352u64 as u64));
		v68 = lda_u64(v67, v64);
		v69 = lo::<1, 2>(v68);
		v70 = fla((cx.fp as u64).wrapping_add(9748), 24);
		v71 = ld_u32(((cx.fp as u64).wrapping_add(9748)) as *const u8, iota(0), 24);
		v72 = add_r(v71, v58);
		v73 = ld_u32(((cx.fp as u64).wrapping_add(9728)) as *const u8, iota(0), 24);
		v74 = i85342ddb96f2a7ee(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v64, a0, a1, v73);
		v75 = add_r(v69, splat(40u32 as u32));
		v77 = i6bad62e78096314f(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v64, a2, v75, v72, 0u32, v74);
		v78 = lda_u64(v67, v64);
		v79 = lo::<1, 2>(v78);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(9748)) as *const u8, iota(0), 24);
		v81 = add_r(v80, v58);
		v82 = lda_u64(a1, v64);
		v84 = lda_u32(add64(a1, splat64(44u64 as u64)), v64);
		v88 = lda_u32(add64(v82, cat_w(add_r(v84, v36), R([vdupq_n_u32(0); 1]))), v64);
		v89 = add_r(v79, splat(40u32 as u32));
		v91 = i6bad62e78096314f(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v64, a2, v89, v81, 1u32, cat_w(v88, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `kill_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05d9677596ca2477(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = lda_u64(a0, v0);
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u32(v14, v0);
			v16 = mul_r(splat(4u32 as u32), a1);
			v20 = lda_u32(add64(v13, cat_w(add_r(v15, v16), R([vdupq_n_u32(0); 1]))), v0);
			v21 = lda_u64(a0, v0);
			v22 = lda_u32(v14, v0);
			v23 = mul_r(splat(4u32 as u32), a2);
			v27 = lda_u32(add64(v21, cat_w(add_r(v22, v23), R([vdupq_n_u32(0); 1]))), v0);
			v29 = cne_r(v20, v27);
			v30 = and_r(v0, v29);
			v31 = clt_r(v20, v27);
			v32 = bic_r(v0, v30);
			v33 = any(&v32);
			if v33 {
				v39 = lda_u64(a0, v32);
				v40 = add64(a0, splat64(12u64 as u64));
				v41 = lda_u32(v40, v32);
				v45 = lda_u32(add64(v39, cat_w(add_r(v41, v16), R([vdupq_n_u32(0); 1]))), v32);
				v46 = lda_u64(a0, v32);
				v47 = lda_u32(v40, v32);
				v51 = lda_u32(add64(v46, cat_w(add_r(v47, v23), R([vdupq_n_u32(0); 1]))), v32);
				v53 = cne_r(v45, v51);
				v54 = and_r(v32, v53);
				v56 = bsl_r(v54, clt_r(v45, v51), v31);
				v57 = orr_r(v30, v54);
				v58 = bic_r(v32, v57);
				v60 = bsl_r(v58, clt_r(a1, a2), v56);
				v37 = v60;
				break 'b5;
			} else {
				v37 = v31;
				break 'b5;
			}
		} else {
			v35 = i4cfd90d907d7be76(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05f0ba3993427369(cx: Cx) {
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
	i27f45814857cf92b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i062dc4a28814ae36(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: bool;
	let mut v20: u32;
	let mut v22: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v29: i64;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v42: bool;
	let mut v36: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v89: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v46: R<1>;
	let mut v95: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v84: R<1>;
	let mut v119: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v131: bool;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v161: R<1>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<1>;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v20 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v24 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v26 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v29 = ((-1i64 as i32) as i64);
			v30 = i514c06a090089f5e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v4, a0, v22, v24, v29, v29);
			(v38, v39, v40, v41) = (v4, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v42 = any(&v38);
					if v42 {
						v49 = clt_r(v39, v30);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							'b18: {
								v55 = iaba4c68d656ed8d9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v50, a0, v22, v24, v29, v29, cat_w(v39, R([vdupq_n_u32(0); 1])));
								v56 = cne_r(v55, splat(4294967295u32 as u32));
								v57 = v56;
								v58 = and_r(v50, v57);
								v59 = any(&v58);
								if v59 {
									v62 = cat_w(v55, R([vdupq_n_u32(0); 1]));
									v63 = fla((cx.fp as u64).wrapping_add(10240), 8);
									v64 = iab75a739d9d8d17d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v58, splat64(a0 as u64), splat64(v22 as u64), v62, v63);
									v66 = bsl_r(v58, ceq_r(v64, splat(1u32 as u32)), v56);
									v69 = v66;
									break 'b18;
								} else {
									v69 = v56;
									break 'b18;
								}
							}
							v70 = v69;
							v71 = and_r(v50, v70);
							v72 = fla((cx.fp as u64).wrapping_add(10240), 8);
							v73 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
							v76 = and_r(v69, eq64(v73, a2));
							v77 = and_r(v50, v76);
							v78 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v40);
							v79 = orr_r(v41, v77);
							v80 = bic_r(v50, v79);
							v81 = any(&v80);
							if v81 {
								v84 = bsl_r(v80, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v44, v45) = (v79, v78);
								break 'b11;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b11;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b11;
					}
				}
				v46 = bic_r(v4, v44);
				(v33, v34, v35) = (v46, v44, v45);
				break 'b4;
			}
		} else {
			(v33, v34, v35) = (v4, v14, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v36 = any(&v33);
		if v36 {
			(v91, v92, v93, v94) = (v33, splat(0u32 as u32), v34, v35);
			'l12: loop {
				'b21: {
					v95 = any(&v91);
					if v95 {
						v103 = clt_r(v92, splat(v26 as u32));
						v104 = and_r(v91, v103);
						v105 = any(&v104);
						if v105 {
							'b27: {
								v112 = eq64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v92, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v113 = and_r(v104, v112);
								v114 = bic_r(v104, v113);
								v115 = bic_r(v114, v93);
								v116 = any(&v115);
								if v116 {
									v119 = i1f7b57b71432d249(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v115, a0, a1, v92);
									(v127, v128, v129, v130) = (v115, splat(0u32 as u32), v94, v93);
									'l26: loop {
										v131 = any(&v127);
										if v131 {
											v134 = clt_r(v128, v119);
											v135 = and_r(v127, v134);
											v136 = any(&v135);
											if v136 {
												v139 = fla((cx.fp as u64).wrapping_add(10240), 8);
												v140 = (words1(v128)[first(&v135) & 15] as u32);
												v141 = ic41500adf8cdab4a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v135, splat64(a0 as u64), splat64(a1 as u64), v92, v140, v139);
												v142 = ceq_r(v141, splat(1u32 as u32));
												v143 = v142;
												v144 = and_r(v135, v143);
												v145 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
												v148 = and_r(v142, eq64(v145, a2));
												v149 = and_r(v135, v148);
												v150 = bsl_r(v149, splat(if true { u32::MAX } else { 0 }), v129);
												v151 = orr_r(v130, v149);
												v152 = bic_r(v135, v151);
												v153 = any(&v152);
												if v153 {
													v157 = bsl_r(v152, add_r(v128, splat(1u32 as u32)), v128);
													(v127, v128, v129, v130) = (v152, v157, v150, v151);
													continue 'l26;
												} else {
													(v122, v123) = (v151, v150);
													break 'b27;
												}
											} else {
												(v122, v123) = (v130, v129);
												break 'b27;
											}
										} else {
											(v122, v123) = (v130, v129);
											break 'b27;
										}
									}
								} else {
									(v122, v123) = (v93, v94);
									break 'b27;
								}
							}
							v124 = bic_r(v104, v122);
							v125 = any(&v124);
							if v125 {
								v161 = bsl_r(v124, add_r(v92, splat(1u32 as u32)), v92);
								(v91, v92, v93, v94) = (v124, v161, v122, v123);
								continue 'l12;
							} else {
								(v97, v98) = (v122, v123);
								break 'b21;
							}
						} else {
							(v97, v98) = (v93, v94);
							break 'b21;
						}
					} else {
						(v97, v98) = (v93, v94);
						break 'b21;
					}
				}
				v99 = bic_r(v33, v97);
				v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v98);
				v89 = v100;
				break 'b13;
			}
		} else {
			v89 = v35;
			break 'b13;
		}
	}
	return v89;
}

/// `text_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i068a0af13fc15e2a(cx: Cx, k: R<1>, a0: u64) -> i32 {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v14: i32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v31: i32;
	let mut v35: u32;
	let mut v32: bool;
	let mut v40: i32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v51: i32;
	'b10: {
		'b5: {
			v0 = k;
			v8 = R([vdupq_n_u32(0); 1]);
			v14 = 0i32;
			v15 = a0.wrapping_add(36u64);
			v16 = (((v15 as u64)) as *const u32).read_unaligned();
			v17 = a0.wrapping_add(32u64);
			v18 = (((v17 as u64)) as *const u32).read_unaligned();
			if ((v16 == v18)) {
				v21 = a0.wrapping_add(24u64);
				v23 = i40a987ea9a5c8abd(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, a0, v21, a0.wrapping_add(28u64));
				(((v17 as u64)) as *mut u32).write_unaligned((words1(v23)[last(&v0)] as u32));
				(((v15 as u64)) as *mut u32).write_unaligned(0u32);
				v26 = (((v17 as u64)) as *const u32).read_unaligned();
				if ((v26 == 0u32)) {
					(v30, v31) = (v8, (-1i64 as i32));
					break 'b5;
				} else {
					v35 = (((v17 as u64)) as *const u32).read_unaligned();
					if ((v35 == 4294967295u32)) {
						v40 = (-2i64 as i32);
						break 'b10;
					} else {
						(v30, v31) = (v0, v14);
						break 'b5;
					}
				}
			} else {
				(v30, v31) = (v0, v14);
				break 'b5;
			}
		}
		v32 = any(&v30);
		if v32 {
			v43 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v15 as u64)) as *const u32).read_unaligned();
			(((v15 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
			v51 = if any(&v30) { ((((v43.wrapping_shr(8u32.wrapping_mul(v44) as u32) & 255u32)) as i32)) } else { v31 };
			v40 = v51;
			break 'b10;
		} else {
			v40 = v31;
			break 'b10;
		}
	}
	return v40;
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06d1c4855d57ac1e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	v0 = k;
	v17 = (((a0 as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v28 = fla((cx.fp as u64).wrapping_add(3840), 32);
	v30 = ceq_r(a2, splat(0u32 as u32));
	v31 = bic_r(v0, v30);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v31, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64).wrapping_add(3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(3844), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(3848), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(3852), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(3856), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v42 = fla((cx.fp as u64).wrapping_add(3860), 32);
	v50 = add_r(add_r(splat(v21 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v19 as u32), a1), splat(v23 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v53 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v50), 1);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v53, a2), |j| (((cx.fp as u64).wrapping_add(3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v56 = fla((cx.fp as u64).wrapping_add(3864), 32);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(splat(v25 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v27 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(3868), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(3840), &v0, 32);
	return ;
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06ee79139cdbad67(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06ef2e243c176d39(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	v2 = k;
	v8 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v9 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
	v11 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v2, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
	v14 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v15 = a1.wrapping_add(4u64);
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v16);
	v18 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v19 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v20 = fla((cx.fp as u64).wrapping_add(23296), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v17, v19);
	v22 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
	v25 = (((v15 as u64)) as *const u32).read_unaligned();
	v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v25);
	v27 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v29 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v30 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v29);
	v31 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v33 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v35 = lda_u32(add64(v33, splat64(4u64 as u64)), v2);
	v36 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v30 as u64), v8, v35);
	v38 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v42 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
	v46 = cne_r(v44, splat(0u32 as u32));
	v47 = bic_r(v2, v46);
	v48 = fla((cx.fp as u64).wrapping_add(25700), 104);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
	v50 = fla((cx.fp as u64).wrapping_add(25688), 104);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(25688)) as *const u8, iota(0), 104);
	return bsl_r(v47, mul_r(v49, v51), splat(0u32 as u32));
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0727b201c1cb36d0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i956c83ebd06087ef(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i66863c54ae3b9b4e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i5f337073de601b2c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072ffa9335d6eabb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v60: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 1]);
	v21 = lda_u64(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i1e12054e54028215(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, splat(0u32 as u32), v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(v29, v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 1])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let a = l64(v43); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v45); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
							v53 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i7d4b297064f2f24b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let a = l64(v43); let xs = words1(a8); let ys = [0; 16]; let b = bits(&v68); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let a = l64(v43); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); let b = bits(&v46); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v98 = bsl_r(v94, add_r(v29, splat(1u32 as u32)), v29);
					(v28, v29, v30, v31) = (v94, v98, v93, v88);
					continue 'l1;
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

/// `plan_lines_list_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08005a41d7da1b49(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0877e1be930d165a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i89ee4a140aebb328(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08c537deb3d1bd5d(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `rx_feed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08d34db1aee321bb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v9: R<1>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u32;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: bool;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v75: bool;
	let mut v83: R<1>;
	let mut v81: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v94: bool;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v125: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: u64;
	let mut v147: bool;
	let mut v149: bool;
	let mut v151: i32;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: bool;
	let mut v176: i32;
	let mut v174: bool;
	let mut v180: u64;
	let mut v181: u32;
	let mut v190: u64;
	let mut v191: u32;
	let mut v186: u32;
	let mut v198: u64;
	let mut v199: bool;
	let mut v201: bool;
	let mut v203: i32;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v225: bool;
	let mut v233: R<1>;
	let mut v231: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v244: bool;
	v9 = k;
	v32 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v33 = a0.wrapping_add(40u64);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		i04cb99338c7f957f(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v9, a0, a1);
		return ;
	} else {
		if ((v34 == 1u32)) {
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			return ;
		} else {
			'b7: {
				v43 = (v34 == 2u32);
				if v43 {
					v45 = ceq_r(a1, splat(63u32 as u32));
					v48 = v45;
					break 'b7;
				} else {
					v48 = splat(if v43 { u32::MAX } else { 0 });
					break 'b7;
				}
			}
			'b10: {
				v49 = v48;
				v50 = and_r(v9, v49);
				v51 = bic_r(v9, v49);
				v52 = any(&v50);
				if v52 {
					(((v33 as u64)) as *mut u32).write_unaligned(3u32);
					break 'b10;
				} else {
					break 'b10;
				}
			}
			v57 = any(&v51);
			if v57 {
				'b15: {
					v59 = (v34 == 3u32);
					if v59 {
						v63 = bsl_r(v51, ceq_r(a1, splat(80u32 as u32)), splat(if v59 { u32::MAX } else { 0 }));
						v66 = v63;
						break 'b15;
					} else {
						v66 = splat(if v59 { u32::MAX } else { 0 });
						break 'b15;
					}
				}
				'b18: {
					v67 = v66;
					v68 = and_r(v51, v67);
					v69 = bic_r(v51, v67);
					v70 = any(&v68);
					if v70 {
						(((v33 as u64)) as *mut u32).write_unaligned(4u32);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v75 = any(&v69);
				if v75 {
					'b23: {
						if v59 {
							v83 = splat(if v59 { u32::MAX } else { 0 });
							break 'b23;
						} else {
							v81 = bsl_r(v69, splat(if ((v34 == 4u32)) { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }));
							v83 = v81;
							break 'b23;
						}
					}
					'b26: {
						v86 = and_r(v83, ceq_r(a1, splat(60u32 as u32)));
						v87 = and_r(v69, v86);
						v88 = bic_r(v69, v86);
						v89 = any(&v87);
						if v89 {
							(((v33 as u64)) as *mut u32).write_unaligned(5u32);
							break 'b26;
						} else {
							break 'b26;
						}
					}
					v94 = any(&v88);
					if v94 {
						'b31: {
							if v43 {
								break 'b31;
							} else {
								if v59 {
									break 'b31;
								} else {
									if ((v34 == 4u32)) {
										break 'b31;
									} else {
										'b38: {
											v106 = (v34 == 5u32);
											if v106 {
												v108 = ceq_r(a1, splat(61u32 as u32));
												v110 = orr_r(v108, ceq_r(a1, splat(33u32 as u32)));
												v113 = bsl_r(v88, orr_r(v110, ceq_r(a1, splat(62u32 as u32))), splat(if v106 { u32::MAX } else { 0 }));
												v116 = v113;
												break 'b38;
											} else {
												v116 = splat(if v106 { u32::MAX } else { 0 });
												break 'b38;
											}
										}
										'b41: {
											v117 = v116;
											v118 = and_r(v88, v117);
											v119 = bic_r(v88, v117);
											v120 = any(&v118);
											if v120 {
												(((v33 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b41;
											} else {
												break 'b41;
											}
										}
										v125 = any(&v119);
										if v125 {
											if v106 {
												'b50: {
													(((v33 as u64)) as *mut u32).write_unaligned(6u32);
													v130 = fla((cx.fp as u64).wrapping_add(4352), 40);
													cpy(at((cx.fp as u64).wrapping_add(4352), iota(0), 40), [(a2 as u64); 16], &v119, 24);
													v132 = fla((cx.fp as u64).wrapping_add(4376), 40);
													{ let i = words1(iota(0)); stj_u32(v119, splat(v32 as u32), |j| (((cx.fp as u64).wrapping_add(4376)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
													v134 = fla((cx.fp as u64).wrapping_add(4380), 40);
													{ let i = words1(iota(0)); stj_u32(v119, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4380)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
													v136 = fla((cx.fp as u64).wrapping_add(4384), 40);
													{ let i = words1(iota(0)); stj_u32(v119, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4384)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
													v138 = fla((cx.fp as u64).wrapping_add(4388), 40);
													{ let i = words1(iota(0)); stj_u32(v119, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4388)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
													v140 = fla((cx.fp as u64).wrapping_add(5632), 40);
													cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4352), &v119, 40);
													v142 = fla((cx.fp as u64).wrapping_add(1536), 40);
													cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v119, 40);
													{ let f = at((cx.fp as u64).wrapping_add(1536), iota(0), 40); core::ptr::copy(f[first(&v119) & 15] as *const u8, (a0 as u64) as *mut u8, 40); }
													v145 = a0.wrapping_add(56u64);
													(((v145 as u64)) as *mut u8).write_unaligned((true as u8));
													v147 = ((((v145 as u64)) as *const u8).read_unaligned() != 0);
													if v147 {
														v151 = i068a0af13fc15e2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v119, a0);
														v154 = bsl_r(v119, ceq_r(splat(v151 as u32), a1), splat(if v147 { u32::MAX } else { 0 }));
														v157 = v154;
														break 'b50;
													} else {
														v157 = splat(if v147 { u32::MAX } else { 0 });
														break 'b50;
													}
												}
												(((v145 as u64)) as *mut u8).write_unaligned(((words1(v157)[last(&v119)] != 0) as u8));
												return ;
											} else {
												'b51: {
													v149 = (v34 == 6u32);
													if v149 {
														v161 = bsl_r(v119, ceq_r(a1, splat(62u32 as u32)), splat(if v149 { u32::MAX } else { 0 }));
														v164 = v161;
														break 'b51;
													} else {
														v164 = splat(if v149 { u32::MAX } else { 0 });
														break 'b51;
													}
												}
												'b56: {
													v165 = v164;
													v166 = and_r(v119, v165);
													v167 = bic_r(v119, v165);
													v168 = any(&v166);
													if v168 {
														'b59: {
															v171 = ((((a0.wrapping_add(56u64) as u64)) as *const u8).read_unaligned() != 0);
															if v171 {
																v176 = i068a0af13fc15e2a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v166, a0);
																if ((v176 == (-1i64 as i32))) {
																	v180 = a0.wrapping_add(52u64);
																	v181 = (((v180 as u64)) as *const u32).read_unaligned();
																	if ((v181 == 4294967295u32)) {
																		v186 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		(((v180 as u64)) as *mut u32).write_unaligned(v186);
																		break 'b59;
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
														v190 = a0.wrapping_add(48u64);
														v191 = (((v190 as u64)) as *const u32).read_unaligned();
														(((v190 as u64)) as *mut u32).write_unaligned(v191.wrapping_add(1u32));
														(((v33 as u64)) as *mut u32).write_unaligned(0u32);
														break 'b56;
													} else {
														break 'b56;
													}
												}
												v174 = any(&v167);
												if v174 {
													if v149 {
														'b70: {
															v198 = a0.wrapping_add(56u64);
															v199 = ((((v198 as u64)) as *const u8).read_unaligned() != 0);
															if v199 {
																v203 = i068a0af13fc15e2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v167, a0);
																v206 = bsl_r(v167, ceq_r(splat(v203 as u32), a1), splat(if v199 { u32::MAX } else { 0 }));
																v209 = v206;
																break 'b70;
															} else {
																v209 = splat(if v199 { u32::MAX } else { 0 });
																break 'b70;
															}
														}
														(((v198 as u64)) as *mut u8).write_unaligned(((words1(v209)[last(&v167)] != 0) as u8));
														return ;
													} else {
														'b71: {
															v201 = (v34 == 7u32);
															if v201 {
																v213 = bsl_r(v167, ceq_r(a1, splat(94u32 as u32)), splat(if v201 { u32::MAX } else { 0 }));
																v216 = v213;
																break 'b71;
															} else {
																v216 = splat(if v201 { u32::MAX } else { 0 });
																break 'b71;
															}
														}
														'b74: {
															v217 = v216;
															v218 = and_r(v167, v217);
															v219 = bic_r(v167, v217);
															v220 = any(&v218);
															if v220 {
																(((v33 as u64)) as *mut u32).write_unaligned(8u32);
																break 'b74;
															} else {
																break 'b74;
															}
														}
														v225 = any(&v219);
														if v225 {
															'b79: {
																if v201 {
																	v233 = splat(if v201 { u32::MAX } else { 0 });
																	break 'b79;
																} else {
																	v231 = bsl_r(v219, splat(if ((v34 == 8u32)) { u32::MAX } else { 0 }), splat(if v201 { u32::MAX } else { 0 }));
																	v233 = v231;
																	break 'b79;
																}
															}
															'b82: {
																v236 = and_r(v233, ceq_r(a1, splat(93u32 as u32)));
																v237 = and_r(v219, v236);
																v238 = bic_r(v219, v236);
																v239 = any(&v237);
																if v239 {
																	(((v33 as u64)) as *mut u32).write_unaligned(9u32);
																	break 'b82;
																} else {
																	break 'b82;
																}
															}
															v244 = any(&v238);
															if v244 {
																if ((v34 == 10u32)) {
																	(((v33 as u64)) as *mut u32).write_unaligned(9u32);
																	return ;
																} else {
																	i8cb4d2c8783238fc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v238, a0, a1);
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
										} else {
											return ;
										}
									}
								}
							}
						}
						i04cb99338c7f957f(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v88, a0, a1);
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
	}
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08e42d06e022d7a8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(54272);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v7, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v7, v98);
		v100 = bic_r(v7, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla((cx.fp as u64).wrapping_add(19968), 176);
				v113 = fla((cx.fp as u64).wrapping_add(25600), 176);
				iabd32472a7aca492(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v100, v53, v67, v70);
				v115 = fla((cx.fp as u64).wrapping_add(50176), 176);
				cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(50176), &v100, 176);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(25600), &v100, 176);
				v118 = (cx.fp as u64).wrapping_add(31232);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v100, v53, v120);
				v122 = (cx.fp as u64).wrapping_add(37632);
				core::ptr::write_bytes((v122 as u64) as *mut u8, 0, 16);
				(((v122 as u64)) as *mut u64).write_unaligned(v121);
				v125 = (cx.fp as u64).wrapping_add(37640);
				v127 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v125 as u64)) as *mut u32).write_unaligned(v127);
				v129 = (cx.fp as u64).wrapping_add(38400);
				core::ptr::copy((v122 as u64) as *const u8, (v129 as u64) as *mut u8, 16);
				v131 = (cx.fp as u64).wrapping_add(31744);
				core::ptr::copy((v129 as u64) as *const u8, (v131 as u64) as *mut u8, 16);
				core::ptr::copy((v131 as u64) as *const u8, (v118 as u64) as *mut u8, 16);
				v134 = fla((cx.fp as u64).wrapping_add(32256), 56);
				v135 = fla((cx.fp as u64).wrapping_add(34048), 56);
				i986725891b74c73b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v100, v112, v81);
				v137 = fla((cx.fp as u64).wrapping_add(40960), 56);
				cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(40960), &v100, 56);
				cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(34048), &v100, 56);
				v140 = fla((cx.fp as u64).wrapping_add(32304), 56);
				v141 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32304)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v142 = v141;
				v143 = and_r(v100, v142);
				v144 = any(&v143);
				if v144 {
					v147 = i02a5fc903ad05638(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v143, v134);
					v148 = i1682f75190108d32(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v143, splat64(v118 as u64), v134, v147);
					v149 = bsl_r(v143, v148, splat(0u32 as u32));
					v151 = ceq_r(v149, splat(4294967295u32 as u32));
					v152 = and_r(v143, v151);
					v153 = fla((cx.fp as u64).wrapping_add(32305), 56);
					v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32305)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v155 = v154;
					v156 = bic_r(v152, v155);
					v158 = bsl_r(v152, bsl_r(v156, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v149);
					v161 = v158;
					break 'b13;
				} else {
					v161 = splat(0u32 as u32);
					break 'b13;
				}
			}
			'b16: {
				v162 = fla((cx.fp as u64).wrapping_add(32306), 56);
				v163 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32306)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v164 = v163;
				v165 = and_r(v100, v164);
				v166 = any(&v165);
				if v166 {
					v168 = add64(v134, splat64(24u64 as u64));
					v169 = i02a5fc903ad05638(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v165, v168);
					v170 = i1682f75190108d32(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v165, splat64(v118 as u64), v168, v169);
					v171 = bsl_r(v165, v170, splat(0u32 as u32));
					v173 = ceq_r(v171, splat(4294967295u32 as u32));
					v174 = and_r(v165, v173);
					v175 = bsl_r(v174, splat(4294967295u32 as u32), v171);
					v178 = v175;
					break 'b16;
				} else {
					v178 = splat(0u32 as u32);
					break 'b16;
				}
			}
			v180 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v100, v53, v180);
			v183 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v81));
			v184 = cat_w(v183, R([vdupq_n_u32(0); 1]));
			{ let i = words1(v183); stj_u32(v100, v161, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			{ let i = words1(v183); stj_u32(v100, v178, |j| ((0u64.wrapping_add(4u64).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `src_diff`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i090fde718860835b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v36: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	'b3: {
		v2 = k;
		v8 = 0i32;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((v11 != 0u64)) {
			v15 = (((v11.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
			v16 = mul_r(splat(4u32 as u32), a1);
			v21 = ld_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v2, v16), 1);
			v36 = v21;
			break 'b3;
		} else {
			v23 = fla((cx.fp as u64).wrapping_add(7680), 80);
			v24 = fla((cx.fp as u64).wrapping_add(7168), 4);
			v25 = fla((cx.fp as u64).wrapping_add(7424), 1);
			v26 = fla((cx.fp as u64).wrapping_add(10240), 80);
			i8c7dc4838e3f0412(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v2, splat64(a0 as u64), a1, v24, v25);
			v28 = fla((cx.fp as u64).wrapping_add(29696), 80);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29696), &v2, 80);
			cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v2, 80);
			v31 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
			v32 = v31;
			v33 = bic_r(v2, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v38 = fla((cx.fp as u64).wrapping_add(7744), 80);
					v39 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7744)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v40 = v39;
					v41 = and_r(v33, v40);
					v42 = bic_r(v33, v40);
					v43 = any(&v41);
					if v43 {
						v46 = ld_u64(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 80);
						v47 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(16 * r))));
						v48 = fla((cx.fp as u64).wrapping_add(7724), 80);
						v49 = ld_u32(((cx.fp as u64).wrapping_add(7724)) as *const u8, iota(0), 80);
						v50 = sub_r(v47, v49);
						v52 = lda_u64(add64(v46, splat64(600u64 as u64)), v41);
						v58 = lda_u32(add64(v46, add64(v52, cat_w(mul_r(splat(4u32 as u32), v50), R([vdupq_n_u32(0); 1])))), v41);
						v61 = v58;
						break 'b8;
					} else {
						v61 = splat(v8 as u32);
						break 'b8;
					}
				}
				v63 = bsl_r(v33, bsl_r(v42, splat((1i64 as i32) as u32), v61), splat((-1i64 as i32) as u32));
				v36 = v63;
				break 'b3;
			} else {
				v36 = splat((-1i64 as i32) as u32);
				break 'b3;
			}
		}
	}
	return v36;
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0916c1abe678212c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v34: bool;
	let mut v43: u32;
	let mut v84: u32;
	let mut v28: bool;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v63: u32;
	let mut v66: bool;
	let mut v69: bool;
	let mut v71: u32;
	let mut v74: u32;
	let mut v79: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(248u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b9: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = any(&v2);
					if v22 {
						'b10: {
							v36 = v21.wrapping_mul(128u32);
							v37 = v19.wrapping_add(256u32);
							v38 = (v37 < a2);
							if v38 {
								v43 = v37;
								break 'b10;
							} else {
								v43 = a2;
								break 'b10;
							}
						}
						if ((v36 < v43)) {
							(v28, v29) = (v20, v21);
							'l17: loop {
								'b22: {
									v30 = splat(if v28 { u32::MAX } else { 0 });
									v31 = bic_r(v2, v30);
									v32 = any(&v31);
									if v32 {
										v48 = (cx.fp as u64).wrapping_add(13312);
										core::ptr::copy((v15 as u64) as *const u8, (v48 as u64) as *mut u8, 104);
										v50 = (cx.fp as u64).wrapping_add(13348);
										v51 = (((v50 as u64)) as *const u32).read_unaligned();
										v52 = (cx.fp as u64).wrapping_add(13400);
										v53 = (((v52 as u64)) as *const u32).read_unaligned();
										v63 = (((v16.wrapping_add(((v51.wrapping_add(a1.wrapping_mul(v53).wrapping_add(v29).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
										v66 = if any(&v31) { ((v63.wrapping_shr(16u32 as u32) != 0u32)) } else { v28 };
										v69 = v66;
										break 'b22;
									} else {
										v69 = v28;
										break 'b22;
									}
								}
								if v22 {
									v71 = v29.wrapping_add(1u32);
									if v22 {
										'b29: {
											v74 = v71.wrapping_mul(128u32);
											if v38 {
												v79 = v37;
												break 'b29;
											} else {
												v79 = a2;
												break 'b29;
											}
										}
										if ((v74 < v79)) {
											(v28, v29) = (v69, v71);
											continue 'l17;
										} else {
											v34 = v69;
											break 'b9;
										}
									} else {
										v34 = v69;
										break 'b9;
									}
								} else {
									v34 = v69;
									break 'b9;
								}
							}
						} else {
							v34 = v20;
							break 'b9;
						}
					} else {
						v34 = v20;
						break 'b9;
					}
				}
				if v22 {
					v84 = v19.wrapping_add(2048u32);
					if v22 {
						if ((v84 < a2)) {
							(v19, v20) = (v84, v34);
							continue 'l3;
						} else {
							v24 = v34;
							break 'b4;
						}
					} else {
						v24 = v34;
						break 'b4;
					}
				} else {
					v24 = v34;
					break 'b4;
				}
			}
		} else {
			v24 = false;
			break 'b4;
		}
	}
	return v24;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0983f03d0b234559(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(46080), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v2, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
	v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(29184), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(26112), 64);
	cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v30 = ld_u64(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 64);
	v32 = lda_u32(add64(v30, splat64(8u64 as u64)), v2);
	v34 = cne_r(v32, splat(0u32 as u32));
	v35 = bic_r(v2, v34);
	return bsl_r(v35, splat(1u32 as u32), splat(0u32 as u32));
}

/// `wave_retract_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09df3ca1abdaf3dc(cx: Cx) {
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
	ie0069d93a87543d0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a0519719b1b5acb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v145: R<1>;
	let mut v149: u64;
	let mut v150: R<1>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v142: R<1>;
	let mut v169: R<1>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v25 = false;
	v26 = a3.wrapping_add(40u32);
	v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	v35 = v26.wrapping_add(24u32);
	v38 = (((v35 & ((!7u32)))) as i64);
	v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
	v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
	v49 = (((v48 as u64)) as *const u32).read_unaligned();
	(v51, v52, v53, v54) = (v4, splat(v49 as u32), splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))));
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v62, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v66 = (v30 as u64);
				v67 = shl64(v65, (v66 as u32) % 64);
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 1]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(splat(v30 as u32), v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<1, 2>(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(splat(v30 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
					(v91, v92, v93, v94) = (v79, splat(0u32 as u32), v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(v92, splat(v34 as u32));
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v109 = add_r(splat(v45 as u32), mul_r(v92, splat(776u32 as u32)));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = i1b1e67ab937eac44(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 1])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v142 = bsl_r(v125, add_r(v92, splat(1u32 as u32)), v92);
										(v91, v92, v93, v94) = (v125, v142, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v145 = add_r(v52, splat(1u32 as u32));
								(((v48 as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v99)] as u32));
								v149 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
								v150 = R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-2))));
								v154 = shl64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v150, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), (v66 as u32) % 64);
								v156 = cat_w(and_r(v145, splat(3)), R([vdupq_n_u32(0); 1]));
								(((v149 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(add64(v154, mul64(v156, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(splat(v30 as u32), v150), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))))))))[last(&v99)] as u32));
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v169 = bsl_r(v99, add_r(v52, splat(1u32 as u32)), v52);
							(v51, v52, v53, v54) = (v99, v169, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v174 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v175.wrapping_add(a4));
				v178 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v181 = v178;
				break 'b12;
			} else {
				v181 = v58;
				break 'b12;
			}
		}
		return v181;
	}
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a4986bbad7cb526(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<1, 2>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<1, 2>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = if660d455a14b3d60(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i956f6e32a7074748(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a775f564e9080ec(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 1]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v63, v66, v68, and_r((lo::<1, 2>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}


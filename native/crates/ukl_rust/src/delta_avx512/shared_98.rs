//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3814c5a371afa4c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ic3ad4cab15aa2f66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, splat(v150 as u32), v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_single`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic39b4a273262bf09(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v11: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v48: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b4: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v11 = 0i64;
		v20 = (l64(a0)[first(&v4)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = (l64(a1)[first(&v4)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v4, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i2221c99cad693f10(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, a0, a2, a3, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v4, v31, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v11 as u64), v9, splat(if v10 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v48 = any(&v37);
					if v48 {
						v57 = cne_r(v38, splat(4294967295u32 as u32));
						v58 = and_r(v37, v57);
						v59 = any(&v58);
						if v59 {
							'b14: {
								v62 = add64(a0, splat64(180u64 as u64));
								v63 = lda_u32(v62, v58);
								v64 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v58, a0, v63, v38, splat(2u32 as u32));
								v65 = bsl_w(v58, v64, v39);
								v66 = lda_u32(v62, v58);
								v67 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v58, a0, v66, v38, splat(3u32 as u32));
								v68 = bsl_w(v58, v67, v40);
								v69 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v41);
								v70 = lda_u32(v62, v58);
								v71 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v58, a0, v70, v38, splat(4u32 as u32));
								v73 = lda_u32(add64(a1, splat64(424u64 as u64)), v58);
								v75 = bsl_w(v58, cat_w(v73, R([vdupq_n_u32(0); 1])), v42);
								v77 = eq64(v71, v75);
								v78 = and_r(v58, v77);
								v79 = bic_r(v58, v78);
								v80 = bic_r(v79, v43);
								v81 = any(&v80);
								if v81 {
									v84 = lda_u32(v62, v80);
									v85 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v80, a0, v84, v38, splat(5u32 as u32));
									v86 = i29275d54454db3c7(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v80, a0, a2, a3, v65, v68);
									v87 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v80, a1, v85, v86);
									v89 = ceq_r(v87, splat(4294967295u32 as u32));
									v90 = and_r(v80, v89);
									v91 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v44);
									v92 = orr_r(v43, v90);
									v93 = bic_r(v80, v78);
									v94 = bic_r(v93, v92);
									v95 = any(&v94);
									if v95 {
										v106 = i60329e12c0bba891(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v94, a0, a2, a3, v65, v68, splat(0u32 as u32));
										v108 = ceq_r(v106, splat(4294967295u32 as u32));
										v109 = and_r(v94, v108);
										v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v91);
										v111 = orr_r(v92, v109);
										v112 = bic_r(v94, v78);
										v113 = bic_r(v112, v111);
										v114 = any(&v113);
										if v114 {
											v117 = cat_w(v106, R([vdupq_n_u32(0); 1]));
											v118 = fla(cx.fp as u64 + 9728, 8);
											v119 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v113, a0, a2, v117, v118);
											v121 = cne_r(v119, splat(1u32 as u32));
											v122 = and_r(v113, v121);
											v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v110);
											v124 = orr_r(v111, v122);
											v125 = bic_r(v113, v78);
											v126 = bic_r(v125, v124);
											v127 = v45;
											v128 = and_r(v126, v127);
											v129 = ld64n((cx.fp as u64 + 9728) as u64);
											v132 = and_r(v45, ne64(v46, v129));
											v133 = and_r(v126, v132);
											v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v123);
											v135 = orr_r(v124, v133);
											v136 = bic_r(v126, v78);
											v137 = bic_r(v136, v135);
											v138 = bsl_r(v137, splat(if true { u32::MAX } else { 0 }), v47);
											v139 = bsl_r(v137, splat(if true { u32::MAX } else { 0 }), v45);
											v140 = ld64n((cx.fp as u64 + 9728) as u64);
											v141 = bsl_w(v137, v140, v46);
											(v98, v99, v100, v101, v102) = (v135, v134, v139, v141, v138);
											break 'b14;
										} else {
											(v98, v99, v100, v101, v102) = (v111, v110, v45, v46, v47);
											break 'b14;
										}
									} else {
										(v98, v99, v100, v101, v102) = (v92, v91, v45, v46, v47);
										break 'b14;
									}
								} else {
									(v98, v99, v100, v101, v102) = (v43, v44, v45, v46, v47);
									break 'b14;
								}
							}
							v103 = bic_r(v58, v98);
							v104 = any(&v103);
							if v104 {
								v144 = i2221c99cad693f10(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v103, a0, a2, a3, v69, v65, v68);
								v145 = bsl_r(v103, v144, v38);
								(v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v103, v145, v65, v68, v69, v75, v98, v99, v100, v101, v102);
								continue 'l3;
							} else {
								(v50, v51, v52) = (v98, v102, v99);
								break 'b9;
							}
						} else {
							(v50, v51, v52) = (v43, v47, v44);
							break 'b9;
						}
					} else {
						(v50, v51, v52) = (v43, v47, v44);
						break 'b9;
					}
				}
				v53 = bic_r(v4, v50);
				v54 = bsl_r(v53, v51, v52);
				v35 = v54;
				break 'b4;
			}
		} else {
			v33 = i72f03490de9fecd9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v20, v24, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ad4cab15aa2f66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3bf177955f389fb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic43da8d5ba5c8acd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic43e60e84230f636(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ibfe20c69678db7cb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i9d3c83b6fbc1ff23(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `house_probe_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic45f203602de086a(cx: Cx) {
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
	i01cff767573aeace(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_instance`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4a8739055b97d25(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v56: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4ce09ef4e4ca123(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4dbec6a9c2b3897(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64 + 3584);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v18 as u64) as *mut u8, 480); }
		v20 = (cx.fp as u64 + 3804);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(splat(v21 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v24 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a3));
		v26 = add64(splat64(v15 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = cge_r(v22, splat(v27 as u32));
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 20224, 480);
			cpy(at((cx.fp as u64 + 20224), iota(0), 480), [(v18 as u64); 16], &v30, 480);
			v35 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, splat64(a0 as u64), v33, v22);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = v18.wrapping_add(232u64);
			v50 = (((v20 as u64)) as *const u32).read_unaligned();
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(splat(v50 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = v18.wrapping_add(56u64);
			v53 = cat_w(v22, R([vdupq_n_u32(0); 1]));
			v55 = add64(splat64(v52 as u64), mul64(v53, splat64(32u64 as u64)));
			v56 = v18.wrapping_add(16u64);
			v59 = ld_u32((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v46, v22), 4);
			v60 = i967a5d088f4d839b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, splat64(v49 as u64), v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	{ let i = words1(v24); stj_u64(v1, v64, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic50fe480e9e8904d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i215ff96524a42bbb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_colset`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic540a76b22ef250e(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	'b4: {
		v1 = k;
		v9 = (l64(a2)[first(&v1)] as u64);
		v11 = eq64(a2, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			sta_u32(a2, v1, splat(0u32 as u32));
			(v21, v22, v23) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v26 = clt_r(v22, a0);
					v29 = and_r(v26, clt_r(v22, splat(16u32 as u32)));
					v30 = and_r(v21, v29);
					v31 = any(&v30);
					if v31 {
						'b11: {
							v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v38 = and_r(v30, v37);
							v39 = any(&v38);
							if v39 {
								v42 = cat_w(v22, R([vdupq_n_u32(0); 1]));
								v43 = lda_u32(a2, v38);
								v48 = bsl_w(v38, orr_r(v23, shlv64(v42, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v43), R([vdupq_n_u32(0); 1]))), splat(63)))), v23);
								v49 = lda_u32(a2, v38);
								sta_u32(a2, v38, add_r(v49, splat(1u32 as u32)));
								v54 = v48;
								break 'b11;
							} else {
								v54 = v23;
								break 'b11;
							}
						}
						if v31 {
							v57 = bsl_r(v30, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23) = (v30, v57, v54);
							continue 'l3;
						} else {
							v19 = v54;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i0c43b6e04ac39387(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, a1, v9);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic54616cb27ebf801(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v28: R<1>;
	let mut v30: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v61: u32;
	let mut v55: bool;
	let mut v56: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27, v28) = (v1, v23, v16, v7);
	'l1: loop {
		'b4: {
			v30 = a1.wrapping_add(8u32.wrapping_mul(v26));
			v32 = a0.wrapping_add(((v30 as u64)));
			v33 = (((base_on(&v25, (v32 as u64)) as u64)) as *const u32).read_unaligned();
			v36 = a0.wrapping_add(((v30.wrapping_add(4u32) as u64)));
			v37 = (((base_on(&v25, (v36 as u64)) as u64)) as *const u32).read_unaligned();
			if ((v33 == 0u32)) {
				if any(&v25) { (((v32 as u64)) as *mut u32).write_unaligned(a3); }
				if any(&v25) { (((v36 as u64)) as *mut u32).write_unaligned(a4); }
				v42 = if any(&v25) { true } else { v27 };
				v43 = orr_r(v28, v25);
				(v47, v48) = (v43, v42);
				break 'b4;
			} else {
				if ((v33 == a3)) {
					if ((v37 == a4)) {
						v55 = if any(&v25) { false } else { v27 };
						v56 = orr_r(v28, v25);
						(v47, v48) = (v56, v55);
						break 'b4;
					} else {
						(v47, v48) = (v28, v27);
						break 'b4;
					}
				} else {
					(v47, v48) = (v28, v27);
					break 'b4;
				}
			}
		}
		v49 = bic_r(v25, v47);
		v50 = any(&v49);
		if v50 {
			v61 = if any(&v49) { ((v26.wrapping_add(1u32) & v22)) } else { v26 };
			if v50 {
				(v25, v26, v27, v28) = (v49, v61, v48, v47);
				continue 'l1;
			} else {
				return v48;
			}
		} else {
			return v48;
		}
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic55b8b1c56a9480a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned(a3);
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned(((a3 as i32)));
		return ;
	}
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic563648891ea4e97(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: bool;
	let mut v24: i32;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v147: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	'b5: {
		v3 = k;
		v15 = false;
		v24 = 0i32;
		v25 = (l64(a0)[first(&v3)] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v3, v27);
		v29 = (l64(a4)[first(&v3)] as u64);
		v31 = eq64(a4, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add64(a0, splat64(208u64 as u64));
			v37 = fla(cx.fp as u64 + 13312, 48);
			cpy(at((cx.fp as u64 + 13312), iota(0), 48), l64(v36), &v3, 48);
			v39 = fla(cx.fp as u64 + 13356, 48);
			v40 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
			v41 = ceq_r(v40, splat(2u32 as u32));
			v42 = v41;
			v43 = and_r(v3, v42);
			v44 = fla(cx.fp as u64 + 13348, 48);
			v45 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
			v47 = and_r(v41, ceq_r(v45, splat(1u32 as u32)));
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = fla(cx.fp as u64 + 13344, 48);
			v51 = ld_u32(((cx.fp as u64 + 13344)) as *const u8, iota(0), 48);
			v54 = and_r(v47, cne_r(v51, splat(0u32 as u32)));
			v55 = and_r(v3, v54);
			v56 = bic_r(v3, v55);
			v57 = any(&v56);
			if v57 {
				v63 = fla(cx.fp as u64 + 10496, 4);
				{ let i = words1(iota(0)); stj_u32(v56, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v65 = ib0e9749e7dded0bb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v56, a0, a1, a2, v63);
				v67 = ceq_r(v65, splat(4294967295u32 as u32));
				v68 = and_r(v56, v67);
				v69 = orr_r(v55, v68);
				v70 = bic_r(v56, v69);
				v71 = any(&v70);
				if v71 {
					v75 = lda_u64(add64(a0, splat64(224u64 as u64)), v70);
					v76 = fla(cx.fp as u64 + 18944, 48);
					cpy(at((cx.fp as u64 + 18944), iota(0), 48), l64(v36), &v70, 48);
					v78 = ld_u64(((cx.fp as u64 + 18944)) as *const u8, iota(0), 48);
					v79 = fla(cx.fp as u64 + 18968, 48);
					v80 = ld_u32(((cx.fp as u64 + 18968)) as *const u8, iota(0), 48);
					v85 = lda_u32(add64(v78, mul64(cat_w(add_r(v80, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
					v86 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v70, a0, v85);
					v88 = lda_u32(add64(v86, splat64(344u64 as u64)), v70);
					v89 = sub_r(v88, splat(1u32 as u32));
					v90 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v70, a0);
					v93 = lda_u32(add64(v75, cat_w(v65, R([vdupq_n_u32(0); 1]))), v70);
					(v96, v97, v98, v99, v100, v101, v102) = (v70, v93, splat(v24 as u32), v69, splat(if v15 { u32::MAX } else { 0 }), a6, a6);
					'l8: loop {
						'b13: {
							v103 = any(&v96);
							if v103 {
								v112 = cne_r(v97, splat(0u32 as u32));
								v113 = and_r(v96, v112);
								v114 = any(&v113);
								if v114 {
									'b18: {
										v117 = sub_r(v97, splat(1u32 as u32));
										v118 = i02260534e6891245(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v113, a0, a1, v86, v117);
										v119 = v118;
										v120 = and_r(v113, v119);
										v121 = any(&v120);
										if v121 {
											v125 = ne64(v90, splat64(0u64 as u64));
											v126 = and_r(v120, v125);
											v127 = any(&v126);
											if v127 {
												{ let a = l64(add64(v90, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v126); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
												break 'b18;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									}
									'b23: {
										v131 = lda_u64(add64(v86, splat64(600u64 as u64)), v113);
										v132 = mul_r(splat(4u32 as u32), v117);
										v137 = lda_u32(add64(v86, add64(v131, cat_w(v132, R([vdupq_n_u32(0); 1])))), v113);
										v138 = bsl_r(v113, v137, v98);
										v140 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v138.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v141 = and_r(v113, v140);
										v142 = bic_r(v113, v141);
										v143 = bic_r(v142, v99);
										v144 = any(&v143);
										if v144 {
											'b24: {
												cpy(at((cx.fp as u64 + 13312), iota(0), 48), l64(v36), &v143, 48);
												v151 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
												v152 = ceq_r(v151, splat(4u32 as u32));
												v153 = v152;
												v154 = and_r(v143, v153);
												v155 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
												v158 = bsl_r(v143, and_r(v152, ceq_r(v155, splat(1u32 as u32))), v100);
												v159 = v158;
												v160 = and_r(v143, v159);
												v161 = any(&v160);
												if v161 {
													v171 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v160, v86, v117, v89);
													v173 = lda_u32(add64(a0, splat64(248u64 as u64)), v160);
													v176 = bsl_r(v160, lt64s(cat_w(v173, R([vdupq_n_u32(0); 1])), v171), v158);
													v179 = v176;
													break 'b24;
												} else {
													v179 = v158;
													break 'b24;
												}
											}
											v180 = v179;
											v181 = and_r(v143, v180);
											v182 = orr_r(v141, v181);
											v183 = bic_r(v143, v182);
											v184 = bic_r(v183, v99);
											v185 = any(&v184);
											if v185 {
												v187 = i407dc66f9060a77c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v184, a0, a1, v86, v117);
												v189 = ceq_r(v187, R([vdupq_n_u32(0); 1]));
												v190 = and_r(v184, v189);
												v191 = orr_r(v182, v190);
												v192 = bic_r(v184, v191);
												v193 = bic_r(v192, v99);
												v194 = any(&v193);
												if v194 {
													v198 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v193, a0, a1, orr_r(v117, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v101);
													v199 = bsl_r(v193, v198, v101);
													if a3 {
														v202 = bsl_r(v193, v198, v102);
														v203 = orr_r(v99, v193);
														(v164, v165, v166, v167) = (v203, v158, v199, v202);
														break 'b23;
													} else {
														(v164, v165, v166, v167) = (v99, v158, v199, v102);
														break 'b23;
													}
												} else {
													(v164, v165, v166, v167) = (v99, v158, v101, v102);
													break 'b23;
												}
											} else {
												(v164, v165, v166, v167) = (v99, v158, v101, v102);
												break 'b23;
											}
										} else {
											(v164, v165, v166, v167) = (v99, v100, v101, v102);
											break 'b23;
										}
									}
									v168 = bic_r(v113, v164);
									v169 = any(&v168);
									if v169 {
										v206 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10496)) as *const u32).add(16 * r))));
										v210 = lda_u32(add64(v75, cat_w(add_r(v206, v132), R([vdupq_n_u32(0); 1]))), v168);
										v211 = bsl_r(v168, v210, v97);
										(v96, v97, v98, v99, v100, v101, v102) = (v168, v211, v138, v164, v165, v166, v167);
										continue 'l8;
									} else {
										(v105, v106, v107) = (v164, v166, v167);
										break 'b13;
									}
								} else {
									(v105, v106, v107) = (v99, v101, v102);
									break 'b13;
								}
							} else {
								(v105, v106, v107) = (v99, v101, v102);
								break 'b13;
							}
						}
						v108 = bic_r(v70, v105);
						v109 = bsl_r(v108, v106, v107);
						v61 = v109;
						break 'b5;
					}
				} else {
					v61 = a6;
					break 'b5;
				}
			} else {
				v61 = a6;
				break 'b5;
			}
		} else {
			v59 = i4fead568397dbb48(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v25, a1, a2, a3, v29, a5, a6);
			v61 = v59;
			break 'b5;
		}
	}
	return v61;
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5aab574a8154650(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words1(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		{ let i = words1(v29); stj_u32(v0, (lo::<1, 2>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5c8cda093a9e928(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v18: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v18 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = ie869d0dc33e15ece(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, v8, 0u32, a1);
			v14 = ceq_r(v12, splat(4294967295u32 as u32));
			v15 = bic_r(v0, v14);
			v16 = any(&v15);
			if v16 {
				v20 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v15, a0, v8, v12, 1u32);
				v22 = bsl_r(v15, (lo::<1, 2>(v20)), splat(4294967295u32 as u32));
				v18 = v22;
				break 'b3;
			} else {
				v18 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v18;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5f1afbf6e5e49fe(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 8192, 368);
			v23 = (cx.fp as u64 + 19968);
			ib5c2f4212633805f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = (cx.fp as u64 + 63488);
			{ let f = [(v25 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v23 as u64) as *mut u8, 368); }
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), [(v23 as u64); 16], &v0, 368);
			v28 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, splat64(a3 as u64));
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, splat64(a4 as u64)), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, cat_w(a5, R([vdupq_n_u32(0); 1]))), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `order_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5fb3eab8626de94(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v165: R<2>;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v202: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 51712);
	{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v5, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v5, v99);
		v101 = bic_r(v5, v100);
		v102 = any(&v101);
		if v102 {
			v113 = fla(cx.fp as u64 + 19968, 144);
			v114 = fla(cx.fp as u64 + 24576, 144);
			i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v68, v71);
			v116 = fla(cx.fp as u64 + 49152, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v101, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v101, 144);
			v120 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v120);
			v122 = fla(cx.fp as u64 + 20100, 144);
			v123 = ld_u32(((cx.fp as u64 + 20100)) as *const u8, iota(0), 144);
			v124 = fla(cx.fp as u64 + 20076, 144);
			v125 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
			v127 = add_r(v123, mul_r(splat(4u32 as u32), v125));
			v128 = i1ad8c7c19faa572f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v121);
			v131 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v79, 1u32, cat_w(add_r(v127, splat(v128 as u32)), R([vdupq_n_u32(0); 1])));
			v133 = ceq_r(v131, R([vdupq_n_u32(0); 1]));
			v134 = and_r(v101, v133);
			v135 = orr_r(v100, v134);
			v136 = bic_r(v101, v135);
			v137 = any(&v136);
			if v137 {
				'b16: {
					iafb448053266864c(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v121);
					v141 = fla(cx.fp as u64 + 29440, 144);
					i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v54, v68, v71);
					cpy(at((cx.fp as u64 + 29440), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v136, 144);
					cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 29440), iota(0), 144), &v136, 144);
					v145 = fla(cx.fp as u64 + 20084, 144);
					v146 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
					v149 = fla(cx.fp as u64 + 20072, 144);
					v150 = ld_u32(((cx.fp as u64 + 20072)) as *const u8, iota(0), 144);
					{ let i = words1(v146); stj_u32(v136, v150, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v153 = add_r(v152, splat(4u32 as u32));
					v155 = add64(splat64(v121 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = fla(cx.fp as u64 + 20064, 144);
					v157 = ld_u32(((cx.fp as u64 + 20064)) as *const u8, iota(0), 144);
					{ let i = words1(v153); stj_u32(v136, v157, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v137 {
						v161 = 0u32;
						'l15: loop {
							v162 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
							v165 = add64(add64(splat64(v121 as u64), cat_w(v162, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
							v167 = (2u32.wrapping_mul(v161) as u64);
							v168 = add64(v165, splat64(v167 as u64));
							v169 = add64(v113, splat64(80u64 as u64));
							v171 = ((v161 as u64)).wrapping_mul(4u64);
							v173 = ld_u32(((cx.fp as u64 + 19968).wrapping_add(80u64).wrapping_add((v171 as u64))) as *const u8, iota(0), 144);
							{ let i = words1(v162); stj_u16(v136, and_r(v173, splat(0xffff)), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add(8u64).wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v137 {
								v202 = v161.wrapping_add(1u32);
								if v137 {
									if ((v202 < 4u32)) {
										v161 = v202;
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
				v177 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v178 = add_r(v177, splat(24u32 as u32));
				v180 = add64(splat64(v121 as u64), cat_w(v178, R([vdupq_n_u32(0); 1])));
				v181 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				{ let i = words1(v178); stj_u32(v136, v181, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v183 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v184 = add_r(v183, splat(28u32 as u32));
				v186 = add64(splat64(v121 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
				v187 = fla(cx.fp as u64 + 20080, 144);
				v188 = ld_u32(((cx.fp as u64 + 20080)) as *const u8, iota(0), 144);
				{ let i = words1(v184); stj_u32(v136, v188, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v190 = fla(cx.fp as u64 + 20096, 144);
				v191 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
				{ let i = words1(v191); stj_u32(v136, splat(64u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v195 = add_r(v191, splat(4u32 as u32));
				{ let i = words1(v195); stj_u32(v136, splat(0u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6543c8817a8f02f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i1ab8b699b2b2f55b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i86c02708521b1e0d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `tr_spec`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6d9a28c513a584a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v16: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v33: bool;
	let mut v37: u32;
	let mut v50: bool;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v62: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v120: u32;
	let mut v99: u32;
	let mut v72: u32;
	let mut v77: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v122: u32;
	let mut v123: u32;
	let mut v124: u32;
	let mut v125: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v90: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v141: u32;
	let mut v142: u32;
	let mut v143: bool;
	let mut v139: bool;
	let mut v157: u32;
	let mut v158: u32;
	let mut v543: u32;
	let mut v553: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v154: u32;
	let mut v228: R<1>;
	let mut v229: u32;
	let mut v230: u32;
	let mut v231: u32;
	let mut v232: bool;
	let mut v564: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v236: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v173: u32;
	let mut v174: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v575: u32;
	let mut v584: u32;
	let mut v217: u32;
	let mut v181: u32;
	let mut v182: u32;
	let mut v188: u32;
	let mut v250: u32;
	let mut v186: u32;
	let mut v189: u32;
	let mut v243: u32;
	let mut v244: u32;
	let mut v251: bool;
	let mut v195: u32;
	let mut v248: u32;
	let mut v279: bool;
	let mut v276: bool;
	let mut v260: u32;
	let mut v282: bool;
	let mut v285: bool;
	let mut v269: u32;
	let mut v270: u32;
	let mut v271: bool;
	let mut v334: bool;
	let mut v177: u32;
	let mut v327: u8;
	let mut v328: u32;
	let mut v331: bool;
	let mut v289: bool;
	let mut v290: u32;
	let mut v296: u8;
	let mut v299: bool;
	let mut v301: u32;
	let mut v348: bool;
	let mut v346: bool;
	let mut v352: bool;
	let mut v355: bool;
	let mut v304: u32;
	let mut v308: bool;
	let mut v336: u32;
	let mut v337: bool;
	let mut v311: bool;
	let mut v314: bool;
	let mut v339: u32;
	let mut v342: u32;
	let mut v344: bool;
	let mut v362: u32;
	let mut v364: bool;
	let mut v367: bool;
	let mut v463: bool;
	let mut v379: bool;
	let mut v376: bool;
	let mut v471: u32;
	let mut v479: u32;
	let mut v382: bool;
	let mut v385: bool;
	let mut v421: bool;
	let mut v489: u32;
	let mut v490: u32;
	let mut v369: u32;
	let mut v370: u32;
	let mut v371: bool;
	let mut v438: bool;
	let mut v431: u8;
	let mut v432: u32;
	let mut v435: bool;
	let mut v439: bool;
	let mut v442: u32;
	let mut v502: u32;
	let mut v531: u64;
	let mut v389: bool;
	let mut v390: u32;
	let mut v397: u8;
	let mut v400: bool;
	let mut v402: u32;
	let mut v445: bool;
	let mut v508: u64;
	let mut v512: u32;
	let mut v538: u32;
	let mut v449: bool;
	let mut v452: bool;
	let mut v516: u32;
	let mut v405: u32;
	let mut v409: bool;
	let mut v412: bool;
	let mut v415: bool;
	v6 = k;
	v12 = 0u32;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v27 = 0u32;
	'l1: loop {
		'b6: {
			v28 = (v27 as u64);
			v29 = a3.wrapping_add(v28);
			v31 = (((a0.wrapping_add(v28) as u64)) as *const u32).read_unaligned();
			(((v29 as u64)) as *mut u32).write_unaligned(v31);
			v33 = any(&v6);
			if v33 {
				v37 = v27.wrapping_add(4u32);
				if v33 {
					if ((v37 < 128u32)) {
						v27 = v37;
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
			if ((a2 == 0u32)) {
				v50 = true;
				break 'b11;
			} else {
				'b15: {
					v47 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v47)) {
						(v52, v53) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v55 = 64u32.wrapping_add(v52.wrapping_mul(16u32));
								v58 = (((a0.wrapping_add(((v55 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v58 & 1u32)) != 0u32)) {
									v66 = v53;
									break 'b20;
								} else {
									if v33 {
										'b33: {
											if v33 {
												v72 = 0u32;
												'l32: loop {
													v77 = a3.wrapping_add(((64u32.wrapping_add(v53.wrapping_mul(16u32)).wrapping_add(v72) as u64)));
													v81 = (((a0.wrapping_add(((v55.wrapping_add(v72) as u64))) as u64)) as *const u32).read_unaligned();
													(((v77 as u64)) as *mut u32).write_unaligned(v81);
													if v33 {
														v90 = if any(&v6) { v72.wrapping_add(4u32) } else { v72 };
														if v33 {
															if ((v90 < 16u32)) {
																v72 = v90;
																continue 'l32;
															} else {
																break 'b33;
															}
														} else {
															break 'b33;
														}
													} else {
														break 'b33;
													}
												}
											} else {
												break 'b33;
											}
										}
										v85 = if any(&v6) { v53.wrapping_add(1u32) } else { v53 };
										v66 = v85;
										break 'b20;
									} else {
										v66 = v53;
										break 'b20;
									}
								}
							}
							if v33 {
								v99 = if any(&v6) { v52.wrapping_add(1u32) } else { v52 };
								if v33 {
									if ((v99 < v47)) {
										(v52, v53) = (v99, v66);
										continue 'l14;
									} else {
										v62 = v66;
										break 'b15;
									}
								} else {
									v62 = v66;
									break 'b15;
								}
							} else {
								v62 = v66;
								break 'b15;
							}
						}
					} else {
						v62 = 0u32;
						break 'b15;
					}
				}
				if v33 {
					'b29: {
						v108 = (((a1.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v110 = (((a1.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v112 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v114 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v114 != 0u32)) {
							v120 = 1u32;
							break 'b29;
						} else {
							v120 = 0u32;
							break 'b29;
						}
					}
					'b41: {
						if v33 {
							(v122, v123, v124, v125) = (v12, 16u32, v62, true);
							'l40: loop {
								'b51: {
									if v33 {
										(v132, v133, v134, v135, v136, v137, v138) = (v6, v13, v122, 0u32, 0u32, v124, v125);
										'l50: loop {
											'b63: {
												v139 = any(&v132);
												if v139 {
													if ((0u32 < v110)) {
														(v147, v148, v149) = (0u32, v134, 4294967295u32);
														'l67: loop {
															'b81: {
																v151 = v108.wrapping_add(8u32.wrapping_mul(v147));
																v154 = (((a1.wrapping_add(((v151 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v154 != a2)) {
																	(v165, v166) = (v148, v149);
																	break 'b81;
																} else {
																	if v139 {
																		'b105: {
																			v173 = (((a1.wrapping_add(((v151.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v174 = v173.wrapping_shr(16u32 as u32);
																			if v139 {
																				(v181, v182) = (0u32, 0u32);
																				'l104: loop {
																					v186 = if any(&v132) { v182.wrapping_add(((v174.wrapping_shr(v181 as u32) & 1u32))) } else { v182 };
																					if v139 {
																						v195 = if any(&v132) { v181.wrapping_add(1u32) } else { v181 };
																						if v139 {
																							if ((v195 < 32u32)) {
																								(v181, v182) = (v195, v186);
																								continue 'l104;
																							} else {
																								v188 = v186;
																								break 'b105;
																							}
																						} else {
																							v188 = v186;
																							break 'b105;
																						}
																					} else {
																						v188 = v186;
																						break 'b105;
																					}
																				}
																			} else {
																				v188 = 0u32;
																				break 'b105;
																			}
																		}
																		v189 = if any(&v132) { v188 } else { v148 };
																		if ((v189 == v123)) {
																			'b133: {
																				if ((v135 == 0u32)) {
																					break 'b133;
																				} else {
																					if ((v174 > v136)) {
																						break 'b133;
																					} else {
																						(v165, v166) = (v189, v149);
																						break 'b81;
																					}
																				}
																			}
																			'b149: {
																				if ((v149 == 4294967295u32)) {
																					break 'b149;
																				} else {
																					if ((v174 < v149)) {
																						break 'b149;
																					} else {
																						(v165, v166) = (v189, v149);
																						break 'b81;
																					}
																				}
																			}
																			v177 = if any(&v132) { v174 } else { v149 };
																			(v165, v166) = (v189, v177);
																			break 'b81;
																		} else {
																			(v165, v166) = (v189, v149);
																			break 'b81;
																		}
																	} else {
																		(v165, v166) = (v148, v149);
																		break 'b81;
																	}
																}
															}
															if v139 {
																v217 = if any(&v132) { v147.wrapping_add(1u32) } else { v147 };
																if v139 {
																	if ((v217 < v110)) {
																		(v147, v148, v149) = (v217, v165, v166);
																		continue 'l67;
																	} else {
																		(v157, v158) = (v166, v165);
																		break 'b63;
																	}
																} else {
																	(v157, v158) = (v166, v165);
																	break 'b63;
																}
															} else {
																(v157, v158) = (v166, v165);
																break 'b63;
															}
														}
													} else {
														(v157, v158) = (4294967295u32, v134);
														break 'b63;
													}
												} else {
													(v157, v158) = (4294967295u32, v134);
													break 'b63;
												}
											}
											'b78: {
												if v139 {
													if ((v157 == 4294967295u32)) {
														v236 = orr_r(v133, v132);
														(v228, v229, v230, v231, v232) = (v236, v135, v136, v137, v138);
														break 'b78;
													} else {
														if v139 {
															'b108: {
																v239 = if any(&v132) { 1u32 } else { v135 };
																v240 = if any(&v132) { v157 } else { v136 };
																if v139 {
																	if ((0u32.wrapping_add(v120) < v112)) {
																		(v243, v244) = (0u32, v120);
																		'l119: loop {
																			v248 = if any(&v132) { v244.wrapping_add(((v157.wrapping_shr(v243 as u32) & 1u32))) } else { v244 };
																			if v139 {
																				v260 = if any(&v132) { v243.wrapping_add(1u32) } else { v243 };
																				if v139 {
																					if ((v260.wrapping_add(v120) < v112)) {
																						(v243, v244) = (v260, v248);
																						continue 'l119;
																					} else {
																						v250 = v248;
																						break 'b108;
																					}
																				} else {
																					v250 = v248;
																					break 'b108;
																				}
																			} else {
																				v250 = v248;
																				break 'b108;
																			}
																		}
																	} else {
																		v250 = v120;
																		break 'b108;
																	}
																} else {
																	v250 = v120;
																	break 'b108;
																}
															}
															'b130: {
																v251 = (v250 <= v112);
																if v139 {
																	'b138: {
																		v279 = (0u32.wrapping_add(v120) < v112);
																		if v279 {
																			v282 = if any(&v132) { v251 } else { v279 };
																			v285 = v282;
																			break 'b138;
																		} else {
																			v285 = v279;
																			break 'b138;
																		}
																	}
																	if v285 {
																		(v269, v270, v271) = (0u32, 0u32, v251);
																		'l152: loop {
																			'b160: {
																				if ((((v157.wrapping_shr(v269 as u32) & 1u32)) == 0u32)) {
																					(v289, v290) = (v271, v270);
																					break 'b160;
																				} else {
																					v296 = (((a3.wrapping_add(((48u32.wrapping_add(v270) as u64))) as u64)) as *const u8).read_unaligned();
																					v299 = if any(&v132) { ((((v296 as u32)) == v269)) } else { v271 };
																					v301 = if any(&v132) { v270.wrapping_add(1u32) } else { v270 };
																					(v289, v290) = (v299, v301);
																					break 'b160;
																				}
																			}
																			if v139 {
																				v304 = if any(&v132) { v269.wrapping_add(1u32) } else { v269 };
																				if v139 {
																					'b180: {
																						v308 = (v304.wrapping_add(v120) < v112);
																						if v308 {
																							v311 = if any(&v132) { v289 } else { v308 };
																							v314 = v311;
																							break 'b180;
																						} else {
																							v314 = v308;
																							break 'b180;
																						}
																					}
																					if v314 {
																						(v269, v270, v271) = (v304, v290, v289);
																						continue 'l152;
																					} else {
																						v276 = v289;
																						break 'b130;
																					}
																				} else {
																					v276 = v289;
																					break 'b130;
																				}
																			} else {
																				v276 = v289;
																				break 'b130;
																			}
																		}
																	} else {
																		v276 = v251;
																		break 'b130;
																	}
																} else {
																	v276 = v251;
																	break 'b130;
																}
															}
															if v139 {
																'b155: {
																	if v276 {
																		if ((v120 != 0u32)) {
																			v327 = (((a3.wrapping_add(((48u32.wrapping_add(v250).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																			v328 = (v327 as u32);
																			v331 = if any(&v132) { ((v328 == v112.wrapping_sub(1u32))) } else { v276 };
																			v334 = v331;
																			break 'b155;
																		} else {
																			v334 = v276;
																			break 'b155;
																		}
																	} else {
																		v334 = v276;
																		break 'b155;
																	}
																}
																'b163: {
																	if v139 {
																		'b166: {
																			v348 = (0u32 < v137);
																			if v348 {
																				v352 = if any(&v132) { ((!v334)) } else { v348 };
																				v355 = v352;
																				break 'b166;
																			} else {
																				v355 = v348;
																				break 'b166;
																			}
																		}
																		if v355 {
																			(v336, v337) = (0u32, v334);
																			'l177: loop {
																				'b187: {
																					v339 = 64u32.wrapping_add(v336.wrapping_mul(16u32));
																					v342 = (((a3.wrapping_add(((v339 as u64))) as u64)) as *const u32).read_unaligned();
																					v344 = (((v342 & 1u32)) != 0u32);
																					if v344 {
																						v362 = (((a3.wrapping_add(((v339.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v364 = if any(&v132) { ((v362 >= v250)) } else { v344 };
																						v367 = v364;
																						break 'b187;
																					} else {
																						v367 = v344;
																						break 'b187;
																					}
																				}
																				'b197: {
																					if v139 {
																						'b200: {
																							v379 = (0u32.wrapping_add(v120) < v112);
																							if v379 {
																								v382 = if any(&v132) { v367 } else { v379 };
																								v385 = v382;
																								break 'b200;
																							} else {
																								v385 = v379;
																								break 'b200;
																							}
																						}
																						if v385 {
																							(v369, v370, v371) = (0u32, 0u32, v367);
																							'l214: loop {
																								'b232: {
																									if ((((v157.wrapping_shr(v369 as u32) & 1u32)) == 0u32)) {
																										(v389, v390) = (v371, v370);
																										break 'b232;
																									} else {
																										v397 = (((a3.wrapping_add(((v339.wrapping_add(8u32).wrapping_add(v370) as u64))) as u64)) as *const u8).read_unaligned();
																										v400 = if any(&v132) { ((((v397 as u32)) == v369)) } else { v371 };
																										v402 = if any(&v132) { v370.wrapping_add(1u32) } else { v370 };
																										(v389, v390) = (v400, v402);
																										break 'b232;
																									}
																								}
																								if v139 {
																									v405 = if any(&v132) { v369.wrapping_add(1u32) } else { v369 };
																									if v139 {
																										'b250: {
																											v409 = (v405.wrapping_add(v120) < v112);
																											if v409 {
																												v412 = if any(&v132) { v389 } else { v409 };
																												v415 = v412;
																												break 'b250;
																											} else {
																												v415 = v409;
																												break 'b250;
																											}
																										}
																										if v415 {
																											(v369, v370, v371) = (v405, v390, v389);
																											continue 'l214;
																										} else {
																											v376 = v389;
																											break 'b197;
																										}
																									} else {
																										v376 = v389;
																										break 'b197;
																									}
																								} else {
																									v376 = v389;
																									break 'b197;
																								}
																							}
																						} else {
																							v376 = v367;
																							break 'b197;
																						}
																					} else {
																						v376 = v367;
																						break 'b197;
																					}
																				}
																				'b210: {
																					if v139 {
																						'b217: {
																							if v376 {
																								if ((v120 != 0u32)) {
																									v431 = (((a3.wrapping_add(((v339.wrapping_add(8u32).wrapping_add(v250).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																									v432 = (v431 as u32);
																									v435 = if any(&v132) { ((v432 == v112.wrapping_sub(1u32))) } else { v376 };
																									v438 = v435;
																									break 'b217;
																								} else {
																									v438 = v376;
																									break 'b217;
																								}
																							} else {
																								v438 = v376;
																								break 'b217;
																							}
																						}
																						v439 = if any(&v132) { v438 } else { v337 };
																						v421 = v439;
																						break 'b210;
																					} else {
																						v421 = v337;
																						break 'b210;
																					}
																				}
																				if v139 {
																					v442 = if any(&v132) { v336.wrapping_add(1u32) } else { v336 };
																					if v139 {
																						'b239: {
																							v445 = (v442 < v137);
																							if v445 {
																								v449 = if any(&v132) { ((!v421)) } else { v445 };
																								v452 = v449;
																								break 'b239;
																							} else {
																								v452 = v445;
																								break 'b239;
																							}
																						}
																						if v452 {
																							(v336, v337) = (v442, v421);
																							continue 'l177;
																						} else {
																							v346 = v421;
																							break 'b163;
																						}
																					} else {
																						v346 = v421;
																						break 'b163;
																					}
																				} else {
																					v346 = v421;
																					break 'b163;
																				}
																			}
																		} else {
																			v346 = v334;
																			break 'b163;
																		}
																	} else {
																		v346 = v334;
																		break 'b163;
																	}
																}
																if v139 {
																	if v346 {
																		(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																		break 'b78;
																	} else {
																		if v139 {
																			'b188: {
																				if ((v137 == 4u32)) {
																					break 'b188;
																				} else {
																					if ((v250 > 8u32)) {
																						break 'b188;
																					} else {
																						if v139 {
																							'b205: {
																								v471 = 64u32.wrapping_add(v137.wrapping_mul(16u32));
																								(((a3.wrapping_add(((v471 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																								(((a3.wrapping_add(((v471.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v250);
																								v479 = v471.wrapping_add(8u32);
																								(((a3.wrapping_add(((v479 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								(((a3.wrapping_add(((v471.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								if v139 {
																									if ((0u32.wrapping_add(v120) < v112)) {
																										(v489, v490) = (0u32, 0u32);
																										'l211: loop {
																											'b228: {
																												if ((((v157.wrapping_shr(v489 as u32) & 1u32)) == 0u32)) {
																													v502 = v490;
																													break 'b228;
																												} else {
																													if v139 {
																														v508 = a3.wrapping_add(((v479.wrapping_add(v490) as u64)));
																														(((v508 as u64)) as *mut u8).write_unaligned(((v489 as u8)));
																														v512 = if any(&v132) { v490.wrapping_add(1u32) } else { v490 };
																														v502 = v512;
																														break 'b228;
																													} else {
																														v502 = v490;
																														break 'b228;
																													}
																												}
																											}
																											if v139 {
																												v516 = if any(&v132) { v489.wrapping_add(1u32) } else { v489 };
																												if v139 {
																													if ((v516.wrapping_add(v120) < v112)) {
																														(v489, v490) = (v516, v502);
																														continue 'l211;
																													} else {
																														break 'b205;
																													}
																												} else {
																													break 'b205;
																												}
																											} else {
																												break 'b205;
																											}
																										}
																									} else {
																										break 'b205;
																									}
																								} else {
																									break 'b205;
																								}
																							}
																							if v139 {
																								'b231: {
																									if ((v120 != 0u32)) {
																										v531 = a3.wrapping_add(((v479.wrapping_add(v250).wrapping_sub(1u32) as u64)));
																										(((v531 as u64)) as *mut u8).write_unaligned(((v112.wrapping_sub(1u32) as u8)));
																										break 'b231;
																									} else {
																										break 'b231;
																									}
																								}
																								v538 = if any(&v132) { v137.wrapping_add(1u32) } else { v137 };
																								(v228, v229, v230, v231, v232) = (v133, v239, v240, v538, v138);
																								break 'b78;
																							} else {
																								(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																								break 'b78;
																							}
																						} else {
																							(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																							break 'b78;
																						}
																					}
																				}
																			}
																			v463 = if any(&v132) { false } else { v138 };
																			(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v463);
																			break 'b78;
																		} else {
																			(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																			break 'b78;
																		}
																	}
																} else {
																	(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																	break 'b78;
																}
															} else {
																(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																break 'b78;
															}
														} else {
															(v228, v229, v230, v231, v232) = (v133, v135, v136, v137, v138);
															break 'b78;
														}
													}
												} else {
													(v228, v229, v230, v231, v232) = (v133, v135, v136, v137, v138);
													break 'b78;
												}
											}
											v233 = bic_r(v132, v228);
											v234 = any(&v233);
											if v234 {
												(v132, v133, v134, v135, v136, v137, v138) = (v233, v228, v158, v229, v230, v231, v232);
												continue 'l50;
											} else {
												(v141, v142, v143) = (v158, v231, v232);
												break 'b51;
											}
										}
									} else {
										(v141, v142, v143) = (v122, v124, v125);
										break 'b51;
									}
								}
								if v33 {
									v543 = if any(&v6) { v123.wrapping_sub(1u32) } else { v123 };
									if v33 {
										if ((v543 >= 1u32)) {
											(v122, v123, v124, v125) = (v141, v543, v142, v143);
											continue 'l40;
										} else {
											(v127, v128) = (v142, v143);
											break 'b41;
										}
									} else {
										(v127, v128) = (v142, v143);
										break 'b41;
									}
								} else {
									(v127, v128) = (v142, v143);
									break 'b41;
								}
							}
						} else {
							(v127, v128) = (v62, true);
							break 'b41;
						}
					}
					if v33 {
						'b60: {
							if v33 {
								if ((v127 < 4u32)) {
									v553 = v127;
									'l66: loop {
										'b80: {
											if v33 {
												v564 = 0u32;
												'l79: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v553.wrapping_mul(16u32)).wrapping_add(v564) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v33 {
														v575 = if any(&v6) { v564.wrapping_add(4u32) } else { v564 };
														if v33 {
															if ((v575 < 16u32)) {
																v564 = v575;
																continue 'l79;
															} else {
																break 'b80;
															}
														} else {
															break 'b80;
														}
													} else {
														break 'b80;
													}
												}
											} else {
												break 'b80;
											}
										}
										if v33 {
											v584 = if any(&v6) { v553.wrapping_add(1u32) } else { v553 };
											if v33 {
												if ((v584 < 4u32)) {
													v553 = v584;
													continue 'l66;
												} else {
													break 'b60;
												}
											} else {
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
								} else {
									break 'b60;
								}
							} else {
								break 'b60;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v127);
						v50 = v128;
						break 'b11;
					} else {
						v50 = v16;
						break 'b11;
					}
				} else {
					v50 = v16;
					break 'b11;
				}
			}
		}
		return v50;
	}
}


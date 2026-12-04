//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf69f1f40da136e3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i98f10227acb6a1be(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfa35fc183848e05(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v187: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73728);
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 216);
				v107 = fla(cx.fp as u64 + 26880, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v94, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v94, 216);
				v112 = fla(cx.fp as u64 + 33792, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20180, 216);
				v117 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v118 = fla(cx.fp as u64 + 35840, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 38144, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 41472, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v94, 104);
				v165 = fla(cx.fp as u64 + 44800, 360);
				v166 = (l64(v112)[first(&v94)] as u64);
				v168 = eq64(v112, splat64(v166 as u64));
				v169 = bic_r(v94, v168);
				v170 = orr_r(v152, v169);
				v172 = splat(if ((v135 == v135)) { u32::MAX } else { 0 });
				v173 = bic_r(v94, v172);
				v174 = orr_r(v170, v173);
				v175 = (l64(v136)[first(&v94)] as u64);
				v177 = eq64(v136, splat64(v175 as u64));
				v178 = bic_r(v94, v177);
				v179 = orr_r(v174, v178);
				v180 = any(&v179);
				if v180 {
					i5b8355b32244959c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				} else {
					ia1804b4e80325550(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v149, v166, v135, v175);
					v187 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				}
			}
			ie2f81bb1675b708c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v165, splat64(v135 as u64), v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfcb657271afa902(cx: Cx) {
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
	iffac07f2dcae5fdb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_stc_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icff97454a5c344f5(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: bool;
	'b3: {
		v1 = k;
		v12 = ceq_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v15 = any(&v13);
		if v15 {
			sta_u64(add64(splat64(a0 as u64), a1), v13, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v14);
	if v22 {
		i00aaa0637410a674(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v14, a0, a1, a2, 64u32);
		return ;
	} else {
		return ;
	}
}

/// `po_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0034213450905ef(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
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
	let mut v27: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v91: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v0)] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = if90f2959d444c8de(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a1, a2);
			sta_u32(a4, v0, splat(1u32 as u32));
			(v34, v35, v36) = (v0, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, v27);
					v42 = and_r(v39, clt_r(v35, splat(16u32 as u32)));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						'b13: {
							v47 = fla(cx.fp as u64 + 10496, 8);
							v48 = (words1(v35)[first(&v43)] as u32);
							v49 = if34094f45fe0076b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v43, a0, a1, a2, v48, v47);
							v50 = ceq_r(v49, splat(4u32 as u32));
							v53 = orr_r(v50, ceq_r(v49, splat(5u32 as u32)));
							v54 = and_r(v43, v53);
							v55 = bic_r(v43, v53);
							v56 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v35.0[r], vdupq_n_u32(31))))));
							v58 = bsl_r(v54, orr_r(v36, v56), v36);
							v59 = any(&v55);
							if v59 {
								'b14: {
									v62 = ceq_r(v49, splat(1u32 as u32));
									v63 = v62;
									v64 = and_r(v55, v63);
									v65 = any(&v64);
									if v65 {
										v70 = ld64n((cx.fp as u64 + 10496) as u64);
										v71 = i0dcd28752a55bab7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v70, a3);
										v72 = bsl_r(v64, v71, v62);
										v75 = v72;
										break 'b14;
									} else {
										v75 = v62;
										break 'b14;
									}
								}
								v76 = v75;
								v77 = and_r(v55, v76);
								v78 = bic_r(v55, v76);
								v80 = bsl_r(v77, orr_r(v58, v56), v58);
								v81 = any(&v78);
								if v81 {
									v83 = and_r(v78, v63);
									v84 = any(&v83);
									if v84 {
										sta_u32(a4, v83, splat(0u32 as u32));
										v68 = v80;
										break 'b13;
									} else {
										v68 = v80;
										break 'b13;
									}
								} else {
									v68 = v80;
									break 'b13;
								}
							} else {
								v68 = v58;
								break 'b13;
							}
						}
						if v44 {
							v91 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v91, v68);
							continue 'l3;
						} else {
							v32 = v68;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i62dc51cbb46d9dd8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, a3, v20);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id018a65996959667(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id021a8de275e7fba(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v22: u32;
	v2 = k;
	v8 = a1.wrapping_add(24u32);
	v11 = (((a0.wrapping_add(((v8 as u64))) as u64)) as *const u32).read_unaligned();
	v13 = (((v11 as i32)) as u32);
	v15 = (v8 & ((18446744073709551608u64 as u32)));
	v17 = v15.wrapping_add(v13.wrapping_mul(8u32));
	v22 = (((a0.wrapping_add(((v17.wrapping_add(a2.wrapping_mul(776u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v22;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id049b8827b302248(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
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
				v15 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), a1, splat(v14 as u32));
				v17 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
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

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id085b63625d54964(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i36ed9c70faf63bec(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i36ed9c70faf63bec(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0b1cf68ddf9145d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

/// `sw_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0e6d2572c3ac151(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v9: R<1>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v139: R<1>;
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
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	v9 = k;
	v29 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v32 = fla(cx.fp as u64 + 7424, 104);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10752, 216);
	v35 = fla(cx.fp as u64 + 17664, 216);
	ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, a1);
	v37 = fla(cx.fp as u64 + 45568, 216);
	cpy(at((cx.fp as u64 + 17664), iota(0), 216), at((cx.fp as u64 + 45568), iota(0), 216), &v9, 216);
	cpy(at((cx.fp as u64 + 10752), iota(0), 216), at((cx.fp as u64 + 17664), iota(0), 216), &v9, 216);
	v40 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	v41 = fla(cx.fp as u64 + 10760, 216);
	v42 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	v44 = mul_r(add_r(v40, v42), a2);
	v45 = (!63u32);
	v47 = ((383u32 & v45)).wrapping_add(4194304u32);
	v50 = v29.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v51 = fla(cx.fp as u64 + 7432, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v47 as u32), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v56 = (v47.wrapping_add(8u32.wrapping_mul(v29)).wrapping_add(63u32) & v45);
	v57 = fla(cx.fp as u64 + 7436, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7436)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v63 = (v56.wrapping_add(8u32.wrapping_mul(v50.wrapping_add(1u32))).wrapping_add(63u32) & v45);
	v64 = fla(cx.fp as u64 + 7440, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v63 as u32), |j| (((cx.fp as u64 + 7440)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = (v63.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v29.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v45);
	v73 = fla(cx.fp as u64 + 7444, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v72 as u32), |j| (((cx.fp as u64 + 7444)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v78 = and_r(add_r(add_r(splat(v72 as u32), mul_r(splat(8u32 as u32), v44)), splat(63u32 as u32)), splat(v45 as u32));
	v79 = fla(cx.fp as u64 + 7448, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v78, |j| (((cx.fp as u64 + 7448)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = mul_r(splat(4u32 as u32), v44);
	v84 = and_r(add_r(add_r(v78, v81), splat(63u32 as u32)), splat(v45 as u32));
	v85 = fla(cx.fp as u64 + 7452, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v84, |j| (((cx.fp as u64 + 7452)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v89 = and_r(add_r(add_r(v84, v81), splat(63u32 as u32)), splat(v45 as u32));
	v90 = fla(cx.fp as u64 + 7488, 104);
	{ let i = words1(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7488)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v92 = fla(cx.fp as u64 + 7492, 104);
	v94 = (((v31.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v9, splat(v94 as u32), |j| (((cx.fp as u64 + 7492)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v96 = fla(cx.fp as u64 + 7496, 104);
	v98 = (((v31.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v9, splat(v98 as u32), |j| (((cx.fp as u64 + 7496)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v100 = fla(cx.fp as u64 + 7500, 104);
	v101 = fla(cx.fp as u64 + 10764, 216);
	v102 = ld_u32(((cx.fp as u64 + 10764)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v102, |j| (((cx.fp as u64 + 7500)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v104 = fla(cx.fp as u64 + 7504, 104);
	v105 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7504)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7508, 104);
	v108 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v108, |j| (((cx.fp as u64 + 7508)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v110 = fla(cx.fp as u64 + 7512, 104);
	v111 = add_r(a2, splat(128u32 as u32));
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v111, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7512)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v115 = fla(cx.fp as u64 + 7516, 104);
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7516)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v118 = fla(cx.fp as u64 + 7520, 104);
	v119 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v121 = ceq_r(v119, splat(2u32 as u32));
	v122 = bic_r(v9, v121);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v122, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7520)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v128 = fla(cx.fp as u64 + 7524, 104);
	v129 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v131 = ceq_r(v129, splat(0u32 as u32));
	v132 = bic_r(v9, v131);
	v133 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v134 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v132, add_r(v133, mul_r(splat(2u32 as u32), v134)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7524)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v139 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v141 = ceq_r(v139, splat(2u32 as u32));
	v142 = and_r(v9, v141);
	v143 = bic_r(v9, v141);
	v144 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v145 = mul_r(splat(2u32 as u32), v144);
	v146 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v147 = mul_r(v145, v146);
	v148 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v149 = mul_r(splat(4u32 as u32), v148);
	v150 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v153 = bsl_r(v143, add_r(v149, mul_r(splat(6u32 as u32), v150)), v147);
	v154 = fla(cx.fp as u64 + 7460, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v89, |j| (((cx.fp as u64 + 7460)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v156 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(384u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7512)) as *const u8, iota(0), 104);
	v162 = and_r(add_r(add_r(v89, mul_r(v157, v158)), splat(63u32 as u32)), splat(v45 as u32));
	v163 = fla(cx.fp as u64 + 7464, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v162, |j| (((cx.fp as u64 + 7464)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v165 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v166 = mul_r(splat(768u32 as u32), v165);
	v167 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v171 = and_r(add_r(add_r(v162, mul_r(v166, v167)), splat(63u32 as u32)), splat(v45 as u32));
	v172 = fla(cx.fp as u64 + 7468, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v171, |j| (((cx.fp as u64 + 7468)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v174 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v175 = mul_r(splat(128u32 as u32), v174);
	v176 = ld_u32(((cx.fp as u64 + 7516)) as *const u8, iota(0), 104);
	v180 = and_r(add_r(add_r(v171, mul_r(v175, v176)), splat(63u32 as u32)), splat(v45 as u32));
	v181 = fla(cx.fp as u64 + 7472, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v180, |j| (((cx.fp as u64 + 7472)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v183 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v187 = and_r(add_r(add_r(v180, mul_r(splat(256u32 as u32), v183)), splat(63u32 as u32)), splat(v45 as u32));
	v188 = fla(cx.fp as u64 + 7476, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v187, |j| (((cx.fp as u64 + 7476)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v190 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v191 = mul_r(splat(4u32 as u32), v190);
	v196 = and_r(add_r(add_r(v187, mul_r(v191, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v45 as u32));
	v197 = fla(cx.fp as u64 + 7480, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v196, |j| (((cx.fp as u64 + 7480)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v199 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v204 = and_r(add_r(add_r(v196, mul_r(mul_r(splat(8u32 as u32), v199), a2)), splat(63u32 as u32)), splat(v45 as u32));
	v205 = fla(cx.fp as u64 + 7484, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v204, |j| (((cx.fp as u64 + 7484)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v207 = add_r(v204, splat(64u32 as u32));
	v211 = and_r(add_r(add_r(v207, mul_r(splat(32u32 as u32), v153)), splat(63u32 as u32)), splat(v45 as u32));
	v212 = fla(cx.fp as u64 + 7456, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v211, |j| (((cx.fp as u64 + 7456)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v214 = fla(cx.fp as u64 + 26112, 104);
	cpy(at((cx.fp as u64 + 26112), iota(0), 104), at((cx.fp as u64 + 7424), iota(0), 104), &v9, 104);
	return ;
}

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0e8f46ccdd11807(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: i64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<2>;
	let mut v68: u64;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v87: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v149: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v195: R<2>;
	let mut v199: u64;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u64;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v216: R<2>;
	let mut v220: u64;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v243: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v246: R<1>;
	v4 = k;
	v32 = (l64(a0)[first(&v4)] as u64);
	v34 = eq64(a0, splat64(v32 as u64));
	v35 = bic_r(v4, v34);
	v36 = (l64(a1)[first(&v4)] as u64);
	v38 = eq64(a1, splat64(v36 as u64));
	v39 = bic_r(v4, v38);
	v40 = orr_r(v35, v39);
	v41 = any(&v40);
	if v41 {
		v44 = lda_u64(add64(a0, splat64(248u64 as u64)), v4);
		v45 = fla(cx.fp as u64 + 13056, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 13064, 88);
		v48 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v4, splat64(v48 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v50 = fla(cx.fp as u64 + 13072, 88);
		v51 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v4, v51, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v53 = add64(v45, splat64(40u64 as u64));
		v54 = (cx.fp as u64 + 21504);
		(((v54 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v57 = (cx.fp as u64 + 21512);
		(((v57 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v59 = (cx.fp as u64 + 22016);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v59 as u64) as *mut u8, 16); }
		v61 = (cx.fp as u64 + 15872);
		{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(40u64), iota(0), 88), [(v61 as u64); 16], &v4, 16);
		v64 = add64(v45, splat64(56u64 as u64));
		(((v54 as u64)) as *mut u64).write_unaligned(0u64);
		(((v57 as u64)) as *mut i64).write_unaligned(v48);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v59 as u64) as *mut u8, 16); }
		v68 = (cx.fp as u64 + 16384);
		{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v68 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), [(v68 as u64); 16], &v4, 16);
		v71 = fla(cx.fp as u64 + 13128, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v73 = fla(cx.fp as u64 + 13136, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 13140, 88);
		v76 = add64(a1, splat64(20u64 as u64));
		v77 = lda_u32(v76, v4);
		{ let i = words1(iota(0)); stj_u32(v4, v77, |j| (((cx.fp as u64 + 13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		(v82, v83, v84) = (v4, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v85 = any(&v82);
				if v85 {
					v95 = mul_r(v83, splat(128u32 as u32));
					v96 = lda_u32(v76, v82);
					v98 = clt_r(v95, v96);
					v99 = and_r(v82, v98);
					v100 = any(&v99);
					if v100 {
						'b13: {
							v104 = lda_u32(add64(a1, splat64(24u64 as u64)), v99);
							v106 = lda_u32(add64(a1, splat64(28u64 as u64)), v99);
							v108 = add_r(v104, mul_r(v83, v106));
							v109 = lda_u32(v76, v99);
							v110 = sub_r(v109, v95);
							v112 = clt_r(splat(128u32 as u32), v110);
							v113 = bic_r(v99, v112);
							v114 = bsl_r(v113, v110, splat(128u32 as u32));
							v117 = lda_u64(add64(v44, cat_w(v108, R([vdupq_n_u32(0); 1]))), v99);
							v121 = lda_u64(add64(v44, cat_w(add_r(v108, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							v122 = fla(cx.fp as u64 + 18432, 16);
							v126 = lda_u64(add64(v44, cat_w(add_r(v108, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							{ let i = words1(iota(0)); stj_u64(v99, v126, |j| (((cx.fp as u64 + 18432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v128 = fla(cx.fp as u64 + 18440, 16);
							v132 = lda_u64(add64(v44, cat_w(add_r(v108, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							{ let i = words1(iota(0)); stj_u64(v99, v132, |j| (((cx.fp as u64 + 18440)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v134 = fla(cx.fp as u64 + 18944, 16);
							v138 = lda_u64(add64(v44, cat_w(add_r(v108, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							{ let i = words1(iota(0)); stj_u64(v99, v138, |j| (((cx.fp as u64 + 18944)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v140 = fla(cx.fp as u64 + 18952, 16);
							v144 = lda_u64(add64(v44, cat_w(add_r(v108, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							{ let i = words1(iota(0)); stj_u64(v99, v144, |j| (((cx.fp as u64 + 18952)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v149 = lda_u32(add64(v44, cat_w(add_r(v108, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							v152 = add64(v44, cat_w(add_r(v108, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
							v153 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
							sta_u64(v152, v99, v153);
							v157 = add64(v44, cat_w(add_r(v108, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
							v158 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
							sta_u32(v157, v99, v158);
							v160 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
							v162 = lt64s(v117, v160);
							v163 = bic_r(v99, v162);
							v164 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
							{ let i = words1(iota(0)); stj_u64(v99, bsl_w(v163, v164, v117), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v167 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
							v169 = lt64s(v167, v121);
							v170 = bic_r(v99, v169);
							v171 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
							{ let i = words1(iota(0)); stj_u64(v99, bsl_w(v170, v171, v121), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v174 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
							v176 = lt64s(v174, v117);
							v177 = bic_r(v99, v176);
							v178 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
							{ let i = words1(iota(0)); stj_u64(v99, bsl_w(v177, v178, v117), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v181 = fla(cx.fp as u64 + 19712, 16);
							v182 = (l64(v53)[first(&v99)] as u64);
							v184 = eq64(v53, splat64(v182 as u64));
							v185 = bic_r(v99, v184);
							v186 = (l64(v122)[first(&v99)] as u64);
							v188 = eq64(v122, splat64(v186 as u64));
							v189 = bic_r(v99, v188);
							v190 = orr_r(v185, v189);
							v191 = any(&v190);
							if v191 {
								ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v99, v53, v122);
								v195 = fla(cx.fp as u64 + 23040, 16);
								cpy(at((cx.fp as u64 + 19712), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v99, 16);
								break 'b13;
							} else {
								i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v99, v182, v186);
								v199 = (cx.fp as u64 + 23040);
								cpy(at((cx.fp as u64 + 19712), iota(0), 16), [(v199 as u64); 16], &v99, 16);
								break 'b13;
							}
						}
						'b19: {
							cpy(at((cx.fp as u64 + 13056).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19712), iota(0), 16), &v99, 16);
							v203 = fla(cx.fp as u64 + 20224, 16);
							v204 = (l64(v64)[first(&v99)] as u64);
							v206 = eq64(v64, splat64(v204 as u64));
							v207 = bic_r(v99, v206);
							v208 = (l64(v134)[first(&v99)] as u64);
							v210 = eq64(v134, splat64(v208 as u64));
							v211 = bic_r(v99, v210);
							v212 = orr_r(v207, v211);
							v213 = any(&v212);
							if v213 {
								i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v99, v64, v134);
								v216 = fla(cx.fp as u64 + 23040, 16);
								cpy(at((cx.fp as u64 + 20224), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v99, 16);
								break 'b19;
							} else {
								iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v99, v204, v208);
								v220 = (cx.fp as u64 + 23040);
								cpy(at((cx.fp as u64 + 20224), iota(0), 16), [(v220 as u64); 16], &v99, 16);
								break 'b19;
							}
						}
						cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 20224), iota(0), 16), &v99, 16);
						v224 = and_r(v149, splat(65535u32 as u32));
						v225 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u32(v99, add_r(v225, v224), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v228 = cat_w(v114, R([vdupq_n_u32(0); 1]));
						v229 = v121;
						v231 = sub64(v229, v117);
						v232 = { let w0 = l64(v231); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
						v236 = mul64(v228, cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v232))), R([vdupq_n_u32(0); 1])));
						v237 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u64(v99, add64(v237, v236), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v243 = bsl_r(v99, orr_r(v84, cne_r(R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v84);
						if v100 {
							v246 = bsl_r(v99, add_r(v83, splat(1u32 as u32)), v83);
							(v82, v83, v84) = (v99, v246, v243);
							continue 'l3;
						} else {
							v87 = v243;
							break 'b8;
						}
					} else {
						v87 = v84;
						break 'b8;
					}
				} else {
					v87 = v84;
					break 'b8;
				}
			}
			'b14: {
				v88 = fla(cx.fp as u64 + 13080, 88);
				v89 = lda_u32(v76, v4);
				v91 = ceq_r(v89, splat(0u32 as u32));
				v92 = bic_r(v4, v91);
				v93 = any(&v92);
				if v93 {
					v249 = ie4f0c0dfa218bff9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v92, a0, a1, splat(0u32 as u32));
					v250 = bsl_w(v92, v249, splat64((0i64 as i64) as u64));
					v253 = v250;
					break 'b14;
				} else {
					v253 = splat64((0i64 as i64) as u64);
					break 'b14;
				}
			}
			'b20: {
				{ let i = words1(iota(0)); stj_u64(v4, v253, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
				v255 = fla(cx.fp as u64 + 13088, 88);
				v256 = lda_u32(v76, v4);
				v258 = ceq_r(v256, splat(0u32 as u32));
				v259 = bic_r(v4, v258);
				v260 = any(&v259);
				if v260 {
					v262 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
					v263 = lda_u32(v76, v259);
					v265 = ie4f0c0dfa218bff9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v259, a0, a1, sub_r(v263, splat(1u32 as u32)));
					v266 = lda_u32(v76, v259);
					v267 = i0e4750cc3f51e36b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v259, v262, v265, v266);
					v268 = bsl_w(v259, v267, splat64((0i64 as i64) as u64));
					v271 = v268;
					break 'b20;
				} else {
					v271 = splat64((0i64 as i64) as u64);
					break 'b20;
				}
			}
			{ let i = words1(iota(0)); stj_u64(v4, v271, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v274 = add64(v44, cat_w(a2, R([vdupq_n_u32(0); 1])));
			v275 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
			sta_u64(v274, v4, v275);
			v279 = add64(v44, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v280 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
			sta_u64(v279, v4, v280);
			v284 = add64(v44, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			v285 = fla(cx.fp as u64 + 13096, 88);
			v286 = ld_u64(((cx.fp as u64 + 13096)) as *const u8, iota(0), 88);
			sta_u64(v284, v4, v286);
			v290 = add64(v44, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
			v291 = fla(cx.fp as u64 + 13104, 88);
			v292 = ld_u64(((cx.fp as u64 + 13104)) as *const u8, iota(0), 88);
			sta_u64(v290, v4, v292);
			v296 = add64(v44, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			v297 = fla(cx.fp as u64 + 13112, 88);
			v298 = ld_u64(((cx.fp as u64 + 13112)) as *const u8, iota(0), 88);
			sta_u64(v296, v4, v298);
			v302 = add64(v44, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			v303 = fla(cx.fp as u64 + 13120, 88);
			v304 = ld_u64(((cx.fp as u64 + 13120)) as *const u8, iota(0), 88);
			sta_u64(v302, v4, v304);
			v308 = add64(v44, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
			v309 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
			sta_u64(v308, v4, v309);
			v313 = add64(v44, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
			v314 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
			sta_u32(v313, v4, v314);
			v318 = add64(v44, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
			v319 = ld_u32(((cx.fp as u64 + 13140)) as *const u8, iota(0), 88);
			sta_u32(v318, v4, v319);
			v323 = add64(v44, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1])));
			v324 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
			sta_u64(v323, v4, v324);
			v328 = add64(v44, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1])));
			v329 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
			sta_u64(v328, v4, v329);
			v333 = add64(v44, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1])));
			v334 = ld_u64(((cx.fp as u64 + 13088)) as *const u8, iota(0), 88);
			sta_u64(v333, v4, v334);
			v338 = add64(v44, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
			v339 = v87;
			v340 = bic_r(v4, v339);
			sta_u32(v338, v4, bsl_r(v340, splat(0u32 as u32), splat(1u32 as u32)));
			return ;
		}
	} else {
		i2a395dbab0593862(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v32, v36, a2);
		return ;
	}
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id110db109e6ec603(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: u64;
	let mut v168: u64;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: u64;
	let mut v183: R<2>;
	let mut v185: R<1>;
	v9 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 55808);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v9, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v9, v97);
		v99 = bic_r(v9, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 216);
				v112 = fla(cx.fp as u64 + 26880, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v99, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v99, 216);
				v117 = fla(cx.fp as u64 + 33792, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20180, 216);
				v122 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v123 = fla(cx.fp as u64 + 35840, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38912, 64);
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v143 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(8u64 as u64)), v99);
				v148 = ceq_r(cne_r(v145, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v149 = and_r(v99, v148);
				v150 = any(&v149);
				if v150 {
					i2f41f88afe8cffbf(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v149, v111, v140);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				i150ea93b170626e6(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v111, v117, v140, 0u64);
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v157 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v159 = lda_u32(add64(v157, splat64(8u64 as u64)), v99);
				v162 = ceq_r(cne_r(v159, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v163 = and_r(v99, v162);
				v164 = any(&v163);
				if v164 {
					v166 = v77.wrapping_add(372u64);
					v168 = (((v140.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v166 as u64)) as *mut u32).write_unaligned(((v168 as u32)));
					break 'b19;
				} else {
					break 'b19;
				}
			}
			cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
			v174 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
			v176 = lda_u32(add64(v174, splat64(8u64 as u64)), v99);
			v178 = cne_r(v176, splat(0u32 as u32));
			v179 = and_r(v99, v178);
			v180 = any(&v179);
			if v180 {
				v182 = v77.wrapping_add(360u64);
				v183 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v185 = lda_u32(add64(v183, splat64(8u64 as u64)), v179);
				(((v182 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v185))[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `state_count`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id11d1b199e9d5c79(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v17: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	(v11, v12, v13, v14) = (v1, a1, splat(if v9 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v15 = any(&v11);
			if v15 {
				v21 = cne_r(v12, splat(4294967295u32 as u32));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b11: {
						v26 = fla(cx.fp as u64 + 6912, 80);
						v27 = fla(cx.fp as u64 + 9472, 80);
						ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, a0, v12);
						v29 = fla(cx.fp as u64 + 22016, 80);
						cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v22, 80);
						cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v22, 80);
						v32 = fla(cx.fp as u64 + 6976, 80);
						v33 = cne_r(ld_u8(((cx.fp as u64 + 6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v35 = ceq_r(v33, R([vdupq_n_u32(0); 1]));
						v36 = and_r(v22, v35);
						v37 = any(&v36);
						if v37 {
							'b12: {
								v40 = fla(cx.fp as u64 + 12032, 4);
								v41 = fla(cx.fp as u64 + 12288, 4);
								v42 = iafb5e3da2e2fb64a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v26, a2, v40, v41);
								v43 = v42;
								v44 = and_r(v36, v43);
								v45 = any(&v44);
								if v45 {
									v55 = ld_u64(((cx.fp as u64 + 6912)) as *const u8, iota(0), 80);
									v56 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12032)) as *const u32).add(16 * r))));
									v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12288)) as *const u32).add(16 * r))));
									v58 = ie49178261564aac4(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, v55, v56, v57, a3, splat64(a4 as u64));
									v59 = bsl_r(v44, v58, v42);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v42;
									break 'b12;
								}
							}
							v63 = bsl_r(v36, v62, v13);
							v64 = orr_r(v14, v36);
							(v48, v49) = (v64, v63);
							break 'b11;
						} else {
							(v48, v49) = (v14, v13);
							break 'b11;
						}
					}
					v50 = bic_r(v22, v48);
					v51 = fla(cx.fp as u64 + 6964, 80);
					v52 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
					v53 = bsl_r(v50, v52, v12);
					(v11, v12, v13, v14) = (v50, v53, v49, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = bic_r(v1, v14);
		return bsl_r(v17, splat(if false { u32::MAX } else { 0 }), v13);
	}
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id12d11efcd9ef6d8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i8f30984ca76c08c7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id159069fb927d55b(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: u8;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v23: u32;
	let mut v30: u8;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: u8;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v26: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, v10, v5);
	'l1: loop {
		'b4: {
			v16 = a0.wrapping_add(51536u64);
			v23 = (((base_on(&v12, (v16.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v13).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v23 > 0u32)) {
				v30 = if any(&v12) { ((v13 as u8)) } else { v14 };
				v31 = orr_r(v15, v12);
				(v34, v35) = (v31, v30);
				break 'b4;
			} else {
				(v34, v35) = (v15, v14);
				break 'b4;
			}
		}
		'b9: {
			v36 = bic_r(v12, v34);
			v37 = any(&v36);
			if v37 {
				v40 = if any(&v36) { v13.wrapping_sub(1u32) } else { v13 };
				if v37 {
					if ((v40 > 0u32)) {
						(v12, v13, v14, v15) = (v36, v40, v35, v34);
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
		v26 = bic_r(v1, v34);
		return (if any(&v26) { 0u8 } else { v35 });
	}
}

/// `cache_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id199b45ac830ff2e(cx: Cx, k: R<1>, a0: u64, a1: u32) {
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
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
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
			v35 = (cx.fp as u64 + 1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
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
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i9a88bce65e9e1bb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1ab9742dbaa0131(cx: Cx) {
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
	ic4aebf71c84fe24f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `one_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1d10567b688daf7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v14: bool;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v83: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v78: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v118: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v111: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v153: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v209: bool;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v211: R<1>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add64(a0, splat64(184u64 as u64));
			v30 = lda_u64(v29, v3);
			v32 = lda_u32(add64(v30, splat64(0u64 as u64)), v3);
			v33 = sub_r(v32, splat(1u32 as u32));
			v34 = lda_u64(a1, v3);
			v35 = add64(a1, splat64(36u64 as u64));
			v36 = lda_u32(v35, v3);
			v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
			v42 = add_r(a2, splat(1u32 as u32));
			v43 = lda_u64(v29, v3);
			v44 = i2015d8fddc062cf6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v3, v43, v33);
			(v50, v51) = (v3, a2);
			'l3: loop {
				'b9: {
					v52 = any(&v50);
					if v52 {
						'b10: {
							v54 = cgt_r(v51, splat(0u32 as u32));
							v55 = v54;
							v56 = and_r(v50, v55);
							v57 = any(&v56);
							if v57 {
								v60 = lda_u64(a1, v56);
								v61 = lda_u32(v35, v56);
								v67 = lda_u32(add64(v60, cat_w(add_r(v61, mul_r(splat(4u32 as u32), sub_r(v51, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
								v68 = i9734ebffe5d37c9f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v56, a0, v44, v33, v67, v41);
								v69 = bsl_r(v56, v68, v54);
								v72 = v69;
								break 'b10;
							} else {
								v72 = v54;
								break 'b10;
							}
						}
						v73 = v72;
						v74 = and_r(v50, v73);
						v75 = any(&v74);
						if v75 {
							v78 = bsl_r(v74, sub_r(v51, splat(1u32 as u32)), v51);
							(v50, v51) = (v74, v78);
							continue 'l3;
						} else {
							(v81, v82) = (v3, v42);
							break 'b9;
						}
					} else {
						(v81, v82) = (v3, v42);
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v83 = any(&v81);
						if v83 {
							'b18: {
								v85 = lda_u64(a1, v81);
								v87 = lda_u32(add64(v85, splat64(0u64 as u64)), v81);
								v88 = clt_r(v82, v87);
								v89 = v88;
								v90 = and_r(v81, v89);
								v91 = any(&v90);
								if v91 {
									v94 = lda_u64(a1, v90);
									v95 = lda_u32(v35, v90);
									v100 = lda_u32(add64(v94, cat_w(add_r(v95, mul_r(splat(4u32 as u32), v82)), R([vdupq_n_u32(0); 1]))), v90);
									v101 = i9734ebffe5d37c9f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v90, a0, v44, v33, v100, v41);
									v102 = bsl_r(v90, v101, v88);
									v105 = v102;
									break 'b18;
								} else {
									v105 = v88;
									break 'b18;
								}
							}
							v106 = v105;
							v107 = and_r(v81, v106);
							v108 = any(&v107);
							if v108 {
								v111 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
								(v81, v82) = (v107, v111);
								continue 'l9;
							} else {
								(v114, v115, v116, v117) = (v3, v51, splat(if v14 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v114, v115, v116, v117) = (v3, v51, splat(if v14 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v118 = any(&v114);
							if v118 {
								v126 = clt_r(v115, v82);
								v127 = and_r(v114, v126);
								v128 = any(&v127);
								if v128 {
									v131 = cne_r(v115, a2);
									v132 = v131;
									v133 = and_r(v127, v132);
									v134 = lda_u64(a1, v133);
									v136 = lda_u32(add64(a1, splat64(40u64 as u64)), v133);
									v141 = lda_u32(add64(v134, cat_w(add_r(v136, mul_r(splat(4u32 as u32), v115)), R([vdupq_n_u32(0); 1]))), v133);
									v144 = and_r(v131, ceq_r(v141, splat(1u32 as u32)));
									v145 = and_r(v127, v144);
									v146 = bsl_r(v145, splat(if false { u32::MAX } else { 0 }), v116);
									v147 = orr_r(v117, v145);
									v148 = bic_r(v127, v147);
									v149 = any(&v148);
									if v149 {
										v153 = bsl_r(v148, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116, v117) = (v148, v153, v146, v147);
										continue 'l17;
									} else {
										(v120, v121) = (v147, v146);
										break 'b25;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b25;
								}
							} else {
								(v120, v121) = (v117, v116);
								break 'b25;
							}
						}
						v122 = bic_r(v3, v120);
						v123 = any(&v122);
						if v123 {
							'b32: {
								v156 = fla(cx.fp as u64 + 10496, 368);
								v157 = add64(a0, splat64(208u64 as u64));
								v158 = lda_u32(v157, v122);
								v160 = lda_u64(add64(a0, splat64(176u64 as u64)), v122);
								v161 = fla(cx.fp as u64 + 22272, 368);
								v162 = (l64(a0)[first(&v122)] as u64);
								v164 = eq64(a0, splat64(v162 as u64));
								v165 = bic_r(v122, v164);
								v166 = (l64(v160)[first(&v122)] as u64);
								v168 = eq64(v160, splat64(v166 as u64));
								v169 = bic_r(v122, v168);
								v170 = orr_r(v165, v169);
								v171 = any(&v170);
								if v171 {
									i158a9c1abb55354c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, a0, v158, v160, v41, v44, v33);
									v175 = fla(cx.fp as u64 + 66560, 368);
									cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v122, 368);
									break 'b32;
								} else {
									i2cf3cb6f1fddceb9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, v162, v158, v166, v41, v44, v33);
									v179 = fla(cx.fp as u64 + 66560, 368);
									cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v122, 368);
									break 'b32;
								}
							}
							cpy(at((cx.fp as u64 + 10496), iota(0), 368), at((cx.fp as u64 + 22272), iota(0), 368), &v122, 368);
							v183 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, v156);
							(v185, v186, v187, v188) = (v122, v183, v120, v121);
							'l33: loop {
								'b38: {
									v189 = any(&v185);
									if v189 {
										v197 = cne_r(v186, splat(4294967295u32 as u32));
										v198 = and_r(v185, v197);
										v199 = any(&v198);
										if v199 {
											v202 = lda_u32(v157, v198);
											v203 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v198, a0, v202, v186, v33);
											(v206, v207, v208) = (v198, v51, splat(if false { u32::MAX } else { 0 }));
											'l39: loop {
												'b44: {
													v209 = any(&v206);
													if v209 {
														v221 = clt_r(v207, v82);
														v224 = and_r(v221, ceq_r(v208, R([vdupq_n_u32(0); 1])));
														v225 = and_r(v206, v224);
														v226 = any(&v225);
														if v226 {
															'b49: {
																v229 = lda_u64(a1, v225);
																v231 = lda_u32(add64(a1, splat64(40u64 as u64)), v225);
																v232 = mul_r(splat(4u32 as u32), v207);
																v236 = lda_u32(add64(v229, cat_w(add_r(v231, v232), R([vdupq_n_u32(0); 1]))), v225);
																v237 = cne_r(v236, splat(1u32 as u32));
																v238 = v237;
																v239 = and_r(v225, v238);
																v240 = any(&v239);
																if v240 {
																	v243 = lda_u64(a1, v239);
																	v244 = lda_u32(v35, v239);
																	v248 = lda_u32(add64(v243, cat_w(add_r(v244, v232), R([vdupq_n_u32(0); 1]))), v239);
																	v249 = i2c886ef15265ed74(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v239, a0, v248, v33);
																	v251 = bsl_r(v239, eq64(v249, v203), v237);
																	v254 = v251;
																	break 'b49;
																} else {
																	v254 = v237;
																	break 'b49;
																}
															}
															v255 = bsl_r(v225, v254, v208);
															v256 = bic_r(v225, v187);
															v257 = any(&v256);
															if v257 {
																v260 = bsl_r(v256, add_r(v207, splat(1u32 as u32)), v207);
																(v206, v207, v208) = (v256, v260, v255);
																continue 'l39;
															} else {
																v211 = v255;
																break 'b44;
															}
														} else {
															v211 = v208;
															break 'b44;
														}
													} else {
														v211 = v208;
														break 'b44;
													}
												}
												v212 = bic_r(v198, v187);
												v214 = ceq_r(v211, R([vdupq_n_u32(0); 1]));
												v215 = and_r(v212, v214);
												v216 = bsl_r(v215, splat(if false { u32::MAX } else { 0 }), v188);
												v217 = orr_r(v187, v215);
												v218 = bic_r(v198, v217);
												v219 = any(&v218);
												if v219 {
													v263 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v218, v156);
													v264 = bsl_r(v218, v263, v186);
													(v185, v186, v187, v188) = (v218, v264, v217, v216);
													continue 'l33;
												} else {
													(v191, v192) = (v217, v216);
													break 'b38;
												}
											}
										} else {
											(v191, v192) = (v187, v188);
											break 'b38;
										}
									} else {
										(v191, v192) = (v187, v188);
										break 'b38;
									}
								}
								v193 = bic_r(v122, v191);
								v194 = bsl_r(v193, splat(if true { u32::MAX } else { 0 }), v192);
								v48 = v194;
								break 'b4;
							}
						} else {
							v48 = v121;
							break 'b4;
						}
					}
				}
			}
		} else {
			v46 = i7079361f905e8fa4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v48 = v46;
			break 'b4;
		}
	}
	return v48;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1fcd42635dfde85(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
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
	v20 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id23370e646be1383(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v65: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v86: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v122: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v140: R<2>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v154: bool;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v183: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v156: R<2>;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v179: R<1>;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = (l64(a0)[first(&v8)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
			v30 = add64(v29, splat64(432u64 as u64));
			v32 = lda_u32(add64(v30, splat64(24u64 as u64)), v8);
			(v38, v39, v40, v41) = (v8, splat(0u32 as u32), v11, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(v39, v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v56 = add_r(splat(64u32 as u32), mul_r(v39, splat(16u32 as u32)));
							v60 = lda_u32(add64(v30, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v51);
							v65 = lda_u64(add64(v29, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v39)), R([vdupq_n_u32(0); 1]))), v51);
							v68 = lda_u32(add64(v30, cat_w(v56, R([vdupq_n_u32(0); 1]))), v51);
							v70 = cne_r(and_r(v68, splat(16u32 as u32)), splat(0u32 as u32));
							v71 = v70;
							v72 = and_r(v51, v71);
							v73 = add64(a0, splat64(304u64 as u64));
							v74 = lda_u32(v73, v72);
							v76 = and_r(v70, ceq_r(v60, v74));
							v78 = and_r(v76, ne64(v65, splat64(0u64 as u64)));
							(v81, v82, v83) = (v51, splat(0u32 as u32), v78);
							'l10: loop {
								'b15: {
									v84 = any(&v81);
									if v84 {
										v97 = and_r(clt_r(v82, v60), v83);
										v98 = and_r(v81, v97);
										v99 = any(&v98);
										if v99 {
											v106 = lda_u8(add64(v30, cat_w(add_r(add_r(v56, splat(8u32 as u32)), v82), R([vdupq_n_u32(0); 1]))), v98);
											v107 = v106;
											v109 = lda_u64(add64(a0, splat64(280u64 as u64)), v98);
											v116 = bsl_r(v98, ceq_r(v107, and_r((lo::<1, 2>(shrv64(v109, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v82), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v83);
											v117 = bic_r(v98, v40);
											v118 = any(&v117);
											if v118 {
												v122 = bsl_r(v117, add_r(v82, splat(1u32 as u32)), v82);
												(v81, v82, v83) = (v117, v122, v116);
												continue 'l10;
											} else {
												v86 = v116;
												break 'b15;
											}
										} else {
											v86 = v83;
											break 'b15;
										}
									} else {
										v86 = v83;
										break 'b15;
									}
								}
								'b22: {
									v87 = bic_r(v51, v40);
									v89 = ceq_r(v86, R([vdupq_n_u32(0); 1]));
									v90 = and_r(v87, v89);
									v91 = bic_r(v87, v90);
									v92 = bic_r(v91, v40);
									v93 = any(&v92);
									if v93 {
										'b24: {
											v125 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v92, a0, 0u32);
											v126 = lda_u32(v73, v92);
											v128 = cgt_r(v126, splat(1u32 as u32));
											v129 = and_r(v92, v128);
											v130 = any(&v129);
											if v130 {
												(v151, v152, v153) = (v129, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v154 = any(&v151);
														if v154 {
															v162 = lda_u32(v73, v151);
															v164 = clt_r(v152, v162);
															v165 = and_r(v151, v164);
															v166 = any(&v165);
															if v166 {
																v169 = (words1(v152)[first(&v165)] as u32);
																v170 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v165, a0, v169);
																v172 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v165, 0u64, 0u32, v153, v170);
																v173 = bsl_w(v165, v172, v153);
																v174 = bic_r(v165, v40);
																v175 = any(&v174);
																if v175 {
																	v179 = bsl_r(v174, add_r(v152, splat(1u32 as u32)), v152);
																	(v151, v152, v153) = (v174, v179, v173);
																	continue 'l23;
																} else {
																	v156 = v173;
																	break 'b31;
																}
															} else {
																v156 = v153;
																break 'b31;
															}
														} else {
															v156 = v153;
															break 'b31;
														}
													}
													v157 = bic_r(v129, v40);
													v158 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v157, 0u64, 0u32, v156, 24301u64);
													v160 = bsl_w(v157, v158, v125);
													v140 = v160;
													break 'b24;
												}
											} else {
												v140 = v125;
												break 'b24;
											}
										}
										v141 = lo::<1, 2>(v65);
										v143 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v92, 0u64, 0u32, v140);
										v144 = i12f64c1c35bb2240(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v92, v29, v141, v143);
										v146 = ceq_r(v144, splat(0u32 as u32));
										v147 = and_r(v92, v146);
										v148 = bsl_r(v147, splat(if false { u32::MAX } else { 0 }), v41);
										v149 = orr_r(v40, v147);
										(v133, v134) = (v149, v148);
										break 'b22;
									} else {
										(v133, v134) = (v40, v41);
										break 'b22;
									}
								}
								v135 = bic_r(v51, v133);
								v136 = any(&v135);
								if v136 {
									v183 = bsl_r(v135, add_r(v39, splat(1u32 as u32)), v39);
									(v38, v39, v40, v41) = (v135, v183, v133, v134);
									continue 'l3;
								} else {
									(v44, v45) = (v133, v134);
									break 'b9;
								}
							}
						} else {
							(v44, v45) = (v40, v41);
							break 'b9;
						}
					} else {
						(v44, v45) = (v40, v41);
						break 'b9;
					}
				}
				v46 = bic_r(v8, v44);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = iec8156cf207d8c58(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v23, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2342aeb9d4d3545(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	'b5: {
		v4 = k;
		v12 = (l64(a0)[first(&v4)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = (l64(a1)[first(&v4)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v4)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = ceq_r(a3, splat(0u32 as u32));
			v30 = and_r(v4, v29);
			v31 = (4294967295u32 as u64);
			v32 = bic_r(v4, v30);
			v33 = any(&v32);
			if v33 {
				v39 = sub_r(a3, splat(1u32 as u32));
				v40 = i92bee7c33b05e47d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v32, a0, a1, a2, 0u32, v39);
				v43 = eq64(and_r(v40, splat64(1u64 as u64)), splat64(0u64 as u64));
				v44 = and_r(v32, v43);
				v46 = bsl_w(v44, cat_w(v39, R([vdupq_n_u32(0); 1])), splat64(v31 as u64));
				v47 = orr_r(v30, v44);
				v48 = bic_r(v32, v47);
				v49 = any(&v48);
				if v49 {
					v53 = lo::<1, 2>(shr64(v40, (2u64 as u32) % 64));
					v56 = cge_r(sub_r(v53, splat(1u32 as u32)), a3);
					v57 = and_r(v48, v56);
					v58 = bsl_w(v57, splat64(v31 as u64), v46);
					v59 = orr_r(v47, v57);
					v60 = bic_r(v48, v59);
					v61 = any(&v60);
					if v61 {
						v64 = sub_r(a3, v53);
						v67 = ne64(and_r(v40, splat64(2u64 as u64)), splat64(0u64 as u64));
						v68 = and_r(v60, v67);
						v69 = cat_w(v64, R([vdupq_n_u32(0); 1]));
						v70 = bsl_w(v68, v69, v58);
						v71 = orr_r(v59, v68);
						v72 = bic_r(v60, v71);
						v74 = ceq_r(v64, splat(0u32 as u32));
						v75 = and_r(v72, v74);
						v76 = bsl_w(v75, splat64(v31 as u64), v70);
						v77 = orr_r(v71, v75);
						v78 = bic_r(v72, v77);
						v81 = bsl_w(v78, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v69), v76);
						v37 = v81;
						break 'b5;
					} else {
						v37 = v58;
						break 'b5;
					}
				} else {
					v37 = v46;
					break 'b5;
				}
			} else {
				v37 = splat64(v31 as u64);
				break 'b5;
			}
		} else {
			v35 = i61171b65233130b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12, v16, v21, a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `doc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id28df7c057ab27bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v8 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v3)] as *const u8, (v8 as u64) as *mut u8, 32); }
		v11 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v12 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v11);
		v13 = (((v8 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v15);
		v17 = (cx.fp as u64 + 6160);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		v19 = (cx.fp as u64 + 6168);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v22);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v25);
		v27 = fla(cx.fp as u64 + 7168, 168);
		v29 = splat(if ((v12 == v12)) { u32::MAX } else { 0 });
		v30 = bic_r(v3, v29);
		v32 = splat(if ((v16 == v16)) { u32::MAX } else { 0 });
		v33 = bic_r(v3, v32);
		v34 = orr_r(v30, v33);
		v36 = splat(if ((v23 == v23)) { u32::MAX } else { 0 });
		v37 = bic_r(v3, v36);
		v38 = orr_r(v34, v37);
		v40 = splat(if ((v26 == v26)) { u32::MAX } else { 0 });
		v41 = bic_r(v3, v40);
		v42 = orr_r(v38, v41);
		v43 = any(&v42);
		if v43 {
			ibbf5c4769502128e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, splat64(v12 as u64), splat64(v13 as u64), splat64(v16 as u64), splat64(v18 as u64), splat64(v20 as u64), splat64(v23 as u64), splat64(v26 as u64));
			v46 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		} else {
			i8d800daf8126877e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v12, splat64(v13 as u64), v16, splat64(v18 as u64), splat64(v20 as u64), v23, v26);
			v50 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		}
	}
	v53 = fla(cx.fp as u64 + 12800, 168);
	cpy(at((cx.fp as u64 + 12800), iota(0), 168), at((cx.fp as u64 + 7168), iota(0), 168), &v3, 168);
	return ;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2a1f4aa5e8f91c3(cx: Cx) {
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
	i773595aec278ce05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}


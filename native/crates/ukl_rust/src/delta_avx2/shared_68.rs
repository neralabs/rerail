//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie988a5f3f4b5f965(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v7 = fla((cx.fp as u64).wrapping_add(37120), 368);
	v8 = fla((cx.fp as u64).wrapping_add(48896), 368);
	i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, a0, splat(a1 as u32));
	v10 = fla((cx.fp as u64).wrapping_add(90624), 368);
	cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(48896), &v0, 368);
	v13 = fla((cx.fp as u64).wrapping_add(37424), 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(37400), 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(37400)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(37384), 368);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(37384)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(60928), 368);
	cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(37120), &v0, 368);
	v22 = fla((cx.fp as u64).wrapping_add(18176), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(60928), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v25 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v6);
	return v25;
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9b2cbf51164fb8e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: u32;
	let mut v145: u32;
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i16850fd5f4b4c155(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9e2f84eb440396c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: bool;
	let mut v58: bool;
	let mut v46: u32;
	let mut v76: R<1>;
	let mut v60: R<1>;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v104: u64;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v117: R<1>;
	let mut v119: u32;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: bool;
	let mut v188: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v194: R<1>;
	let mut v196: u64;
	let mut v197: R<1>;
	let mut v220: u32;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (0u32 < a1);
		if v20 {
			v22 = 0u32;
			'l3: loop {
				v23 = fla((cx.fp as u64).wrapping_add(18944), 8);
				v24 = (v22 as u64);
				v26 = a0.wrapping_add(v24.wrapping_mul(80u64));
				v27 = fla((cx.fp as u64).wrapping_add(19200), 8);
				i93d7eb7dc0115678(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v26, a2);
				v29 = fla((cx.fp as u64).wrapping_add(23552), 8);
				cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
				cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
				v32 = fla((cx.fp as u64).wrapping_add(1536), 260);
				v33 = v24.wrapping_mul(4u64);
				v34 = add64(v32, splat64(v33 as u64));
				v35 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v37 = fla((cx.fp as u64).wrapping_add(9984), 260);
				v38 = add64(v37, splat64(v33 as u64));
				v39 = fla((cx.fp as u64).wrapping_add(18948), 8);
				v40 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v40, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v42 = any(&v3);
				if v42 {
					v46 = v22.wrapping_add(1u32);
					if v42 {
						if ((v46 < a1)) {
							v22 = v46;
							continue 'l3;
						} else {
							(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
							break 'b4;
						}
					} else {
						(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
						break 'b4;
					}
				} else {
					(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
					break 'b4;
				}
			}
		} else {
			(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v58 = any(&v54);
			if v58 {
				if v20 {
					(v60, v61, v62) = (v54, 0u32, splat(4294967295u32 as u32));
					'l16: loop {
						'b26: {
							v63 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v64 = (v61 as u64);
							v65 = v64.wrapping_mul(4u64);
							v66 = add64(v63, splat64(v65 as u64));
							v67 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v65 as u64))) as *const u8, iota(0), 260);
							v68 = fla((cx.fp as u64).wrapping_add(9984), 260);
							v70 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v65 as u64))) as *const u8, iota(0), 260);
							v71 = clt_r(v67, v70);
							v72 = v71;
							v73 = and_r(v60, v72);
							v74 = any(&v73);
							if v74 {
								'b32: {
									v90 = ceq_r(v62, splat(4294967295u32 as u32));
									v91 = v90;
									v92 = bic_r(v73, v91);
									v93 = any(&v92);
									if v93 {
										v104 = a0.wrapping_add(v64.wrapping_mul(80u64));
										v105 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v65 as u64))) as *const u8, iota(0), 260);
										v106 = cat_w(v62, R([vdupq_n_u32(0); 1]));
										v108 = add64(splat64(a0 as u64), mul64(v106, splat64(80u64 as u64)));
										v111 = lda_u32(add64(v63, mul64(v106, splat64(4u64 as u64))), v92);
										v112 = ic47014bd0cd93e3f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v92, splat64(v104 as u64), v105, v108, v111);
										v113 = bsl_r(v92, v112, v90);
										v116 = v113;
										break 'b32;
									} else {
										v116 = v90;
										break 'b32;
									}
								}
								v117 = bsl_r(v73, v116, v71);
								v96 = v117;
								break 'b26;
							} else {
								v96 = v71;
								break 'b26;
							}
						}
						v97 = v96;
						v98 = and_r(v60, v97);
						v99 = bsl_r(v98, splat(v61 as u32), v62);
						v100 = bic_r(v60, v55);
						v101 = any(&v100);
						if v101 {
							v119 = v61.wrapping_add(1u32);
							if v101 {
								if ((v119 < a1)) {
									(v60, v61, v62) = (v100, v119, v99);
									continue 'l16;
								} else {
									v76 = v99;
									break 'b13;
								}
							} else {
								v76 = v99;
								break 'b13;
							}
						} else {
							v76 = v99;
							break 'b13;
						}
					}
				} else {
					v76 = splat(4294967295u32 as u32);
					break 'b13;
				}
			} else {
				v76 = splat(4294967295u32 as u32);
				break 'b13;
			}
		}
		'b23: {
			v77 = bic_r(v54, v55);
			v79 = ceq_r(v76, splat(4294967295u32 as u32));
			v80 = and_r(v77, v79);
			v81 = bsl_r(v80, v56, v57);
			v82 = orr_r(v55, v80);
			v83 = bic_r(v77, v82);
			v84 = any(&v83);
			if v84 {
				'b29: {
					v127 = fla((cx.fp as u64).wrapping_add(1536), 260);
					v128 = cat_w(v76, R([vdupq_n_u32(0); 1]));
					v130 = add64(v127, mul64(v128, splat64(4u64 as u64)));
					v131 = lda_u32(v130, v83);
					sta_u32(v130, v83, add_r(v131, splat(1u32 as u32)));
					v135 = add64(splat64(a0 as u64), mul64(v128, splat64(80u64 as u64)));
					v137 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v83, v76), 80), R([vdupq_n_u32(0); 1]));
					v138 = v137;
					v139 = and_r(v83, v138);
					v140 = any(&v139);
					if v140 {
						'b35: {
							v147 = fla((cx.fp as u64).wrapping_add(19968), 80);
							cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v76, 80), &v139, 80);
							v149 = fla((cx.fp as u64).wrapping_add(20028), 80);
							v150 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v139, v152);
							v154 = any(&v153);
							if v154 {
								v164 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v165 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v153, v147, v131, v164);
								v166 = bsl_w(v153, v165, splat64((0i64 as i64) as u64));
								v169 = v166;
								break 'b35;
							} else {
								v169 = splat64((0i64 as i64) as u64);
								break 'b35;
							}
						}
						v171 = bsl_r(v139, ne64(v169, a2), v137);
						v157 = v171;
						break 'b29;
					} else {
						v157 = v137;
						break 'b29;
					}
				}
				v158 = v157;
				v159 = and_r(v83, v158);
				v160 = bic_r(v83, v159);
				v161 = bic_r(v160, v82);
				v162 = any(&v161);
				if v162 {
					v173 = ib48d95f41bb9ad41(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v161, a0, v76, a2, v131);
					v174 = v173;
					v175 = and_r(v161, v174);
					v176 = orr_r(v159, v175);
					v177 = bic_r(v161, v176);
					v178 = bic_r(v177, v82);
					v179 = any(&v178);
					if v179 {
						'b47: {
							if ((a3 != 0u64)) {
								(v190, v191) = (v178, 0u32);
								'l46: loop {
									'b52: {
										v192 = any(&v190);
										if v192 {
											v206 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v190, v76), 80);
											v208 = clt_r(splat(v191 as u32), v206);
											v209 = and_r(v190, v208);
											v210 = any(&v209);
											if v210 {
												v213 = add_r(a4, v56);
												v214 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v209, v135, v131, splat(v191 as u32));
												i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v209, a3, v213, v191, v214);
												v216 = bic_r(v209, v82);
												v217 = any(&v216);
												if v217 {
													v220 = v191.wrapping_add(1u32);
													(v190, v191) = (v216, v220);
													continue 'l46;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v194 = add_r(a4, v56);
									v196 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v197 = mul_r(splat(4u32 as u32), v194);
									{ let i = words1(v197); stj_u32(v178, splat(a5 as u32), |j| ((0u64.wrapping_add((v196 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v178, a3, v194, a5);
									break 'b47;
								}
							} else {
								break 'b47;
							}
						}
						v188 = bsl_r(v178, add_r(v56, splat(1u32 as u32)), v56);
						v143 = v188;
						break 'b23;
					} else {
						v143 = v56;
						break 'b23;
					}
				} else {
					v143 = v56;
					break 'b23;
				}
			} else {
				v143 = v56;
				break 'b23;
			}
		}
		v144 = bic_r(v54, v82);
		v145 = any(&v144);
		if v145 {
			(v54, v55, v56, v57) = (v144, v82, v143, v81);
			continue 'l4;
		} else {
			return v81;
		}
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9f8904ca8fe419c(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = i932933706886ed91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea0e521bc70ab09d(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v38: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v39: u32;
	let mut v61: R<1>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(7));
		v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v12 = a2.checked_div(8u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let i = words1(v11); stj_u32(v20, splat(v17 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v51 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v44, v34), 4);
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = ld_u32(base_on(&v54, 0u64.wrapping_add((a3 as u64))), ix_on(v54, v34), 4);
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(8u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words1(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `unheld_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea4d6fbda1519cd5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	let mut v107: u32;
	let mut v109: u64;
	let mut v110: R<1>;
	let mut v114: R<2>;
	let mut v115: i32;
	let mut v104: R<2>;
	let mut v124: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = i694b1ec482453e3a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = R(core::array::from_fn(|r| vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1))));
								v58 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a3, v57, 0u32);
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v47, a0, a1, a2, v103);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v47, a6, a7, v103, v104);
											if v48 {
												v124 = v103.wrapping_add(1u32);
												if v48 {
													if ((v124 < a4)) {
														v103 = v124;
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
							v107 = ((-1i64 as i32) as u32);
							v109 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v110 = mul_r(splat(4u32 as u32), a7);
							v114 = add64(splat64(a6 as u64), add64(splat64(v109 as u64), cat_w(v110, R([vdupq_n_u32(0); 1]))));
							v115 = (v107 as i32);
							{ let i = words1(v110); stj_u32(v47, splat(v115 as u32), |j| ((0u64.wrapping_add((v109 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v47, a6, a7, v115);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `phase_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea823543ca11e33f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v110: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v122: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (cx.fp as u64).wrapping_add(10240);
				ib89871481d1d4053(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, a2);
				v38 = (cx.fp as u64).wrapping_add(36352);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 248);
				v40 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(v40);
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (0u32, 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned(((v72 as u64)));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = i713bb9077c662ad4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29, v72.wrapping_add(v73));
				v110 = v107;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned(((v110 as u64)));
			v113 = a3.wrapping_add(368u64);
			v115 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v117 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v115 < v117)) {
				v122 = v115;
				break 'b14;
			} else {
				v122 = v117;
				break 'b14;
			}
		}
		(((v113 as u64)) as *mut u64).write_unaligned(((v122 as u64)));
		return ;
	}
}

/// `wv_below`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea935e9e94cf5ffc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	'b3: {
		v1 = k;
		v16 = cne_r(a3, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = and_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(208u64 as u64));
			v22 = fla((cx.fp as u64).wrapping_add(10752), 56);
			cpy(at((cx.fp as u64).wrapping_add(10752), iota(0), 56), l64(v21), &v18, 56);
			v24 = fla((cx.fp as u64).wrapping_add(10804), 56);
			v25 = ld_u32(((cx.fp as u64).wrapping_add(10804)) as *const u8, iota(0), 56);
			v26 = ceq_r(v25, splat(4u32 as u32));
			v27 = v26;
			v28 = and_r(v18, v27);
			v29 = fla((cx.fp as u64).wrapping_add(10796), 56);
			v30 = ld_u32(((cx.fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
			v33 = bsl_r(v18, and_r(v26, ceq_r(v30, splat(1u32 as u32))), v16);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v16;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = and_r(v1, v37);
	v39 = any(&v38);
	if v39 {
		v42 = lda_u64(add64(a0, splat64(184u64 as u64)), v38);
		v49 = lda_u32(add64(v42, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
		v50 = sub_r(v49, splat(1u32 as u32));
		v52 = lda_u32(add64(a0, splat64(256u64 as u64)), v38);
		v54 = add64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64((1i64 as i64) as u64));
		sta_u32(add64(a1, splat64(352u64 as u64)), v38, v50);
		sta_u64(add64(a1, splat64(360u64 as u64)), v38, v54);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaa927b8e01ff489(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `ch_step_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieadc4fea93d4c9ac(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<1>, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: i64;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v16 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v15, a4, 2u32);
		v17 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v15, a4, 3u32);
		v18 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v15, a4, 4u32);
		v20 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
		v22 = eq64(v18, splat64(((v20 as i64)) as u64));
		v23 = v22;
		v24 = and_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = a5.wrapping_add(1u32);
			v28 = i7dc88feb7b27530b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v24, a0, a2, a3, v16, v17);
			v30 = bsl_r(v24, ceq_r(splat(v27 as u32), v28), v22);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v22;
			break 'b3;
		}
	}
	v34 = v33;
	v35 = bic_r(v1, v34);
	v36 = ((-1i64 as i32) as i64);
	v39 = ia50da6b46aac53eb(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v16, v17, bsl_w(v35, splat64(((a5 as i64)) as u64), splat64(v36 as u64)));
	return v39;
}

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieae02d5932e0fcc2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = id3d4437db440b77e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v3, v19);
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v32 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v30 = iaab36161509a0af1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v21, a3, a4, v16);
					v32 = v30;
					break 'b6;
				}
			}
			(v34, v35, v36, v37, v38) = (v21, splat(a1 as u32), splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v20);
			'l7: loop {
				'b12: {
					v39 = any(&v34);
					if v39 {
						v45 = cne_r(v35, splat(a2 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v51 = fla((cx.fp as u64).wrapping_add(12032), 80);
								i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, a0, v35);
								v53 = fla((cx.fp as u64).wrapping_add(24064), 80);
								cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v46, 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v46, 80);
								v57 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v58 = bsl_r(v46, v57, v36);
								v59 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v46, 80);
								v61 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v62 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = bic_r(v46, v63);
								v66 = any(&v64);
								if v66 {
									v69 = i4c2e69a4efd0921b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v64, v59, splat64(a3 as u64), a4);
									v71 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v69.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v74 = v71;
									break 'b15;
								} else {
									v74 = splat(v13 as u32);
									break 'b15;
								}
							}
							'b18: {
								v75 = any(&v65);
								if v75 {
									v77 = i1016ad30f1d8c140(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v65, v59, v32, a4);
									v79 = bsl_r(v65, and_r(v77, splat(1)), v74);
									v82 = v79;
									break 'b18;
								} else {
									v82 = v74;
									break 'b18;
								}
							}
							v84 = cne_r(v82, R([vdupq_n_u32(0); 1]));
							v85 = and_r(v46, v84);
							v86 = bsl_r(v85, splat(if false { u32::MAX } else { 0 }), v37);
							v87 = orr_r(v38, v85);
							v88 = bic_r(v46, v87);
							v89 = bsl_r(v88, v58, v35);
							(v34, v35, v36, v37, v38) = (v88, v89, v58, v86, v87);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v41 = bic_r(v21, v38);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v37);
				v27 = v42;
				break 'b5;
			}
		} else {
			v27 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v27;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb96187148694f99(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v74: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v72: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = (v59 as u64);
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v69 = v65.wrapping_shl(((v67 as u64)) as u32);
			v72 = (((v69 | ((v64 as u64)))) as i64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `intern_made_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebdd0d4dacc674a6(cx: Cx) {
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
	id1f489201c251a82(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_size_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebf67e1b6dd0e52e(cx: Cx) {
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
	i4ea3c254f8d2df66(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec196d8e330cc236(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<1, 2>(cat_w(v88, R([vdupq_n_u32(0); 1]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = if6c7761b78b7ec4b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `house_probe_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec27bc92b07fd312(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v9: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v113: R<1>;
	let mut v110: u32;
	let mut v111: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u32;
	let mut v126: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v130: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v127: R<1>;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v170: R<1>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v171: u32;
	let mut v189: R<1>;
	let mut v192: u64;
	let mut v193: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v255: u32;
	let mut v263: u32;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v303: u32;
	let mut v280: u32;
	v9 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(8704);
	v62 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, a29);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v87 = a29.wrapping_sub(v71);
			v89 = ceq_r(a30, splat(0u32 as u32));
			v90 = and_r(v9, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v93 = a27.wrapping_add(0u64);
					v98 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v99 = (v87 >= v98);
					if v99 {
						v113 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v110 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v111 = (v110 != 0u32);
							if v111 {
								v126 = splat(if v111 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v122 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v124 = bsl_r(v90, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
								v126 = v124;
								break 'b13;
							}
						}
						v127 = bsl_r(v90, v126, splat(if v99 { u32::MAX } else { 0 }));
						v113 = v127;
						break 'b8;
					}
				}
				v114 = v113;
				v115 = bic_r(v90, v114);
				v117 = (words1(bsl_r(v115, splat(0u32 as u32), splat(1u32 as u32)))[first(&v90) & 7] as u32);
				(((v93 as u64)) as *mut u32).write_unaligned(v117);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v104 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v105 = (v104 != 0u32);
		if v105 {
			return ;
		} else {
			'b16: {
				v130 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v78 as u64) as *const u8, (v130 as u64) as *mut u8, 144);
				v132 = (cx.fp as u64).wrapping_add(30464);
				core::ptr::copy((v61 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
				v135 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, v132, v135);
				v137 = (((v78 as u64)) as *const u64).read_unaligned();
				v139 = v136.wrapping_add(((v137 as u64)));
				v141 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v61, v141);
				v144 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v61, v144);
				v147 = (((v139.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v149 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v147 < v149)) {
					v154 = v147;
					break 'b16;
				} else {
					v154 = v149;
					break 'b16;
				}
			}
			'b19: {
				v156 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v158 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v156 < v158)) {
					v163 = v156;
					break 'b19;
				} else {
					v163 = v158;
					break 'b19;
				}
			}
			(v165, v166, v167) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v168 = any(&v165);
					if v168 {
						v174 = clt_r(v166, splat(v154 as u32));
						v175 = and_r(v165, v174);
						v176 = any(&v175);
						if v176 {
							v179 = (cx.fp as u64).wrapping_add(21000);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = iaca28620404a1f8c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v175, v61, v142, v145, v163, v180, v166);
							v182 = v181;
							v183 = bic_r(v175, v182);
							v186 = bsl_r(v175, add_r(v167, bsl_r(v183, splat(0u32 as u32), splat(1u32 as u32))), v167);
							if v176 {
								v189 = add_r(v166, splat(a31 as u32));
								(v165, v166, v167) = (v175, v189, v186);
								continue 'l20;
							} else {
								v170 = v186;
								break 'b25;
							}
						} else {
							v170 = v167;
							break 'b25;
						}
					} else {
						v170 = v167;
						break 'b25;
					}
				}
				'b30: {
					v171 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v170, a30, a31, a27);
					if v91 {
						v192 = a28.wrapping_add(0u64);
						v193 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v90, v145, v171);
						(((v192 as u64)) as *mut u32).write_unaligned(v193);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v199 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v154)) {
					(v202, v203) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v204 = add_r(splat(v202 as u32), a30);
							v205 = clt_r(v204, splat(v154 as u32));
							v206 = v205;
							v207 = and_r(v9, v206);
							v208 = any(&v207);
							if v208 {
								v212 = (cx.fp as u64).wrapping_add(21000);
								v213 = (((v212 as u64)) as *const u32).read_unaligned();
								v214 = iaca28620404a1f8c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, v61, v142, v145, v163, v213, v204);
								v215 = bsl_r(v207, v214, v205);
								v218 = v215;
								break 'b36;
							} else {
								v218 = v205;
								break 'b36;
							}
						}
						'b41: {
							v219 = v218;
							v220 = bic_r(v9, v219);
							v221 = bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32));
							v222 = fla((cx.fp as u64).wrapping_add(28416), 8);
							v223 = fla((cx.fp as u64).wrapping_add(28672), 8);
							icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v221, a30, a31, a27);
							v225 = fla((cx.fp as u64).wrapping_add(33280), 8);
							cpyb((cx.fp as u64).wrapping_add(28672), (cx.fp as u64).wrapping_add(33280), &v9, 8);
							cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(28672), &v9, 8);
							v228 = cne_r(v221, splat(0u32 as u32));
							v231 = and_r(v228, splat(if ((v199 != 4294967295u32)) { u32::MAX } else { 0 }));
							v232 = and_r(v9, v231);
							v233 = any(&v232);
							if v233 {
								'b43: {
									v235 = add_r(splat(v199 as u32), v203);
									v236 = ld_u32(((cx.fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v237 = add_r(v235, v236);
									if v233 {
										v241 = 0u32;
										'l42: loop {
											v243 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204));
											v244 = 8u32.wrapping_mul(v241);
											v245 = add_r(v243, splat(v244 as u32));
											v248 = ld_u64((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v232, v245), 1);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v232, v145, v237, v241, v248);
											if v233 {
												v255 = v241.wrapping_add(1u32);
												if v233 {
													if ((v255 < 4u32)) {
														v241 = v255;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v233 {
										v263 = 0u32;
										'l53: loop {
											v264 = 4u32.wrapping_add(v263);
											v265 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v232, v139, v204, v263);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v232, v145, v237, v264, v265);
											if v233 {
												v280 = v263.wrapping_add(1u32);
												if v233 {
													if ((v280 < 3u32)) {
														v263 = v280;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v269 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v270 = mul_r(splat(4u32 as u32), v237);
								{ let i = words1(v270); stj_u32(v232, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v269 as u64)).wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v232, v145, v237, (1i64 as i32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v208 {
								v290 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204)), splat(32u32 as u32));
								v292 = add64(splat64(v142 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
								v293 = bic_r(v207, v231);
								{ let i = words1(v290); stj_u32(v207, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v298 = fla((cx.fp as u64).wrapping_add(28420), 8);
						v299 = ld_u32(((cx.fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v300 = add_r(v203, v299);
						v301 = any(&v9);
						if v301 {
							v303 = v202.wrapping_add(a31);
							if v301 {
								if ((v303 < v154)) {
									(v202, v203) = (v303, v300);
									continue 'l33;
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

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec99c19fc473bcc2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i575930648d854c91(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i6a8760dbbd14004e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v23, a0, v19, v20, a4);
			v27 = bsl_w(v23, v26, splat64((0i64 as i64) as u64));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v30;
}

/// `intern_made_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecbb162619f14f9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v101: R<1>;
	let mut v97: u32;
	let mut v99: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v102: R<1>;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v124: u32;
	let mut v125: R<1>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v148: R<1>;
	let mut v150: R<2>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v9, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v9, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v73 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v78 = (((v69.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v79 = cge_r(v73, splat(v78 as u32));
			v80 = v79;
			v81 = bic_r(v9, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v85 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v86 = (v85 != 0u32);
					if v86 {
						v101 = splat(if v86 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v97 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v99 = bsl_r(v81, splat(if ((v97 != 0u32)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
						v101 = v99;
						break 'b8;
					}
				}
				v102 = bsl_r(v81, v101, v79);
				v89 = v102;
				break 'b7;
			} else {
				v89 = v79;
				break 'b7;
			}
		}
		v90 = v89;
		v91 = and_r(v9, v90);
		v92 = bic_r(v9, v91);
		v93 = any(&v92);
		if v93 {
			v105 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v106 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v92, v48, v105);
			v107 = (cx.fp as u64).wrapping_add(20224);
			v109 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v110 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v92, v48, v109);
			v111 = (cx.fp as u64).wrapping_add(23296);
			core::ptr::write_bytes((v111 as u64) as *mut u8, 0, 16);
			(((v111 as u64)) as *mut u64).write_unaligned(v110);
			v114 = (cx.fp as u64).wrapping_add(23304);
			v116 = (((v110.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v114 as u64)) as *mut u32).write_unaligned(v116);
			v118 = (cx.fp as u64).wrapping_add(24064);
			core::ptr::copy((v111 as u64) as *const u8, (v118 as u64) as *mut u8, 16);
			v120 = (cx.fp as u64).wrapping_add(20736);
			core::ptr::copy((v118 as u64) as *const u8, (v120 as u64) as *mut u8, 16);
			core::ptr::copy((v120 as u64) as *const u8, (v107 as u64) as *mut u8, 16);
			v124 = (((v106.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v125 = add_r(splat(v124 as u32), v73);
			v127 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v92, v48, v127);
			v129 = fla((cx.fp as u64).wrapping_add(21504), 24);
			v130 = i84bfb853b117a226(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v92, v106, v128, v125, v129);
			v132 = ceq_r(v130, R([vdupq_n_u32(0); 1]));
			v133 = and_r(v92, v132);
			v134 = orr_r(v91, v133);
			v135 = bic_r(v92, v134);
			v136 = any(&v135);
			if v136 {
				v139 = id573736e6db19246(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v135, v129);
				v140 = ia917e833fc19f4fd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v135, splat64(v107 as u64), v129, v139);
				v142 = cne_r(v140, splat(4294967295u32 as u32));
				v143 = and_r(v135, v142);
				v144 = any(&v143);
				if v144 {
					v148 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v125));
					v150 = add64(splat64(v106 as u64), cat_w(v148, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v148); stj_u64(v143, cat_w(v140, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v106 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecbfdfb60834c3f9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v63: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(47616);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(30720);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(27648);
		core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			v38 = (cx.fp as u64).wrapping_add(27648);
			core::ptr::copy((v11 as u64) as *const u8, (v38 as u64) as *mut u8, 216);
			v40 = (cx.fp as u64).wrapping_add(27832);
			v41 = (((v40 as u64)) as *const u64).read_unaligned();
			v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v43.wrapping_add(8u32);
			v45 = (cx.fp as u64).wrapping_add(25600);
			i353be8166d70a423(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, v11);
			v47 = (cx.fp as u64).wrapping_add(37376);
			core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 20);
			v49 = (((v45 as u64)) as *const u32).read_unaligned();
			v50 = (cx.fp as u64).wrapping_add(26368);
			i353be8166d70a423(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v2, v11);
			core::ptr::copy((v47 as u64) as *const u8, (v50 as u64) as *mut u8, 20);
			v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v55 = v49.wrapping_add(v54);
			core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v57 = (((v30 as u64)) as *const u64).read_unaligned();
			v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v60 = v55.wrapping_mul(v59);
			if ((v44 > v60)) {
				v63 = v44;
				break 'b3;
			} else {
				v63 = v60;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied1be88ef4cbbf5d(cx: Cx) {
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
	i175ee9f12f52fc05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied1efb62e77634d9(cx: Cx) {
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
	i8a077eeb2d45fc30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied28491bcaeb3ce3(cx: Cx) {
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
	i7d6842e8f9983d69(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied66f4ad8019e6f5(cx: Cx) {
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
	ic05fea79657e87ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied6eebb84f7c5bcb(cx: Cx) {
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
	i2a6f02b671670ac4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedb13c8ad150e101(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v47: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	'b3: {
		v1 = k;
		v15 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v16 = mul_r(a4, v15);
		v21 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v22 = add_r(v16, v21);
		if ((a3 == 0u32)) {
			v47 = v22;
			break 'b3;
		} else {
			v30 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v32 = sub_r(v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v34 = clt_r(v32, splat(1024u32 as u32));
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, splat(1024u32 as u32), v32);
			v43 = lda_u32(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v45 = add_r(v22, mul_r(v36, v43));
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedd372769cb4301f(cx: Cx, k: R<1>, a0: R<1>, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v39: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 1]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<1, 2>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = i981ce767e04151ca(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iede1d64caa3529e4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedf4e02cad6827a3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = shr64(a1, (32u64 as u32) % 64);
	v10 = and_r(a1, splat64(4294967295u64 as u64));
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, v10);
	v19 = add64(v17, mul64(v8, v9));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, v10);
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee2053ed56de0e5b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v8, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v8, v95);
		v97 = bic_r(v8, v96);
		v98 = any(&v97);
		if v98 {
			v110 = cne_r(v78, splat(0u32 as u32));
			v111 = and_r(v97, v110);
			v112 = orr_r(v96, v111);
			v113 = bic_r(v97, v112);
			v114 = any(&v113);
			if v114 {
				v118 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v119 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v50, v118);
				v120 = v119.wrapping_add(328u64);
				v121 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v120 as u64)) as *mut u64).write_unaligned(v121);
				(((v119.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee30798a87ecade1(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `merge_ixplaces`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee31d7f2ae03cdf0(cx: Cx) {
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
	i91968bc8f6ecec75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}


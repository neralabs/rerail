//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d11404b938c4621(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = id3b586eb51381b7b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d217ddb7011515b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v4, 208);
					break 'b6;
				} else {
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v4, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v4, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v4, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v4, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v4, 64);
			v68 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v4);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					v76 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
					v78 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v73);
					v82 = lda_u32(add64(v76, splat64(24u64 as u64)), v73);
					v84 = clt_r(v82, v80);
					v85 = bic_r(v73, v84);
					v86 = bsl_r(v85, splat(0u32 as u32), v80);
					v87 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v88 = fla(cx.fp as u64 + 25088, 216);
					v89 = (l64(v25)[first(&v73)] as u64);
					v91 = eq64(v25, splat64(v89 as u64));
					v92 = bic_r(v73, v91);
					v93 = any(&v92);
					if v93 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v97 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v73, 216);
						break 'b14;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v101 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v104 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v105 = fla(cx.fp as u64 + 32000, 216);
					if v93 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v108 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v73, 216);
						break 'b17;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v112 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v73, 216);
						break 'b17;
					}
				}
				v116 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v117 = add_r(v104, v116);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
				v119 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v121 = lda_u32(add64(v119, splat64(4u64 as u64)), v73);
				v122 = mul_r(v117, v121);
				v124 = lda_u32(add64(v87, splat64(32u64 as u64)), v73);
				v126 = clt_r(v124, v122);
				v127 = bic_r(v73, v126);
				v130 = bsl_r(v73, add_r(v86, bsl_r(v127, splat(0u32 as u32), v122)), splat(0u32 as u32));
				v31 = v130;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = ic666afd9917fdd7e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `wave_filter_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d50259d0d5fe495(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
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
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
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
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
		i058b5723d54da12e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d90ecdf8af15b1d(cx: Cx) {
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
	i47b1e82f71c4179a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6daeba1c0a4be76b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: bool) {
	let mut v5: R<1>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u64;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v87: R<2>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: u32;
	v5 = k;
	v16 = fla(cx.fp as u64 + 6400, 208);
	cpy(at((cx.fp as u64 + 6400), iota(0), 208), l64(a0), &v5, 176);
	if a3 {
		v19 = fla(cx.fp as u64 + 6576, 208);
		v21 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v22 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, splat(v21 as u32));
		{ let i = words1(iota(0)); stj_u64(v5, v22, |j| (((cx.fp as u64 + 6576)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 6584, 208);
		v25 = ld_u64(((cx.fp as u64 + 6576)) as *const u8, iota(0), 208);
		{ let i = words1(iota(0)); stj_u64(v5, add64(v25, splat64(344u64 as u64)), |j| (((cx.fp as u64 + 6584)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v28 = fla(cx.fp as u64 + 6600, 208);
		v29 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v5, splat(v29 as u32), |j| (((cx.fp as u64 + 6600)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 6604, 208);
		v32 = ld_u64(((cx.fp as u64 + 6576)) as *const u8, iota(0), 208);
		v34 = lda_u32(add64(v32, splat64(336u64 as u64)), v5);
		v36 = lda_u32(add64(v32, splat64(332u64 as u64)), v5);
		v38 = clt_r(v34, v36);
		v39 = bic_r(v5, v38);
		{ let i = words1(iota(0)); stj_u32(v5, bsl_r(v39, v36, v34), |j| (((cx.fp as u64 + 6604)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v42 = fla(cx.fp as u64 + 6592, 208);
		{ let i = words1(iota(0)); stj_u32(v5, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6592)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v44 = fla(cx.fp as u64 + 6596, 208);
		{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 6596)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v46 = fla(cx.fp as u64 + 19456, 208);
		cpy(at((cx.fp as u64 + 19456), iota(0), 208), at((cx.fp as u64 + 6400), iota(0), 208), &v5, 208);
		return ;
	} else {
		v49 = (cx.fp as u64 + 13056);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v51 = fla(cx.fp as u64 + 6576, 208);
		{ let i = words1(iota(0)); stj_u64(v5, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6576)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v53 = fla(cx.fp as u64 + 6592, 208);
		v54 = (((v49 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v5, splat(v54 as u32), |j| (((cx.fp as u64 + 6592)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v56 = fla(cx.fp as u64 + 6596, 208);
		v57 = (cx.fp as u64 + 13060);
		v58 = (((v57 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v5, splat(v58 as u32), |j| (((cx.fp as u64 + 6596)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v60 = fla(cx.fp as u64 + 6600, 208);
		v61 = (cx.fp as u64 + 13064);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v5, splat(v62 as u32), |j| (((cx.fp as u64 + 6600)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 6584, 208);
		v65 = (((v49 as u64)) as *const u32).read_unaligned();
		v66 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, splat(v65 as u32));
		v67 = (((v49 as u64)) as *const u32).read_unaligned();
		v68 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, splat(v67 as u32));
		v70 = lda_u32(add64(v68, splat64(328u64 as u64)), v5);
		v72 = ceq_r(v70, splat(810440018u32 as u32));
		v73 = bic_r(v5, v72);
		{ let i = words1(iota(0)); stj_u64(v5, add64(v66, cat_w(bsl_r(v73, splat(432u32 as u32), splat(344u32 as u32)), R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64 + 6584)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v78 = fla(cx.fp as u64 + 6604, 208);
		{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 6604)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v80 = (((v49 as u64)) as *const u32).read_unaligned();
		(v82, v83, v84) = (v5, 0u32, splat(v80 as u32));
		'l3: loop {
			'b8: {
				v85 = any(&v82);
				if v85 {
					v90 = (((v57 as u64)) as *const u32).read_unaligned();
					v92 = splat(if ((v83 < v90)) { u32::MAX } else { 0 });
					v93 = and_r(v82, v92);
					v94 = any(&v93);
					if v94 {
						'b11: {
							v97 = fla(cx.fp as u64 + 14080, 80);
							v98 = fla(cx.fp as u64 + 16640, 80);
							v99 = (l64(a0)[first(&v93)] as u64);
							v101 = eq64(a0, splat64(v99 as u64));
							v102 = bic_r(v93, v101);
							v103 = any(&v102);
							if v103 {
								i410364107f662e32(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v93, a0, v84);
								v107 = fla(cx.fp as u64 + 34816, 80);
								cpy(at((cx.fp as u64 + 16640), iota(0), 80), at((cx.fp as u64 + 34816), iota(0), 80), &v93, 80);
								break 'b11;
							} else {
								i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v93, v99, v84);
								v111 = fla(cx.fp as u64 + 34816, 80);
								cpy(at((cx.fp as u64 + 16640), iota(0), 80), at((cx.fp as u64 + 34816), iota(0), 80), &v93, 80);
								break 'b11;
							}
						}
						cpy(at((cx.fp as u64 + 14080), iota(0), 80), at((cx.fp as u64 + 16640), iota(0), 80), &v93, 80);
						v115 = fla(cx.fp as u64 + 14128, 80);
						v116 = ld_u32(((cx.fp as u64 + 14128)) as *const u8, iota(0), 80);
						v117 = fla(cx.fp as u64 + 14124, 80);
						v118 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 80);
						v119 = sub_r(v116, v118);
						v120 = ic1966bf68aac5a23(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v93, v97);
						v121 = add_r(v119, v120);
						v122 = ld_u32(((cx.fp as u64 + 6604)) as *const u8, iota(0), 208);
						{ let i = words1(iota(0)); stj_u32(v93, add_r(v122, v121), |j| (((cx.fp as u64 + 6604)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
						v125 = fla(cx.fp as u64 + 14132, 80);
						v126 = ld_u32(((cx.fp as u64 + 14132)) as *const u8, iota(0), 80);
						v127 = bsl_r(v93, v126, v84);
						if v94 {
							v130 = if any(&v93) { v83.wrapping_add(1u32) } else { v83 };
							(v82, v83, v84) = (v93, v130, v127);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v87 = fla(cx.fp as u64 + 19456, 208);
			cpy(at((cx.fp as u64 + 19456), iota(0), 208), at((cx.fp as u64 + 6400), iota(0), 208), &v5, 208);
			return ;
		}
	}
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6dbb11c89b655193(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v136: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v150: u64;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v186: u32;
	let mut v187: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v218: u32;
	let mut v219: R<2>;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v230: u32;
	let mut v231: R<2>;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v254: u32;
	let mut v255: R<2>;
	let mut v258: u32;
	let mut v259: R<2>;
	let mut v262: u32;
	let mut v263: R<2>;
	let mut v266: u32;
	let mut v267: R<2>;
	let mut v270: u32;
	let mut v271: R<2>;
	let mut v274: u32;
	let mut v275: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v282: u32;
	let mut v283: R<2>;
	let mut v286: u32;
	let mut v287: R<2>;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v298: u32;
	let mut v299: R<2>;
	let mut v302: u32;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v305: u32;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: u64;
	let mut v310: u64;
	v36 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64 + 7936);
	v81 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64 + 37376);
	{ let f = [(v83 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
	{ let f = [(v81 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v80 as u64) as *mut u8, 176); }
	v86 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v108 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(16u32) as u32), a28);
			v113 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v108, splat(v113 as u32));
			v115 = v114;
			v116 = bic_r(v36, v115);
			v117 = any(&v116);
			if v117 {
				'b8: {
					v120 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v121 = (v120 != 0u32);
					if v121 {
						v136 = splat(if v121 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v132 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v134 = bsl_r(v116, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
						v136 = v134;
						break 'b8;
					}
				}
				v137 = bsl_r(v116, v136, v114);
				v124 = v137;
				break 'b7;
			} else {
				v124 = v114;
				break 'b7;
			}
		}
		v125 = v124;
		v126 = and_r(v36, v125);
		v127 = bic_r(v36, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v139 = v97.wrapping_add(56u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				if ((((v140.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v146 = v94.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v147 as u32));
					v150 = (((v97.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v152 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(((v150 as u32)) as u32));
					v153 = (l64(v148)[first(&v127)] as u64);
					v154 = (l64(v152)[first(&v127)] as u64);
					ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v153, v154);
					v156 = (((v146 as u64)) as *const u32).read_unaligned();
					v157 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v156 as u32));
					v158 = (((v80 as u64)) as *const u64).read_unaligned();
					v159 = (((v146 as u64)) as *const u32).read_unaligned();
					v160 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v158, splat(v159 as u32));
					v162 = lda_u64(add64(v160, splat64(24u64 as u64)), v127);
					v163 = (l64(v157)[first(&v127)] as u64);
					v164 = (l64(v162)[first(&v127)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v163, v164);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v168 = (((v139 as u64)) as *const u32).read_unaligned();
			if ((((v168.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v173 = v94.wrapping_add(16u64);
				v174 = (((v173 as u64)) as *const u32).read_unaligned();
				v175 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v174 as u32));
				sta_u32(add64(v175, splat64(344u64 as u64)), v127, splat(1u32 as u32));
				v178 = (((v173 as u64)) as *const u32).read_unaligned();
				v179 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v178 as u32));
				sta_u32(add64(v179, splat64(348u64 as u64)), v127, splat(0u32 as u32));
				v182 = (((v173 as u64)) as *const u32).read_unaligned();
				v183 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v182 as u32));
				sta_u32(add64(v183, splat64(352u64 as u64)), v127, splat(0u32 as u32));
				v186 = (((v173 as u64)) as *const u32).read_unaligned();
				v187 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v186 as u32));
				sta_u32(add64(v187, splat64(356u64 as u64)), v127, splat(0u32 as u32));
				v190 = (((v173 as u64)) as *const u32).read_unaligned();
				v191 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v190 as u32));
				sta_u32(add64(v191, splat64(360u64 as u64)), v127, splat(0u32 as u32));
				v194 = (((v173 as u64)) as *const u32).read_unaligned();
				v195 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v194 as u32));
				sta_u32(add64(v195, splat64(364u64 as u64)), v127, splat(0u32 as u32));
				v198 = (((v173 as u64)) as *const u32).read_unaligned();
				v199 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v198 as u32));
				sta_u32(add64(v199, splat64(368u64 as u64)), v127, splat(0u32 as u32));
				v202 = (((v173 as u64)) as *const u32).read_unaligned();
				v203 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v202 as u32));
				sta_u32(add64(v203, splat64(372u64 as u64)), v127, splat(0u32 as u32));
				v206 = (((v173 as u64)) as *const u32).read_unaligned();
				v207 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v206 as u32));
				sta_u32(add64(v207, splat64(376u64 as u64)), v127, splat(0u32 as u32));
				v210 = (((v173 as u64)) as *const u32).read_unaligned();
				v211 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v210 as u32));
				sta_u32(add64(v211, splat64(380u64 as u64)), v127, splat(0u32 as u32));
				v214 = (((v173 as u64)) as *const u32).read_unaligned();
				v215 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v214 as u32));
				sta_u32(add64(v215, splat64(384u64 as u64)), v127, splat(0u32 as u32));
				v218 = (((v173 as u64)) as *const u32).read_unaligned();
				v219 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v218 as u32));
				sta_u32(add64(v219, splat64(388u64 as u64)), v127, splat(0u32 as u32));
				v222 = (((v173 as u64)) as *const u32).read_unaligned();
				v223 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v222 as u32));
				sta_u32(add64(v223, splat64(392u64 as u64)), v127, splat(0u32 as u32));
				v226 = (((v173 as u64)) as *const u32).read_unaligned();
				v227 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v226 as u32));
				sta_u32(add64(v227, splat64(396u64 as u64)), v127, splat(0u32 as u32));
				v230 = (((v173 as u64)) as *const u32).read_unaligned();
				v231 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v230 as u32));
				sta_u32(add64(v231, splat64(400u64 as u64)), v127, splat(0u32 as u32));
				v234 = (((v173 as u64)) as *const u32).read_unaligned();
				v235 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v234 as u32));
				sta_u32(add64(v235, splat64(404u64 as u64)), v127, splat(0u32 as u32));
				v238 = (((v173 as u64)) as *const u32).read_unaligned();
				v239 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v238 as u32));
				sta_u32(add64(v239, splat64(408u64 as u64)), v127, splat(0u32 as u32));
				v242 = (((v173 as u64)) as *const u32).read_unaligned();
				v243 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v242 as u32));
				sta_u32(add64(v243, splat64(412u64 as u64)), v127, splat(0u32 as u32));
				v246 = (((v173 as u64)) as *const u32).read_unaligned();
				v247 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v246 as u32));
				sta_u32(add64(v247, splat64(416u64 as u64)), v127, splat(0u32 as u32));
				v250 = (((v173 as u64)) as *const u32).read_unaligned();
				v251 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v250 as u32));
				sta_u32(add64(v251, splat64(420u64 as u64)), v127, splat(0u32 as u32));
				v254 = (((v173 as u64)) as *const u32).read_unaligned();
				v255 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v254 as u32));
				sta_u32(add64(v255, splat64(424u64 as u64)), v127, splat(0u32 as u32));
				v258 = (((v173 as u64)) as *const u32).read_unaligned();
				v259 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v258 as u32));
				sta_u32(add64(v259, splat64(428u64 as u64)), v127, splat(0u32 as u32));
				v262 = (((v173 as u64)) as *const u32).read_unaligned();
				v263 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v262 as u32));
				sta_u32(add64(v263, splat64(432u64 as u64)), v127, splat(0u32 as u32));
				v266 = (((v173 as u64)) as *const u32).read_unaligned();
				v267 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v266 as u32));
				sta_u32(add64(v267, splat64(436u64 as u64)), v127, splat(0u32 as u32));
				v270 = (((v173 as u64)) as *const u32).read_unaligned();
				v271 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v270 as u32));
				sta_u32(add64(v271, splat64(440u64 as u64)), v127, splat(0u32 as u32));
				v274 = (((v173 as u64)) as *const u32).read_unaligned();
				v275 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v274 as u32));
				sta_u32(add64(v275, splat64(444u64 as u64)), v127, splat(0u32 as u32));
				v278 = (((v173 as u64)) as *const u32).read_unaligned();
				v279 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v278 as u32));
				sta_u32(add64(v279, splat64(448u64 as u64)), v127, splat(0u32 as u32));
				v282 = (((v173 as u64)) as *const u32).read_unaligned();
				v283 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v282 as u32));
				sta_u32(add64(v283, splat64(452u64 as u64)), v127, splat(0u32 as u32));
				v286 = (((v173 as u64)) as *const u32).read_unaligned();
				v287 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v286 as u32));
				sta_u32(add64(v287, splat64(456u64 as u64)), v127, splat(0u32 as u32));
				v290 = (((v173 as u64)) as *const u32).read_unaligned();
				v291 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v290 as u32));
				sta_u32(add64(v291, splat64(460u64 as u64)), v127, splat(0u32 as u32));
				v294 = (((v173 as u64)) as *const u32).read_unaligned();
				v295 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v294 as u32));
				sta_u32(add64(v295, splat64(464u64 as u64)), v127, splat(0u32 as u32));
				v298 = (((v173 as u64)) as *const u32).read_unaligned();
				v299 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v298 as u32));
				sta_u32(add64(v299, splat64(468u64 as u64)), v127, splat(0u32 as u32));
				v302 = (((v173 as u64)) as *const u32).read_unaligned();
				v303 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, splat(v302 as u32));
				v304 = (((v80 as u64)) as *const u64).read_unaligned();
				v305 = (((v173 as u64)) as *const u32).read_unaligned();
				v306 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v304, splat(v305 as u32));
				v308 = lda_u64(add64(v306, splat64(24u64 as u64)), v127);
				v309 = (l64(v303)[first(&v127)] as u64);
				v310 = (l64(v308)[first(&v127)] as u64);
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v309, v310);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rel_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6dce802a5926271e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6de41175632ee2da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: u32;
	let mut v44: u32;
	let mut v41: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v42: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v80: R<1>;
	v0 = k;
	v6 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v22 = id71bf637ff8772eb(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v0, v19);
	(v24, v25, v26, v27) = (v0, splat(0u32 as u32), splat(v6 as u32), v8);
	'l1: loop {
		v28 = any(&v24);
		if v28 {
			v31 = clt_r(v25, splat(v22 as u32));
			v32 = and_r(v24, v31);
			v33 = any(&v32);
			if v33 {
				'b10: {
					v38 = v21.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v33 {
						if ((1u32 < v38)) {
							v41 = 1u32;
							'l11: loop {
								v42 = v41.wrapping_mul(2u32);
								if v33 {
									if ((v42 < v38)) {
										v41 = v42;
										continue 'l11;
									} else {
										v44 = v42;
										break 'b10;
									}
								} else {
									v44 = v42;
									break 'b10;
								}
							}
						} else {
							v44 = 1u32;
							break 'b10;
						}
					} else {
						v44 = 1u32;
						break 'b10;
					}
				}
				'b16: {
					v45 = bsl_r(v32, splat(v44 as u32), v26);
					v46 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v32, a3, 1u32, splat(64u32 as u32), splat(64u32 as u32));
					v48 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v32, a3, 1u32, mul_r(splat(8u32 as u32), v45), splat(64u32 as u32));
					v49 = ceq_r(v46, splat(4294967295u32 as u32));
					v52 = orr_r(v49, ceq_r(v48, splat(4294967295u32 as u32)));
					v53 = and_r(v32, v52);
					v54 = orr_r(v27, v53);
					v55 = bic_r(v32, v54);
					v56 = any(&v55);
					if v56 {
						ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, a1, v46, v48, v45, 8u32);
						v69 = i22c1c3052a9a329b(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, v19, v25);
						v71 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v69));
						v73 = add64(splat64(a1 as u64), cat_w(v71, R([vdupq_n_u32(0); 1])));
						{ let i = words1(v71); stj_u64(v55, cat_w(v46, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b16;
					} else {
						break 'b16;
					}
				}
				if v56 {
					v80 = bsl_r(v55, add_r(v25, splat(1u32 as u32)), v25);
					(v24, v25, v26, v27) = (v55, v80, v45, v54);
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

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e183b364c4d1b92(cx: Cx) {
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
	i7be06cee281fa7a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `src_diff`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e1e37dfc03f757f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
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
						i2e9fa213fa0f9296(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, a0, a1, v45, v46);
						v66 = fla(cx.fp as u64 + 29184, 80);
						cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v41, 80);
						break 'b11;
					} else {
						i84a67ddd2adaac82(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, v48, a1, v52, v57);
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
								v91 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 6912)) as *const u32).add(16 * r))));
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
			v24 = ifa22be8990f7bc25(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e3bf9378e775425(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = i809289ea87ed6e97(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i816c33d277760a36(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e7dd7dcb33ee1b2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v228: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v187: u64;
	let mut v241: bool;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v215: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: u64;
	let mut v253: u64;
	let mut v307: bool;
	let mut v297: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v281: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v360: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v329: R<1>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: u64;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: u64;
	let mut v319: u64;
	let mut v373: bool;
	let mut v363: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v347: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v426: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v395: R<1>;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v439: bool;
	let mut v429: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v413: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v492: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: u64;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: u64;
	let mut v451: u64;
	let mut v505: bool;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v479: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v548: R<2>;
	let mut v549: R<1>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v558: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v534: R<2>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v511: u64;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v516: u64;
	let mut v517: u64;
	let mut v571: bool;
	let mut v561: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v545: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v614: R<2>;
	let mut v615: R<1>;
	let mut v616: R<2>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v593: R<1>;
	let mut v594: R<2>;
	let mut v595: R<1>;
	let mut v598: R<2>;
	let mut v599: R<1>;
	let mut v600: R<2>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v573: R<1>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v576: R<2>;
	let mut v577: u64;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v582: u64;
	let mut v583: u64;
	let mut v629: bool;
	let mut v611: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v651: R<1>;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v658: R<2>;
	let mut v662: R<1>;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v634: R<2>;
	let mut v635: u64;
	let mut v636: R<1>;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: u64;
	let mut v641: u64;
	let mut v669: R<1>;
	v13 = k;
	v62 = (l64(a3)[first(&v13)] as u64);
	v64 = eq64(a3, splat64(v62 as u64));
	v65 = bic_r(v13, v64);
	v66 = any(&v65);
	if v66 {
		v68 = (cx.fp as u64 + 7936);
		v69 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v71 = (cx.fp as u64 + 37888);
		{ let f = [(v71 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v69 as u64) as *mut u8, 176); }
		{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v68 as u64) as *mut u8, 176); }
		v74 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
		v76 = ceq_r(v74, splat(4294967295u32 as u32));
		v77 = and_r(v13, v76);
		v78 = bic_r(v13, v77);
		v79 = any(&v78);
		if v79 {
			'b7: {
				v83 = (words1(v74)[first(&v78)] as u32);
				v84 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v78, a5, a3, v83);
				v86 = lda_u32(add64(a3, splat64(12u64 as u64)), v78);
				v91 = bsl_w(v78, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v74, v86), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v93 = lda_u32(add64(a3, splat64(16u64 as u64)), v78);
				v97 = bsl_w(v78, add64(splat64(a2 as u64), cat_w(mul_r(v74, v93), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v103 = mul64(cat_w(mul_r(v74, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v105 = bsl_w(v78, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v78, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v84), splat(16u32 as u32)), a28);
				v111 = lda_u32(a3, v78);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v78);
				v117 = cge_r(v110, v116);
				v118 = v117;
				v119 = bic_r(v78, v118);
				v120 = any(&v119);
				if v120 {
					v124 = lda_u32(add64(v107, splat64(360u64 as u64)), v119);
					v125 = cne_r(v124, splat(0u32 as u32));
					v126 = v125;
					v127 = bic_r(v119, v126);
					v129 = lda_u32(add64(v107, splat64(364u64 as u64)), v127);
					v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v117);
					v135 = v132;
					break 'b7;
				} else {
					v135 = v117;
					break 'b7;
				}
			}
			v136 = v135;
			v137 = and_r(v78, v136);
			v138 = orr_r(v77, v137);
			v139 = bic_r(v78, v138);
			v140 = any(&v139);
			if v140 {
				'b13: {
					v142 = add64(v97, splat64(16u64 as u64));
					v143 = lda_u32(v142, v139);
					v147 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v143.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v148 = and_r(v139, v147);
					v149 = any(&v148);
					if v149 {
						v152 = add64(v91, splat64(52u64 as u64));
						v153 = lda_u32(v152, v148);
						v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v148, v68, v153);
						v156 = lda_u32(add64(v154, splat64(324u64 as u64)), v148);
						v158 = lda_u32(add64(v97, splat64(12u64 as u64)), v148);
						v162 = add_r(v156, mul_r(splat(128u32 as u32), add_r(mul_r(v158, splat(8u32 as u32)), splat(0u32 as u32))));
						(v173, v174) = (v148, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v175 = any(&v173);
								if v175 {
									v191 = clt_r(v174, splat(32u32 as u32));
									v192 = and_r(v173, v191);
									v193 = any(&v192);
									if v193 {
										v197 = lda_u32(add64(v91, splat64(20u64 as u64)), v192);
										v198 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v192, v68, v197);
										v199 = mul_r(splat(4u32 as u32), v174);
										v202 = add64(v198, cat_w(add_r(splat(344u32 as u32), v199), R([vdupq_n_u32(0); 1])));
										v203 = lda_u32(v152, v192);
										v204 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v192, v68, v203);
										v208 = lda_u32(add64(v204, cat_w(add_r(v162, v199), R([vdupq_n_u32(0); 1]))), v192);
										sta_u32(v202, v192, v208);
										v210 = bic_r(v192, v138);
										v211 = any(&v210);
										if v211 {
											v215 = bsl_r(v210, add_r(v174, splat(1u32 as u32)), v174);
											(v173, v174) = (v210, v215);
											continue 'l12;
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							}
							v177 = bic_r(v148, v138);
							v178 = add64(v91, splat64(20u64 as u64));
							v179 = lda_u32(v178, v177);
							v180 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v177, v68, v179);
							v181 = (((base_on(&v177, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v182 = lda_u32(v178, v177);
							v183 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v177, v181, v182);
							v185 = lda_u64(add64(v183, splat64(24u64 as u64)), v177);
							v186 = (l64(v180)[first(&v177)] as u64);
							v187 = (l64(v185)[first(&v177)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v177, v186, v187);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v165 = lda_u32(v142, v139);
					v169 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v170 = and_r(v139, v169);
					v171 = any(&v170);
					if v171 {
						v218 = add64(v91, splat64(52u64 as u64));
						v219 = lda_u32(v218, v170);
						v220 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v170, v68, v219);
						v222 = lda_u32(add64(v220, splat64(324u64 as u64)), v170);
						v224 = lda_u32(add64(v97, splat64(12u64 as u64)), v170);
						v228 = add_r(v222, mul_r(splat(128u32 as u32), add_r(mul_r(v224, splat(8u32 as u32)), splat(1u32 as u32))));
						(v239, v240) = (v170, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v241 = any(&v239);
								if v241 {
									v257 = clt_r(v240, splat(32u32 as u32));
									v258 = and_r(v239, v257);
									v259 = any(&v258);
									if v259 {
										v263 = lda_u32(add64(v91, splat64(24u64 as u64)), v258);
										v264 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v258, v68, v263);
										v265 = mul_r(splat(4u32 as u32), v240);
										v268 = add64(v264, cat_w(add_r(splat(344u32 as u32), v265), R([vdupq_n_u32(0); 1])));
										v269 = lda_u32(v218, v258);
										v270 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v258, v68, v269);
										v274 = lda_u32(add64(v270, cat_w(add_r(v228, v265), R([vdupq_n_u32(0); 1]))), v258);
										sta_u32(v268, v258, v274);
										v276 = bic_r(v258, v138);
										v277 = any(&v276);
										if v277 {
											v281 = bsl_r(v276, add_r(v240, splat(1u32 as u32)), v240);
											(v239, v240) = (v276, v281);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v243 = bic_r(v170, v138);
							v244 = add64(v91, splat64(24u64 as u64));
							v245 = lda_u32(v244, v243);
							v246 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v243, v68, v245);
							v247 = (((base_on(&v243, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v248 = lda_u32(v244, v243);
							v249 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v243, v247, v248);
							v251 = lda_u64(add64(v249, splat64(24u64 as u64)), v243);
							v252 = (l64(v246)[first(&v243)] as u64);
							v253 = (l64(v251)[first(&v243)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v243, v252, v253);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v231 = lda_u32(v142, v139);
					v235 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v231.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v236 = and_r(v139, v235);
					v237 = any(&v236);
					if v237 {
						v284 = add64(v91, splat64(52u64 as u64));
						v285 = lda_u32(v284, v236);
						v286 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v236, v68, v285);
						v288 = lda_u32(add64(v286, splat64(324u64 as u64)), v236);
						v290 = lda_u32(add64(v97, splat64(12u64 as u64)), v236);
						v294 = add_r(v288, mul_r(splat(128u32 as u32), add_r(mul_r(v290, splat(8u32 as u32)), splat(2u32 as u32))));
						(v305, v306) = (v236, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v307 = any(&v305);
								if v307 {
									v323 = clt_r(v306, splat(32u32 as u32));
									v324 = and_r(v305, v323);
									v325 = any(&v324);
									if v325 {
										v329 = lda_u32(add64(v91, splat64(28u64 as u64)), v324);
										v330 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v324, v68, v329);
										v331 = mul_r(splat(4u32 as u32), v306);
										v334 = add64(v330, cat_w(add_r(splat(344u32 as u32), v331), R([vdupq_n_u32(0); 1])));
										v335 = lda_u32(v284, v324);
										v336 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v324, v68, v335);
										v340 = lda_u32(add64(v336, cat_w(add_r(v294, v331), R([vdupq_n_u32(0); 1]))), v324);
										sta_u32(v334, v324, v340);
										v342 = bic_r(v324, v138);
										v343 = any(&v342);
										if v343 {
											v347 = bsl_r(v342, add_r(v306, splat(1u32 as u32)), v306);
											(v305, v306) = (v342, v347);
											continue 'l32;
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
							v309 = bic_r(v236, v138);
							v310 = add64(v91, splat64(28u64 as u64));
							v311 = lda_u32(v310, v309);
							v312 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v309, v68, v311);
							v313 = (((base_on(&v309, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v314 = lda_u32(v310, v309);
							v315 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v309, v313, v314);
							v317 = lda_u64(add64(v315, splat64(24u64 as u64)), v309);
							v318 = (l64(v312)[first(&v309)] as u64);
							v319 = (l64(v317)[first(&v309)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v309, v318, v319);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v297 = lda_u32(v142, v139);
					v301 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v297.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v302 = and_r(v139, v301);
					v303 = any(&v302);
					if v303 {
						v350 = add64(v91, splat64(52u64 as u64));
						v351 = lda_u32(v350, v302);
						v352 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v302, v68, v351);
						v354 = lda_u32(add64(v352, splat64(324u64 as u64)), v302);
						v356 = lda_u32(add64(v97, splat64(12u64 as u64)), v302);
						v360 = add_r(v354, mul_r(splat(128u32 as u32), add_r(mul_r(v356, splat(8u32 as u32)), splat(3u32 as u32))));
						(v371, v372) = (v302, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v373 = any(&v371);
								if v373 {
									v389 = clt_r(v372, splat(32u32 as u32));
									v390 = and_r(v371, v389);
									v391 = any(&v390);
									if v391 {
										v395 = lda_u32(add64(v91, splat64(32u64 as u64)), v390);
										v396 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v390, v68, v395);
										v397 = mul_r(splat(4u32 as u32), v372);
										v400 = add64(v396, cat_w(add_r(splat(344u32 as u32), v397), R([vdupq_n_u32(0); 1])));
										v401 = lda_u32(v350, v390);
										v402 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v390, v68, v401);
										v406 = lda_u32(add64(v402, cat_w(add_r(v360, v397), R([vdupq_n_u32(0); 1]))), v390);
										sta_u32(v400, v390, v406);
										v408 = bic_r(v390, v138);
										v409 = any(&v408);
										if v409 {
											v413 = bsl_r(v408, add_r(v372, splat(1u32 as u32)), v372);
											(v371, v372) = (v408, v413);
											continue 'l43;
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
							v375 = bic_r(v302, v138);
							v376 = add64(v91, splat64(32u64 as u64));
							v377 = lda_u32(v376, v375);
							v378 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v375, v68, v377);
							v379 = (((base_on(&v375, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v380 = lda_u32(v376, v375);
							v381 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v375, v379, v380);
							v383 = lda_u64(add64(v381, splat64(24u64 as u64)), v375);
							v384 = (l64(v378)[first(&v375)] as u64);
							v385 = (l64(v383)[first(&v375)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v375, v384, v385);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v363 = lda_u32(v142, v139);
					v367 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v363.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v368 = and_r(v139, v367);
					v369 = any(&v368);
					if v369 {
						v416 = add64(v91, splat64(52u64 as u64));
						v417 = lda_u32(v416, v368);
						v418 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v368, v68, v417);
						v420 = lda_u32(add64(v418, splat64(324u64 as u64)), v368);
						v422 = lda_u32(add64(v97, splat64(12u64 as u64)), v368);
						v426 = add_r(v420, mul_r(splat(128u32 as u32), add_r(mul_r(v422, splat(8u32 as u32)), splat(4u32 as u32))));
						(v437, v438) = (v368, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v439 = any(&v437);
								if v439 {
									v455 = clt_r(v438, splat(32u32 as u32));
									v456 = and_r(v437, v455);
									v457 = any(&v456);
									if v457 {
										v461 = lda_u32(add64(v91, splat64(36u64 as u64)), v456);
										v462 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v456, v68, v461);
										v463 = mul_r(splat(4u32 as u32), v438);
										v466 = add64(v462, cat_w(add_r(splat(344u32 as u32), v463), R([vdupq_n_u32(0); 1])));
										v467 = lda_u32(v416, v456);
										v468 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v456, v68, v467);
										v472 = lda_u32(add64(v468, cat_w(add_r(v426, v463), R([vdupq_n_u32(0); 1]))), v456);
										sta_u32(v466, v456, v472);
										v474 = bic_r(v456, v138);
										v475 = any(&v474);
										if v475 {
											v479 = bsl_r(v474, add_r(v438, splat(1u32 as u32)), v438);
											(v437, v438) = (v474, v479);
											continue 'l54;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							}
							v441 = bic_r(v368, v138);
							v442 = add64(v91, splat64(36u64 as u64));
							v443 = lda_u32(v442, v441);
							v444 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v441, v68, v443);
							v445 = (((base_on(&v441, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v446 = lda_u32(v442, v441);
							v447 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v441, v445, v446);
							v449 = lda_u64(add64(v447, splat64(24u64 as u64)), v441);
							v450 = (l64(v444)[first(&v441)] as u64);
							v451 = (l64(v449)[first(&v441)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v441, v450, v451);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v429 = lda_u32(v142, v139);
					v433 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v429.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v434 = and_r(v139, v433);
					v435 = any(&v434);
					if v435 {
						v482 = add64(v91, splat64(52u64 as u64));
						v483 = lda_u32(v482, v434);
						v484 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v434, v68, v483);
						v486 = lda_u32(add64(v484, splat64(324u64 as u64)), v434);
						v488 = lda_u32(add64(v97, splat64(12u64 as u64)), v434);
						v492 = add_r(v486, mul_r(splat(128u32 as u32), add_r(mul_r(v488, splat(8u32 as u32)), splat(5u32 as u32))));
						(v503, v504) = (v434, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v505 = any(&v503);
								if v505 {
									v521 = clt_r(v504, splat(32u32 as u32));
									v522 = and_r(v503, v521);
									v523 = any(&v522);
									if v523 {
										v527 = lda_u32(add64(v91, splat64(40u64 as u64)), v522);
										v528 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v522, v68, v527);
										v529 = mul_r(splat(4u32 as u32), v504);
										v532 = add64(v528, cat_w(add_r(splat(344u32 as u32), v529), R([vdupq_n_u32(0); 1])));
										v533 = lda_u32(v482, v522);
										v534 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v522, v68, v533);
										v538 = lda_u32(add64(v534, cat_w(add_r(v492, v529), R([vdupq_n_u32(0); 1]))), v522);
										sta_u32(v532, v522, v538);
										v540 = bic_r(v522, v138);
										v541 = any(&v540);
										if v541 {
											v545 = bsl_r(v540, add_r(v504, splat(1u32 as u32)), v504);
											(v503, v504) = (v540, v545);
											continue 'l65;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								} else {
									break 'b75;
								}
							}
							v507 = bic_r(v434, v138);
							v508 = add64(v91, splat64(40u64 as u64));
							v509 = lda_u32(v508, v507);
							v510 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v507, v68, v509);
							v511 = (((base_on(&v507, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v512 = lda_u32(v508, v507);
							v513 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v507, v511, v512);
							v515 = lda_u64(add64(v513, splat64(24u64 as u64)), v507);
							v516 = (l64(v510)[first(&v507)] as u64);
							v517 = (l64(v515)[first(&v507)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v507, v516, v517);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v495 = lda_u32(v142, v139);
					v499 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v495.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v500 = and_r(v139, v499);
					v501 = any(&v500);
					if v501 {
						v548 = add64(v91, splat64(52u64 as u64));
						v549 = lda_u32(v548, v500);
						v550 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v500, v68, v549);
						v552 = lda_u32(add64(v550, splat64(324u64 as u64)), v500);
						v554 = lda_u32(add64(v97, splat64(12u64 as u64)), v500);
						v558 = add_r(v552, mul_r(splat(128u32 as u32), add_r(mul_r(v554, splat(8u32 as u32)), splat(6u32 as u32))));
						(v569, v570) = (v500, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v571 = any(&v569);
								if v571 {
									v587 = clt_r(v570, splat(32u32 as u32));
									v588 = and_r(v569, v587);
									v589 = any(&v588);
									if v589 {
										v593 = lda_u32(add64(v91, splat64(44u64 as u64)), v588);
										v594 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v588, v68, v593);
										v595 = mul_r(splat(4u32 as u32), v570);
										v598 = add64(v594, cat_w(add_r(splat(344u32 as u32), v595), R([vdupq_n_u32(0); 1])));
										v599 = lda_u32(v548, v588);
										v600 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v588, v68, v599);
										v604 = lda_u32(add64(v600, cat_w(add_r(v558, v595), R([vdupq_n_u32(0); 1]))), v588);
										sta_u32(v598, v588, v604);
										v606 = bic_r(v588, v138);
										v607 = any(&v606);
										if v607 {
											v611 = bsl_r(v606, add_r(v570, splat(1u32 as u32)), v570);
											(v569, v570) = (v606, v611);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v573 = bic_r(v500, v138);
							v574 = add64(v91, splat64(44u64 as u64));
							v575 = lda_u32(v574, v573);
							v576 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v573, v68, v575);
							v577 = (((base_on(&v573, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v578 = lda_u32(v574, v573);
							v579 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v573, v577, v578);
							v581 = lda_u64(add64(v579, splat64(24u64 as u64)), v573);
							v582 = (l64(v576)[first(&v573)] as u64);
							v583 = (l64(v581)[first(&v573)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v573, v582, v583);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v561 = lda_u32(v142, v139);
				v565 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v561.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v566 = and_r(v139, v565);
				v567 = any(&v566);
				if v567 {
					v614 = add64(v91, splat64(52u64 as u64));
					v615 = lda_u32(v614, v566);
					v616 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v566, v68, v615);
					v618 = lda_u32(add64(v616, splat64(324u64 as u64)), v566);
					v620 = lda_u32(add64(v97, splat64(12u64 as u64)), v566);
					v624 = add_r(v618, mul_r(splat(128u32 as u32), add_r(mul_r(v620, splat(8u32 as u32)), splat(7u32 as u32))));
					(v627, v628) = (v566, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v629 = any(&v627);
							if v629 {
								v645 = clt_r(v628, splat(32u32 as u32));
								v646 = and_r(v627, v645);
								v647 = any(&v646);
								if v647 {
									v651 = lda_u32(add64(v91, splat64(48u64 as u64)), v646);
									v652 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v646, v68, v651);
									v653 = mul_r(splat(4u32 as u32), v628);
									v656 = add64(v652, cat_w(add_r(splat(344u32 as u32), v653), R([vdupq_n_u32(0); 1])));
									v657 = lda_u32(v614, v646);
									v658 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v646, v68, v657);
									v662 = lda_u32(add64(v658, cat_w(add_r(v624, v653), R([vdupq_n_u32(0); 1]))), v646);
									sta_u32(v656, v646, v662);
									v664 = bic_r(v646, v138);
									v665 = any(&v664);
									if v665 {
										v669 = bsl_r(v664, add_r(v628, splat(1u32 as u32)), v628);
										(v627, v628) = (v664, v669);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v631 = bic_r(v566, v138);
						v632 = add64(v91, splat64(48u64 as u64));
						v633 = lda_u32(v632, v631);
						v634 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v631, v68, v633);
						v635 = (((base_on(&v631, (v68 as u64)) as u64)) as *const u64).read_unaligned();
						v636 = lda_u32(v632, v631);
						v637 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v631, v635, v636);
						v639 = lda_u64(add64(v637, splat64(24u64 as u64)), v631);
						v640 = (l64(v634)[first(&v631)] as u64);
						v641 = (l64(v639)[first(&v631)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v631, v640, v641);
						return ;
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
	} else {
		ic7858bf76c1b3d14(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v62, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `probe_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e7ea8fad1b09a3f(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v67: u64;
	let mut v73: u32;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v99: R<1>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v146: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v152: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v183: u32;
	let mut v281: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v188: R<1>;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v205: u32;
	let mut v206: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v209: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v265: u32;
	let mut v266: u32;
	let mut v232: u32;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v25 = 0u32;
	(v27, v28, v29, v30, v31, v32) = (v0, v2, splat(v25 as u32), splat(v25 as u32), splat(v25 as u32), splat(v25 as u32));
	'l1: loop {
		(v34, v35, v36) = (v27, v28, v29);
		'l2: loop {
			'b7: {
				v37 = any(&v34);
				if v37 {
					'b8: {
						v43 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
						v44 = (v43 == 3u32);
						if v44 {
							v48 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v50 = bsl_r(v34, splat(if ((v48 != 0u32)) { u32::MAX } else { 0 }), splat(if v44 { u32::MAX } else { 0 }));
							v53 = v50;
							break 'b8;
						} else {
							v53 = splat(if v44 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v54 = v53;
					v55 = and_r(v34, v54);
					v56 = any(&v55);
					if v56 {
						'b23: {
							v58 = a0.wrapping_add(324u64);
							v59 = (((v58 as u64)) as *const u32).read_unaligned();
							v60 = v59.wrapping_sub(1u32);
							v61 = a0.wrapping_add(184u64);
							v63 = (((v61.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v64 = v63.wrapping_add(v60);
							v65 = (((v61 as u64)) as *const u64).read_unaligned();
							v67 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v73 = (((v65.wrapping_add(((v67.wrapping_add(((4u32.wrapping_mul(v60) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v58 as u64)) as *mut u32).write_unaligned(v73);
							v76 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
							v77 = ifeb0949c5b49df6d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v55, splat64(a0 as u64), splat64(v61 as u64), splat(v64 as u32), splat(v76 as u32));
							v79 = cne_r(v77, splat((0i64 as i32) as u32));
							v80 = and_r(v55, v79);
							v81 = bic_r(v55, v80);
							v82 = bic_r(v81, v35);
							v83 = any(&v82);
							if v83 {
								v87 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
								v89 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
								v90 = ia93bcc007de71f3c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v82, splat64(a0 as u64), splat(v87 as u32), splat(v89 as u32), splat64(v61 as u64), splat(v64 as u32));
								v91 = v90;
								v92 = and_r(v82, v91);
								v93 = bsl_r(v92, splat(v64 as u32), v36);
								v94 = orr_r(v35, v92);
								(v97, v98) = (v94, v93);
								break 'b23;
							} else {
								(v97, v98) = (v35, v36);
								break 'b23;
							}
						}
						v99 = bic_r(v55, v97);
						(v34, v35, v36) = (v99, v97, v98);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v39 = bic_r(v27, v35);
				v40 = any(&v39);
				if v40 {
					'b20: {
						if v40 {
							v129 = a0.wrapping_add(324u64);
							v130 = (((v129 as u64)) as *const u32).read_unaligned();
							v131 = a0.wrapping_add(328u64);
							v132 = (((v131 as u64)) as *const u32).read_unaligned();
							if ((v130 < v132)) {
								(v111, v112, v113, v114, v115, v116) = (v39, v30, v31, v32, v35, v36);
								'l24: loop {
									'b31: {
										v117 = a0.wrapping_add(316u64);
										v118 = (((base_on(&v111, (v117 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v118 == 1u32)) {
											v139 = (((base_on(&v111, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v141 = (((base_on(&v111, (a0.wrapping_add(320u64) as u64)) as u64)) as *const u32).read_unaligned();
											v142 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
											v143 = ie4b2dc1641d93749(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v111, splat64(v139 as u64), 0u32, splat(v141 as u32), splat(v142 as u32));
											v144 = bsl_r(v111, v143, v112);
											(v149, v150, v151) = (v144, v113, v114);
											break 'b31;
										} else {
											'b38: {
												v146 = (((base_on(&v111, (v117 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v146 == 4u32)) {
													v171 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
													v173 = (((base_on(&v111, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
													v175 = (((base_on(&v111, (a0.wrapping_add(336u64) as u64)) as u64)) as *const u32).read_unaligned();
													v180 = (((base_on(&v111, (v173.wrapping_add(((v175.wrapping_add(4u32.wrapping_mul(v171)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v181 = bsl_r(v111, splat(v180 as u32), v113);
													(v186, v187) = (v181, v114);
													break 'b38;
												} else {
													'b44: {
														v183 = (((base_on(&v111, (v117 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v183 == 5u32)) {
															v190 = a0.wrapping_add(184u64);
															v192 = (((base_on(&v111, (v190.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
															v194 = (((base_on(&v111, (v190.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
															v196 = (((base_on(&v111, (a0.wrapping_add(336u64) as u64)) as u64)) as *const u32).read_unaligned();
															v198 = v194.wrapping_add(((v196 as u64)));
															v199 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
															v200 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v111, splat64(v198 as u64), splat(v199 as u32));
															v203 = bsl_r(v111, add_r(splat(v192 as u32), (lo::<1, 2>(v200))), v114);
															v208 = v203;
															break 'b44;
														} else {
															v205 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
															v206 = bsl_r(v111, splat(v205 as u32), v114);
															v208 = v206;
															break 'b44;
														}
													}
													v209 = bsl_r(v111, v208, v113);
													(v186, v187) = (v209, v208);
													break 'b38;
												}
											}
											v188 = bsl_r(v111, v186, v112);
											(v149, v150, v151) = (v188, v186, v187);
											break 'b31;
										}
									}
									'b43: {
										v152 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v111) { (((v129 as u64)) as *mut u32).write_unaligned(v152.wrapping_add(1u32)); }
										v155 = a0.wrapping_add(184u64);
										v157 = (((base_on(&v111, (v155.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v158 = clt_r(v149, splat(v157 as u32));
										v159 = v158;
										v160 = bic_r(v111, v159);
										v162 = (((base_on(&v160, (v155.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v165 = orr_r(v158, cge_r(v149, splat(v162 as u32)));
										v166 = and_r(v111, v165);
										v167 = bic_r(v111, v166);
										v168 = bic_r(v167, v115);
										v169 = any(&v168);
										if v169 {
											'b45: {
												v211 = (((v117 as u64)) as *const u32).read_unaligned();
												v212 = (v211 == 0u32);
												if v212 {
													v221 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
													v222 = ifeb0949c5b49df6d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v168, splat64(a0 as u64), splat64(v155 as u64), v149, splat(v221 as u32));
													v224 = bsl_r(v168, cne_r(v222, splat((0i64 as i32) as u32)), splat(if v212 { u32::MAX } else { 0 }));
													v227 = v224;
													break 'b45;
												} else {
													v227 = splat(if v212 { u32::MAX } else { 0 });
													break 'b45;
												}
											}
											'b52: {
												v228 = v227;
												v229 = and_r(v168, v228);
												v230 = any(&v229);
												if v230 {
													v232 = (((v131 as u64)) as *const u32).read_unaligned();
													(((v129 as u64)) as *mut u32).write_unaligned(v232);
													v234 = orr_r(v166, v229);
													v237 = v234;
													break 'b52;
												} else {
													v237 = v166;
													break 'b52;
												}
											}
											v238 = bic_r(v168, v237);
											v239 = bic_r(v238, v115);
											v240 = any(&v239);
											if v240 {
												v243 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
												v244 = ifeb0949c5b49df6d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v239, splat64(a0 as u64), splat64(v155 as u64), v149, splat(v243 as u32));
												v246 = cne_r(v244, splat((0i64 as i32) as u32));
												v247 = and_r(v239, v246);
												v248 = orr_r(v237, v247);
												v249 = bic_r(v239, v248);
												v250 = bic_r(v249, v115);
												v251 = any(&v250);
												if v251 {
													v255 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v257 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
													v258 = ia93bcc007de71f3c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v250, splat64(a0 as u64), splat(v255 as u32), splat(v257 as u32), splat64(v155 as u64), v149);
													v259 = v258;
													v260 = and_r(v250, v259);
													v261 = bsl_r(v260, v149, v116);
													v262 = orr_r(v115, v260);
													(v215, v216) = (v262, v261);
													break 'b43;
												} else {
													(v215, v216) = (v115, v116);
													break 'b43;
												}
											} else {
												(v215, v216) = (v115, v116);
												break 'b43;
											}
										} else {
											(v215, v216) = (v115, v116);
											break 'b43;
										}
									}
									v217 = bic_r(v111, v215);
									v218 = any(&v217);
									if v218 {
										v265 = (((v129 as u64)) as *const u32).read_unaligned();
										v266 = (((v131 as u64)) as *const u32).read_unaligned();
										if ((v265 < v266)) {
											(v111, v112, v113, v114, v115, v116) = (v217, v149, v150, v151, v215, v216);
											continue 'l24;
										} else {
											(v121, v122, v123, v124, v125) = (v215, v216, v149, v150, v151);
											break 'b20;
										}
									} else {
										(v121, v122, v123, v124, v125) = (v215, v216, v149, v150, v151);
										break 'b20;
									}
								}
							} else {
								(v121, v122, v123, v124, v125) = (v35, v36, v30, v31, v32);
								break 'b20;
							}
						} else {
							(v121, v122, v123, v124, v125) = (v35, v36, v30, v31, v32);
							break 'b20;
						}
					}
					v126 = bic_r(v39, v121);
					v127 = any(&v126);
					if v127 {
						v272 = a0.wrapping_add(312u64);
						v273 = (((v272 as u64)) as *const u32).read_unaligned();
						if ((v273 == 4294967295u32)) {
							v277 = bsl_r(v126, splat(4294967295u32 as u32), v122);
							v278 = orr_r(v121, v126);
							(v103, v104, v105, v106, v107) = (v278, v277, v123, v124, v125);
							break 'b15;
						} else {
							if v127 {
								v281 = (((v272 as u64)) as *const u32).read_unaligned();
								i218e1065d07e25bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v126, splat64(a0 as u64), splat(v281 as u32));
								(v103, v104, v105, v106, v107) = (v121, v122, v123, v124, v125);
								break 'b15;
							} else {
								(v103, v104, v105, v106, v107) = (v121, v122, v123, v124, v125);
								break 'b15;
							}
						}
					} else {
						(v103, v104, v105, v106, v107) = (v121, v122, v123, v124, v125);
						break 'b15;
					}
				} else {
					(v103, v104, v105, v106, v107) = (v35, v36, v30, v31, v32);
					break 'b15;
				}
			}
			v108 = bic_r(v27, v103);
			v109 = any(&v108);
			if v109 {
				(v27, v28, v29, v30, v31, v32) = (v108, v103, v104, v105, v106, v107);
				continue 'l1;
			} else {
				return v104;
			}
		}
	}
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e9f6fb85fd3c399(cx: Cx) {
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
	i0d08e756203ceb57(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ec7263f7c497cc1(cx: Cx) {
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
	i47aee982d5802e09(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ed24f5ceb01877d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i7b72187201ce6920(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = icd4ac77154bdb5d9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i1f963d8acda8bbf8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `runs_claim`, called.
pub(super) unsafe fn i58460acb6f53e4a7(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	'b5: {
		v3 = k;
		v8 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v10 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v11 = (words2(v10)[first(&v3) & 7] as u32);
		v12 = v11.wrapping_add(a1);
		if ((v12 > v8)) {
			'b6: {
				v15 = a0.wrapping_add(340u64);
				if ((v11 > v8)) {
					v21 = v11;
					break 'b6;
				} else {
					v21 = v8;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let x = (v12.wrapping_sub(v21) as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			v25 = 4294967295u32;
			break 'b5;
		} else {
			v25 = v11;
			break 'b5;
		}
	}
	return v25;
}

/// `text_hex`, called.
pub(super) unsafe fn i590363a5beddabe4(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<2>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, 0u64, v17);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v39, v4);
								(v76, v77, v78) = (v69, v40, 4294967295u32);
								break 'b20;
							} else {
								v71 = v40.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v39, v4);
									(v76, v77, v78) = (v82, v73, 4294967295u32);
									break 'b20;
								} else {
									(v76, v77, v78) = (v39, v73, v41);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v76, v77, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v77, v78);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v77, v78);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v77, v78);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v11, 0u64, v17);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `consolidate_rowsout_inner`, called.
pub(super) unsafe fn i59b1e02a9965fdad(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v82: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v110: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v216: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v219: R<4>;
	let mut v221: R<4>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(105984);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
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
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v114 = fla((cx.fp as u64).wrapping_add(26624), 208);
				i3c31f9e0ff724fbb(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v68, v71, true);
				v116 = fla((cx.fp as u64).wrapping_add(108544), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(108544), &v101, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v101, 208);
				v119 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v121);
				v123 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v125 = fla((cx.fp as u64).wrapping_add(35328), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v122, v124);
				v127 = fla((cx.fp as u64).wrapping_add(92160), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(92160), &v101, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v101, 64);
				v130 = (((v120 as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v130);
				v132 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v134 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v134);
				v136 = fla((cx.fp as u64).wrapping_add(89088), 64);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
				v138 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v101);
				v141 = fla((cx.fp as u64).wrapping_add(40960), 104);
				i7146784786cd6205(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, splat64(v135 as u64), v113, v140);
				v143 = fla((cx.fp as u64).wrapping_add(114688), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(114688), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
				v147 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(0u64 as u64)), v101);
				v151 = clt_r(v82, v149);
				v152 = and_r(v101, v151);
				v153 = any(&v152);
				if v153 {
					if8dc214d71a45e48(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v152, v113, v119, v82);
					i5496266834441876(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v152, v113, v119, v82);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v160 = fla((cx.fp as u64).wrapping_add(44288), 216);
				i0aa838d96cab103d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
				v162 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(104448), &v101, 216);
				v164 = ld_u32(((cx.fp as u64).wrapping_add(44288)) as *const u8, iota(0), 216);
				v165 = fla((cx.fp as u64).wrapping_add(51200), 216);
				i0aa838d96cab103d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
				cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(104448), &v101, 216);
				v169 = ld_u32(((cx.fp as u64).wrapping_add(51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v170 = add_r(v164, v169);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
				v172 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(4u64 as u64)), v101);
				v177 = clt_r(v82, mul_r(v170, v174));
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					v181 = fla((cx.fp as u64).wrapping_add(58112), 472);
					i46422d0955d41c87(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, v113, splat64(v131 as u64));
					v183 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(58112), (cx.fp as u64).wrapping_add(125952), &v178, 472);
					idaacf2ccc79a02c0(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, splat64(v131 as u64), v132, v181, v82);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v188 = fla((cx.fp as u64).wrapping_add(20152), 208);
			v189 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 208);
			v190 = iea22d3136f54a87d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v189);
			cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
			v192 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
			v194 = lda_u32(add64(v192, splat64(4u64 as u64)), v101);
			v197 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v194, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v199, v200) = (v101, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v201 = any(&v199);
					if v201 {
						v210 = clt_r(v200, v197);
						v211 = and_r(v199, v210);
						v212 = any(&v211);
						if v212 {
							v216 = bsl_r(v211, mul_r(v200, splat(2u32 as u32)), v200);
							(v199, v200) = (v211, v216);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v205 = clt_r(v82, mul_r(v190, v200));
				v206 = and_r(v101, v205);
				v207 = any(&v206);
				if v207 {
					v219 = fla((cx.fp as u64).wrapping_add(73216), 472);
					i46422d0955d41c87(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v206, v113, splat64(v131 as u64));
					v221 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(73216), (cx.fp as u64).wrapping_add(125952), &v206, 472);
					ib16be536a8bc143b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v206, v113, splat64(v131 as u64), v219, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `ch_lower`, called.
pub(super) unsafe fn i59b279878e6bc168(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: R<2>) -> R<2> {
	let mut v23: R<2>;
	let mut v31: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: u32;
	let mut v80: i64;
	let mut v81: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v84: R<2>;
	let mut v95: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: i64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v258: R<2>;
	let mut v259: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v263: bool;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v216: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v400: R<2>;
	let mut v401: u32;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v413: bool;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v291: u32;
	let mut v292: u32;
	let mut v293: R<2>;
	let mut v295: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v386: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v428: bool;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v345: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v383: u32;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v1107: R<2>;
	let mut v1108: bool;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v358: u32;
	let mut v359: R<2>;
	let mut v364: u32;
	let mut v365: R<2>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v372: u32;
	let mut v373: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v1112: R<2>;
	let mut v1118: R<2>;
	let mut v1124: R<2>;
	let mut v1130: R<2>;
	let mut v1136: R<2>;
	let mut v1142: R<2>;
	let mut v1148: R<2>;
	let mut v1154: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v1165: R<2>;
	let mut v1166: bool;
	let mut v477: R<2>;
	let mut v478: R<4>;
	let mut v480: R<4>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: R<2>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v457: R<4>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v464: R<4>;
	let mut v466: R<2>;
	let mut v469: R<4>;
	let mut v470: R<2>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v1169: R<2>;
	let mut v1175: R<2>;
	let mut v1181: R<2>;
	let mut v1187: R<2>;
	let mut v1193: R<2>;
	let mut v1199: R<2>;
	let mut v1205: R<2>;
	let mut v1211: R<2>;
	let mut v1212: u32;
	let mut v1213: R<2>;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v498: R<2>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v505: R<2>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v516: R<2>;
	let mut v1216: bool;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: u32;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1227: bool;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1220: R<2>;
	let mut v548: bool;
	let mut v1230: R<2>;
	let mut v1232: R<2>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1237: bool;
	let mut v1221: R<2>;
	let mut v1222: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v1240: R<4>;
	let mut v1241: R<4>;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1245: R<2>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1250: bool;
	let mut v1253: R<2>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1334: R<2>;
	let mut v1339: R<2>;
	let mut v564: R<4>;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v1259: R<4>;
	let mut v1260: R<2>;
	let mut v1262: R<2>;
	let mut v1263: R<2>;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v1266: R<2>;
	let mut v1267: R<2>;
	let mut v1270: R<2>;
	let mut v1273: R<2>;
	let mut v1274: R<2>;
	let mut v1277: R<2>;
	let mut v1278: R<2>;
	let mut v1279: R<2>;
	let mut v1280: R<2>;
	let mut v1256: R<2>;
	let mut v1257: bool;
	let mut v575: R<4>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1284: R<2>;
	let mut v1285: R<2>;
	let mut v1286: R<2>;
	let mut v1288: R<2>;
	let mut v1289: R<2>;
	let mut v1290: R<2>;
	let mut v1291: R<2>;
	let mut v1292: R<2>;
	let mut v1293: bool;
	let mut v1329: u32;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v1297: R<2>;
	let mut v1299: R<2>;
	let mut v1305: R<2>;
	let mut v1311: R<2>;
	let mut v1313: R<4>;
	let mut v1314: R<4>;
	let mut v1319: R<2>;
	let mut v1321: R<4>;
	let mut v1322: R<4>;
	let mut v600: R<4>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v606: R<2>;
	let mut v615: u32;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v1104: u32;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v648: R<2>;
	let mut v649: u32;
	let mut v650: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v651: bool;
	let mut v670: bool;
	let mut v653: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v674: R<2>;
	let mut v677: R<2>;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v739: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: bool;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v753: R<2>;
	let mut v783: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v686: u64;
	let mut v687: u32;
	let mut v689: bool;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v773: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v692: u32;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v780: R<2>;
	let mut v774: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v862: R<2>;
	let mut v865: R<2>;
	let mut v801: R<2>;
	let mut v807: R<2>;
	let mut v809: R<4>;
	let mut v814: R<2>;
	let mut v820: R<2>;
	let mut v822: R<4>;
	let mut v824: R<2>;
	let mut v830: R<2>;
	let mut v832: R<4>;
	let mut v837: R<2>;
	let mut v839: R<4>;
	let mut v840: R<4>;
	let mut v845: R<2>;
	let mut v960: R<2>;
	let mut v961: u32;
	let mut v962: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v781: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v963: bool;
	let mut v705: u32;
	let mut v871: R<4>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v879: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v965: R<2>;
	let mut v886: R<4>;
	let mut v887: R<4>;
	let mut v888: R<2>;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v987: R<4>;
	let mut v988: R<2>;
	let mut v989: R<4>;
	let mut v990: R<4>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v994: R<2>;
	let mut v996: R<2>;
	let mut v998: R<4>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
	let mut v968: R<2>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v945: R<2>;
	let mut v948: R<2>;
	let mut v1006: R<4>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1017: R<2>;
	let mut v1019: R<4>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v898: R<4>;
	let mut v899: R<4>;
	let mut v900: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: bool;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v958: R<2>;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1071: bool;
	let mut v1027: R<2>;
	let mut v1029: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1040: R<2>;
	let mut v1046: R<2>;
	let mut v1048: R<4>;
	let mut v1049: R<4>;
	let mut v1054: R<2>;
	let mut v1056: R<4>;
	let mut v1057: R<4>;
	let mut v1062: R<2>;
	let mut v1063: bool;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: bool;
	let mut v1075: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: bool;
	let mut v1101: u32;
	let mut v922: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v936: R<2>;
	let mut v939: R<2>;
	let mut v1084: R<2>;
	let mut v1087: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v1088: bool;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1095: R<2>;
	let mut v1098: R<2>;
	'b4: {
		v23 = k;
		v31 = 0u32;
		v50 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v53 = i88590947385f68fa(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v23, a0, a2);
		v55 = ceq_r(v53, splat(4294967295u32 as u32));
		v56 = and_r(v23, v55);
		v57 = bic_r(v23, v56);
		v58 = any(&v57);
		if v58 {
			v60 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v50, a2);
			v61 = fla((cx.fp as u64).wrapping_add(25856), 80);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v60);
			v63 = fla((cx.fp as u64).wrapping_add(37888), 80);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v57, 80);
			v65 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, v61, a2, splat(0u32 as u32));
			v66 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v50, a2);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v66);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v57, 80);
			v69 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, v61, a2, splat(1u32 as u32));
			v70 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v50, a2);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v70);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v57, 80);
			v73 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, v61, a2, splat(2u32 as u32));
			v74 = id433e7632e75c61a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, a1, v65, v69);
			v76 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 as i64);
			v79 = (((a1.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 as i64);
			v81 = i09247d24bb84c7d5(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, v65, v69, true, (0i64 as i64), (0i64 as i64));
			(v86, v87, v88, v89, v90, v91, v92, v93, v94) = (v57, v81, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v95 = any(&v86);
					if v95 {
						v172 = cne_r(v87, splat(4294967295u32 as u32));
						v173 = and_r(v86, v172);
						v174 = any(&v173);
						if v174 {
							'b14: {
								v177 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v52, v87);
								v178 = fla((cx.fp as u64).wrapping_add(33536), 80);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v177);
								v180 = fla((cx.fp as u64).wrapping_add(45568), 80);
								cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v173, 80);
								v182 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, v178, v87, splat(2u32 as u32));
								v183 = bsl_w(v173, v182, v88);
								v184 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v52, v87);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v184);
								cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v173, 80);
								v187 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, v178, v87, splat(3u32 as u32));
								v188 = bsl_w(v173, v187, v89);
								v189 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v90);
								v190 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v173, a0, v52, v87);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v173, a0, v190);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v173, 80);
								v193 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v173, v61, v87, splat(4u32 as u32));
								v195 = ne64(v193, splat64(v77 as u64));
								v196 = and_r(v173, v195);
								v198 = bsl_r(v196, add_r(v91, splat(1u32 as u32)), v91);
								v199 = (a3 > 0u32);
								if v199 {
									v203 = bsl_r(v196, ceq_r(v198, splat(a3 as u32)), splat(if v199 { u32::MAX } else { 0 }));
									v206 = v203;
									break 'b14;
								} else {
									v206 = splat(if v199 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v207 = v206;
							v208 = and_r(v196, v207);
							v209 = bsl_r(v208, v87, v92);
							v210 = bsl_r(v208, v93, v94);
							v212 = bsl_r(v173, add_r(v93, splat(1u32 as u32)), v93);
							v213 = bic_r(v173, v56);
							v214 = any(&v213);
							if v214 {
								v216 = ia1200ae0453436b3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v213, a0, v65, v69, v189, v183, v188);
								(v86, v87, v88, v89, v90, v91, v92, v93, v94) = (v213, v216, v183, v188, v189, v198, v209, v212, v210);
								continue 'l3;
							} else {
								(v97, v98, v99, v100) = (v198, v210, v212, v209);
								break 'b9;
							}
						} else {
							(v97, v98, v99, v100) = (v91, v94, v93, v92);
							break 'b9;
						}
					} else {
						(v97, v98, v99, v100) = (v91, v94, v93, v92);
						break 'b9;
					}
				}
				'b16: {
					v101 = ceq_r(v74, R([vdupq_n_u32(0); 2]));
					v104 = and_r(v101, ceq_r(splat(a3 as u32), add_r(v97, splat(1u32 as u32))));
					v105 = ((-1i64 as i32) as i64);
					v106 = i36ce211b46c1d6e1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, v65, v69, v105, v105);
					v107 = add_r(a4, splat(0u32 as u32));
					v109 = add64(splat64(a1 as u64), cat_w(v107, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v107); stj_u32(v57, (lo::<2, 4>(v65)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v112 = add_r(a4, splat(4u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v112); stj_u32(v57, (lo::<2, 4>(v69)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(8u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					v120 = lo::<2, 4>(v73);
					{ let i = words2(v117); stj_u32(v57, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(12u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
					v125 = ic195961ba22a7d7a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, v65);
					{ let i = words2(v122); stj_u32(v57, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v127 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v127); stj_u32(v57, v98, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v131 = add_r(a4, splat(20u32 as u32));
					v133 = add64(splat64(a1 as u64), cat_w(v131, R([vdupq_n_u32(0); 2])));
					v134 = v74;
					v135 = bic_r(v57, v134);
					v136 = v104;
					v137 = bic_r(v135, v136);
					{ let i = words2(v131); stj_u32(v57, bsl_r(v135, bsl_r(v137, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v141 = add_r(a4, splat(24u32 as u32));
					v143 = add64(splat64(a1 as u64), cat_w(v141, R([vdupq_n_u32(0); 2])));
					v144 = bic_r(v57, v136);
					{ let i = words2(v141); stj_u32(v57, add_r(v99, bsl_r(v144, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v148 = add_r(a4, splat(28u32 as u32));
					v150 = add64(splat64(a1 as u64), cat_w(v148, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v148); stj_u32(v57, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v152); stj_u32(v57, v106, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v156 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v156); stj_u32(v57, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v160 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v160); stj_u32(v57, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v164); stj_u32(v57, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v168 = and_r(v57, v136);
					v169 = any(&v168);
					if v169 {
						v219 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v219); stj_u32(v168, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v223 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v223); stj_u32(v168, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v227 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v227); stj_u32(v168, v106, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v231 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v231); stj_u32(v168, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v235 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v235); stj_u32(v168, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v239 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v239); stj_u32(v168, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v243 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v243); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v258, v259, v260, v261, v262) = (v168, 0u32, splat(0u32 as u32), v56, splat(0u32 as u32));
						'l15: loop {
							'b25: {
								v263 = any(&v258);
								if v263 {
									v272 = clt_r(splat(v259 as u32), v106);
									v273 = and_r(v258, v272);
									v274 = any(&v273);
									if v274 {
										'b35: {
											v277 = ic24e2c97ba6262d4(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v273, a0, v65, v69, v105, v105, v259);
											v279 = ceq_r(v277, splat(4294967295u32 as u32));
											v280 = and_r(v273, v279);
											v281 = bsl_r(v280, splat(8u32 as u32), v260);
											v282 = orr_r(v261, v280);
											v283 = bic_r(v273, v282);
											v284 = any(&v283);
											if v284 {
												'b41: {
													v287 = cat_w(v277, R([vdupq_n_u32(0); 2]));
													v288 = fla((cx.fp as u64).wrapping_add(13056), 8);
													v289 = i76478b33e87bb08a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v283, splat64(a0 as u64), v65, v287, v288);
													v291 = 20u32.wrapping_add(4u32.wrapping_mul(v259));
													v292 = 4u32.wrapping_mul(v291);
													v293 = add_r(a4, splat(v292 as u32));
													v295 = add64(splat64(a1 as u64), cat_w(v293, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v293); stj_u32(v283, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v298 = ceq_r(v289, splat(1u32 as u32));
													v299 = and_r(v283, v298);
													v300 = bic_r(v283, v298);
													v301 = any(&v299);
													if v301 {
														v310 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														v311 = i5c04c2a5b4cbcde2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v299, a1, a4, v291, v310);
														v313 = cne_r(v311, splat(4294967295u32 as u32));
														v314 = and_r(v299, v313);
														v315 = bic_r(v299, v313);
														v316 = bsl_r(v314, splat(3u32 as u32), v289);
														v319 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v311, splat(1u32 as u32))));
														v322 = ld_u32(base_on(&v314, 0u64.wrapping_add((a1 as u64))), ix_on(v314, v319), 1);
														v323 = bsl_r(v314, v322, splat(0u32 as u32));
														v324 = any(&v315);
														if v324 {
															v345 = bsl_r(v315, splat(((65024u32 | v259.wrapping_shl(16u32 as u32))) as u32), v323);
															(v327, v328) = (v316, v345);
															break 'b41;
														} else {
															(v327, v328) = (v316, v323);
															break 'b41;
														}
													} else {
														(v327, v328) = (v289, splat(0u32 as u32));
														break 'b41;
													}
												}
												v330 = ceq_r(v327, splat(6u32 as u32));
												v331 = and_r(v300, v330);
												v332 = bic_r(v300, v330);
												v333 = bsl_r(v331, splat(6u32 as u32), v281);
												v334 = orr_r(v282, v331);
												v336 = ceq_r(v327, splat(0u32 as u32));
												v337 = and_r(v332, v336);
												v338 = bsl_r(v337, splat(8u32 as u32), v333);
												v339 = orr_r(v334, v337);
												v340 = bic_r(v283, v339);
												v341 = any(&v340);
												if v341 {
													v348 = ceq_r(v327, splat(4u32 as u32));
													v351 = orr_r(v348, ceq_r(v327, splat(5u32 as u32)));
													v352 = and_r(v340, v351);
													v355 = bsl_r(v352, orr_r(v262, splat(1u32.wrapping_shl(v259 as u32) as u32)), v262);
													{ let i = words2(v293); stj_u32(v340, v327, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v358 = 4u32.wrapping_mul(v291.wrapping_add(1u32));
													v359 = add_r(a4, splat(v358 as u32));
													{ let i = words2(v359); stj_u32(v340, v328, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v364 = 4u32.wrapping_mul(v291.wrapping_add(2u32));
													v365 = add_r(a4, splat(v364 as u32));
													v367 = add64(splat64(a1 as u64), cat_w(v365, R([vdupq_n_u32(0); 2])));
													v368 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words2(v365); stj_u32(v340, (lo::<2, 4>(v368)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v372 = 4u32.wrapping_mul(v291.wrapping_add(3u32));
													v373 = add_r(a4, splat(v372 as u32));
													v375 = add64(splat64(a1 as u64), cat_w(v373, R([vdupq_n_u32(0); 2])));
													v376 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words2(v373); stj_u32(v340, (lo::<2, 4>(shr64(v376, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v304, v305, v306) = (v339, v338, v355);
													break 'b35;
												} else {
													(v304, v305, v306) = (v339, v338, v262);
													break 'b35;
												}
											} else {
												(v304, v305, v306) = (v282, v281, v262);
												break 'b35;
											}
										}
										v307 = bic_r(v273, v304);
										v308 = any(&v307);
										if v308 {
											v383 = v259.wrapping_add(1u32);
											(v258, v259, v260, v261, v262) = (v307, v383, v305, v304, v306);
											continue 'l15;
										} else {
											(v265, v266, v267) = (v304, v306, v305);
											break 'b25;
										}
									} else {
										(v265, v266, v267) = (v261, v262, v260);
										break 'b25;
									}
								} else {
									(v265, v266, v267) = (v261, v262, v260);
									break 'b25;
								}
							}
							v268 = bic_r(v168, v265);
							v269 = any(&v268);
							if v269 {
								v386 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v386); stj_u32(v268, v266, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v393 = bsl_r(v268, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v106))), splat(12u32 as u32));
								v394 = bsl_r(v268, splat(1u32 as u32), splat(0u32 as u32));
								v395 = bsl_r(v268, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v249, v250, v251, v252, v253, v254) = (v265, v259, v393, v267, v395, v394);
								break 'b16;
							} else {
								(v249, v250, v251, v252, v253, v254) = (v265, v259, splat(12u32 as u32), v267, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b16;
							}
						}
					} else {
						(v249, v250, v251, v252, v253, v254) = (v56, v31, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
						break 'b16;
					}
				}
				v255 = bic_r(v57, v249);
				v256 = any(&v255);
				if v256 {
					(v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v255, 0u32, splat(v250 as u32), splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), v251, v252, v249, splat(v31 as u32), splat(v31 as u32), v253, v254);
					'l26: loop {
						'b38: {
							v413 = any(&v400);
							if v413 {
								v423 = clt_r(splat(v401 as u32), v99);
								v424 = and_r(v400, v423);
								v425 = any(&v424);
								if v425 {
									'b50: {
										v428 = (v401 == 0u32);
										if v428 {
											v432 = bsl_r(v424, cne_r(v100, splat(4294967295u32 as u32)), splat(if v428 { u32::MAX } else { 0 }));
											v435 = v432;
											break 'b50;
										} else {
											v435 = splat(if v428 { u32::MAX } else { 0 });
											break 'b50;
										}
									}
									'b58: {
										v436 = v435;
										v437 = and_r(v424, v436);
										v438 = bic_r(v424, v436);
										v439 = bsl_r(v437, v100, v402);
										v440 = any(&v438);
										if v440 {
											'b61: {
												v442 = ia1200ae0453436b3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v438, a0, v65, v69, v403, v404, v405);
												v443 = bsl_r(v438, v442, v439);
												v445 = ceq_r(v443, v100);
												v446 = and_r(v438, v445);
												v447 = any(&v446);
												if v447 {
													v477 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, a0, v52, v443);
													v478 = fla((cx.fp as u64).wrapping_add(33536), 80);
													ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, a0, v477);
													v480 = fla((cx.fp as u64).wrapping_add(45568), 80);
													cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v446, 80);
													v482 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, v478, v443, splat(2u32 as u32));
													v483 = bsl_w(v446, v482, v404);
													v484 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, a0, v52, v443);
													ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, a0, v484);
													cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v446, 80);
													v487 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, v478, v443, splat(3u32 as u32));
													v488 = bsl_w(v446, v487, v405);
													v489 = bsl_r(v446, splat(if false { u32::MAX } else { 0 }), v403);
													v490 = ia1200ae0453436b3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v446, a0, v65, v69, v489, v483, v488);
													v491 = bsl_r(v446, v490, v443);
													(v494, v495, v496, v497) = (v491, v483, v488, v489);
													break 'b61;
												} else {
													(v494, v495, v496, v497) = (v443, v404, v405, v403);
													break 'b61;
												}
											}
											v498 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, a0, v52, v494);
											v499 = fla((cx.fp as u64).wrapping_add(33536), 80);
											ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, a0, v498);
											v501 = fla((cx.fp as u64).wrapping_add(45568), 80);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v438, 80);
											v503 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, v499, v494, splat(2u32 as u32));
											v504 = bsl_w(v438, v503, v495);
											v505 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, a0, v52, v494);
											ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, a0, v505);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v438, 80);
											v508 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, v499, v494, splat(3u32 as u32));
											v509 = bsl_w(v438, v508, v496);
											v510 = bsl_r(v438, splat(if false { u32::MAX } else { 0 }), v497);
											(v450, v451, v452, v453) = (v494, v510, v504, v509);
											break 'b58;
										} else {
											(v450, v451, v452, v453) = (v439, v403, v404, v405);
											break 'b58;
										}
									}
									'b65: {
										v454 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, a0, v52, v450);
										v455 = fla((cx.fp as u64).wrapping_add(33536), 80);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, a0, v454);
										v457 = fla((cx.fp as u64).wrapping_add(45568), 80);
										cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v424, 80);
										v459 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, v455, v450, splat(2u32 as u32));
										v460 = fla((cx.fp as u64).wrapping_add(13056), 8);
										v461 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, a0, v52, v450);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, a0, v461);
										cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v424, 80);
										v464 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, v455, v450, splat(3u32 as u32));
										{ let i = words2(iota(0)); stj_u64(v424, v464, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v466 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, a0, v52, v450);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, a0, v466);
										cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v424, 80);
										v469 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, v61, v450, splat(4u32 as u32));
										v470 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, a0, v52, v450);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, a0, v470);
										cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v424, 80);
										v473 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, v61, v450, splat(5u32 as u32));
										v474 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
										v475 = i91acf36affc5a4a9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v424, a0, v65, v69, v459, v474);
										if v428 {
											v513 = bsl_r(v424, cne_r(v100, splat(4294967295u32 as u32)), splat(if v428 { u32::MAX } else { 0 }));
											v516 = v513;
											break 'b65;
										} else {
											v516 = splat(if v428 { u32::MAX } else { 0 });
											break 'b65;
										}
									}
									v517 = ceq_r(v100, splat(4294967295u32 as u32));
									v519 = orr_r(v517, splat(if v428 { u32::MAX } else { 0 }));
									v520 = bic_r(v424, v519);
									v521 = v401.wrapping_sub(1u32);
									v523 = cgt_r(splat(v401 as u32), v98);
									v524 = bic_r(v520, v523);
									v527 = bsl_r(v520, add_r(splat(v521 as u32), bsl_r(v524, splat(0u32 as u32), splat(1u32 as u32))), splat(v401 as u32));
									v528 = eq64(v469, splat64(v77 as u64));
									v530 = orr_r(v517, v528);
									v531 = bic_r(v424, v530);
									v532 = v516;
									v533 = bic_r(v531, v532);
									v535 = clt_r(v527, v98);
									v536 = bic_r(v533, v535);
									v539 = bsl_r(v531, bsl_r(v533, bsl_r(v536, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
									(v541, v542, v543, v544, v545, v546, v547) = (v424, 0u32, v407, v408, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v409);
									'l68: loop {
										'b80: {
											v548 = any(&v541);
											if v548 {
												v559 = clt_r(splat(v542 as u32), v475);
												v560 = and_r(v541, v559);
												v561 = any(&v560);
												if v561 {
													'b93: {
														v564 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														v565 = ica2a8f92f5778894(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v560, a0, v65, v69, v459, v564, v542);
														v567 = ceq_r(v565, splat(4294967295u32 as u32));
														v568 = and_r(v560, v567);
														v569 = bsl_r(v568, splat(8u32 as u32), v543);
														v570 = orr_r(v544, v568);
														v571 = bic_r(v560, v570);
														v572 = any(&v571);
														if v572 {
															v575 = cat_w(v565, R([vdupq_n_u32(0); 2]));
															v576 = fla((cx.fp as u64).wrapping_add(15872), 8);
															v577 = i76478b33e87bb08a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v571, splat64(a0 as u64), v65, v575, v576);
															v579 = ceq_r(v577, splat(0u32 as u32));
															v580 = and_r(v571, v579);
															v581 = bsl_r(v580, splat(8u32 as u32), v569);
															v582 = orr_r(v570, v580);
															v583 = bic_r(v571, v582);
															v584 = any(&v583);
															if v584 {
																'b106: {
																	v594 = ceq_r(v577, splat(1u32 as u32));
																	v595 = v594;
																	v596 = and_r(v583, v595);
																	v597 = any(&v596);
																	if v597 {
																		v600 = ld64n((cx.fp as u64).wrapping_add(15872) as u64);
																		v601 = iad623a22340fbd12(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v596, a1, a4, v406, v600);
																		v603 = bsl_r(v596, ceq_r(v601, splat(4294967295u32 as u32)), v594);
																		v606 = v603;
																		break 'b106;
																	} else {
																		v606 = v594;
																		break 'b106;
																	}
																}
																v607 = v606;
																v608 = and_r(v583, v607);
																v609 = bsl_r(v608, splat(if true { u32::MAX } else { 0 }), v545);
																v611 = ceq_r(v577, splat(6u32 as u32));
																v612 = and_r(v583, v611);
																v613 = bsl_r(v612, splat(if true { u32::MAX } else { 0 }), v546);
																(v587, v588, v589, v590) = (v582, v581, v609, v613);
																break 'b93;
															} else {
																(v587, v588, v589, v590) = (v582, v581, v545, v546);
																break 'b93;
															}
														} else {
															(v587, v588, v589, v590) = (v570, v569, v545, v546);
															break 'b93;
														}
													}
													v591 = bic_r(v560, v587);
													v592 = any(&v591);
													if v592 {
														v615 = v542.wrapping_add(1u32);
														(v541, v542, v543, v544, v545, v546, v547) = (v591, v615, v588, v587, v589, v590, v565);
														continue 'l68;
													} else {
														(v550, v551, v552, v553, v554) = (v587, v588, v589, v590, v565);
														break 'b80;
													}
												} else {
													(v550, v551, v552, v553, v554) = (v544, v543, v545, v546, v547);
													break 'b80;
												}
											} else {
												(v550, v551, v552, v553, v554) = (v544, v543, v545, v546, v547);
												break 'b80;
											}
										}
										'b96: {
											v555 = bic_r(v424, v550);
											v556 = any(&v555);
											if v556 {
												'b103: {
													v618 = v528;
													v619 = bic_r(v555, v618);
													v620 = any(&v619);
													if v620 {
														v633 = if7db5af535b9c39b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v619, a1, v473, v475);
														v634 = bsl_r(v619, v633, splat(4294967295u32 as u32));
														v637 = v634;
														break 'b103;
													} else {
														v637 = splat(4294967295u32 as u32);
														break 'b103;
													}
												}
												'b110: {
													v638 = and_r(v555, v618);
													v639 = any(&v638);
													if v639 {
														(v648, v649, v650) = (v638, 0u32, splat(4294967295u32 as u32));
														'l109: loop {
															'b117: {
																v651 = any(&v648);
																if v651 {
																	'b121: {
																		v670 = (v649 < 6u32);
																		if v670 {
																			v674 = bsl_r(v648, ceq_r(v650, splat(4294967295u32 as u32)), splat(if v670 { u32::MAX } else { 0 }));
																			v677 = v674;
																			break 'b121;
																		} else {
																			v677 = splat(if v670 { u32::MAX } else { 0 });
																			break 'b121;
																		}
																	}
																	v678 = v677;
																	v679 = and_r(v648, v678);
																	v680 = any(&v679);
																	if v680 {
																		'b141: {
																			v686 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v649))) as u64)));
																			v687 = (((v686 as u64)) as *const u32).read_unaligned();
																			v689 = (((v687 as i64)) != (0i64 as i64));
																			if v689 {
																				v692 = (((v686 as u64)) as *const u32).read_unaligned();
																				v695 = bsl_r(v679, eq64(splat64(((v692 as i64)) as u64), v473), splat(if v689 { u32::MAX } else { 0 }));
																				v698 = v695;
																				break 'b141;
																			} else {
																				v698 = splat(if v689 { u32::MAX } else { 0 });
																				break 'b141;
																			}
																		}
																		v699 = v698;
																		v700 = and_r(v679, v699);
																		v701 = bsl_r(v700, splat(v649 as u32), v650);
																		v702 = bic_r(v679, v550);
																		v703 = any(&v702);
																		if v703 {
																			v705 = v649.wrapping_add(1u32);
																			(v648, v649, v650) = (v702, v705, v701);
																			continue 'l109;
																		} else {
																			v653 = v701;
																			break 'b117;
																		}
																	} else {
																		v653 = v650;
																		break 'b117;
																	}
																} else {
																	v653 = v650;
																	break 'b117;
																}
															}
															v654 = bic_r(v638, v550);
															v656 = ceq_r(v653, splat(4294967295u32 as u32));
															v657 = and_r(v654, v656);
															v658 = bsl_r(v657, splat(7u32 as u32), v551);
															v659 = orr_r(v550, v657);
															v660 = bic_r(v654, v659);
															v662 = orr_r(v552, v553);
															v663 = and_r(v660, v662);
															v664 = bsl_r(v663, splat(5u32 as u32), v658);
															v665 = orr_r(v659, v663);
															v666 = bic_r(v660, v665);
															v667 = bsl_r(v666, splat(5u32 as u32), v554);
															v668 = bsl_r(v666, v653, v410);
															(v643, v644, v645, v646) = (v664, v665, v667, v668);
															break 'b110;
														}
													} else {
														(v643, v644, v645, v646) = (v551, v550, v554, v410);
														break 'b110;
													}
												}
												'b120: {
													if v620 {
														v709 = eq64(v469, splat64(v80 as u64));
														v710 = and_r(v619, v709);
														v711 = bic_r(v619, v709);
														v714 = and_r(ceq_r(v516, R([vdupq_n_u32(0); 2])), v552);
														v715 = and_r(v710, v714);
														v716 = bsl_r(v715, splat(4u32 as u32), v643);
														v717 = orr_r(v644, v715);
														v718 = bic_r(v710, v717);
														v719 = bic_r(v718, v532);
														v721 = bsl_r(v718, bsl_r(v719, splat(4u32 as u32), splat(1u32 as u32)), v645);
														v723 = ceq_r(v637, splat(4294967295u32 as u32));
														v724 = bic_r(v718, v723);
														v726 = bsl_r(v718, bsl_r(v724, v637, splat(255u32 as u32)), v646);
														v727 = bsl_r(v718, splat(1u32 as u32), splat(0u32 as u32));
														v728 = any(&v711);
														if v728 {
															'b130: {
																v739 = and_r(v553, v101);
																v742 = orr_r(v552, and_r(v739, ceq_r(v104, R([vdupq_n_u32(0); 2]))));
																v743 = v742;
																v744 = bic_r(v711, v743);
																v745 = any(&v744);
																if v745 {
																	'b137: {
																		v748 = v101;
																		v749 = and_r(v744, v748);
																		v750 = any(&v749);
																		if v750 {
																			'b142: {
																				v767 = eq64(v473, v73);
																				v768 = v767;
																				v769 = bic_r(v749, v768);
																				v770 = any(&v769);
																				if v770 {
																					v776 = ie47dad75af2f180d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v769, a0, v473);
																					v777 = bsl_r(v769, v776, v767);
																					v780 = v777;
																					break 'b142;
																				} else {
																					v780 = v767;
																					break 'b142;
																				}
																			}
																			v781 = bsl_r(v749, v780, v101);
																			v773 = v781;
																			break 'b137;
																		} else {
																			v773 = v101;
																			break 'b137;
																		}
																	}
																	v774 = bsl_r(v744, v773, v742);
																	v753 = v774;
																	break 'b130;
																} else {
																	v753 = v742;
																	break 'b130;
																}
															}
															v756 = orr_r(v516, and_r(v753, v411));
															v757 = bic_r(v711, v756);
															v758 = v753;
															v759 = bic_r(v757, v758);
															v762 = bsl_r(v711, bsl_r(v757, bsl_r(v759, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v721);
															v763 = bic_r(v711, v723);
															v765 = bsl_r(v711, bsl_r(v763, v637, splat(255u32 as u32)), v726);
															(v731, v732, v733, v734, v735) = (v717, v762, v765, v727, v716);
															break 'b120;
														} else {
															(v731, v732, v733, v734, v735) = (v717, v721, v726, v727, v716);
															break 'b120;
														}
													} else {
														(v731, v732, v733, v734, v735) = (v644, v645, v646, splat(0u32 as u32), v643);
														break 'b120;
													}
												}
												v736 = bic_r(v555, v731);
												v737 = any(&v736);
												if v737 {
													'b140: {
														v783 = ceq_r(v732, splat(1u32 as u32));
														v786 = orr_r(v783, ceq_r(v732, splat(2u32 as u32)));
														v787 = and_r(v736, v786);
														v788 = any(&v787);
														if v788 {
															'b143: {
																v792 = ceq_r(v637, splat(4294967295u32 as u32));
																v793 = bic_r(v787, v792);
																v794 = any(&v793);
																if v794 {
																	v851 = ceq_r(v637, splat(2u32 as u32));
																	v852 = bic_r(v793, v851);
																	v854 = ceq_r(v637, splat(3u32 as u32));
																	v855 = bic_r(v852, v854);
																	v857 = ceq_r(v637, splat(6u32 as u32));
																	v858 = bic_r(v855, v857);
																	v862 = bsl_r(v793, bsl_r(v852, bsl_r(v855, bsl_r(v858, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																	v865 = v862;
																	break 'b143;
																} else {
																	v865 = splat(4294967295u32 as u32);
																	break 'b143;
																}
															}
															'b153: {
																v867 = cne_r(v865, splat(4294967295u32 as u32));
																v868 = and_r(v787, v867);
																v869 = any(&v868);
																if v869 {
																	'b157: {
																		v871 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																		v872 = i6857ecd202420c83(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v868, a0, v65, v69, v459, v871, v865);
																		v873 = cne_r(v872, splat(4294967295u32 as u32));
																		v874 = v873;
																		v875 = and_r(v868, v874);
																		v876 = any(&v875);
																		if v876 {
																			v886 = cat_w(v872, R([vdupq_n_u32(0); 2]));
																			v887 = fla((cx.fp as u64).wrapping_add(17664), 8);
																			v888 = i76478b33e87bb08a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v875, splat64(a0 as u64), v65, v886, v887);
																			v890 = bsl_r(v875, ceq_r(v888, splat(1u32 as u32)), v873);
																			v893 = v890;
																			break 'b157;
																		} else {
																			v893 = v873;
																			break 'b157;
																		}
																	}
																	v894 = v893;
																	v895 = and_r(v868, v894);
																	v896 = any(&v895);
																	if v896 {
																		v898 = fla((cx.fp as u64).wrapping_add(17664), 8);
																		v899 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																		v900 = iad623a22340fbd12(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v895, a1, a4, v406, v899);
																		v902 = cne_r(v900, splat(4294967295u32 as u32));
																		v903 = and_r(v895, v902);
																		v904 = any(&v903);
																		if v904 {
																			'b178: {
																				v909 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v900, splat(1u32 as u32))));
																				v912 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v903, v909), 1);
																				v914 = and_r(R(core::array::from_fn(|r| vshlq_u32(v912.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																				v915 = clt_r(v914, splat(6u32 as u32));
																				v916 = v915;
																				v917 = and_r(v903, v916);
																				v918 = any(&v917);
																				if v918 {
																					v922 = and_r(R(core::array::from_fn(|r| vshlq_u32(v912.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v924 = ceq_r(v914, splat(2u32 as u32));
																					v925 = bic_r(v917, v924);
																					v927 = ceq_r(v914, splat(3u32 as u32));
																					v928 = bic_r(v925, v927);
																					v930 = ceq_r(v914, splat(6u32 as u32));
																					v931 = bic_r(v928, v930);
																					v936 = bsl_r(v917, ceq_r(v922, bsl_r(v925, bsl_r(v928, bsl_r(v931, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v915);
																					v939 = v936;
																					break 'b178;
																				} else {
																					v939 = v915;
																					break 'b178;
																				}
																			}
																			v940 = v939;
																			v941 = and_r(v903, v940);
																			v942 = bsl_r(v941, v912, splat(4294967295u32 as u32));
																			v879 = v942;
																			break 'b153;
																		} else {
																			v879 = splat(4294967295u32 as u32);
																			break 'b153;
																		}
																	} else {
																		v879 = splat(4294967295u32 as u32);
																		break 'b153;
																	}
																} else {
																	v879 = splat(4294967295u32 as u32);
																	break 'b153;
																}
															}
															'b164: {
																v881 = cne_r(v879, splat(4294967295u32 as u32));
																v882 = and_r(v787, v881);
																v883 = bic_r(v787, v881);
																v884 = any(&v882);
																if v884 {
																	v945 = bsl_r(v882, and_r(v879, splat(255u32 as u32)), splat(255u32 as u32));
																	v948 = v945;
																	break 'b164;
																} else {
																	v948 = splat(255u32 as u32);
																	break 'b164;
																}
															}
															v953 = orr_r(ceq_r(and_r(v74, ceq_r(v637, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v516);
															v954 = and_r(v883, v953);
															v955 = bsl_r(v954, v412, splat(4294967295u32 as u32));
															v956 = bsl_r(v954, v412, v948);
															v958 = bsl_r(v954, add_r(v412, splat(1u32 as u32)), v412);
															(v797, v798, v799) = (v955, v956, v958);
															break 'b140;
														} else {
															(v797, v798, v799) = (splat(4294967295u32 as u32), splat(255u32 as u32), v412);
															break 'b140;
														}
													}
													v801 = add_r(a4, mul_r(splat(4u32 as u32), v406));
													{ let i = words2(v801); stj_u32(v736, v732, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v807 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(1u32 as u32))));
													v809 = add64(splat64(a1 as u64), cat_w(v807, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v807); stj_u32(v736, (lo::<2, 4>(v473)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v814 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(2u32 as u32))));
													{ let i = words2(v814); stj_u32(v736, v475, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v820 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(3u32 as u32))));
													v822 = add64(splat64(a1 as u64), cat_w(v820, R([vdupq_n_u32(0); 2])));
													v824 = orr_r(v733, R(core::array::from_fn(|r| vshlq_u32(v539.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words2(v820); stj_u32(v736, orr_r(v824, R(core::array::from_fn(|r| vshlq_u32(v734.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v830 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(4u32 as u32))));
													v832 = add64(splat64(a1 as u64), cat_w(v830, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v830); stj_u32(v736, (lo::<2, 4>(v459)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v837 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(5u32 as u32))));
													v839 = add64(splat64(a1 as u64), cat_w(v837, R([vdupq_n_u32(0); 2])));
													v840 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words2(v837); stj_u32(v736, (lo::<2, 4>(v840)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v845 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(6u32 as u32))));
													{ let i = words2(v845); stj_u32(v736, v797, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v960, v961, v962) = (v736, 0u32, splat(0u32 as u32));
													'l144: loop {
														'b156: {
															v963 = any(&v960);
															if v963 {
																v982 = clt_r(splat(v961 as u32), v475);
																v983 = and_r(v960, v982);
																v984 = any(&v983);
																if v984 {
																	'b167: {
																		v987 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																		v988 = ica2a8f92f5778894(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v983, a0, v65, v69, v459, v987, v961);
																		v989 = cat_w(v988, R([vdupq_n_u32(0); 2]));
																		v990 = fla((cx.fp as u64).wrapping_add(17664), 8);
																		v991 = i76478b33e87bb08a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v983, splat64(a0 as u64), v65, v989, v990);
																		v992 = add_r(v406, splat(8u32 as u32));
																		v994 = add_r(v992, splat(4u32.wrapping_mul(v961) as u32));
																		v996 = add_r(a4, mul_r(splat(4u32 as u32), v994));
																		v998 = add64(splat64(a1 as u64), cat_w(v996, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v996); stj_u32(v983, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1001 = ceq_r(v991, splat(1u32 as u32));
																		v1002 = and_r(v983, v1001);
																		v1003 = any(&v1002);
																		if v1003 {
																			v1006 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																			v1007 = iad623a22340fbd12(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1002, a1, a4, v994, v1006);
																			v1008 = cne_r(v1007, splat(4294967295u32 as u32));
																			v1011 = and_r(v1008, cge_r(v1007, v406));
																			v1012 = and_r(v1002, v1011);
																			v1013 = bic_r(v1002, v1011);
																			v1014 = bsl_r(v1012, splat(3u32 as u32), v991);
																			v1017 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1007, splat(1u32 as u32))));
																			v1019 = add64(splat64(a1 as u64), cat_w(v1017, R([vdupq_n_u32(0); 2])));
																			v1020 = ld_u32(base_on(&v1012, 0u64.wrapping_add((a1 as u64))), ix_on(v1012, v1017), 1);
																			v1021 = bsl_r(v1012, v1020, splat(0u32 as u32));
																			v1022 = any(&v1013);
																			if v1022 {
																				v1065 = v1008;
																				v1066 = and_r(v1013, v1065);
																				v1067 = bic_r(v1013, v1065);
																				v1068 = bsl_r(v1066, splat(2u32 as u32), v1014);
																				v1069 = ld_u32(base_on(&v1066, 0u64.wrapping_add((a1 as u64))), ix_on(v1066, v1017), 1);
																				v1070 = bsl_r(v1066, v1069, v1021);
																				v1071 = any(&v1067);
																				if v1071 {
																					'b179: {
																						v1075 = and_r(v74, cne_r(v637, splat(4294967295u32 as u32)));
																						v1078 = and_r(v1075, splat(if ((v961 == 0u32)) { u32::MAX } else { 0 }));
																						v1079 = and_r(v1067, v1078);
																						v1080 = bic_r(v1067, v1078);
																						v1081 = any(&v1079);
																						if v1081 {
																							v1084 = bsl_r(v1079, splat(65535u32 as u32), v1070);
																							v1087 = v1084;
																							break 'b179;
																						} else {
																							v1087 = v1070;
																							break 'b179;
																						}
																					}
																					v1088 = any(&v1080);
																					if v1088 {
																						v1091 = ceq_r(v637, splat(4294967295u32 as u32));
																						v1092 = bic_r(v1080, v1091);
																						v1095 = orr_r(v798, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1092, v637, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																						v1098 = bsl_r(v1080, orr_r(v1095, splat(v961.wrapping_shl(16u32 as u32) as u32)), v1087);
																						(v1025, v1026) = (v1068, v1098);
																						break 'b167;
																					} else {
																						(v1025, v1026) = (v1068, v1087);
																						break 'b167;
																					}
																				} else {
																					(v1025, v1026) = (v1068, v1070);
																					break 'b167;
																				}
																			} else {
																				(v1025, v1026) = (v1014, v1021);
																				break 'b167;
																			}
																		} else {
																			(v1025, v1026) = (v991, splat(0u32 as u32));
																			break 'b167;
																		}
																	}
																	v1027 = ceq_r(v1025, splat(2u32 as u32));
																	v1029 = orr_r(v1027, ceq_r(v1025, splat(4u32 as u32)));
																	v1032 = orr_r(v1029, ceq_r(v1025, splat(5u32 as u32)));
																	v1033 = and_r(v983, v1032);
																	v1036 = bsl_r(v1033, orr_r(v962, splat(1u32.wrapping_shl(v961 as u32) as u32)), v962);
																	{ let i = words2(v996); stj_u32(v983, v1025, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1040 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v994, splat(1u32 as u32))));
																	{ let i = words2(v1040); stj_u32(v983, v1026, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1046 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v994, splat(2u32 as u32))));
																	v1048 = add64(splat64(a1 as u64), cat_w(v1046, R([vdupq_n_u32(0); 2])));
																	v1049 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																	{ let i = words2(v1046); stj_u32(v983, (lo::<2, 4>(v1049)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1054 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v994, splat(3u32 as u32))));
																	v1056 = add64(splat64(a1 as u64), cat_w(v1054, R([vdupq_n_u32(0); 2])));
																	v1057 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																	{ let i = words2(v1054); stj_u32(v983, (lo::<2, 4>(shr64(v1057, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1062 = bic_r(v983, v731);
																	v1063 = any(&v1062);
																	if v1063 {
																		v1101 = v961.wrapping_add(1u32);
																		(v960, v961, v962) = (v1062, v1101, v1036);
																		continue 'l144;
																	} else {
																		v965 = v1036;
																		break 'b156;
																	}
																} else {
																	v965 = v962;
																	break 'b156;
																}
															} else {
																v965 = v962;
																break 'b156;
															}
														}
														v968 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(7u32 as u32))));
														{ let i = words2(v968); stj_u32(v736, v965, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v975 = bsl_r(v736, add_r(v406, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v475))), v406);
														v977 = ne64(v469, splat64(v77 as u64));
														v978 = and_r(v736, v977);
														v979 = bsl_r(v978, splat(if false { u32::MAX } else { 0 }), v411);
														(v623, v624, v625, v626, v627, v628, v629) = (v731, v975, v735, v732, v733, v979, v799);
														break 'b96;
													}
												} else {
													(v623, v624, v625, v626, v627, v628, v629) = (v731, v406, v735, v732, v733, v411, v412);
													break 'b96;
												}
											} else {
												(v623, v624, v625, v626, v627, v628, v629) = (v550, v406, v551, v554, v410, v411, v412);
												break 'b96;
											}
										}
										v630 = bic_r(v424, v623);
										v631 = any(&v630);
										if v631 {
											v1104 = v401.wrapping_add(1u32);
											(v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v630, v1104, v450, v451, v452, v453, v624, v625, v623, v626, v627, v628, v629);
											continue 'l26;
										} else {
											(v415, v416, v417, v418) = (v623, v624, v629, v625);
											break 'b38;
										}
									}
								} else {
									(v415, v416, v417, v418) = (v408, v406, v412, v407);
									break 'b38;
								}
							} else {
								(v415, v416, v417, v418) = (v408, v406, v412, v407);
								break 'b38;
							}
						}
						v419 = bic_r(v255, v415);
						v420 = any(&v419);
						if v420 {
							'b55: {
								v1107 = and_r(v419, v136);
								v1108 = any(&v1107);
								if v1108 {
									v1112 = add_r(a4, mul_r(splat(4u32 as u32), v416));
									{ let i = words2(v1112); stj_u32(v1107, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1118 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(1u32 as u32))));
									{ let i = words2(v1118); stj_u32(v1107, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1124 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32))));
									{ let i = words2(v1124); stj_u32(v1107, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1130 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32))));
									{ let i = words2(v1130); stj_u32(v1107, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1136 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(4u32 as u32))));
									{ let i = words2(v1136); stj_u32(v1107, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1142 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(5u32 as u32))));
									{ let i = words2(v1142); stj_u32(v1107, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1148 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(6u32 as u32))));
									{ let i = words2(v1148); stj_u32(v1107, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1154 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(7u32 as u32))));
									{ let i = words2(v1154); stj_u32(v1107, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									{ let i = words2(v148); stj_u32(v1107, v417, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1159 = bsl_r(v1107, splat(0u32 as u32), v418);
									v1160 = orr_r(v415, v1107);
									(v1163, v1164) = (v1160, v1159);
									break 'b55;
								} else {
									(v1163, v1164) = (v415, v418);
									break 'b55;
								}
							}
							v1165 = bic_r(v419, v1163);
							v1166 = any(&v1165);
							if v1166 {
								v1169 = add_r(a4, mul_r(splat(4u32 as u32), v416));
								{ let i = words2(v1169); stj_u32(v1165, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1175 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(1u32 as u32))));
								{ let i = words2(v1175); stj_u32(v1165, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1181 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32))));
								{ let i = words2(v1181); stj_u32(v1165, v106, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1187 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32))));
								{ let i = words2(v1187); stj_u32(v1165, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1193 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(4u32 as u32))));
								{ let i = words2(v1193); stj_u32(v1165, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1199 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(5u32 as u32))));
								{ let i = words2(v1199); stj_u32(v1165, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1205 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(6u32 as u32))));
								{ let i = words2(v1205); stj_u32(v1165, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1211, v1212, v1213, v1214, v1215) = (v1165, 0u32, v1164, v1163, splat(0u32 as u32));
								'l64: loop {
									'b71: {
										v1216 = any(&v1211);
										if v1216 {
											v1225 = clt_r(splat(v1212 as u32), v106);
											v1226 = and_r(v1211, v1225);
											v1227 = any(&v1226);
											if v1227 {
												'b83: {
													v1230 = ic24e2c97ba6262d4(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1226, a0, v65, v69, v105, v105, v1212);
													v1232 = ceq_r(v1230, splat(4294967295u32 as u32));
													v1233 = and_r(v1226, v1232);
													v1234 = bsl_r(v1233, splat(8u32 as u32), v1213);
													v1235 = orr_r(v1214, v1233);
													v1236 = bic_r(v1226, v1235);
													v1237 = any(&v1236);
													if v1237 {
														'b88: {
															v1240 = cat_w(v1230, R([vdupq_n_u32(0); 2]));
															v1241 = fla((cx.fp as u64).wrapping_add(13056), 8);
															v1242 = i76478b33e87bb08a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1236, splat64(a0 as u64), v65, v1240, v1241);
															v1243 = add_r(v416, splat(8u32 as u32));
															v1245 = add_r(v1243, splat(4u32.wrapping_mul(v1212) as u32));
															v1247 = ceq_r(v1242, splat(1u32 as u32));
															v1248 = and_r(v1236, v1247);
															v1249 = bic_r(v1236, v1247);
															v1250 = any(&v1248);
															if v1250 {
																v1259 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																v1260 = iad623a22340fbd12(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1248, a1, a4, v416, v1259);
																v1262 = ceq_r(v1260, splat(4294967295u32 as u32));
																v1263 = and_r(v1248, v1262);
																v1264 = bsl_r(v1263, splat(6u32 as u32), v1234);
																v1265 = orr_r(v1235, v1263);
																v1266 = bic_r(v1248, v1265);
																v1267 = bsl_r(v1266, splat(2u32 as u32), v1242);
																v1270 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1260, splat(1u32 as u32))));
																v1273 = ld_u32(base_on(&v1266, 0u64.wrapping_add((a1 as u64))), ix_on(v1266, v1270), 1);
																v1274 = bsl_r(v1266, v1273, splat(0u32 as u32));
																(v1277, v1278, v1279, v1280) = (v1267, v1264, v1265, v1274);
																break 'b88;
															} else {
																(v1277, v1278, v1279, v1280) = (v1242, v1234, v1235, splat(0u32 as u32));
																break 'b88;
															}
														}
														v1282 = ceq_r(v1277, splat(6u32 as u32));
														v1283 = and_r(v1249, v1282);
														v1284 = bic_r(v1249, v1282);
														v1285 = bsl_r(v1283, splat(6u32 as u32), v1278);
														v1286 = orr_r(v1279, v1283);
														v1288 = ceq_r(v1277, splat(0u32 as u32));
														v1289 = and_r(v1284, v1288);
														v1290 = bsl_r(v1289, splat(8u32 as u32), v1285);
														v1291 = orr_r(v1286, v1289);
														v1292 = bic_r(v1236, v1291);
														v1293 = any(&v1292);
														if v1293 {
															v1297 = bsl_r(v1292, orr_r(v1215, splat(1u32.wrapping_shl(v1212 as u32) as u32)), v1215);
															v1299 = add_r(a4, mul_r(splat(4u32 as u32), v1245));
															{ let i = words2(v1299); stj_u32(v1292, v1277, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1305 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1245, splat(1u32 as u32))));
															{ let i = words2(v1305); stj_u32(v1292, v1280, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1311 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1245, splat(2u32 as u32))));
															v1313 = add64(splat64(a1 as u64), cat_w(v1311, R([vdupq_n_u32(0); 2])));
															v1314 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															{ let i = words2(v1311); stj_u32(v1292, (lo::<2, 4>(v1314)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1319 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1245, splat(3u32 as u32))));
															v1321 = add64(splat64(a1 as u64), cat_w(v1319, R([vdupq_n_u32(0); 2])));
															v1322 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															{ let i = words2(v1319); stj_u32(v1292, (lo::<2, 4>(shr64(v1322, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1253, v1254, v1255) = (v1291, v1290, v1297);
															break 'b83;
														} else {
															(v1253, v1254, v1255) = (v1291, v1290, v1215);
															break 'b83;
														}
													} else {
														(v1253, v1254, v1255) = (v1235, v1234, v1215);
														break 'b83;
													}
												}
												v1256 = bic_r(v1226, v1253);
												v1257 = any(&v1256);
												if v1257 {
													v1329 = v1212.wrapping_add(1u32);
													(v1211, v1212, v1213, v1214, v1215) = (v1256, v1329, v1254, v1253, v1255);
													continue 'l64;
												} else {
													(v1218, v1219, v1220) = (v1253, v1255, v1254);
													break 'b71;
												}
											} else {
												(v1218, v1219, v1220) = (v1214, v1215, v1213);
												break 'b71;
											}
										} else {
											(v1218, v1219, v1220) = (v1214, v1215, v1213);
											break 'b71;
										}
									}
									v1221 = bic_r(v1165, v1218);
									v1222 = any(&v1221);
									if v1222 {
										v1334 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(7u32 as u32))));
										{ let i = words2(v1334); stj_u32(v1221, v1219, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										{ let i = words2(v148); stj_u32(v1221, v417, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1339 = bsl_r(v1221, splat(0u32 as u32), v1220);
										v84 = v1339;
										break 'b4;
									} else {
										v84 = v1220;
										break 'b4;
									}
								}
							} else {
								v84 = v1164;
								break 'b4;
							}
						} else {
							v84 = v418;
							break 'b4;
						}
					}
				} else {
					v84 = v252;
					break 'b4;
				}
			}
		} else {
			v84 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v84;
}

/// `k0_doc`, called.
pub(super) unsafe fn i59bd42bd6e897cf9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = (cx.fp as u64).wrapping_add(19200);
	(((v57 as u64)) as *mut u64).write_unaligned(v22.wrapping_add(((v28 as u64))));
	v61 = (cx.fp as u64).wrapping_add(19208);
	(((v61 as u64)) as *mut u64).write_unaligned(v36.wrapping_add(((v42 as u64))));
	v65 = (cx.fp as u64).wrapping_add(19216);
	(((v65 as u64)) as *mut u64).write_unaligned(v56);
	v67 = (cx.fp as u64).wrapping_add(19224);
	(((v67 as u64)) as *mut u64).write_unaligned(a2);
	v69 = (((v61 as u64)) as *const u64).read_unaligned();
	ib18ae2316e1de6f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, v57.wrapping_add(32u64));
	v72 = (cx.fp as u64).wrapping_add(24576);
	core::ptr::copy((v57 as u64) as *const u8, (v72 as u64) as *mut u8, 168);
	v74 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v72 as u64) as *const u8, (v74 as u64) as *mut u8, 168);
	v76 = (cx.fp as u64).wrapping_add(11776);
	core::ptr::copy((v74 as u64) as *const u8, (v76 as u64) as *mut u8, 168);
	return ;
}

/// `consolidate_digests`'s chunk of every lane.
pub(super) unsafe fn i59ef7f67177f1f47(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i3f319ff7674f032c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `enc_dict_limit`, called.
pub(super) unsafe fn i5a6d410ff3d20d93(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v4: R<2>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v44: bool;
	let mut v57: u64;
	let mut v62: u32;
	let mut v69: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							'b17: {
								v49 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
								v51 = v49.checked_div(((v15 as u64))).unwrap_or(0);
								v52 = 1u64.wrapping_shl(v29 as u32);
								if ((v52 < v51)) {
									v57 = v52;
									break 'b17;
								} else {
									v57 = v51;
									break 'b17;
								}
							}
							if ((v57 > v27)) {
								v43 = v57;
								break 'b12;
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v62 = v26.wrapping_add(1u32);
						if v44 {
							'b24: {
								if v22 {
									v69 = v15;
									break 'b24;
								} else {
									v69 = 32u32;
									break 'b24;
								}
							}
							if ((v62 < v69)) {
								(v26, v27) = (v62, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `k0_pass_docs_items`'s chunk of every lane.
pub(super) unsafe fn i5a9e56444aed84ee(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ifc88c29c286b5544(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_register`, called.
pub(super) unsafe fn i5aa7d5763d849935(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u8;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `wave_retract_write_items_inner`, called.
pub(super) unsafe fn i5ab1768184e30205(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v111 = bsl_r(v57, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v57, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v57, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v57, v103);
							if v105 {
								v131 = a1.wrapping_add((((v74.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v132 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v104, 176);
								v135 = (((v131.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v136 = (l64(v132)[first(&v104) & 7] as u64);
								v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v136, v135);
								v139 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v142 = v139;
								break 'b25;
							} else {
								v142 = v42;
								break 'b25;
							}
						}
						v144 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v142 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v81, a3, v144);
						if v58 {
							v147 = v74.wrapping_add(1u32);
							if v58 {
								if ((v147 < v45)) {
									v74 = v147;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_clear_items_inner`, called.
pub(super) unsafe fn i5aec2772ea0cf89f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = if8131b52555c6f5e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}


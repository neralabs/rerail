//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_seed_seed_items_inner`, called.
pub(super) unsafe fn i566eb9243f0713d6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = ie05c6e32336fbe18(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `order_open_inner`, called.
pub(super) unsafe fn i568393400265d84e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v120: u32;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: u64;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v204: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 51712);
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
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
			i1d7af85dd9a50f7e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v68, v71);
			v116 = fla(cx.fp as u64 + 49152, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v101, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v101, 144);
			v120 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, splat(v120 as u32));
			v122 = fla(cx.fp as u64 + 20100, 144);
			v123 = ld_u32(((cx.fp as u64 + 20100)) as *const u8, iota(0), 144);
			v124 = fla(cx.fp as u64 + 20076, 144);
			v125 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
			v127 = add_r(v123, mul_r(splat(4u32 as u32), v125));
			v128 = (l64(v121)[first(&v101)] as u64);
			v129 = i275aaaae5514b05e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v128);
			v132 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v79, 1u32, cat_w(add_r(v127, splat(v129 as u32)), R([vdupq_n_u32(0); 2])));
			v134 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
			v135 = and_r(v101, v134);
			v136 = orr_r(v100, v135);
			v137 = bic_r(v101, v136);
			v138 = any(&v137);
			if v138 {
				'b16: {
					v141 = (l64(v121)[first(&v137)] as u64);
					iea47196c1ba77668(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v137, v141);
					v143 = fla(cx.fp as u64 + 29440, 144);
					i1d7af85dd9a50f7e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v137, v54, v68, v71);
					cpy(at((cx.fp as u64 + 29440), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v137, 144);
					cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 29440), iota(0), 144), &v137, 144);
					v147 = fla(cx.fp as u64 + 20084, 144);
					v148 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v150 = add64(v121, cat_w(v148, R([vdupq_n_u32(0); 2])));
					v151 = fla(cx.fp as u64 + 20072, 144);
					v152 = ld_u32(((cx.fp as u64 + 20072)) as *const u8, iota(0), 144);
					sta_u32(v150, v137, v152);
					v154 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v157 = add64(v121, cat_w(add_r(v154, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
					v158 = fla(cx.fp as u64 + 20064, 144);
					v159 = ld_u32(((cx.fp as u64 + 20064)) as *const u8, iota(0), 144);
					sta_u32(v157, v137, v159);
					if v138 {
						v163 = 0u32;
						'l15: loop {
							v164 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
							v167 = add64(add64(v121, cat_w(v164, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
							v170 = add64(v167, splat64(((2u32.wrapping_mul(v163) as u64)) as u64));
							v171 = add64(v113, splat64(80u64 as u64));
							v173 = ((v163 as u64)).wrapping_mul(4u64);
							v175 = ld_u32(((cx.fp as u64 + 19968).wrapping_add(80u64).wrapping_add((v173 as u64))) as *const u8, iota(0), 144);
							sta_u16(v170, v137, and_r(v175, splat(0xffff)));
							if v138 {
								v204 = v163.wrapping_add(1u32);
								if v138 {
									if ((v204 < 4u32)) {
										v163 = v204;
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
				v179 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v182 = add64(v121, cat_w(add_r(v179, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
				v183 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				sta_u32(v182, v137, v183);
				v185 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v188 = add64(v121, cat_w(add_r(v185, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
				v189 = fla(cx.fp as u64 + 20080, 144);
				v190 = ld_u32(((cx.fp as u64 + 20080)) as *const u8, iota(0), 144);
				sta_u32(v188, v137, v190);
				v192 = fla(cx.fp as u64 + 20096, 144);
				v193 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
				sta_u32(add64(v121, cat_w(v193, R([vdupq_n_u32(0); 2]))), v137, splat(64u32 as u32));
				sta_u32(add64(v121, cat_w(add_r(v193, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v137, splat(0u32 as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_hex`, called.
pub(super) unsafe fn i56949a1cfa04f097(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v110: R<2>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v23 = clt_r(a1, a2);
			v24 = v23;
			v25 = and_r(v4, v24);
			v28 = lda_u8(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v25);
			v32 = and_r(v23, ceq_r(v28, splat((43i64 as i32) as u32)));
			v33 = and_r(v4, v32);
			v35 = bsl_r(v33, add_r(a1, splat(1u32 as u32)), a1);
			v37 = ceq_r(v35, a2);
			v38 = and_r(v4, v37);
			v39 = bic_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v48, v49, v50, v51, v52, v53, v54) = (v39, v35, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v38, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v48);
						if v55 {
							v65 = clt_r(v49, a2);
							v66 = and_r(v48, v65);
							v67 = any(&v66);
							if v67 {
								v72 = lda_u8(add64(a0, cat_w(v49, R([vdupq_n_u32(0); 2]))), v66);
								v73 = v72;
								v74 = sub_r(v73, splat(48u32 as u32));
								v76 = clt_r(v74, splat(10u32 as u32));
								v77 = and_r(v66, v76);
								v78 = bic_r(v66, v76);
								v79 = bsl_r(v77, v74, v50);
								v81 = sub_r(orr_r(v73, splat(32u32 as u32)), splat(97u32 as u32));
								v83 = clt_r(v81, splat(6u32 as u32));
								v84 = and_r(v78, v83);
								v85 = bic_r(v78, v83);
								v88 = bsl_r(v85, splat(16u32 as u32), bsl_r(v84, add_r(v81, splat(10u32 as u32)), v51));
								v89 = bsl_r(v78, v88, v79);
								v91 = ceq_r(v89, splat(16u32 as u32));
								v92 = and_r(v66, v91);
								v93 = bsl_r(v92, splat(4294967295u32 as u32), v52);
								v94 = orr_r(v53, v92);
								v95 = bic_r(v66, v94);
								v96 = mul64(v54, splat64(16u64 as u64));
								v99 = bsl_w(v95, add64(v96, cat_w(v89, R([vdupq_n_u32(0); 2]))), v54);
								v101 = lt64(splat64(4294967295u64 as u64), v99);
								v102 = and_r(v95, v101);
								v103 = bsl_r(v102, splat(4294967295u32 as u32), v93);
								v104 = orr_r(v94, v102);
								v105 = bic_r(v66, v104);
								v106 = any(&v105);
								if v106 {
									v110 = bsl_r(v105, add_r(v49, splat(1u32 as u32)), v49);
									(v48, v49, v50, v51, v52, v53, v54) = (v105, v110, v89, v88, v103, v104, v99);
									continue 'l6;
								} else {
									(v57, v58, v59) = (v104, v99, v103);
									break 'b11;
								}
							} else {
								(v57, v58, v59) = (v53, v54, v52);
								break 'b11;
							}
						} else {
							(v57, v58, v59) = (v53, v54, v52);
							break 'b11;
						}
					}
					v60 = bic_r(v39, v57);
					v62 = bsl_r(v60, (lo::<2, 4>(v58)), v59);
					v44 = v62;
					break 'b5;
				}
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = if39de3d45a92d5c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `layer_part_rows`, called.
pub(super) unsafe fn i5696812a701b9ff3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v1: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	v1 = k;
	v13 = fla(cx.fp as u64 + 2816, 8);
	zro(at((cx.fp as u64 + 2816), iota(0), 8), &v1, 8);
	v15 = add64(a0, splat64(44u64 as u64));
	v16 = lda_u32(v15, v1);
	{ let i = words2(iota(0)); stj_u32(v1, v16, |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 2820, 8);
	v20 = lda_u32(add64(a0, splat64(48u64 as u64)), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v23 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v24 = ceq_r(v23, splat(4294967295u32 as u32));
	v25 = v24;
	v26 = bic_r(v1, v25);
	v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v26), R([vdupq_n_u32(0); 2]));
	v30 = orr_r(v24, v28);
	v31 = and_r(v1, v30);
	v32 = fla(cx.fp as u64 + 3584, 8);
	cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v31, 8);
	v34 = bic_r(v1, v31);
	v35 = any(&v34);
	if v35 {
		'b5: {
			v37 = if4a7d0f26c7f0527(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v34, a0, a1);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v34, v39);
			v41 = any(&v40);
			if v41 {
				v44 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
				{ let i = words2(iota(0)); stj_u32(v40, v44, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v40, 8);
				v47 = orr_r(v31, v40);
				v50 = v47;
				break 'b5;
			} else {
				v50 = v31;
				break 'b5;
			}
		}
		v51 = bic_r(v34, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u32(v15, v51);
			v55 = add64(a0, splat64(8u64 as u64));
			v56 = lda_u64(v55, v51);
			v57 = i267b7ba2e63bfa08(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v56, 0u32, v37, splat(4u32 as u32), 0u64);
			{ let i = words2(iota(0)); stj_u32(v51, add_r(v54, (lo::<2, 4>(v57))), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v62 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
			v63 = lda_u64(v55, v51);
			v64 = i267b7ba2e63bfa08(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v63, 0u32, v37, splat(2u32 as u32), 0u64);
			{ let i = words2(iota(0)); stj_u32(v51, add_r(v62, (lo::<2, 4>(v64))), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v51, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn i56a0ae8e8454b778(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v71: bool;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<2>;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v149: R<2>;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v150: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v161: R<4>;
	let mut v165: u64;
	let mut v170: u32;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v258: bool;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: bool;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v267: R<2>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v321: bool;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v281: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u32;
	let mut v295: u32;
	let mut v296: bool;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v330: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v380: bool;
	let mut v306: R<2>;
	let mut v350: u64;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v354: bool;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v389: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v423: bool;
	let mut v315: R<2>;
	let mut v365: R<4>;
	let mut v366: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v445: R<2>;
	let mut v449: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v375: R<2>;
	let mut v411: R<2>;
	let mut v458: u64;
	let mut v459: u32;
	let mut v460: u32;
	let mut v461: u32;
	let mut v462: bool;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v484: bool;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v634: bool;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v607: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v497: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v658: R<2>;
	let mut v662: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v670: R<2>;
	let mut v671: R<4>;
	let mut v672: R<2>;
	let mut v673: R<4>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<4>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v701: u64;
	let mut v702: u32;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: bool;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v1108: u64;
	let mut v1110: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: bool;
	let mut v573: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v584: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v733: bool;
	let mut v718: R<2>;
	let mut v719: bool;
	let mut v1118: u64;
	let mut v590: u64;
	let mut v591: u32;
	let mut v592: u32;
	let mut v593: u32;
	let mut v594: u32;
	let mut v595: bool;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v603: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v1066: R<2>;
	let mut v600: R<2>;
	let mut v741: R<2>;
	let mut v746: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v755: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v781: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: bool;
	let mut v793: R<4>;
	let mut v794: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v811: bool;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v839: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v813: R<2>;
	let mut v1062: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v855: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v824: R<2>;
	let mut v827: R<4>;
	let mut v828: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v866: R<2>;
	let mut v870: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v894: R<2>;
	let mut v902: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v903: bool;
	let mut v982: bool;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v990: bool;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: bool;
	let mut v922: R<2>;
	let mut v995: R<2>;
	let mut v999: R<2>;
	let mut v1003: R<2>;
	let mut v1007: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1014: R<2>;
	let mut v1017: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v928: u64;
	let mut v929: u32;
	let mut v930: u32;
	let mut v931: u32;
	let mut v932: u32;
	let mut v933: bool;
	let mut v934: R<2>;
	let mut v937: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v1026: R<2>;
	let mut v1027: u64;
	let mut v1028: u32;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1031: u32;
	let mut v1032: bool;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1055: R<4>;
	let mut v1056: R<2>;
	let mut v938: R<2>;
	let mut v941: R<2>;
	let mut v949: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1040: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: bool;
	let mut v950: bool;
	let mut v1050: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: bool;
	let mut v958: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v970: R<2>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 2]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v126 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v121, splat(v126 as u32));
			v128 = v127;
			v129 = bic_r(v28, v128);
			v130 = any(&v129);
			if v130 {
				'b8: {
					v133 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v134 = (v133 != 0u32);
					if v134 {
						v149 = splat(if v134 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v145 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v147 = bsl_r(v129, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v149 = v147;
						break 'b8;
					}
				}
				v150 = bsl_r(v129, v149, v127);
				v137 = v150;
				break 'b7;
			} else {
				v137 = v127;
				break 'b7;
			}
		}
		v138 = v137;
		v139 = and_r(v28, v138);
		v140 = bic_r(v28, v139);
		v141 = any(&v140);
		if v141 {
			'b13: {
				v152 = fla(cx.fp as u64 + 19968, 208);
				v153 = fla(cx.fp as u64 + 26624, 208);
				v155 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
				v156 = bic_r(v140, v155);
				v157 = any(&v156);
				if v157 {
					i143301b178990149(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
					v161 = fla(cx.fp as u64 + 59904, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 59904), iota(0), 208), &v140, 208);
					break 'b13;
				} else {
					ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v110);
					v165 = (cx.fp as u64 + 59904);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v165 as u64); 8], &v140, 208);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v140, 208);
			v170 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, splat(v170 as u32));
			v172 = ib103b0be437e7320(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
			v174 = lda_u32(add64(v171, splat64(484u64 as u64)), v140);
			v176 = lda_u32(add64(v171, splat64(480u64 as u64)), v140);
			v178 = lda_u32(add64(v171, splat64(488u64 as u64)), v140);
			v179 = add64(v171, splat64(504u64 as u64));
			v180 = lda_u32(v179, v140);
			(v182, v183, v184) = (v140, splat(0u32 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v185 = any(&v182);
					if v185 {
						v188 = clt_r(v183, v172);
						v189 = and_r(v182, v188);
						v190 = any(&v189);
						if v190 {
							'b26: {
								v194 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v183));
								v197 = lda_u32(add64(v171, cat_w(v194, R([vdupq_n_u32(0); 2]))), v189);
								v201 = lda_u32(add64(v171, cat_w(add_r(v194, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v189);
								v205 = lda_u32(add64(v171, cat_w(add_r(v194, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v189);
								v206 = ceq_r(v205, splat(0u32 as u32));
								v209 = and_r(v206, cgt_r(v201, splat(0u32 as u32)));
								v210 = and_r(v189, v209);
								v211 = any(&v210);
								if v211 {
									'b30: {
										v218 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), v197)), R([vdupq_n_u32(0); 2]))), v210);
										v222 = lda_u32(add64(v171, cat_w(add_r(v218, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v210);
										v223 = cne_r(v222, splat(0u32 as u32));
										v224 = v223;
										v225 = and_r(v210, v224);
										v226 = any(&v225);
										if v226 {
											v242 = (l64(v171)[first(&v225)] as u64);
											v243 = (words2(v218)[first(&v225)] as u32);
											v244 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v225, v242, v243);
											v245 = bsl_r(v225, splat(if v244 { u32::MAX } else { 0 }), v223);
											v248 = v245;
											break 'b30;
										} else {
											v248 = v223;
											break 'b30;
										}
									}
									v249 = bsl_r(v210, v248, splat(if false { u32::MAX } else { 0 }));
									v229 = v249;
									break 'b26;
								} else {
									v229 = splat(if false { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							v232 = add64(v171, cat_w(add_r(v194, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
							v233 = v229;
							v234 = and_r(v189, v233);
							v235 = bic_r(v189, v233);
							v237 = bsl_r(v235, splat(0u32 as u32), bsl_r(v234, splat(1u32 as u32), v184));
							sta_u32(v232, v189, v237);
							v239 = bic_r(v189, v139);
							v240 = any(&v239);
							if v240 {
								v252 = bsl_r(v239, add_r(v183, splat(1u32 as u32)), v183);
								(v182, v183, v184) = (v239, v252, v237);
								continue 'l14;
							} else {
								(v255, v256, v257) = (v140, splat(0u32 as u32), splat(v58 as u32));
								break 'b19;
							}
						} else {
							(v255, v256, v257) = (v140, splat(0u32 as u32), splat(v58 as u32));
							break 'b19;
						}
					} else {
						(v255, v256, v257) = (v140, splat(0u32 as u32), splat(v58 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b29: {
						v258 = any(&v255);
						if v258 {
							v261 = clt_r(v256, v172);
							v262 = and_r(v255, v261);
							v263 = any(&v262);
							if v263 {
								'b37: {
									v267 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v256));
									v270 = add64(v171, cat_w(add_r(v267, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
									v271 = lda_u32(v270, v262);
									v273 = cne_r(and_r(v271, splat(1u32 as u32)), splat(0u32 as u32));
									v274 = v273;
									v275 = and_r(v262, v274);
									v276 = any(&v275);
									if v276 {
										v281 = lda_u32(add64(v171, cat_w(v267, R([vdupq_n_u32(0); 2]))), v275);
										v286 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), v281)), R([vdupq_n_u32(0); 2]))), v275);
										v290 = lda_u32(add64(v171, cat_w(add_r(v286, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v275);
										v291 = bsl_r(v275, v290, v257);
										v292 = (l64(v171)[first(&v275)] as u64);
										v293 = (words2(v172)[first(&v275)] as u32);
										v294 = (words2(v178)[first(&v275)] as u32);
										v295 = (words2(v291)[first(&v275)] as u32);
										v296 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v275, v292, v293, v294, v295, v295);
										v297 = bsl_r(v275, splat(if v296 { u32::MAX } else { 0 }), v273);
										(v300, v301) = (v297, v291);
										break 'b37;
									} else {
										(v300, v301) = (v273, v257);
										break 'b37;
									}
								}
								'b47: {
									v302 = v300;
									v303 = and_r(v262, v302);
									v304 = any(&v303);
									if v304 {
										v306 = lda_u32(v270, v303);
										sta_u32(v270, v303, orr_r(v306, splat(2u32 as u32)));
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v311 = bic_r(v262, v139);
								v312 = any(&v311);
								if v312 {
									v315 = bsl_r(v311, add_r(v256, splat(1u32 as u32)), v256);
									(v255, v256, v257) = (v311, v315, v301);
									continue 'l19;
								} else {
									(v318, v319, v320) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b29;
								}
							} else {
								(v318, v319, v320) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b29;
							}
						} else {
							(v318, v319, v320) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b29;
						}
					}
					'l29: loop {
						'b40: {
							v321 = any(&v318);
							if v321 {
								v324 = clt_r(v319, v172);
								v325 = and_r(v318, v324);
								v326 = any(&v325);
								if v326 {
									'b48: {
										v330 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v319));
										v334 = lda_u32(add64(v171, cat_w(add_r(v330, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v325);
										v335 = ceq_r(v334, splat(0u32 as u32));
										v336 = v335;
										v337 = and_r(v325, v336);
										v341 = lda_u32(add64(v171, cat_w(add_r(v330, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v337);
										v344 = bsl_r(v325, and_r(v335, cgt_r(v341, splat(0u32 as u32))), v320);
										v345 = v344;
										v346 = and_r(v325, v345);
										v347 = any(&v346);
										if v347 {
											v350 = (l64(v171)[first(&v346)] as u64);
											v351 = (words2(v172)[first(&v346)] as u32);
											v352 = (words2(v178)[first(&v346)] as u32);
											v353 = (words2(v319)[first(&v346)] as u32);
											v354 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v346, v350, v351, v352, v353);
											v355 = bsl_r(v346, splat(if v354 { u32::MAX } else { 0 }), v344);
											v358 = v355;
											break 'b48;
										} else {
											v358 = v344;
											break 'b48;
										}
									}
									'b60: {
										v359 = v358;
										v360 = and_r(v325, v359);
										v361 = any(&v360);
										if v361 {
											v365 = add64(v171, cat_w(add_r(v330, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
											v366 = lda_u32(v365, v360);
											sta_u32(v365, v360, orr_r(v366, splat(8u32 as u32)));
											break 'b60;
										} else {
											break 'b60;
										}
									}
									v371 = bic_r(v325, v139);
									v372 = any(&v371);
									if v372 {
										v375 = bsl_r(v371, add_r(v319, splat(1u32 as u32)), v319);
										(v318, v319, v320) = (v371, v375, v344);
										continue 'l29;
									} else {
										(v378, v379) = (v140, splat(0u32 as u32));
										break 'b40;
									}
								} else {
									(v378, v379) = (v140, splat(0u32 as u32));
									break 'b40;
								}
							} else {
								(v378, v379) = (v140, splat(0u32 as u32));
								break 'b40;
							}
						}
						'l40: loop {
							'b51: {
								v380 = any(&v378);
								if v380 {
									v383 = clt_r(v379, v172);
									v384 = and_r(v378, v383);
									v385 = any(&v384);
									if v385 {
										'b61: {
											v389 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v379));
											v393 = lda_u32(add64(v171, cat_w(add_r(v389, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v384);
											v396 = cne_r(and_r(v393, splat(8u32 as u32)), splat(0u32 as u32));
											v397 = and_r(v384, v396);
											v398 = any(&v397);
											if v398 {
												sta_u32(add64(v171, cat_w(add_r(v389, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v397, splat(9u32 as u32));
												break 'b61;
											} else {
												break 'b61;
											}
										}
										v407 = bic_r(v384, v139);
										v408 = any(&v407);
										if v408 {
											v411 = bsl_r(v407, add_r(v379, splat(1u32 as u32)), v379);
											(v378, v379) = (v407, v411);
											continue 'l40;
										} else {
											(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b51;
										}
									} else {
										(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b51;
									}
								} else {
									(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									break 'b51;
								}
							}
							'l51: loop {
								'b64: {
									v423 = any(&v414);
									if v423 {
										v432 = clt_r(v415, v172);
										v433 = and_r(v414, v432);
										v434 = any(&v433);
										if v434 {
											'b74: {
												v438 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v415));
												v441 = lda_u32(add64(v171, cat_w(v438, R([vdupq_n_u32(0); 2]))), v433);
												v445 = lda_u32(add64(v171, cat_w(add_r(v438, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v433);
												v449 = lda_u32(add64(v171, cat_w(add_r(v438, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v433);
												v451 = cne_r(v449, splat(0u32 as u32));
												v452 = and_r(v433, v451);
												v453 = bic_r(v433, v452);
												v454 = bic_r(v453, v139);
												v455 = any(&v454);
												if v455 {
													v458 = (l64(v171)[first(&v454)] as u64);
													v459 = (words2(v172)[first(&v454)] as u32);
													v460 = (words2(v178)[first(&v454)] as u32);
													v461 = (words2(v415)[first(&v454)] as u32);
													v462 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v454, v458, v459, v460, v461);
													(v475, v476, v477, v478, v479, v480, v481, v482, v483) = (v454, splat(0u32 as u32), v416, v417, v418, v419, v420, v421, v422);
													'l73: loop {
														v484 = any(&v475);
														if v484 {
															v487 = clt_r(v476, v445);
															v488 = and_r(v475, v487);
															v489 = any(&v488);
															if v489 {
																'b93: {
																	v497 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), add_r(v441, v476))), R([vdupq_n_u32(0); 2]))), v488);
																	v501 = lda_u32(add64(v171, cat_w(add_r(v497, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v488);
																	v503 = ceq_r(v501, splat(0u32 as u32));
																	v504 = and_r(v488, v503);
																	v505 = bsl_r(v504, splat(0u32 as u32), v477);
																	v506 = bic_r(v488, v504);
																	v508 = ceq_r(v501, splat(2u32 as u32));
																	v509 = and_r(v506, v508);
																	v510 = bsl_r(v509, splat(3u32 as u32), v505);
																	v511 = orr_r(v504, v509);
																	v512 = bic_r(v506, v511);
																	v516 = lda_u32(add64(v171, cat_w(add_r(v497, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v512);
																	v518 = ceq_r(v516, splat(4294967295u32 as u32));
																	v519 = and_r(v512, v518);
																	v520 = bic_r(v512, v518);
																	v522 = bsl_r(v520, splat(2u32 as u32), bsl_r(v519, splat(1u32 as u32), v478));
																	v523 = bsl_r(v512, v522, v510);
																	if v462 {
																		v527 = bsl_r(v488, ceq_r(v523, splat(3u32 as u32)), splat(if v462 { u32::MAX } else { 0 }));
																		v530 = v527;
																		break 'b93;
																	} else {
																		v530 = splat(if v462 { u32::MAX } else { 0 });
																		break 'b93;
																	}
																}
																'b104: {
																	v531 = v530;
																	v532 = and_r(v488, v531);
																	v533 = bic_r(v488, v532);
																	v534 = bic_r(v533, v139);
																	v535 = any(&v534);
																	if v535 {
																		'b111: {
																			v538 = ceq_r(v523, splat(0u32 as u32));
																			v539 = and_r(v534, v538);
																			v540 = bic_r(v534, v538);
																			v542 = bsl_r(v539, add_r(v479, splat(1u32 as u32)), v479);
																			v544 = ceq_r(v523, splat(1u32 as u32));
																			v545 = and_r(v540, v544);
																			v546 = bic_r(v540, v544);
																			v548 = bsl_r(v545, add_r(v480, splat(1u32 as u32)), v480);
																			v549 = ceq_r(v523, splat(2u32 as u32));
																			v550 = v549;
																			v551 = and_r(v546, v550);
																			v552 = bic_r(v546, v550);
																			v554 = bsl_r(v551, add_r(v481, splat(1u32 as u32)), v481);
																			v556 = bsl_r(v552, add_r(v482, splat(1u32 as u32)), v482);
																			v557 = and_r(v534, v550);
																			v558 = any(&v557);
																			if v558 {
																				'b118: {
																					v573 = lda_u32(add64(v171, cat_w(add_r(add_r(v497, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v557);
																					v577 = lda_u32(add64(v171, cat_w(add_r(v497, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v557);
																					v578 = ceq_r(v573, v577);
																					v579 = v578;
																					v580 = bic_r(v557, v579);
																					v581 = any(&v580);
																					if v581 {
																						v590 = (l64(v171)[first(&v580)] as u64);
																						v591 = (words2(v172)[first(&v580)] as u32);
																						v592 = (words2(v178)[first(&v580)] as u32);
																						v593 = (words2(v573)[first(&v580)] as u32);
																						v594 = (words2(v577)[first(&v580)] as u32);
																						v595 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v580, v590, v591, v592, v593, v594);
																						v596 = bsl_r(v580, splat(if v595 { u32::MAX } else { 0 }), v578);
																						v599 = v596;
																						break 'b118;
																					} else {
																						v599 = v578;
																						break 'b118;
																					}
																				}
																				v600 = bsl_r(v557, v599, v549);
																				v584 = v600;
																				break 'b111;
																			} else {
																				v584 = v549;
																				break 'b111;
																			}
																		}
																		v585 = v584;
																		v586 = and_r(v534, v585);
																		v588 = bsl_r(v586, add_r(v483, splat(1u32 as u32)), v483);
																		(v561, v562, v563, v564, v565) = (v542, v548, v554, v556, v588);
																		break 'b104;
																	} else {
																		(v561, v562, v563, v564, v565) = (v479, v480, v481, v482, v483);
																		break 'b104;
																	}
																}
																v566 = bic_r(v488, v139);
																v567 = any(&v566);
																if v567 {
																	v603 = bsl_r(v566, add_r(v476, splat(1u32 as u32)), v476);
																	(v475, v476, v477, v478, v479, v480, v481, v482, v483) = (v566, v603, v523, v522, v561, v562, v563, v564, v565);
																	continue 'l73;
																} else {
																	(v465, v466, v467, v468, v469, v470, v471) = (v523, v522, v561, v562, v563, v564, v565);
																	break 'b74;
																}
															} else {
																(v465, v466, v467, v468, v469, v470, v471) = (v477, v478, v479, v480, v481, v482, v483);
																break 'b74;
															}
														} else {
															(v465, v466, v467, v468, v469, v470, v471) = (v477, v478, v479, v480, v481, v482, v483);
															break 'b74;
														}
													}
												} else {
													(v465, v466, v467, v468, v469, v470, v471) = (v416, v417, v418, v419, v420, v421, v422);
													break 'b74;
												}
											}
											v472 = bic_r(v433, v139);
											v473 = any(&v472);
											if v473 {
												v607 = bsl_r(v472, add_r(v415, splat(1u32 as u32)), v415);
												(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v472, v607, v465, v466, v467, v468, v469, v470, v471);
												continue 'l51;
											} else {
												(v425, v426, v427, v428, v429) = (v467, v468, v469, v471, v470);
												break 'b64;
											}
										} else {
											(v425, v426, v427, v428, v429) = (v418, v419, v420, v422, v421);
											break 'b64;
										}
									} else {
										(v425, v426, v427, v428, v429) = (v418, v419, v420, v422, v421);
										break 'b64;
									}
								}
								if v141 {
									v611 = add_r(v180, mul_r(splat(4u32 as u32), v425));
									v613 = add_r(v611, mul_r(splat(4u32 as u32), v426));
									v615 = add_r(v613, mul_r(splat(4u32 as u32), v427));
									(v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v140, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v428, splat(0u32 as u32), splat(0u32 as u32));
									'l75: loop {
										'b86: {
											v634 = any(&v618);
											if v634 {
												v645 = clt_r(v619, v172);
												v646 = and_r(v618, v645);
												v647 = any(&v646);
												if v647 {
													'b94: {
														v651 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v619));
														v654 = lda_u32(add64(v171, cat_w(v651, R([vdupq_n_u32(0); 2]))), v646);
														v658 = lda_u32(add64(v171, cat_w(add_r(v651, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v646);
														v662 = lda_u32(add64(v171, cat_w(add_r(v651, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v646);
														v664 = cne_r(v662, splat(0u32 as u32));
														v665 = and_r(v646, v664);
														v666 = any(&v665);
														if v666 {
															v670 = bsl_r(v665, add_r(v620, splat(1u32 as u32)), v620);
															v671 = fla(cx.fp as u64 + 20144, 208);
															v672 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v673 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v665, v93, v672, v619, splat(0u32 as u32));
															v674 = lo::<2, 4>(v673);
															v675 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v676 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v665, v93, v675, v619, splat(1u32 as u32));
															v677 = lo::<2, 4>(v676);
															v678 = ceq_r(v621, splat(0u32 as u32));
															v680 = orr_r(v678, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v674.0[r]), vreinterpretq_s32_u32(v622.0[r])))));
															v681 = ceq_r(v674, v622);
															v685 = orr_r(v680, and_r(v681, clt_r(v677, v623)));
															v686 = and_r(v665, v685);
															v687 = bsl_r(v686, v674, v622);
															v688 = bsl_r(v686, v677, v623);
															v689 = bsl_r(v686, v662, v621);
															(v692, v693, v694, v695, v696) = (v665, v670, v689, v687, v688);
															break 'b94;
														} else {
															(v692, v693, v694, v695, v696) = (v60, v620, v621, v622, v623);
															break 'b94;
														}
													}
													'b106: {
														v697 = bic_r(v646, v692);
														v698 = bic_r(v697, v139);
														v699 = any(&v698);
														if v699 {
															v701 = (l64(v171)[first(&v698)] as u64);
															v702 = (words2(v172)[first(&v698)] as u32);
															v703 = (words2(v178)[first(&v698)] as u32);
															v704 = (words2(v619)[first(&v698)] as u32);
															v705 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v698, v701, v702, v703, v704);
															(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v698, splat(0u32 as u32), v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
															'l105: loop {
																v733 = any(&v721);
																if v733 {
																	v736 = clt_r(v722, v658);
																	v737 = and_r(v721, v736);
																	v738 = any(&v737);
																	if v738 {
																		'b123: {
																			v741 = add_r(v654, v722);
																			v746 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), v741)), R([vdupq_n_u32(0); 2]))), v737);
																			v750 = lda_u32(add64(v171, cat_w(add_r(v746, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v737);
																			v751 = add_r(v746, splat(48u32 as u32));
																			v755 = lda_u32(add64(v171, cat_w(add_r(v746, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v737);
																			v757 = ceq_r(v755, splat(0u32 as u32));
																			v758 = and_r(v737, v757);
																			v759 = bsl_r(v758, splat(0u32 as u32), v723);
																			v760 = bic_r(v737, v758);
																			v762 = ceq_r(v755, splat(2u32 as u32));
																			v763 = and_r(v760, v762);
																			v764 = bsl_r(v763, splat(3u32 as u32), v759);
																			v765 = orr_r(v758, v763);
																			v766 = bic_r(v760, v765);
																			v770 = lda_u32(add64(v171, cat_w(add_r(v746, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v766);
																			v772 = ceq_r(v770, splat(4294967295u32 as u32));
																			v773 = and_r(v766, v772);
																			v774 = bic_r(v766, v772);
																			v776 = bsl_r(v774, splat(2u32 as u32), bsl_r(v773, splat(1u32 as u32), v724));
																			v777 = bsl_r(v766, v776, v764);
																			if v705 {
																				v781 = bsl_r(v737, ceq_r(v777, splat(3u32 as u32)), splat(if v705 { u32::MAX } else { 0 }));
																				v784 = v781;
																				break 'b123;
																			} else {
																				v784 = splat(if v705 { u32::MAX } else { 0 });
																				break 'b123;
																			}
																		}
																		'b127: {
																			v785 = v784;
																			v786 = and_r(v737, v785);
																			v787 = bic_r(v737, v786);
																			v788 = bic_r(v787, v139);
																			v789 = any(&v788);
																			if v789 {
																				v793 = add64(v171, cat_w(add_r(v746, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																				v794 = lda_u32(v793, v788);
																				(v808, v809, v810) = (v788, splat(0u32 as u32), splat(4294967295u32 as u32));
																				'l126: loop {
																					'b134: {
																						v811 = any(&v808);
																						if v811 {
																							v839 = clt_r(v809, splat(8u32 as u32));
																							v842 = and_r(v839, ceq_r(v810, splat(4294967295u32 as u32)));
																							v843 = and_r(v808, v842);
																							v844 = any(&v843);
																							if v844 {
																								v847 = cne_r(v794, splat(0u32 as u32));
																								v848 = v847;
																								v849 = and_r(v843, v848);
																								v855 = lda_u32(add64(v171, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v809))), R([vdupq_n_u32(0); 2]))), v849);
																								v858 = and_r(v847, ceq_r(v855, v794));
																								v859 = and_r(v843, v858);
																								v860 = bsl_r(v859, v809, v810);
																								v861 = bic_r(v843, v139);
																								v862 = any(&v861);
																								if v862 {
																									v866 = bsl_r(v861, add_r(v809, splat(1u32 as u32)), v809);
																									(v808, v809, v810) = (v861, v866, v860);
																									continue 'l126;
																								} else {
																									v813 = v860;
																									break 'b134;
																								}
																							} else {
																								v813 = v810;
																								break 'b134;
																							}
																						} else {
																							v813 = v810;
																							break 'b134;
																						}
																					}
																					'b139: {
																						sta_u32(add64(v171, cat_w(add_r(v746, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v788, v813);
																						v818 = ceq_r(v813, splat(4294967295u32 as u32));
																						v819 = ceq_r(v777, splat(0u32 as u32));
																						v821 = and_r(v818, v819);
																						v822 = and_r(v788, v821);
																						v824 = bsl_r(v822, add_r(v725, splat(1u32 as u32)), v725);
																						v827 = add64(v171, cat_w(add_r(v746, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
																						v828 = lda_u32(v827, v788);
																						v830 = cgt_r(v828, v726);
																						v831 = and_r(v788, v830);
																						v832 = lda_u32(v827, v831);
																						v833 = bsl_r(v831, v832, v726);
																						v834 = v819;
																						v835 = and_r(v788, v834);
																						v836 = bic_r(v788, v834);
																						v837 = any(&v835);
																						if v837 {
																							v870 = bsl_r(v835, add_r(v727, splat(1u32 as u32)), v727);
																							sta_u32(add64(v171, cat_w(add_r(v180, mul_r(splat(4u32 as u32), v727)), R([vdupq_n_u32(0); 2]))), v835, v741);
																							v878 = v870;
																							break 'b139;
																						} else {
																							v878 = v727;
																							break 'b139;
																						}
																					}
																					'b144: {
																						v879 = any(&v836);
																						if v879 {
																							'b145: {
																								v882 = ceq_r(v777, splat(1u32 as u32));
																								v883 = and_r(v836, v882);
																								v884 = bic_r(v836, v882);
																								v885 = any(&v883);
																								if v885 {
																									v894 = bsl_r(v883, add_r(v728, splat(1u32 as u32)), v728);
																									sta_u32(add64(v171, cat_w(add_r(v611, mul_r(splat(4u32 as u32), v728)), R([vdupq_n_u32(0); 2]))), v883, v741);
																									v902 = v894;
																									break 'b145;
																								} else {
																									v902 = v728;
																									break 'b145;
																								}
																							}
																							v903 = any(&v884);
																							if v903 {
																								'b158: {
																									v905 = ceq_r(v777, splat(2u32 as u32));
																									v906 = v905;
																									v907 = and_r(v884, v906);
																									v908 = any(&v907);
																									if v908 {
																										'b163: {
																											v914 = lda_u32(add64(v171, cat_w(add_r(v751, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v907);
																											v915 = lda_u32(v793, v907);
																											v916 = ceq_r(v914, v915);
																											v917 = v916;
																											v918 = bic_r(v907, v917);
																											v919 = any(&v918);
																											if v919 {
																												v928 = (l64(v171)[first(&v918)] as u64);
																												v929 = (words2(v172)[first(&v918)] as u32);
																												v930 = (words2(v178)[first(&v918)] as u32);
																												v931 = (words2(v914)[first(&v918)] as u32);
																												v932 = (words2(v915)[first(&v918)] as u32);
																												v933 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v918, v928, v929, v930, v931, v932);
																												v934 = bsl_r(v918, splat(if v933 { u32::MAX } else { 0 }), v916);
																												v937 = v934;
																												break 'b163;
																											} else {
																												v937 = v916;
																												break 'b163;
																											}
																										}
																										v938 = bsl_r(v907, v937, v905);
																										v922 = v938;
																										break 'b158;
																									} else {
																										v922 = v905;
																										break 'b158;
																									}
																								}
																								'b167: {
																									v923 = v922;
																									v924 = and_r(v884, v923);
																									v925 = bic_r(v884, v923);
																									v926 = any(&v924);
																									if v926 {
																										v941 = bsl_r(v924, add_r(v729, splat(1u32 as u32)), v729);
																										sta_u32(add64(v171, cat_w(add_r(v613, mul_r(splat(4u32 as u32), v729)), R([vdupq_n_u32(0); 2]))), v924, v741);
																										v949 = v941;
																										break 'b167;
																									} else {
																										v949 = v729;
																										break 'b167;
																									}
																								}
																								v950 = any(&v925);
																								if v950 {
																									'b174: {
																										v952 = and_r(v925, v906);
																										v953 = bic_r(v925, v906);
																										v954 = any(&v952);
																										if v954 {
																											v958 = bsl_r(v952, add_r(v730, splat(1u32 as u32)), v730);
																											sta_u32(add64(v171, cat_w(add_r(v613, mul_r(splat(4u32 as u32), v730)), R([vdupq_n_u32(0); 2]))), v952, v741);
																											v966 = v958;
																											break 'b174;
																										} else {
																											v966 = v730;
																											break 'b174;
																										}
																									}
																									v967 = any(&v953);
																									if v967 {
																										v970 = bsl_r(v953, add_r(v731, splat(1u32 as u32)), v731);
																										sta_u32(add64(v171, cat_w(add_r(v615, mul_r(splat(4u32 as u32), v731)), R([vdupq_n_u32(0); 2]))), v953, v741);
																										(v888, v889, v890, v891) = (v902, v949, v966, v970);
																										break 'b144;
																									} else {
																										(v888, v889, v890, v891) = (v902, v949, v966, v731);
																										break 'b144;
																									}
																								} else {
																									(v888, v889, v890, v891) = (v902, v949, v730, v731);
																									break 'b144;
																								}
																							} else {
																								(v888, v889, v890, v891) = (v902, v729, v730, v731);
																								break 'b144;
																							}
																						} else {
																							(v888, v889, v890, v891) = (v728, v729, v730, v731);
																							break 'b144;
																						}
																					}
																					(v978, v979, v980, v981) = (v788, splat(0u32 as u32), v751, v732);
																					'l146: loop {
																						'b155: {
																							v982 = any(&v978);
																							if v982 {
																								v988 = clt_r(v979, v750);
																								v989 = and_r(v978, v988);
																								v990 = any(&v989);
																								if v990 {
																									'b166: {
																										v995 = lda_u32(add64(v171, cat_w(v980, R([vdupq_n_u32(0); 2]))), v989);
																										v999 = lda_u32(add64(v171, cat_w(add_r(v980, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v989);
																										v1003 = lda_u32(add64(v171, cat_w(add_r(v980, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v989);
																										v1007 = lda_u32(add64(v171, cat_w(add_r(v980, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v989);
																										v1011 = lda_u32(add64(v171, cat_w(add_r(v980, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v989);
																										v1012 = cne_r(v995, splat(5u32 as u32));
																										v1014 = and_r(v1012, cne_r(v995, splat(7u32 as u32)));
																										v1017 = and_r(v1014, ceq_r(and_r(v1007, splat(255u32 as u32)), splat(255u32 as u32)));
																										v1019 = and_r(v1017, cne_r(v1011, splat(0u32 as u32)));
																										v1020 = v1019;
																										v1021 = and_r(v989, v1020);
																										v1022 = any(&v1021);
																										if v1022 {
																											v1026 = orr_r(v1003, R(core::array::from_fn(|r| vshlq_u32(v1011.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																											v1027 = (l64(v171)[first(&v1021)] as u64);
																											v1028 = (words2(v174)[first(&v1021)] as u32);
																											v1029 = (words2(v176)[first(&v1021)] as u32);
																											v1030 = (words2(v999)[first(&v1021)] as u32);
																											v1031 = (words2(v1026)[first(&v1021)] as u32);
																											v1032 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1021, v1027, v1028, v1029, v1030, v1031);
																											v1033 = bsl_r(v1021, splat(if v1032 { u32::MAX } else { 0 }), v1019);
																											v1036 = v1033;
																											break 'b166;
																										} else {
																											v1036 = v1019;
																											break 'b166;
																										}
																									}
																									v1037 = v1036;
																									v1038 = and_r(v989, v1037);
																									v1040 = bsl_r(v1038, add_r(v981, splat(1u32 as u32)), v981);
																									v1045 = bsl_r(v989, add_r(v980, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1003)))), v980);
																									v1046 = bic_r(v989, v139);
																									v1047 = any(&v1046);
																									if v1047 {
																										v1050 = bsl_r(v1046, add_r(v979, splat(1u32 as u32)), v979);
																										(v978, v979, v980, v981) = (v1046, v1050, v1045, v1040);
																										continue 'l146;
																									} else {
																										(v984, v985) = (v1045, v1040);
																										break 'b155;
																									}
																								} else {
																									(v984, v985) = (v980, v981);
																									break 'b155;
																								}
																							} else {
																								(v984, v985) = (v980, v981);
																								break 'b155;
																							}
																						}
																						if v705 {
																							v1055 = add64(v171, cat_w(add_r(v984, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
																							v1056 = lda_u32(v1055, v788);
																							sta_u32(v1055, v788, orr_r(v1056, splat(16777216u32 as u32)));
																							(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v985);
																							break 'b127;
																						} else {
																							(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v985);
																							break 'b127;
																						}
																					}
																				}
																			} else {
																				(v797, v798, v799, v800, v801, v802, v803, v804) = (v725, v726, v727, v728, v729, v730, v731, v732);
																				break 'b127;
																			}
																		}
																		v805 = bic_r(v737, v139);
																		v806 = any(&v805);
																		if v806 {
																			v1062 = bsl_r(v805, add_r(v722, splat(1u32 as u32)), v722);
																			(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v805, v1062, v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																			continue 'l105;
																		} else {
																			(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																			break 'b106;
																		}
																	} else {
																		(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																		break 'b106;
																	}
																} else {
																	(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																	break 'b106;
																}
															}
														} else {
															(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
															break 'b106;
														}
													}
													v718 = bic_r(v646, v139);
													v719 = any(&v718);
													if v719 {
														v1066 = bsl_r(v718, add_r(v619, splat(1u32 as u32)), v619);
														(v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v718, v1066, v693, v694, v695, v696, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717);
														continue 'l75;
													} else {
														(v636, v637, v638, v639, v640, v641, v642) = (v717, v693, v711, v710, v694, v695, v696);
														break 'b86;
													}
												} else {
													(v636, v637, v638, v639, v640, v641, v642) = (v633, v620, v627, v626, v621, v622, v623);
													break 'b86;
												}
											} else {
												(v636, v637, v638, v639, v640, v641, v642) = (v633, v620, v627, v626, v621, v622, v623);
												break 'b86;
											}
										}
										if v141 {
											'b101: {
												sta_u32(add64(v171, splat64(476u64 as u64)), v140, v636);
												sta_u32(add64(v171, splat64(460u64 as u64)), v140, v637);
												sta_u32(add64(v171, splat64(496u64 as u64)), v140, v638);
												sta_u32(add64(v171, splat64(500u64 as u64)), v140, v425);
												sta_u32(v179, v140, v180);
												sta_u32(add64(v171, splat64(512u64 as u64)), v140, v426);
												sta_u32(add64(v171, splat64(516u64 as u64)), v140, v611);
												sta_u32(add64(v171, splat64(520u64 as u64)), v140, v427);
												sta_u32(add64(v171, splat64(524u64 as u64)), v140, v613);
												sta_u32(add64(v171, splat64(528u64 as u64)), v140, v429);
												sta_u32(add64(v171, splat64(532u64 as u64)), v140, v615);
												sta_u32(add64(v171, splat64(508u64 as u64)), v140, v639);
												sta_u32(add64(v171, splat64(536u64 as u64)), v140, v428);
												v1095 = cne_r(v640, splat(0u32 as u32));
												v1096 = and_r(v140, v1095);
												v1097 = any(&v1096);
												if v1097 {
													sta_u32(add64(v171, splat64(464u64 as u64)), v1096, v640);
													sta_u32(add64(v171, splat64(468u64 as u64)), v1096, v641);
													sta_u32(add64(v171, splat64(472u64 as u64)), v1096, v642);
													break 'b101;
												} else {
													break 'b101;
												}
											}
											v1108 = v118.wrapping_add(408u64);
											v1110 = lda_u32(add64(v171, splat64(492u64 as u64)), v140);
											(((v1108 as u64)) as *mut u32).write_unaligned((words2(sub_r(v1110, splat(320u32 as u32)))[last(&v140)] as u32));
											v1114 = cne_r(v637, splat(0u32 as u32));
											v1115 = and_r(v140, v1114);
											v1116 = any(&v1115);
											if v1116 {
												v1118 = v118.wrapping_add(360u64);
												(((v1118 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v640))[last(&v1115)] as u32));
												return ;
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
			}
		} else {
			return ;
		}
	}
}

/// `change_rows_change_items_inner`, called.
pub(super) unsafe fn i56be8494a0b19c33(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_string`, called.
pub(super) unsafe fn i56c7f1ceaf23278e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 768, 24);
		v12 = fla(cx.fp as u64 + 1536, 24);
		i2ffb64cfcb7ad822(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
		v14 = fla(cx.fp as u64 + 5120, 24);
		cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5120), iota(0), 24), &v2, 24);
		cpy(at((cx.fp as u64 + 768), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v2, 24);
		v17 = i8dc4fcc9b1e53099(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
		v19 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(46u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = fla(cx.fp as u64 + 780, 24);
		v23 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
		v24 = fla(cx.fp as u64 + 776, 24);
		v25 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
		v28 = orr_r(v19, clt_r(sub_r(v23, v25), splat(2u32 as u32)));
		v29 = v28;
		v30 = bic_r(v2, v29);
		v31 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
		v32 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
		v35 = lda_u8(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 2]))), v30);
		v38 = orr_r(v28, cne_r(v35, splat((34i64 as i32) as u32)));
		v39 = v38;
		v40 = bic_r(v2, v39);
		v41 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
		v42 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
		v46 = lda_u8(add64(v41, cat_w(sub_r(v42, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), v40);
		v50 = orr_r(v38, cne_r(v46, splat((34i64 as i32) as u32)));
		v51 = and_r(v2, v50);
		v52 = bic_r(v2, v51);
		v53 = any(&v52);
		if v53 {
			v55 = fla(cx.fp as u64 + 2304, 24);
			zro(at((cx.fp as u64 + 2304), iota(0), 24), &v52, 24);
			v57 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			{ let i = words2(iota(0)); stj_u64(v52, v57, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v59 = fla(cx.fp as u64 + 2312, 24);
			v60 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			{ let i = words2(iota(0)); stj_u32(v52, add_r(v60, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v63 = fla(cx.fp as u64 + 2316, 24);
			v64 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			{ let i = words2(iota(0)); stj_u32(v52, sub_r(v64, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v67 = fla(cx.fp as u64 + 2320, 24);
			{ let i = words2(iota(0)); stj_u8(v52, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			{ let f = at((cx.fp as u64 + 2304), iota(0), 24); core::ptr::copy(f[first(&v52)] as *const u8, (a2 as u64) as *mut u8, 24); }
			v70 = i7d2471fce1228479(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v52, v55);
			v71 = bsl_r(v52, v70, splat(if false { u32::MAX } else { 0 }));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v74;
}

/// `wave_head_settle_inner`, called.
pub(super) unsafe fn i56d2648d689f04d0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v95: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: u64;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: u64;
	let mut v213: R<4>;
	let mut v216: u64;
	let mut v218: u64;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v228: u32;
	let mut v229: u32;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v238: R<2>;
	let mut v241: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v248: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v291: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v268: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v306: u32;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v281: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v317: R<2>;
	let mut v318: u32;
	let mut v319: u32;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v327: R<2>;
	v14 = k;
	v60 = (l64(a3)[first(&v14)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v14, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 44032);
		{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v14, v74);
		v76 = bic_r(v14, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words2(v72)[first(&v76)] as u32);
				v82 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(8u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				v141 = lda_u32(add64(v89, splat64(0u64 as u64)), v137);
				v142 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v141);
				v144 = lda_u32(add64(v89, splat64(8u64 as u64)), v137);
				v145 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v144);
				v147 = lda_u32(add64(v89, splat64(12u64 as u64)), v137);
				v148 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v147);
				v150 = lda_u32(add64(v89, splat64(52u64 as u64)), v137);
				v151 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v150);
				v153 = lda_u32(add64(v89, splat64(4u64 as u64)), v137);
				v154 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v153);
				v156 = lda_u32(add64(v89, splat64(16u64 as u64)), v137);
				v157 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v137, v66, v156);
				v158 = add64(v154, splat64(324u64 as u64));
				v159 = lda_u32(v158, v137);
				v166 = lda_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v159, v108), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v137);
				v168 = cne_r(v166, splat(1610612737u32 as u32));
				v169 = and_r(v137, v168);
				v170 = orr_r(v136, v169);
				v171 = bic_r(v137, v170);
				v172 = any(&v171);
				if v172 {
					'b14: {
						v175 = lda_u32(v95, v171);
						v177 = lda_u32(add64(v95, splat64(12u64 as u64)), v171);
						v178 = lda_u32(v158, v171);
						v185 = lda_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v178, v108), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v171);
						v186 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v142, v185, v175);
						v187 = (words2(v175)[first(&v171)] as u32);
						v188 = i31a6af4c42edf975(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v142, v151, v154, v108, v187);
						v189 = (words2(v177)[first(&v171)] as u32);
						v190 = ide8a717e51fd6be6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v142, v151, v154, v108, v187, v189);
						v191 = fla(cx.fp as u64 + 22784, 48);
						v192 = add64(v89, splat64(56u64 as u64));
						v193 = lda_u32(v192, v171);
						v194 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v66, v193);
						v196 = lda_u32(add64(v89, splat64(60u64 as u64)), v171);
						v197 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v66, v196);
						v198 = fla(cx.fp as u64 + 24320, 48);
						v199 = (l64(v194)[first(&v171)] as u64);
						v201 = eq64(v194, splat64(v199 as u64));
						v202 = bic_r(v171, v201);
						v203 = (l64(v197)[first(&v171)] as u64);
						v205 = eq64(v197, splat64(v203 as u64));
						v206 = bic_r(v171, v205);
						v207 = orr_r(v202, v206);
						v208 = any(&v207);
						if v208 {
							v211 = (l64(v89)[first(&v171)] as u64);
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v211, v194, v197, 5u32, v189, 2u32);
							v213 = fla(cx.fp as u64 + 30208, 48);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 30208), iota(0), 48), &v171, 48);
							break 'b14;
						} else {
							v216 = (l64(v89)[first(&v171)] as u64);
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v171, v216, v199, v203, 5u32, v189, 2u32);
							v218 = (cx.fp as u64 + 30208);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v218 as u64); 8], &v171, 48);
							break 'b14;
						}
					}
					'b19: {
						cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v171, 48);
						v223 = cne_r(v188, splat(4294967295u32 as u32));
						v224 = and_r(v171, v223);
						v225 = bic_r(v171, v223);
						v226 = any(&v224);
						if v226 {
							'b20: {
								v228 = (words2(v175)[first(&v224)] as u32);
								v229 = (words2(v177)[first(&v224)] as u32);
								v230 = i22a11348713c33b9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v224, splat64(v66 as u64), v142, v145, v148, v151, v191, v154, v157, v108, v186, v190, v228, v229);
								v231 = i91d26bf256a21a94(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v224, splat64(v66 as u64), v142, v145, v148, v151, v191, v154, v108, v186, v188);
								v232 = mul_r(splat(4u32 as u32), v230);
								v238 = lda_u32(add64(v157, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v232, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v224);
								v241 = add64(v231, sx64(v238));
								v243 = lt64s(v241, splat64((0i64 as i64) as u64));
								v244 = and_r(v224, v243);
								v245 = any(&v244);
								if v245 {
									v250 = lda_u32(v192, v244);
									v251 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v244, v66, v250);
									{ let a = l64(add64(v251, splat64(324u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v244); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
									v254 = add64(v105, splat64(360u64 as u64));
									sta_u32(v254, v244, splat(((2147483648u32 | 3u32)) as u32));
									v257 = orr_r(v170, v244);
									v260 = v257;
									break 'b20;
								} else {
									v260 = v170;
									break 'b20;
								}
							}
							v261 = bic_r(v224, v260);
							v262 = any(&v261);
							if v262 {
								v268 = add64(v157, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v232, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
								sta_u32(v268, v261, (lo::<2, 4>(v231)));
								v271 = eq64(v231, splat64((0i64 as i64) as u64));
								v272 = eq64(v241, splat64((0i64 as i64) as u64));
								v273 = and_r(v271, splat(1));
								v276 = ceq_r(v273, and_r(v272, splat(1)));
								v277 = and_r(v261, v276);
								v278 = any(&v277);
								if v278 {
									v281 = lda_u32(v158, v277);
									sta_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v281, v108), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v277, splat(1879048190u32 as u32));
									break 'b19;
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
					v248 = any(&v225);
					if v248 {
						'b29: {
							v291 = lda_u32(v158, v225);
							v298 = lda_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v291, v108), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v225);
							v300 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v298.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v301 = v300;
							v302 = and_r(v225, v301);
							v303 = any(&v302);
							if v303 {
								v306 = (words2(v175)[first(&v302)] as u32);
								v307 = i48c8abaeefbf47be(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v302, v142, v151, v154, v108, v306);
								v309 = bsl_r(v302, cne_r(v307, splat(4294967295u32 as u32)), v300);
								v312 = v309;
								break 'b29;
							} else {
								v312 = v300;
								break 'b29;
							}
						}
						v313 = v312;
						v314 = and_r(v225, v313);
						v315 = any(&v314);
						if v315 {
							v317 = and_r(v190, splat(2147483647u32 as u32));
							v318 = (words2(v175)[first(&v314)] as u32);
							v319 = (words2(v177)[first(&v314)] as u32);
							v320 = i22a11348713c33b9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v314, splat64(v66 as u64), v142, v145, v148, v151, v191, v154, v157, v108, v186, v317, v318, v319);
							v322 = cne_r(v320, splat(4294967295u32 as u32));
							v323 = and_r(v314, v322);
							v324 = any(&v323);
							if v324 {
								v327 = lda_u32(v158, v323);
								sta_u32(add64(v154, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v327, v108), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v323, splat(1879048191u32 as u32));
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
		i00e8e29f94684cf6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn i56f0aef7b8eeda48(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v14 as u32), splat(1u32 as u32));
			v19 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a1, splat(a2 as u32), (lo::<2, 4>(v16)), splat(a5 as u32));
			i930a3cf9add95bf9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
						continue 'l3;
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

/// `order_passes_items_inner`, called.
pub(super) unsafe fn i56fa2525c45df1c4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = ia65c5fc938480a34(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ow_hash`, called.
pub(super) unsafe fn i573734133abe04c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	'b4: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a2)[first(&v0)] as u64);
		v15 = eq64(a2, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				v28 = any(&v25);
				if v28 {
					v31 = clt_r(v26, a3);
					v32 = and_r(v25, v31);
					v33 = any(&v32);
					if v33 {
						v36 = lda_u64(a0, v32);
						v40 = lda_u32(add64(a2, mul64(cat_w(v26, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v32);
						v41 = i56356857df66b26e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, a0, a1, v40);
						v43 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, v36, 0u32, v27, v41);
						v44 = bsl_w(v32, v43, v27);
						if v33 {
							v48 = bsl_r(v32, add_r(v26, splat(1u32 as u32)), v26);
							(v25, v26, v27) = (v32, v48, v44);
							continue 'l3;
						} else {
							v23 = v44;
							break 'b4;
						}
					} else {
						v23 = v27;
						break 'b4;
					}
				} else {
					v23 = v27;
					break 'b4;
				}
			}
		} else {
			v21 = ie116a445c3bf9e51(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, v13, a3);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `merge_encsum_items_inner`, called.
pub(super) unsafe fn i57463f46292c4be1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = icea914bf2a578faa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_first_child`, called.
pub(super) unsafe fn i574d71d5c5e5ab54(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i338aba4fa19975dc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = ib90ed34ce4d37bfb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `clif_f17_end_stated`, called.
#[inline]
pub(super) unsafe fn i57a92a02934de206(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = i0b4fa5157f533d9c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i008bbd214e04f43b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `state_live`, called.
pub(super) unsafe fn i57bdd5af96a2a92c(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = i2532ae07d07d8912(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla(cx.fp as u64 + 6400, 80);
			ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla(cx.fp as u64 + 18432, 80);
			cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v8, 80);
			v15 = i696dbe485f7c1653(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}


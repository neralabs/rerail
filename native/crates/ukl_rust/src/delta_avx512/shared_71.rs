//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95978ea2251e68ec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v172 = if2a9d674fbb1a4ec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
		ic50fe480e9e8904d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95a25f1dbb6b3f04(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u64;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	v23 = (((v11 as u64)) as *const u64).read_unaligned();
	v25 = ((v23 as u32)).wrapping_add(32u32);
	v26 = (cx.fp as u64 + 1024);
	core::ptr::write_bytes((v26 as u64) as *mut u8, 0, 16);
	(((v26 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64 + 1028);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64 + 1032);
	(((v31 as u64)) as *mut u32).write_unaligned(0u32);
	v33 = (cx.fp as u64 + 1036);
	(((v33 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v38 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v37, 0u32, v26);
	v39 = v22.wrapping_sub(1u32);
	v40 = and_r(v38, splat(v39 as u32));
	(v42, v43, v44, v45) = (v1, v40, splat(v5 as u32), v4);
	'l4: loop {
		v47 = a0.wrapping_add(((v25 as u64)));
		v48 = mul_r(splat(4u32 as u32), v43);
		v51 = { let a = at(0u64.wrapping_add((v47 as u64)), v48, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); let b = bits(&v42); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v52 = bsl_r(v42, v51, v44);
		v54 = ceq_r(v52, splat(0u32 as u32));
		v55 = and_r(v42, v54);
		v56 = orr_r(v45, v55);
		v57 = bic_r(v42, v56);
		v58 = any(&v57);
		if v58 {
			v62 = bsl_r(v57, and_r(add_r(v43, splat(1u32 as u32)), splat(v39 as u32)), v43);
			if v58 {
				(v42, v43, v44, v45) = (v57, v62, v52, v56);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95c9da4b1965eb01(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v143: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v183: R<2>;
	let mut v186: R<1>;
	let mut v191: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v201: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v202: R<1>;
	let mut v205: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v23 = (l64(a0)[first(&v3)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = (l64(a1)[first(&v3)] as u64);
	v29 = eq64(a1, splat64(v27 as u64));
	v30 = bic_r(v3, v29);
	v31 = orr_r(v26, v30);
	v32 = (l64(a2)[first(&v3)] as u64);
	v34 = eq64(a2, splat64(v32 as u64));
	v35 = bic_r(v3, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		v39 = fla(cx.fp as u64 + 3584, 480);
		cpy(at((cx.fp as u64 + 3584), iota(0), 480), l64(a2), &v3, 480);
		v41 = fla(cx.fp as u64 + 3804, 480);
		v42 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
		v43 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v42); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v44 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
		v45 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v44); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v46 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 480);
		v48 = cge_r(v43, v46);
		v49 = and_r(v3, v48);
		v50 = bic_r(v3, v49);
		v51 = any(&v50);
		if v51 {
			v55 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v50, a0, v39, v43);
			v56 = fla(cx.fp as u64 + 22784, 480);
			cpy(at((cx.fp as u64 + 22784), iota(0), 480), at((cx.fp as u64 + 3584), iota(0), 480), &v50, 480);
			v58 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v50, a0, v56, v43);
			v62 = lda_u32(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v50);
			v64 = cne_r(v62, splat(0u32 as u32));
			v65 = and_r(v50, v64);
			v66 = orr_r(v49, v65);
			v67 = bic_r(v50, v66);
			v68 = any(&v67);
			if v68 {
				v71 = lda_u64(a1, v67);
				v76 = lda_u32(add64(v71, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v67);
				v77 = lda_u64(a1, v67);
				v78 = add64(a1, splat64(20u64 as u64));
				v79 = lda_u32(v78, v67);
				v84 = lda_u64(add64(v77, cat_w(add_r(v79, mul_r(splat(8u32 as u32), v76)), R([vdupq_n_u32(0); 1]))), v67);
				v85 = add_r(v55, splat(32u32 as u32));
				v86 = (!3u32);
				v88 = cat_w(and_r(v85, splat(v86 as u32)), R([vdupq_n_u32(0); 1]));
				v91 = lda_u32(add64(a0, cat_w(v85, R([vdupq_n_u32(0); 1]))), v67);
				v95 = lo::<1, 2>(add64(v88, mul64(sx64(v91), splat64((4i64 as i64) as u64))));
				v96 = lo::<1, 2>(v84);
				v97 = fla(cx.fp as u64 + 3812, 480);
				v98 = ld_u32(((cx.fp as u64 + 3812)) as *const u8, iota(0), 480);
				v105 = lda_u32(add64(a0, cat_w(add_r(v95, mul_r(splat(4u32 as u32), and_r(v96, sub_r(v98, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v67);
				v107 = lo::<1, 2>(shr64(v84, (32u64 as u32) % 64));
				v108 = (!1u32);
				v109 = and_r(v107, splat(v108 as u32));
				(v112, v113, v114, v115) = (v67, v45, v9, splat(v10 as u32));
				'l7: loop {
					v116 = any(&v112);
					if v116 {
						v118 = cgt_r(v113, v105);
						v122 = and_r(v118, cgt_r(add_r(v113, splat(8u32 as u32)), v45));
						v123 = and_r(v112, v122);
						v124 = any(&v123);
						if v124 {
							'b16: {
								v127 = lda_u64(a1, v123);
								v128 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
								v136 = lda_u32(add64(v127, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v43, v128), v113), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v123);
								v137 = lda_u64(a1, v123);
								v138 = lda_u32(v78, v123);
								v143 = lda_u64(add64(v137, cat_w(add_r(v138, mul_r(splat(8u32 as u32), v136)), R([vdupq_n_u32(0); 1]))), v123);
								v148 = cne_r(and_r((lo::<1, 2>(shr64(v143, (32u64 as u32) % 64))), splat(v108 as u32)), v109);
								v149 = and_r(v123, v148);
								v150 = bic_r(v123, v114);
								v151 = bic_r(v150, v149);
								v152 = bic_r(v151, v66);
								v153 = any(&v152);
								if v153 {
									'b17: {
										v156 = add64(v39, splat64(232u64 as u64));
										v157 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
										v158 = bsl_r(v152, { let w0 = words1(v136); let w1 = words1(v157); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v159 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
										v160 = bsl_r(v152, { let w0 = words1(v76); let w1 = words1(v159); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v161 = add64(v39, splat64(56u64 as u64));
										v162 = cat_w(v43, R([vdupq_n_u32(0); 1]));
										v164 = add64(v161, mul64(v162, splat64(32u64 as u64)));
										v165 = add64(v39, splat64(16u64 as u64));
										v168 = lda_u32(add64(v165, mul64(v162, splat64(4u64 as u64))), v152);
										v169 = i14c0ccb937d2fbed(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v152, v156, v158, v160, v164, v168);
										v170 = v169;
										v171 = and_r(v152, v170);
										v172 = any(&v171);
										if v172 {
											v181 = add_r(v55, splat(48u32 as u32));
											v183 = cat_w(and_r(v181, splat(v86 as u32)), R([vdupq_n_u32(0); 1]));
											v186 = lda_u32(add64(a0, cat_w(v181, R([vdupq_n_u32(0); 1]))), v171);
											v191 = bsl_r(v171, (lo::<1, 2>(add64(v183, mul64(sx64(v186), splat64((4i64 as i64) as u64))))), v115);
											v195 = add64(a0, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v45)), R([vdupq_n_u32(0); 1])));
											v196 = lda_u32(v195, v171);
											sta_u32(v195, v171, orr_r(v196, splat(1u32 as u32)));
											v201 = v191;
											break 'b17;
										} else {
											v201 = v115;
											break 'b17;
										}
									}
									v202 = orr_r(v114, v152);
									(v175, v176) = (v202, v201);
									break 'b16;
								} else {
									(v175, v176) = (v114, v115);
									break 'b16;
								}
							}
							v177 = bic_r(v123, v175);
							v178 = bic_r(v177, v66);
							v179 = any(&v178);
							if v179 {
								v205 = bsl_r(v178, sub_r(v113, splat(1u32 as u32)), v113);
								(v112, v113, v114, v115) = (v178, v205, v175, v176);
								continue 'l7;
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
	} else {
		ie0e6d8c80f630db8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, v27, v32, a3, a4);
		return ;
	}
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95e1b1dede0c13f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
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
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ic3bf177955f389fb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95fe010050781d68(cx: Cx) {
	let mut v18: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v66: i64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v119: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v123: u32;
	let mut v127: u64;
	let mut v130: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v144: u64;
	let mut v149: u32;
	let mut v150: bool;
	let mut v164: R<1>;
	let mut v161: u32;
	let mut v162: bool;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: bool;
	let mut v165: bool;
	let mut v173: R<1>;
	let mut v169: u32;
	let mut v171: R<1>;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u64;
	let mut v181: u32;
	let mut v175: i32;
	let mut v177: R<1>;
	let mut v194: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v268: R<1>;
	let mut v269: u32;
	let mut v270: R<1>;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v275: u32;
	let mut v212: i64;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v245: R<1>;
	let mut v247: R<2>;
	let mut v248: u64;
	let mut v249: u64;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v289: u32;
	let mut v256: u32;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v259: u64;
	let mut v261: R<1>;
	let mut v263: bool;
	let mut v297: R<2>;
	let mut v299: u64;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v304: u64;
	let mut v305: u32;
	let mut v310: u32;
	let mut v326: u32;
	let mut v313: u32;
	let mut v314: R<2>;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v317: u32;
	let mut v318: u32;
	let mut v319: u32;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v335: u64;
	let mut v339: R<1>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v431: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: u32;
	let mut v434: u32;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v367: u32;
	let mut v368: u32;
	let mut v369: u32;
	let mut v370: u32;
	let mut v372: u32;
	let mut v373: u32;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v419: u32;
	let mut v444: u32;
	let mut v446: u32;
	let mut v447: u64;
	let mut v448: u64;
	let mut v449: u32;
	let mut v387: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v458: u32;
	let mut v456: u32;
	let mut v392: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v462: u32;
	let mut v465: u32;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v466: u64;
	let mut v467: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v471: u32;
	let mut v475: bool;
	let mut v416: R<1>;
	let mut v479: u32;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: u32;
	let mut v483: bool;
	let mut v485: u32;
	let mut v488: u32;
	let mut v490: u32;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v546: u32;
	let mut v504: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v555: u64;
	let mut v557: u32;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v512: R<1>;
	let mut v513: u32;
	let mut v566: bool;
	let mut v560: u64;
	let mut v562: u32;
	let mut v539: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v576: u32;
	let mut v578: R<1>;
	let mut v680: u32;
	let mut v681: R<2>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: u32;
	let mut v712: u32;
	let mut v713: u32;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: u32;
	let mut v585: R<1>;
	let mut v589: u64;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v1417: u64;
	let mut v1418: u64;
	let mut v599: u32;
	let mut v729: u64;
	let mut v733: R<1>;
	let mut v736: R<2>;
	let mut v738: R<2>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<2>;
	let mut v600: u64;
	let mut v614: u32;
	let mut v756: R<1>;
	let mut v757: R<2>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v627: u32;
	let mut v764: R<2>;
	let mut v635: u32;
	let mut v768: R<1>;
	let mut v769: u32;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v835: R<2>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v639: u32;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v785: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v795: R<2>;
	let mut v798: R<2>;
	let mut v799: R<1>;
	let mut v800: u32;
	let mut v802: R<2>;
	let mut v838: R<1>;
	let mut v839: u32;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v833: R<2>;
	let mut v650: u32;
	let mut v807: u32;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v855: R<1>;
	let mut v860: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: bool;
	let mut v1004: R<2>;
	let mut v869: u32;
	let mut v879: R<2>;
	let mut v880: R<1>;
	let mut v1008: R<1>;
	let mut v1009: u32;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1073: R<2>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v660: u32;
	let mut v664: u32;
	let mut v665: u32;
	let mut v667: u32;
	let mut v670: u32;
	let mut v672: u32;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1025: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<1>;
	let mut v1040: u32;
	let mut v1076: R<1>;
	let mut v1077: u32;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1068: R<2>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v1046: u32;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1093: R<1>;
	let mut v1098: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v1241: u32;
	let mut v1242: R<2>;
	let mut v1243: R<1>;
	let mut v1244: u32;
	let mut v1247: u32;
	let mut v1249: u32;
	let mut v1250: u32;
	let mut v910: R<1>;
	let mut v911: u32;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v1107: u32;
	let mut v1117: R<2>;
	let mut v1118: R<1>;
	let mut v1252: u32;
	let mut v1258: u32;
	let mut v1254: R<1>;
	let mut v1255: u32;
	let mut v1256: u32;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v932: R<1>;
	let mut v933: R<2>;
	let mut v934: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v942: R<2>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v985: u32;
	let mut v960: R<2>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v969: R<2>;
	let mut v973: u32;
	let mut v1259: u32;
	let mut v949: u32;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v976: u32;
	let mut v977: u32;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1132: R<1>;
	let mut v1134: R<1>;
	let mut v980: u64;
	let mut v981: u32;
	let mut v983: u32;
	let mut v1147: R<1>;
	let mut v1148: u32;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1265: R<1>;
	let mut v1266: R<1>;
	let mut v1300: R<1>;
	let mut v1301: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1308: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1316: R<1>;
	let mut v1317: R<1>;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v996: u32;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1164: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<2>;
	let mut v1171: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1179: R<2>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1222: u32;
	let mut v1197: R<2>;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1206: R<2>;
	let mut v1210: u32;
	let mut v1267: u64;
	let mut v1268: u64;
	let mut v1269: u32;
	let mut v1270: u32;
	let mut v1279: u32;
	let mut v1282: R<1>;
	let mut v1283: bool;
	let mut v1343: R<1>;
	let mut v1344: R<1>;
	let mut v1333: R<2>;
	let mut v1334: R<1>;
	let mut v1335: u32;
	let mut v1336: u32;
	let mut v1337: R<2>;
	let mut v1338: R<1>;
	let mut v1339: u32;
	let mut v1340: u32;
	let mut v1186: u32;
	let mut v1144: R<2>;
	let mut v1213: u32;
	let mut v1214: u32;
	let mut v1291: R<1>;
	let mut v1347: R<2>;
	let mut v1352: R<1>;
	let mut v1353: bool;
	let mut v1355: R<1>;
	let mut v1356: R<1>;
	let mut v1360: R<1>;
	let mut v1364: bool;
	let mut v1409: u32;
	let mut v1217: u64;
	let mut v1218: u32;
	let mut v1220: u32;
	let mut v1294: u32;
	let mut v1369: R<1>;
	let mut v1378: u32;
	let mut v1233: u32;
	let mut v1372: u32;
	let mut v1379: R<1>;
	let mut v1380: u32;
	let mut v1381: R<1>;
	let mut v1383: R<2>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1393: R<1>;
	let mut v1394: bool;
	let mut v1398: u32;
	'b5: {
		v18 = R([vdupq_n_u32(u32::MAX); 1]);
		v19 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(3) as u64);
		v23 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v45 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v46 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v47 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v51 = R([vdupq_n_u32(0); 1]);
		v52 = (cx.tg as u64 + 0);
		v53 = (cx.tg as u64 + 272);
		v54 = 0u32;
		v66 = 0i64;
		v76 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v78 = (((v22.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v79 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((v46 != 0)) {
			v82 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v86 = (((v46.wrapping_add((((v47 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v82 >= v86)) {
				return;
			} else {
				v91 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v96 = (((v46.wrapping_add((((v47.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v91 >= v96)) {
					return;
				} else {
					v100 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v105 = (((v46.wrapping_add((((v47.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v100 >= v105)) {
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
	v110 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v111 = iota(cx.lid0);
	v112 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v113 = (cx.fp as u64 + 16896);
	v114 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v19, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45);
	v116 = (cx.fp as u64 + 54784);
	{ let f = [(v116 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v114 as u64) as *mut u8, 176); }
	{ let f = [(v114 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v113 as u64) as *mut u8, 176); }
	v119 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v110);
	if ((v119 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v123 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v119);
			v127 = v20.wrapping_add((((v119.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v130 = v21.wrapping_add(((v119.wrapping_mul(v78) as u64)));
			v136 = ((v119.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v137 = v23.wrapping_add(v136);
			v138 = v24.wrapping_add(v136);
			v139 = v110.wrapping_sub(v123);
			v141 = ceq_r(v111, splat(0u32 as u32));
			v142 = any(&v141);
			if v142 {
				'b17: {
					v144 = v52.wrapping_add(0u64);
					v149 = (((v137.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v150 = (v139 >= v149);
					if v150 {
						v164 = splat(if v150 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v161 = (((v138.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v162 = (v161 != 0u32);
							if v162 {
								v173 = splat(if v162 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v169 = (((v138.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v171 = bsl_r(v141, splat(if ((v169 != 0u32)) { u32::MAX } else { 0 }), splat(if v162 { u32::MAX } else { 0 }));
								v173 = v171;
								break 'b24;
							}
						}
						v175 = (words1(and_r(v173, splat(1)))[first(&v141)] as i32);
						v177 = bsl_r(v141, splat(if ((v175 != 0)) { u32::MAX } else { 0 }), splat(if v150 { u32::MAX } else { 0 }));
						v164 = v177;
						break 'b17;
					}
				}
				'b27: {
					v165 = (words1(v164)[first(&v141)] != 0);
					if v165 {
						v181 = 1u32;
						break 'b27;
					} else {
						v181 = 0u32;
						break 'b27;
					}
				}
				(((v144 as u64)) as *mut u32).write_unaligned(v181);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v154 = v52.wrapping_add(0u64);
		v155 = (((v154 as u64)) as *const u32).read_unaligned();
		v156 = (v155 != 0u32);
		if v156 {
			return;
		} else {
			v186 = (((v127.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v113, v186);
			v189 = (((v187.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v189 != 18446744073709551615u64)) {
				return;
			} else {
				'b32: {
					v194 = (((v127.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v195 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v113, v194);
					v197 = (((v127.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v113, v197);
					if v142 {
						if v142 {
							v233 = v198.wrapping_add(328u64);
							v234 = (((v233 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v234 as u32)))) {
								(v204, v205, v206, v207) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32));
								'l36: loop {
									'b42: {
										v212 = (((v198.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v204)) as u64))) as u64)) as *const i64).read_unaligned();
										v213 = bsl_w(v141, splat64(v212 as u64), v205);
										v214 = lo::<1, 2>(v213);
										v215 = fla(cx.fp as u64 + 38400, 16);
										zro(at((cx.fp as u64 + 38400), iota(0), 16), &v141, 16);
										{ let i = words1(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v218 = fla(cx.fp as u64 + 38404, 16);
										{ let i = words1(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64 + 38404)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v220 = fla(cx.fp as u64 + 38408, 16);
										{ let i = words1(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64 + 38408)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v222 = fla(cx.fp as u64 + 38412, 16);
										{ let i = words1(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64 + 38412)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v224 = (words1(v214)[first(&v141)] as u32);
										v225 = ib5371e5676834e6b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v141, v195, splat(v224 as u32), 0u32, v215);
										v226 = bsl_r(v141, v225, v206);
										v228 = ceq_r(v226, splat(4294967295u32 as u32));
										v229 = and_r(v141, v228);
										v230 = bic_r(v141, v229);
										v231 = any(&v230);
										if v231 {
											{ let i = words1(v226); stj_u32(v230, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v245 = add_r(v226, splat(8u32 as u32));
											v247 = add64(splat64(v195 as u64), cat_w(v245, R([vdupq_n_u32(0); 1])));
											v248 = v195.wrapping_add(376u64);
											v249 = (((v248 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v245); stj_u32(v230, splat(((v249 as u32)) as u32), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v248 as u64)) as *mut u64).write_unaligned((l64(cat_w(v226, R([vdupq_n_u32(0); 1])))[last(&v230)] as u64));
											break 'b42;
										} else {
											break 'b42;
										}
									}
									if v142 {
										v256 = v204.wrapping_add(1u32);
										if v142 {
											v259 = (((v233 as u64)) as *const u64).read_unaligned();
											v261 = bsl_r(v141, splat(((v259 as u32)) as u32), v207);
											v263 = (words1(clt_r(splat(v256 as u32), v261))[first(&v141)] != 0);
											if v263 {
												(v204, v205, v206, v207) = (v256, v213, v226, v261);
												continue 'l36;
											} else {
												break 'b32;
											}
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
							} else {
								break 'b32;
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				}
				(v268, v269, v270) = (v18, 0u32, v51);
				'l35: loop {
					'b41: {
						v275 = (((base_on(&v268, (v187.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v269)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v275 == 4294967295u32)) {
							v281 = orr_r(v270, v268);
							v284 = v281;
							break 'b41;
						} else {
							v284 = v270;
							break 'b41;
						}
					}
					'b49: {
						v285 = bic_r(v268, v284);
						v286 = any(&v285);
						if v286 {
							v289 = if any(&v285) { v269.wrapping_add(1u32) } else { v269 };
							if v286 {
								if ((v289 < 9u32)) {
									(v268, v269, v270) = (v285, v289, v284);
									continue 'l35;
								} else {
									break 'b49;
								}
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					v278 = bic_r(v18, v284);
					v279 = any(&v278);
					if v279 {
						'b62: {
							v297 = fla(cx.fp as u64 + 37888, 176);
							cpy(at((cx.fp as u64 + 37888), iota(0), 176), [(v113 as u64); 16], &v278, 176);
							v299 = (((v130 as u64)) as *const u64).read_unaligned();
							v301 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v278, v297, splat(((v299 as u32)) as u32));
							v302 = (l64(v301)[first(&v278)] as u64);
							v304 = (((v302.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v305 = (v304 as u32);
							v310 = (((v187.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v305)) as u64))) as u64)) as *const u32).read_unaligned();
							if v279 {
								if ((0u32 < v305)) {
									(v313, v314, v315, v316, v317, v318, v319) = (0u32, splat64(v66 as u64), splat(v54 as u32), v54, v54, v54, 0u32);
									'l63: loop {
										'b69: {
											v320 = add_r(splat(v313 as u32), v111);
											v321 = clt_r(v320, splat(v305 as u32));
											v322 = v321;
											v323 = and_r(v278, v322);
											v324 = any(&v323);
											if v324 {
												v335 = (l64(v301)[first(&v323)] as u64);
												v339 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v320), splat(0u32 as u32))));
												v342 = ld_u64((0u64.wrapping_add((v335 as u64))) as *const u8, ix_on(v323, v339), 1);
												v344 = bsl_w(v323, v342, v314);
												v346 = ibf20ab25b7321fa3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v323, v195, (lo::<1, 2>(v344)));
												v348 = bsl_r(v323, ceq_r(v346, splat(4294967295u32 as u32)), v321);
												(v351, v352) = (v348, v344);
												break 'b69;
											} else {
												(v351, v352) = (v321, v314);
												break 'b69;
											}
										}
										'b75: {
											v353 = v351;
											v354 = and_r(v278, v353);
											v355 = bic_r(v278, v353);
											v357 = bsl_r(v355, splat(0u32 as u32), bsl_r(v354, splat(1u32 as u32), v315));
											v358 = and_r(v111, splat(15));
											v359 = R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-4))));
											v360 = v112.checked_div(16u32).unwrap_or(0);
											if ((v360 <= 1u32)) {
												v363 = { let v = words1(v357); let b = bits(&v278); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v364 = if any(&v278) { v363 } else { v316 };
												(v367, v368, v369) = (v364, v317, v318);
												break 'b75;
											} else {
												if v279 {
													'b87: {
														v372 = { let v = words1(v357); let b = bits(&v278); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v373 = if any(&v278) { v372 } else { v317 };
														v375 = ceq_r(v358, splat(0u32 as u32));
														v376 = and_r(v278, v375);
														v377 = any(&v376);
														if v377 {
															{ let i = words1(v359); stj_u32(v376, splat(v373 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b87;
														} else {
															break 'b87;
														}
													}
													v387 = fla(cx.fp as u64 + 39936, 4);
													{ let i = words1(iota(0)); stj_u32(v278, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v390, v391) = (v278, v358);
													'l92: loop {
														'b100: {
															v392 = any(&v390);
															if v392 {
																v401 = clt_r(v391, splat(v360 as u32));
																v402 = and_r(v390, v401);
																v403 = any(&v402);
																if v403 {
																	v409 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v402, v391), 4);
																	v410 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v402, add_r(v410, v409), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	if v403 {
																		v416 = bsl_r(v402, add_r(v391, splat(16u32 as u32)), v391);
																		(v390, v391) = (v402, v416);
																		continue 'l92;
																	} else {
																		break 'b100;
																	}
																} else {
																	break 'b100;
																}
															} else {
																break 'b100;
															}
														}
														v394 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v395 = { let v = words1(v394); let b = bits(&v278); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v396 = if any(&v278) { v395 } else { v318 };
														v398 = if any(&v278) { v396 } else { v316 };
														(v367, v368, v369) = (v398, v373, v396);
														break 'b75;
													}
												} else {
													(v367, v368, v369) = (v316, v317, v318);
													break 'b75;
												}
											}
										}
										v370 = v319.wrapping_add(v367);
										if v279 {
											v419 = v313.wrapping_add(v112);
											if v279 {
												if ((v419 < v305)) {
													(v313, v314, v315, v316, v317, v318, v319) = (v419, v352, v357, v367, v368, v369, v370);
													continue 'l63;
												} else {
													v326 = v370;
													break 'b62;
												}
											} else {
												v326 = v370;
												break 'b62;
											}
										} else {
											v326 = v370;
											break 'b62;
										}
									}
								} else {
									v326 = 0u32;
									break 'b62;
								}
							} else {
								v326 = 0u32;
								break 'b62;
							}
						}
						'b68: {
							v327 = and_r(v278, v141);
							v328 = any(&v327);
							if v328 {
								(((v154 as u64)) as *mut u32).write_unaligned(v326);
								break 'b68;
							} else {
								break 'b68;
							}
						}
						'b74: {
							v431 = (((v154 as u64)) as *const u32).read_unaligned();
							if v328 {
								v434 = i5326dccb8bb49240(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v327, v195, v431);
								v435 = bsl_r(v327, splat(v434 as u32), splat(0u32 as u32));
								v438 = v435;
								break 'b74;
							} else {
								v438 = splat(0u32 as u32);
								break 'b74;
							}
						}
						'b84: {
							if v328 {
								(((v154 as u64)) as *mut u32).write_unaligned((words1(v438)[last(&v327)] as u32));
								break 'b84;
							} else {
								break 'b84;
							}
						}
						'b93: {
							v444 = (((v154 as u64)) as *const u32).read_unaligned();
							v446 = i2518f02a26a37d22(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v278, v195, v431);
							v447 = v195.wrapping_add(360u64);
							v448 = (((v447 as u64)) as *const u64).read_unaligned();
							v449 = (v448 as u32);
							if ((v449 == 0u32)) {
								v458 = 0u32;
								break 'b93;
							} else {
								v456 = (((v195.wrapping_add(((v449.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v458 = v456;
								break 'b93;
							}
						}
						'b101: {
							if ((v446 != v458)) {
								v462 = 32u32.wrapping_add(4u32.wrapping_mul(v446));
								v465 = v462;
								break 'b101;
							} else {
								v465 = 0u32;
								break 'b101;
							}
						}
						'b106: {
							v466 = v195.wrapping_add(352u64);
							v467 = (((v466 as u64)) as *const u64).read_unaligned();
							v468 = 384u64.wrapping_add(v467);
							v470 = v468.wrapping_add(((v465 as u64)));
							v471 = v431.wrapping_sub(v444);
							v475 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v278, v138, 13u32, v470.wrapping_add((((v471 as u64)).wrapping_mul(68u64))));
							if v475 {
								v479 = 1u32;
								break 'b106;
							} else {
								v479 = 0u32;
								break 'b106;
							}
						}
						'b109: {
							v480 = and_r(v111, splat(15));
							v481 = R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-4))));
							v482 = v112.checked_div(16u32).unwrap_or(0);
							v483 = (v482 <= 1u32);
							if v483 {
								v485 = { let v = words1(splat(v479 as u32)); let b = bits(&v278); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v488 = v485;
								break 'b109;
							} else {
								if v279 {
									'b117: {
										v490 = { let v = words1(splat(v479 as u32)); let b = bits(&v278); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v492 = ceq_r(v480, splat(0u32 as u32));
										v493 = and_r(v278, v492);
										v494 = any(&v493);
										if v494 {
											{ let i = words1(v481); stj_u32(v493, splat(v490 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b117;
										} else {
											break 'b117;
										}
									}
									v504 = fla(cx.fp as u64 + 39936, 4);
									{ let i = words1(iota(0)); stj_u32(v278, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v507, v508, v509) = (v278, v480, splat(v54 as u32));
									'l120: loop {
										'b129: {
											v510 = any(&v507);
											if v510 {
												v517 = clt_r(v508, splat(v482 as u32));
												v518 = and_r(v507, v517);
												v519 = any(&v518);
												if v519 {
													v524 = add64(splat64(v52 as u64), mul64(cat_w(v508, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v525 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v518, v508), 4);
													v526 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													v528 = clt_r(v525, v526);
													v529 = and_r(v518, v528);
													v530 = bic_r(v518, v528);
													v531 = ld_u32(base_on(&v529, 0u64.wrapping_add((v52 as u64))), ix_on(v529, v508), 4);
													v532 = bsl_r(v529, v531, v509);
													v533 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													v534 = bsl_r(v530, v533, v532);
													{ let i = words1(iota(0)); stj_u32(v518, v534, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													if v519 {
														v539 = bsl_r(v518, add_r(v508, splat(16u32 as u32)), v508);
														(v507, v508, v509) = (v518, v539, v534);
														continue 'l120;
													} else {
														break 'b129;
													}
												} else {
													break 'b129;
												}
											} else {
												break 'b129;
											}
										}
										v512 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
										v513 = { let v = words1(v512); let b = bits(&v278); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v488 = v513;
										break 'b109;
									}
								} else {
									v488 = v54;
									break 'b109;
								}
							}
						}
						'b116: {
							if v328 {
								(((v154 as u64)) as *mut u32).write_unaligned(v488);
								break 'b116;
							} else {
								break 'b116;
							}
						}
						v546 = (((v154 as u64)) as *const u32).read_unaligned();
						if ((v546 == 0u32)) {
							return;
						} else {
							if v279 {
								'b131: {
									if ((v465 != 0u32)) {
										v555 = (((v466 as u64)) as *const u64).read_unaligned();
										v557 = 384u32.wrapping_add(((v555 as u32)));
										(v564, v565) = (v278, v111);
										'l130: loop {
											'b140: {
												v566 = any(&v564);
												if v566 {
													v571 = clt_r(v565, splat(v446 as u32));
													v572 = and_r(v564, v571);
													v573 = any(&v572);
													if v573 {
														v576 = v557.wrapping_add(32u32);
														v578 = add_r(splat(v576 as u32), mul_r(splat(4u32 as u32), v565));
														{ let i = words1(v578); stj_u32(v572, splat(0u32 as u32), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														if v573 {
															v585 = bsl_r(v572, add_r(v565, splat(v112 as u32)), v565);
															(v564, v565) = (v572, v585);
															continue 'l130;
														} else {
															break 'b140;
														}
													} else {
														break 'b140;
													}
												} else {
													break 'b140;
												}
											}
											'b153: {
												if v328 {
													'b159: {
														v589 = v195.wrapping_add(((v557 as u64)));
														(((v589 as u64)) as *mut u32).write_unaligned(0u32);
														(((v195.wrapping_add(((v557.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
														if v328 {
															v599 = 0u32;
															'l158: loop {
																v600 = v589.wrapping_add(8u64);
																(((v600.wrapping_add(((2u32.wrapping_mul(v599) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
																if v328 {
																	v627 = v599.wrapping_add(1u32);
																	if v328 {
																		if ((v627 < 4u32)) {
																			v599 = v627;
																			continue 'l158;
																		} else {
																			break 'b159;
																		}
																	} else {
																		break 'b159;
																	}
																} else {
																	break 'b159;
																}
															}
														} else {
															break 'b159;
														}
													}
													(((v195.wrapping_add(((v557.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v446);
													(((v195.wrapping_add(((v557.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v614 = v557.wrapping_add(32u32);
													(((v466 as u64)) as *mut u64).write_unaligned(((v614.wrapping_add(4u32.wrapping_mul(v446)).wrapping_sub(384u32) as u64)));
													(((v447 as u64)) as *mut u64).write_unaligned(((v557 as u64)));
													(((v195.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
													if v328 {
														if ((384u32 < v557)) {
															v635 = 384u32;
															'l177: loop {
																'b193: {
																	v639 = (((v195.wrapping_add(((v635.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v639 <= 4u32)) {
																		v650 = (((v195.wrapping_add(((v635 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v650 != 4294967295u32)) {
																			id199b45ac830ff2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v327, v195, v635);
																			break 'b193;
																		} else {
																			break 'b193;
																		}
																	} else {
																		break 'b193;
																	}
																}
																if v328 {
																	v660 = (((v195.wrapping_add(((v635.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v664 = (((v195.wrapping_add(((v635.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v665 = v635.wrapping_add(32u32);
																	v667 = 4u32.wrapping_mul(v660).wrapping_add(7u32);
																	v670 = v665.wrapping_add(((v667 & ((!7u32)))));
																	v672 = v670.wrapping_add(8u32.wrapping_mul(v664));
																	if v328 {
																		if ((v672 < v557)) {
																			v635 = v672;
																			continue 'l177;
																		} else {
																			break 'b153;
																		}
																	} else {
																		break 'b153;
																	}
																} else {
																	break 'b153;
																}
															}
														} else {
															break 'b153;
														}
													} else {
														break 'b153;
													}
												} else {
													break 'b153;
												}
											}
											break 'b131;
										}
									} else {
										break 'b131;
									}
								}
								'b143: {
									v560 = (((v466 as u64)) as *const u64).read_unaligned();
									v562 = 384u32.wrapping_add(((v560 as u32)));
									if v279 {
										if ((0u32 < v305)) {
											(v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), 0u32, v54, v54, splat(v54 as u32), splat(v54 as u32), 0u32);
											'l148: loop {
												'b160: {
													v717 = add_r(splat(v680 as u32), v111);
													v718 = clt_r(v717, splat(v305 as u32));
													v719 = v718;
													v720 = and_r(v278, v719);
													v721 = any(&v720);
													if v721 {
														v729 = (l64(v301)[first(&v720)] as u64);
														v733 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v717), splat(0u32 as u32))));
														v736 = ld_u64((0u64.wrapping_add((v729 as u64))) as *const u8, ix_on(v720, v733), 1);
														v738 = bsl_w(v720, v736, v681);
														v740 = bsl_r(v720, (lo::<1, 2>(v738)), splat(0u32 as u32));
														v741 = ibf20ab25b7321fa3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v720, v195, v740);
														v742 = bsl_r(v720, v741, splat(4294967295u32 as u32));
														v744 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v717));
														v747 = ld_u32((0u64.wrapping_add((v187 as u64))) as *const u8, ix_on(v720, v744), 1);
														v748 = bsl_r(v720, v747, splat(0u32 as u32));
														(v751, v752, v753, v754) = (v742, v748, v740, v738);
														break 'b160;
													} else {
														(v751, v752, v753, v754) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v681);
														break 'b160;
													}
												}
												'b182: {
													v756 = and_r(v718, ceq_r(v751, splat(4294967295u32 as u32)));
													v757 = fla(cx.fp as u64 + 34816, 8);
													v758 = v756;
													v759 = and_r(v278, v758);
													v760 = bic_r(v278, v758);
													v762 = bsl_r(v760, splat(0u32 as u32), bsl_r(v759, splat(1u32 as u32), v682));
													if v483 {
														'b179: {
															v764 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v278, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v279 {
																(v768, v769, v770, v771) = (v762, 1u32, v683, v684);
																'l178: loop {
																	v772 = { let v = words1(v768); let l = words1(splat(v769 as u32)); let b = bits(&v278); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v773 = iota(cx.lid0 % 32);
																	v775 = cge_r(v773, splat(v769 as u32));
																	v776 = and_r(v278, v775);
																	v777 = bic_r(v278, v775);
																	v779 = bsl_r(v777, v768, bsl_r(v776, v772, v770));
																	v780 = bsl_r(v278, v779, v771);
																	v782 = cge_r(v480, splat(v769 as u32));
																	v783 = and_r(v278, v782);
																	v785 = bsl_r(v783, add_r(v768, v780), v768);
																	if v279 {
																		v807 = v769.wrapping_shl(1u32 as u32);
																		if v279 {
																			if ((v807 < 16u32)) {
																				(v768, v769, v770, v771) = (v785, v807, v779, v780);
																				continue 'l178;
																			} else {
																				(v787, v788, v789) = (v785, v779, v780);
																				break 'b179;
																			}
																		} else {
																			(v787, v788, v789) = (v785, v779, v780);
																			break 'b179;
																		}
																	} else {
																		(v787, v788, v789) = (v785, v779, v780);
																		break 'b179;
																	}
																}
															} else {
																(v787, v788, v789) = (v762, v683, v684);
																break 'b179;
															}
														}
														v790 = bsl_r(v278, v787, v685);
														v791 = { let v = words1(v790); let l = words1(splat(15u32 as u32)); let b = bits(&v278); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v792 = bsl_r(v278, v791, v686);
														{ let i = words1(iota(0)); stj_u32(v278, v792, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v794 = bsl_r(v278, v787, v687);
														v795 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v278, sub_r(v794, v762), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v798 = fla(cx.fp as u64 + 39684, 8);
														v799 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v800 = (((cx.fp as u64 + 39936).wrapping_add(first(&v278) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v278, splat(v800 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v802 = fla(cx.fp as u64 + 40960, 8);
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v278, 8);
														(v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826, v827, v828) = (v788, v789, v790, v792, v794, v688, v689, v690, v691, v692, v693, v694, v695, v696);
														break 'b182;
													} else {
														if v279 {
															'b188: {
																v835 = fla(cx.fp as u64 + 39936, 4);
																if v279 {
																	(v838, v839, v840, v841) = (v762, 1u32, v688, v689);
																	'l187: loop {
																		v842 = { let v = words1(v838); let l = words1(splat(v839 as u32)); let b = bits(&v278); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v843 = iota(cx.lid0 % 32);
																		v845 = cge_r(v843, splat(v839 as u32));
																		v846 = and_r(v278, v845);
																		v847 = bic_r(v278, v845);
																		v849 = bsl_r(v847, v838, bsl_r(v846, v842, v840));
																		v850 = bsl_r(v278, v849, v841);
																		v852 = cge_r(v480, splat(v839 as u32));
																		v853 = and_r(v278, v852);
																		v855 = bsl_r(v853, add_r(v838, v850), v838);
																		if v279 {
																			v869 = v839.wrapping_shl(1u32 as u32);
																			if v279 {
																				if ((v869 < 16u32)) {
																					(v838, v839, v840, v841) = (v855, v869, v849, v850);
																					continue 'l187;
																				} else {
																					(v857, v858, v859) = (v855, v849, v850);
																					break 'b188;
																				}
																			} else {
																				(v857, v858, v859) = (v855, v849, v850);
																				break 'b188;
																			}
																		} else {
																			(v857, v858, v859) = (v855, v849, v850);
																			break 'b188;
																		}
																	}
																} else {
																	(v857, v858, v859) = (v762, v688, v689);
																	break 'b188;
																}
															}
															'b210: {
																v860 = bsl_r(v278, v857, v690);
																{ let i = words1(iota(0)); stj_u32(v278, v860, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v863 = ceq_r(v480, splat(15u32 as u32));
																v864 = and_r(v278, v863);
																v865 = any(&v864);
																if v865 {
																	v879 = add64(splat64(v52 as u64), mul64(cat_w(v481, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v880 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v481); stj_u32(v864, v880, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b210;
																} else {
																	break 'b210;
																}
															}
															'b258: {
																if ((v482 <= 16u32)) {
																	'b244: {
																		v888 = clt_r(v480, splat(v482 as u32));
																		v889 = and_r(v278, v888);
																		v890 = bic_r(v278, v888);
																		v894 = ld_u32(base_on(&v889, 0u64.wrapping_add((v52 as u64))), ix_on(v889, v480), 4);
																		v896 = bsl_r(v890, splat(0u32 as u32), bsl_r(v889, v894, v691));
																		if v279 {
																			(v910, v911, v912, v913) = (v896, 1u32, v692, v693);
																			'l243: loop {
																				v914 = { let v = words1(v910); let l = words1(splat(v911 as u32)); let b = bits(&v278); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v915 = iota(cx.lid0 % 32);
																				v917 = cge_r(v915, splat(v911 as u32));
																				v918 = and_r(v278, v917);
																				v919 = bic_r(v278, v917);
																				v921 = bsl_r(v919, v910, bsl_r(v918, v914, v912));
																				v922 = bsl_r(v278, v921, v913);
																				v924 = cge_r(v480, splat(v911 as u32));
																				v925 = and_r(v278, v924);
																				v927 = bsl_r(v925, add_r(v910, v922), v910);
																				if v279 {
																					v949 = v911.wrapping_shl(1u32 as u32);
																					if v279 {
																						if ((v949 < 16u32)) {
																							(v910, v911, v912, v913) = (v927, v949, v921, v922);
																							continue 'l243;
																						} else {
																							(v929, v930, v931) = (v927, v921, v922);
																							break 'b244;
																						}
																					} else {
																						(v929, v930, v931) = (v927, v921, v922);
																						break 'b244;
																					}
																				} else {
																					(v929, v930, v931) = (v927, v921, v922);
																					break 'b244;
																				}
																			}
																		} else {
																			(v929, v930, v931) = (v896, v692, v693);
																			break 'b244;
																		}
																	}
																	v932 = bsl_r(v278, v929, v694);
																	v933 = fla(cx.fp as u64 + 39680, 8);
																	v934 = sub_r(v932, v896);
																	v936 = { let v = words1(v934); let l = words1(and_r(v481, splat(15u32 as u32))); let b = bits(&v278); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v937 = bsl_r(v278, v936, v695);
																	v938 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v278, sub_r(add_r(v937, v938), v762), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v942 = fla(cx.fp as u64 + 39684, 8);
																	v943 = { let v = words1(v932); let l = words1(splat(15u32 as u32)); let b = bits(&v278); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v944 = bsl_r(v278, v943, v696);
																	{ let i = words1(iota(0)); stj_u32(v278, v944, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v899, v900, v901, v902, v903, v904) = (v896, v930, v931, v932, v937, v944);
																	break 'b258;
																} else {
																	'b247: {
																		if v328 {
																			'b261: {
																				if v328 {
																					if ((0u32 < v482)) {
																						(v976, v977) = (0u32, 0u32);
																						'l271: loop {
																							v980 = v52.wrapping_add((((v976 as u64)).wrapping_mul(4u64)));
																							v981 = (((v980 as u64)) as *const u32).read_unaligned();
																							(((v980 as u64)) as *mut u32).write_unaligned(v977);
																							v983 = v977.wrapping_add(v981);
																							if v328 {
																								v996 = v976.wrapping_add(1u32);
																								if v328 {
																									if ((v996 < v482)) {
																										(v976, v977) = (v996, v983);
																										continue 'l271;
																									} else {
																										v985 = v983;
																										break 'b261;
																									}
																								} else {
																									v985 = v983;
																									break 'b261;
																								}
																							} else {
																								v985 = v983;
																								break 'b261;
																							}
																						}
																					} else {
																						v985 = 0u32;
																						break 'b261;
																					}
																				} else {
																					v985 = 0u32;
																					break 'b261;
																				}
																			}
																			(((v52.wrapping_add((((v482 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v985);
																			break 'b247;
																		} else {
																			break 'b247;
																		}
																	}
																	v960 = fla(cx.fp as u64 + 39680, 8);
																	v964 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v278, v481), 4);
																	v965 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v278, sub_r(add_r(v964, v965), v762), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v969 = fla(cx.fp as u64 + 39684, 8);
																	v973 = (((v52.wrapping_add((((v482 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v278, splat(v973 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v899, v900, v901, v902, v903, v904) = (v691, v692, v693, v694, v695, v696);
																	break 'b258;
																}
															}
															v906 = fla(cx.fp as u64 + 39680, 8);
															v907 = fla(cx.fp as u64 + 40960, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v278, 8);
															(v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826, v827, v828) = (v683, v684, v685, v686, v687, v858, v859, v860, v899, v900, v901, v902, v903, v904);
															break 'b182;
														} else {
															(v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826, v827, v828) = (v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696);
															break 'b182;
														}
													}
												}
												'b215: {
													v829 = fla(cx.fp as u64 + 40960, 8);
													v830 = fla(cx.fp as u64 + 35072, 8);
													cpy(at((cx.fp as u64 + 35072), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v278, 8);
													cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 35072), iota(0), 8), &v278, 8);
													v833 = fla(cx.fp as u64 + 35328, 8);
													if v483 {
														'b212: {
															v1004 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v278, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v279 {
																(v1008, v1009, v1010, v1011) = (v752, 1u32, v697, v698);
																'l211: loop {
																	v1012 = { let v = words1(v1008); let l = words1(splat(v1009 as u32)); let b = bits(&v278); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v1013 = iota(cx.lid0 % 32);
																	v1015 = cge_r(v1013, splat(v1009 as u32));
																	v1016 = and_r(v278, v1015);
																	v1017 = bic_r(v278, v1015);
																	v1019 = bsl_r(v1017, v1008, bsl_r(v1016, v1012, v1010));
																	v1020 = bsl_r(v278, v1019, v1011);
																	v1022 = cge_r(v480, splat(v1009 as u32));
																	v1023 = and_r(v278, v1022);
																	v1025 = bsl_r(v1023, add_r(v1008, v1020), v1008);
																	if v279 {
																		v1046 = v1009.wrapping_shl(1u32 as u32);
																		if v279 {
																			if ((v1046 < 16u32)) {
																				(v1008, v1009, v1010, v1011) = (v1025, v1046, v1019, v1020);
																				continue 'l211;
																			} else {
																				(v1027, v1028, v1029) = (v1025, v1019, v1020);
																				break 'b212;
																			}
																		} else {
																			(v1027, v1028, v1029) = (v1025, v1019, v1020);
																			break 'b212;
																		}
																	} else {
																		(v1027, v1028, v1029) = (v1025, v1019, v1020);
																		break 'b212;
																	}
																}
															} else {
																(v1027, v1028, v1029) = (v752, v697, v698);
																break 'b212;
															}
														}
														v1030 = bsl_r(v278, v1027, v699);
														v1031 = { let v = words1(v1030); let l = words1(splat(15u32 as u32)); let b = bits(&v278); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v1032 = bsl_r(v278, v1031, v700);
														{ let i = words1(iota(0)); stj_u32(v278, v1032, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v1034 = bsl_r(v278, v1027, v701);
														v1035 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v278, sub_r(v1034, v752), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1038 = fla(cx.fp as u64 + 39684, 8);
														v1039 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v1040 = (((cx.fp as u64 + 39936).wrapping_add(first(&v278) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v278, splat(v1040 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v278, 8);
														(v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067) = (v1028, v1029, v1030, v1032, v1034, v702, v703, v704, v705, v706, v707, v708, v709, v710);
														break 'b215;
													} else {
														if v279 {
															'b225: {
																v1073 = fla(cx.fp as u64 + 39936, 4);
																if v279 {
																	(v1076, v1077, v1078, v1079) = (v752, 1u32, v702, v703);
																	'l224: loop {
																		v1080 = { let v = words1(v1076); let l = words1(splat(v1077 as u32)); let b = bits(&v278); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1081 = iota(cx.lid0 % 32);
																		v1083 = cge_r(v1081, splat(v1077 as u32));
																		v1084 = and_r(v278, v1083);
																		v1085 = bic_r(v278, v1083);
																		v1087 = bsl_r(v1085, v1076, bsl_r(v1084, v1080, v1078));
																		v1088 = bsl_r(v278, v1087, v1079);
																		v1090 = cge_r(v480, splat(v1077 as u32));
																		v1091 = and_r(v278, v1090);
																		v1093 = bsl_r(v1091, add_r(v1076, v1088), v1076);
																		if v279 {
																			v1107 = v1077.wrapping_shl(1u32 as u32);
																			if v279 {
																				if ((v1107 < 16u32)) {
																					(v1076, v1077, v1078, v1079) = (v1093, v1107, v1087, v1088);
																					continue 'l224;
																				} else {
																					(v1095, v1096, v1097) = (v1093, v1087, v1088);
																					break 'b225;
																				}
																			} else {
																				(v1095, v1096, v1097) = (v1093, v1087, v1088);
																				break 'b225;
																			}
																		} else {
																			(v1095, v1096, v1097) = (v1093, v1087, v1088);
																			break 'b225;
																		}
																	}
																} else {
																	(v1095, v1096, v1097) = (v752, v702, v703);
																	break 'b225;
																}
															}
															'b252: {
																v1098 = bsl_r(v278, v1095, v704);
																{ let i = words1(iota(0)); stj_u32(v278, v1098, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v1101 = ceq_r(v480, splat(15u32 as u32));
																v1102 = and_r(v278, v1101);
																v1103 = any(&v1102);
																if v1103 {
																	v1117 = add64(splat64(v52 as u64), mul64(cat_w(v481, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1118 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v481); stj_u32(v1102, v1118, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b252;
																} else {
																	break 'b252;
																}
															}
															'b297: {
																if ((v482 <= 16u32)) {
																	'b285: {
																		v1126 = clt_r(v480, splat(v482 as u32));
																		v1127 = and_r(v278, v1126);
																		v1128 = bic_r(v278, v1126);
																		v1132 = ld_u32(base_on(&v1127, 0u64.wrapping_add((v52 as u64))), ix_on(v1127, v480), 4);
																		v1134 = bsl_r(v1128, splat(0u32 as u32), bsl_r(v1127, v1132, v705));
																		if v279 {
																			(v1147, v1148, v1149, v1150) = (v1134, 1u32, v706, v707);
																			'l284: loop {
																				v1151 = { let v = words1(v1147); let l = words1(splat(v1148 as u32)); let b = bits(&v278); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v1152 = iota(cx.lid0 % 32);
																				v1154 = cge_r(v1152, splat(v1148 as u32));
																				v1155 = and_r(v278, v1154);
																				v1156 = bic_r(v278, v1154);
																				v1158 = bsl_r(v1156, v1147, bsl_r(v1155, v1151, v1149));
																				v1159 = bsl_r(v278, v1158, v1150);
																				v1161 = cge_r(v480, splat(v1148 as u32));
																				v1162 = and_r(v278, v1161);
																				v1164 = bsl_r(v1162, add_r(v1147, v1159), v1147);
																				if v279 {
																					v1186 = v1148.wrapping_shl(1u32 as u32);
																					if v279 {
																						if ((v1186 < 16u32)) {
																							(v1147, v1148, v1149, v1150) = (v1164, v1186, v1158, v1159);
																							continue 'l284;
																						} else {
																							(v1166, v1167, v1168) = (v1164, v1158, v1159);
																							break 'b285;
																						}
																					} else {
																						(v1166, v1167, v1168) = (v1164, v1158, v1159);
																						break 'b285;
																					}
																				} else {
																					(v1166, v1167, v1168) = (v1164, v1158, v1159);
																					break 'b285;
																				}
																			}
																		} else {
																			(v1166, v1167, v1168) = (v1134, v706, v707);
																			break 'b285;
																		}
																	}
																	v1169 = bsl_r(v278, v1166, v708);
																	v1170 = fla(cx.fp as u64 + 39680, 8);
																	v1171 = sub_r(v1169, v1134);
																	v1173 = { let v = words1(v1171); let l = words1(and_r(v481, splat(15u32 as u32))); let b = bits(&v278); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1174 = bsl_r(v278, v1173, v709);
																	v1175 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v278, sub_r(add_r(v1174, v1175), v752), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1179 = fla(cx.fp as u64 + 39684, 8);
																	v1180 = { let v = words1(v1169); let l = words1(splat(15u32 as u32)); let b = bits(&v278); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1181 = bsl_r(v278, v1180, v710);
																	{ let i = words1(iota(0)); stj_u32(v278, v1181, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1137, v1138, v1139, v1140, v1141, v1142) = (v1134, v1167, v1168, v1169, v1174, v1181);
																	break 'b297;
																} else {
																	'b288: {
																		if v328 {
																			'b300: {
																				if v328 {
																					if ((0u32 < v482)) {
																						(v1213, v1214) = (0u32, 0u32);
																						'l311: loop {
																							v1217 = v52.wrapping_add((((v1213 as u64)).wrapping_mul(4u64)));
																							v1218 = (((v1217 as u64)) as *const u32).read_unaligned();
																							(((v1217 as u64)) as *mut u32).write_unaligned(v1214);
																							v1220 = v1214.wrapping_add(v1218);
																							if v328 {
																								v1233 = v1213.wrapping_add(1u32);
																								if v328 {
																									if ((v1233 < v482)) {
																										(v1213, v1214) = (v1233, v1220);
																										continue 'l311;
																									} else {
																										v1222 = v1220;
																										break 'b300;
																									}
																								} else {
																									v1222 = v1220;
																									break 'b300;
																								}
																							} else {
																								v1222 = v1220;
																								break 'b300;
																							}
																						}
																					} else {
																						v1222 = 0u32;
																						break 'b300;
																					}
																				} else {
																					v1222 = 0u32;
																					break 'b300;
																				}
																			}
																			(((v52.wrapping_add((((v482 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1222);
																			break 'b288;
																		} else {
																			break 'b288;
																		}
																	}
																	v1197 = fla(cx.fp as u64 + 39680, 8);
																	v1201 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v278, v481), 4);
																	v1202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v278, sub_r(add_r(v1201, v1202), v752), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1206 = fla(cx.fp as u64 + 39684, 8);
																	v1210 = (((v52.wrapping_add((((v482 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v278, splat(v1210 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1137, v1138, v1139, v1140, v1141, v1142) = (v705, v706, v707, v708, v709, v710);
																	break 'b297;
																}
															}
															v1144 = fla(cx.fp as u64 + 39680, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v278, 8);
															(v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067) = (v697, v698, v699, v700, v701, v1096, v1097, v1098, v1137, v1138, v1139, v1140, v1141, v1142);
															break 'b215;
														} else {
															(v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067) = (v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710);
															break 'b215;
														}
													}
												}
												'b242: {
													v1068 = fla(cx.fp as u64 + 35584, 8);
													cpy(at((cx.fp as u64 + 35584), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v278, 8);
													cpy(at((cx.fp as u64 + 35328), iota(0), 8), at((cx.fp as u64 + 35584), iota(0), 8), &v278, 8);
													if ((v711 < v444)) {
														'b253: {
															v1241 = v444.wrapping_sub(v711);
															v1242 = fla(cx.fp as u64 + 34820, 8);
															v1243 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
															v1244 = (((cx.fp as u64 + 34820).wrapping_add(first(&v278) as u64 * 8)) as *const u32).read_unaligned();
															if ((v1241 < v1244)) {
																v1252 = if any(&v278) { v1241 } else { v712 };
																v1258 = v1252;
																break 'b253;
															} else {
																v1254 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
																v1255 = (((cx.fp as u64 + 34820).wrapping_add(first(&v278) as u64 * 8)) as *const u32).read_unaligned();
																v1256 = if any(&v278) { v1255 } else { v712 };
																v1258 = v1256;
																break 'b253;
															}
														}
														v1259 = if any(&v278) { v1258 } else { v713 };
														(v1249, v1250) = (v1259, v1258);
														break 'b242;
													} else {
														v1247 = if any(&v278) { 0u32 } else { v713 };
														(v1249, v1250) = (v1247, v712);
														break 'b242;
													}
												}
												'b268: {
													if v328 {
														if v328 {
															if ((0u32 < v1249)) {
																(v1265, v1266) = (v327, splat(0u32 as u32));
																'l289: loop {
																	v1267 = v195.wrapping_add(376u64);
																	v1268 = (((base_on(&v1265, (v1267 as u64)) as u64)) as *const u64).read_unaligned();
																	v1269 = (v1268 as u32);
																	v1270 = (words1(v1266)[first(&v1265)] as u32);
																	if any(&v1265) { (((v53.wrapping_add((((1u32.wrapping_add(v1270) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1269); }
																	v1279 = (((base_on(&v1265, (v195.wrapping_add(((v1269.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if any(&v1265) { (((v1267 as u64)) as *mut u64).write_unaligned(((v1279 as u64))); }
																	v1282 = bic_r(v1265, v284);
																	v1283 = any(&v1282);
																	if v1283 {
																		v1291 = bsl_r(v1282, add_r(v1266, splat(1u32 as u32)), v1266);
																		if v1283 {
																			v1294 = (words1(v1291)[first(&v1282)] as u32);
																			if ((v1294 < v1249)) {
																				(v1265, v1266) = (v1282, v1291);
																				continue 'l289;
																			} else {
																				break 'b268;
																			}
																		} else {
																			break 'b268;
																		}
																	} else {
																		break 'b268;
																	}
																}
															} else {
																break 'b268;
															}
														} else {
															break 'b268;
														}
													} else {
														break 'b268;
													}
												}
												'b292: {
													if v721 {
														'b304: {
															v1300 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1301 = add_r(splat(v711 as u32), v1300);
															v1303 = cne_r(v751, splat(4294967295u32 as u32));
															v1304 = and_r(v720, v1303);
															v1305 = bic_r(v720, v1303);
															v1306 = bsl_r(v1304, v751, v714);
															v1308 = clt_r(v1301, splat(v444 as u32));
															v1309 = and_r(v1305, v1308);
															v1310 = bic_r(v1305, v1308);
															v1311 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1312 = add_r(splat(1u32 as u32), v1311);
															v1316 = ld_u32(base_on(&v1309, 0u64.wrapping_add((v53 as u64))), ix_on(v1309, v1312), 4);
															v1317 = bsl_r(v1309, v1316, v715);
															v1321 = bsl_r(v1310, add_r(splat(v562 as u32), mul_r(sub_r(v1301, splat(v444 as u32)), splat(68u32 as u32))), v1317);
															v1322 = bsl_r(v1305, v1321, v1306);
															v1323 = ld_u32(((cx.fp as u64 + 35328)) as *const u8, iota(0), 8);
															v1324 = add_r(splat(v716 as u32), v1323);
															v1325 = add_r(v1322, splat(4u32 as u32));
															{ let i = words1(v1325); stj_u32(v720, splat(0u32 as u32), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v721 {
																(v1343, v1344) = (v720, splat(0u32 as u32));
																'l303: loop {
																	v1347 = add64(add64(splat64(v195 as u64), cat_w(v1322, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	sta_u16(add64(v1347, cat_w(mul_r(splat(2u32 as u32), v1344), R([vdupq_n_u32(0); 1]))), v1343, splat(0u16 as u32));
																	v1352 = bic_r(v1343, v284);
																	v1353 = any(&v1352);
																	if v1353 {
																		v1369 = bsl_r(v1352, add_r(v1344, splat(1u32 as u32)), v1344);
																		if v1353 {
																			v1372 = (words1(v1369)[first(&v1352)] as u32);
																			if ((v1372 < 4u32)) {
																				(v1343, v1344) = (v1352, v1369);
																				continue 'l303;
																			} else {
																				break 'b304;
																			}
																		} else {
																			break 'b304;
																		}
																	} else {
																		break 'b304;
																	}
																}
															} else {
																break 'b304;
															}
														}
														'b329: {
															v1355 = bic_r(v720, v284);
															v1356 = add_r(v1322, splat(24u32 as u32));
															{ let i = words1(v1356); stj_u32(v1355, splat(9u32 as u32), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1360 = add_r(v1322, splat(28u32 as u32));
															{ let i = words1(v1360); stj_u32(v1355, splat(0u32 as u32), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1364 = any(&v1355);
															if v1364 {
																v1378 = 0u32;
																'l328: loop {
																	v1379 = add_r(v1322, splat(32u32 as u32));
																	v1380 = 4u32.wrapping_mul(v1378);
																	v1381 = add_r(v1379, splat(v1380 as u32));
																	v1383 = add64(splat64(v195 as u64), cat_w(v1381, R([vdupq_n_u32(0); 1])));
																	v1385 = i5925f3d69e210771(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1355, v187, v305, v310, add_r(v1324, v752), v1378);
																	v1386 = i5925f3d69e210771(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1355, v187, v305, v310, v1324, v1378);
																	{ let i = words1(v1381); stj_u32(v1355, sub_r(v1385, v1386), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1364 {
																		v1398 = v1378.wrapping_add(1u32);
																		if v1364 {
																			if ((v1398 < 9u32)) {
																				v1378 = v1398;
																				continue 'l328;
																			} else {
																				break 'b329;
																			}
																		} else {
																			break 'b329;
																		}
																	} else {
																		break 'b329;
																	}
																}
															} else {
																break 'b329;
															}
														}
														{ let i = words1(v1322); stj_u32(v1355, v753, |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1393 = and_r(v1355, v758);
														v1394 = any(&v1393);
														if v1394 {
															i95a25f1dbb6b3f04(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1393, v195, v1322);
															(v1331, v1332) = (v1322, v1321);
															break 'b292;
														} else {
															(v1331, v1332) = (v1322, v1321);
															break 'b292;
														}
													} else {
														(v1331, v1332) = (v714, v715);
														break 'b292;
													}
												}
												v1333 = fla(cx.fp as u64 + 34820, 8);
												v1334 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
												v1335 = (((cx.fp as u64 + 34820).wrapping_add(first(&v278) as u64 * 8)) as *const u32).read_unaligned();
												v1336 = v711.wrapping_add(v1335);
												v1337 = fla(cx.fp as u64 + 35332, 8);
												v1338 = ld_u32(((cx.fp as u64 + 35332)) as *const u8, iota(0), 8);
												v1339 = (((cx.fp as u64 + 35332).wrapping_add(first(&v278) as u64 * 8)) as *const u32).read_unaligned();
												v1340 = v716.wrapping_add(v1339);
												if v279 {
													v1409 = v680.wrapping_add(v112);
													if v279 {
														if ((v1409 < v305)) {
															(v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716) = (v1409, v754, v762, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826, v827, v828, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1067, v1336, v1250, v1249, v1331, v1332, v1340);
															continue 'l148;
														} else {
															break 'b143;
														}
													} else {
														break 'b143;
													}
												} else {
													break 'b143;
												}
											}
										} else {
											break 'b143;
										}
									} else {
										break 'b143;
									}
								}
								if v328 {
									v1417 = v195.wrapping_add(368u64);
									v1418 = (((v1417 as u64)) as *const u64).read_unaligned();
									(((v1417 as u64)) as *mut u64).write_unaligned(v1418.wrapping_add(((v431 as u64))));
									if ((v431 > v444)) {
										(((v466 as u64)) as *mut u64).write_unaligned(((v562.wrapping_add(v471.wrapping_mul(68u32)).wrapping_sub(384u32) as u64)));
										return;
									} else {
										return;
									}
								} else {
									return;
								}
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `src_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i961792613c9acf37(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v40: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v108: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v77: R<1>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = a4.wrapping_mul(16u32);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v14 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v14 as u32));
	v18 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v20 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(a3, v16), splat(v14 as u32));
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, splat(v14 as u32)), a3);
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), splat(a4 as u32));
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, splat(a4 as u32)), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(a2, mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = iad1d13daccdfeabf(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, a0, v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v108 = bsl_r(v44, add_r(v34, splat(a4 as u32)), v34);
						(v33, v34, v35, v36, v37) = (v44, v108, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

/// `live_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i965d9f1a8d4f81ca(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v14: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla(cx.fp as u64 + 7680, 80);
						v24 = fla(cx.fp as u64 + 10240, 80);
						i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, a0, v9);
						v26 = fla(cx.fp as u64 + 22528, 80);
						cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 22528), iota(0), 80), &v19, 80);
						cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v19, 80);
						v29 = if82b02522770e472(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, splat64(a0 as u64), v23, a2);
						v30 = cne_r(v29, splat(4294967295u32 as u32));
						v31 = v30;
						v32 = and_r(v19, v31);
						v33 = any(&v32);
						if v33 {
							v36 = ic82c1ff10a3192a4(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v32, a0, a1, v29);
							v37 = bsl_r(v32, v36, v30);
							v40 = v37;
							break 'b9;
						} else {
							v40 = v30;
							break 'b9;
						}
					}
					v41 = v40;
					v42 = and_r(v19, v41);
					v43 = bsl_r(v42, v29, v10);
					v44 = orr_r(v11, v42);
					v45 = bic_r(v19, v44);
					v46 = fla(cx.fp as u64 + 7732, 80);
					v47 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11) = (v45, v48, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `ow_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i967a5d088f4d839b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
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
						v40 = lda_u32(add64(a2, mul64(cat_w(v26, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v32);
						v41 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, a0, a1, v40);
						v43 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, v36, 0u32, v27, v41);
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
			v21 = i68beb1ca3cd1b22f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, v13, a3);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}


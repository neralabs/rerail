//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2860d13266d6f98(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_present`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2939db11abe92f1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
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
		v26 = (l64(a0)[first(&v3)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = (l64(a1)[first(&v3)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v3, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a2)[first(&v3)] as u64);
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
					v67 = ided69f6d743ac111(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v60, a0, a1, a3, a5, a6, v49);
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
								v106 = fla(cx.fp as u64 + 8960, 128);
								v109 = add64(v106, mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
								v110 = ided69f6d743ac111(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v102, a0, a1, a3, a5, a6, v84);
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
					v87 = fla(cx.fp as u64 + 8960, 128);
					v88 = id8133a7e1bcddafc(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a0, a1, a2, a4, v87, v49);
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
								v168 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v157, a0, v167);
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
			v63 = ia02f3f242a4736bf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v26, v30, v35, a3, a4, a5, a6, a7);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `wave_head_size_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2952e7f513900bd(cx: Cx) {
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
	i30b6921c3d82564d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2a015f51f5dc0b1(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v84: bool;
	let mut v74: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v153: u32;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v113: bool;
	let mut v299: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v160: R<2>;
	let mut v161: u32;
	let mut v168: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v108: R<1>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v171: i64;
	let mut v174: i32;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v308: R<1>;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v323: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v184: u32;
	let mut v196: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v149: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v198: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v242: R<1>;
	let mut v349: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v250: bool;
	let mut v235: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v268: R<1>;
	let mut v273: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v293: R<1>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(336u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			v61 = (((v40 & ((!7u32)))) as i64);
			v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			(v82, v83) = (v6, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v84 = any(&v82);
					if v84 {
						'b15: {
							v86 = clt_r(v83, splat(v44 as u32));
							v87 = v86;
							v88 = and_r(v82, v87);
							v89 = any(&v88);
							if v89 {
								v93 = add_r(splat(v68 as u32), mul_r(splat(8u32 as u32), v83));
								v96 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v88, v93), 1);
								v97 = iec59f1c5f8a94c9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v88, splat64(a0 as u64), 0u32);
								v99 = bsl_r(v88, lt64s(v96, v97), v86);
								v102 = v99;
								break 'b15;
							} else {
								v102 = v86;
								break 'b15;
							}
						}
						v103 = v102;
						v104 = and_r(v82, v103);
						v105 = any(&v104);
						if v105 {
							v108 = bsl_r(v104, add_r(v83, splat(1u32 as u32)), v83);
							(v82, v83) = (v104, v108);
							continue 'l3;
						} else {
							(v111, v112) = (v6, v83);
							break 'b11;
						}
					} else {
						(v111, v112) = (v6, v83);
						break 'b11;
					}
				}
				'l11: loop {
					'b26: {
						v113 = any(&v111);
						if v113 {
							'b32: {
								v127 = clt_r(v112, splat(v44 as u32));
								v128 = v127;
								v129 = and_r(v111, v128);
								v130 = any(&v129);
								if v130 {
									v134 = add_r(splat(v68 as u32), mul_r(splat(8u32 as u32), v112));
									v137 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v129, v134), 1);
									v138 = iec59f1c5f8a94c9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v129, splat64(a0 as u64), 0u32);
									v140 = bsl_r(v129, eq64(v137, v138), v127);
									v143 = v140;
									break 'b32;
								} else {
									v143 = v127;
									break 'b32;
								}
							}
							v144 = v143;
							v145 = and_r(v111, v144);
							v146 = any(&v145);
							if v146 {
								v149 = bsl_r(v145, add_r(v112, splat(1u32 as u32)), v112);
								(v111, v112) = (v145, v149);
								continue 'l11;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					v116 = cgt_r(v83, splat(0u32 as u32));
					v117 = bic_r(v6, v116);
					v120 = mul_r(bsl_r(v117, splat(0u32 as u32), sub_r(v83, splat(1u32 as u32))), splat(64u32 as u32));
					v121 = mul_r(v112, splat(64u32 as u32));
					v123 = clt_r(v121, splat(v39 as u32));
					v124 = bic_r(v6, v123);
					v125 = bsl_r(v124, splat(v39 as u32), v121);
					(v71, v72) = (v125, v120);
					break 'b4;
				}
			}
		} else {
			(v71, v72) = (splat(v39 as u32), splat(0u32 as u32));
			break 'b4;
		}
	}
	'b14: {
		v74 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v75 = v34.wrapping_add(72u32);
		v79 = (((v29.wrapping_add(((v75.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v79 != 0u32)) {
			v153 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
			if ((v153 >= v74)) {
				'b28: {
					if ((0u32 < v74)) {
						(v160, v161) = (splat64(2685821657736338717u64 as u64), 0u32);
						'l27: loop {
							v162 = iec59f1c5f8a94c9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, splat64(a0 as u64), v161);
							v165 = mul64(eor_r(v160, v162), splat64(15485907386658061715u64 as u64));
							v166 = any(&v6);
							if v166 {
								v184 = v161.wrapping_add(1u32);
								if v166 {
									if ((v184 < v74)) {
										(v160, v161) = (v165, v184);
										continue 'l27;
									} else {
										v168 = v165;
										break 'b28;
									}
								} else {
									v168 = v165;
									break 'b28;
								}
							} else {
								v168 = v165;
								break 'b28;
							}
						}
					} else {
						v168 = splat64(2685821657736338717u64 as u64);
						break 'b28;
					}
				}
				v171 = (((v75 & ((!0u32)))) as i64);
				v174 = (((v29.wrapping_add(((v75 as u64))) as u64)) as *const i32).read_unaligned();
				v178 = (v171.wrapping_add((((v174 as i64)).wrapping_mul((1i64 as i64)))) as u32);
				v180 = lo::<1, 2>(shr64(v168, (56u64 as u32) % 64));
				(v192, v193, v194, v195) = (v6, v72, v71, v12);
				'l35: loop {
					'b51: {
						v196 = any(&v192);
						if v196 {
							v205 = clt_r(v193, v71);
							v206 = and_r(v192, v205);
							v207 = any(&v206);
							if v207 {
								'b59: {
									v210 = add_r(splat(v178 as u32), v193);
									v213 = ld_u8((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v206, v210), 1);
									v215 = ceq_r(v213, v180);
									v216 = v215;
									v217 = and_r(v206, v216);
									v218 = any(&v217);
									if v218 {
										v221 = i27a1308acd348751(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v217, splat64(a0 as u64), v193, splat(v74 as u32));
										v223 = bsl_r(v217, ceq_r(v221, splat((0i64 as i32) as u32)), v215);
										v226 = v223;
										break 'b59;
									} else {
										v226 = v215;
										break 'b59;
									}
								}
								v227 = v226;
								v228 = and_r(v206, v227);
								v229 = bsl_r(v228, v193, v194);
								v230 = orr_r(v195, v228);
								v231 = bic_r(v206, v230);
								v232 = any(&v231);
								if v232 {
									v235 = bsl_r(v231, add_r(v193, splat(1u32 as u32)), v193);
									(v192, v193, v194, v195) = (v231, v235, v229, v230);
									continue 'l35;
								} else {
									v198 = v229;
									break 'b51;
								}
							} else {
								v198 = v194;
								break 'b51;
							}
						} else {
							v198 = v194;
							break 'b51;
						}
					}
					'b61: {
						v200 = clt_r(v198, v71);
						v201 = and_r(v6, v200);
						v202 = any(&v201);
						if v202 {
							v238 = add_r(v198, splat(1u32 as u32));
							v239 = bsl_r(v201, v238, v198);
							(v248, v249) = (v201, v239);
							'l60: loop {
								'b68: {
									v250 = any(&v248);
									if v250 {
										v252 = clt_r(v249, v71);
										v253 = v252;
										v254 = and_r(v248, v253);
										v255 = add_r(splat(v178 as u32), v249);
										v258 = ld_u8(base_on(&v254, 0u64.wrapping_add((v29 as u64))), ix_on(v254, v255), 1);
										v262 = and_r(v252, ceq_r(v258, v180));
										v263 = and_r(v248, v262);
										v264 = any(&v263);
										if v264 {
											v268 = bsl_r(v263, add_r(v249, splat(1u32 as u32)), v249);
											(v248, v249) = (v263, v268);
											continue 'l60;
										} else {
											(v271, v272) = (v201, v249);
											break 'b68;
										}
									} else {
										(v271, v272) = (v201, v249);
										break 'b68;
									}
								}
								'l68: loop {
									v273 = any(&v271);
									if v273 {
										'b73: {
											v275 = cgt_r(v272, v238);
											v276 = v275;
											v277 = and_r(v271, v276);
											v278 = any(&v277);
											if v278 {
												v282 = i27a1308acd348751(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v277, splat64(a0 as u64), sub_r(v272, splat(1u32 as u32)), splat(v74 as u32));
												v284 = bsl_r(v277, cne_r(v282, splat((0i64 as i32) as u32)), v275);
												v287 = v284;
												break 'b73;
											} else {
												v287 = v275;
												break 'b73;
											}
										}
										v288 = v287;
										v289 = and_r(v271, v288);
										v290 = any(&v289);
										if v290 {
											v293 = bsl_r(v289, sub_r(v272, splat(1u32 as u32)), v272);
											(v271, v272) = (v289, v293);
											continue 'l68;
										} else {
											v242 = v272;
											break 'b61;
										}
									} else {
										v242 = v272;
										break 'b61;
									}
								}
							}
						} else {
							v242 = v198;
							break 'b61;
						}
					}
					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v198)[last(&v6)] as u32));
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v242)[last(&v6)] as u32));
					return ;
				}
			} else {
				(v296, v297, v298) = (v6, v72, v71);
				break 'b14;
			}
		} else {
			(v296, v297, v298) = (v6, v72, v71);
			break 'b14;
		}
	}
	'l14: loop {
		'b31: {
			v299 = any(&v296);
			if v299 {
				v302 = clt_r(v297, v298);
				v303 = and_r(v296, v302);
				v304 = any(&v303);
				if v304 {
					v308 = R(core::array::from_fn(|r| vshlq_u32(add_r(v297, v298).0[r], vdupq_n_s32(-1))));
					v310 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
					v311 = i27a1308acd348751(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v303, splat64(a0 as u64), v308, splat(v310 as u32));
					v313 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v314 = and_r(v303, v313);
					v315 = bic_r(v303, v313);
					v317 = bsl_r(v314, add_r(v308, splat(1u32 as u32)), v297);
					v318 = bsl_r(v315, v308, v298);
					(v296, v297, v298) = (v303, v317, v318);
					continue 'l14;
				} else {
					(v321, v322) = (v6, v297);
					break 'b31;
				}
			} else {
				(v321, v322) = (v6, v297);
				break 'b31;
			}
		}
		'l31: loop {
			'b46: {
				v323 = any(&v321);
				if v323 {
					'b52: {
						v330 = clt_r(v322, splat(v39 as u32));
						v331 = v330;
						v332 = and_r(v321, v331);
						v333 = any(&v332);
						if v333 {
							v337 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
							v338 = i27a1308acd348751(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v332, splat64(a0 as u64), v322, splat(v337 as u32));
							v340 = bsl_r(v332, ceq_r(v338, splat((0i64 as i32) as u32)), v330);
							v343 = v340;
							break 'b52;
						} else {
							v343 = v330;
							break 'b52;
						}
					}
					v344 = v343;
					v345 = and_r(v321, v344);
					v346 = any(&v345);
					if v346 {
						v349 = bsl_r(v345, add_r(v322, splat(1u32 as u32)), v322);
						(v321, v322) = (v345, v349);
						continue 'l31;
					} else {
						break 'b46;
					}
				} else {
					break 'b46;
				}
			}
			(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v297)[last(&v6)] as u32));
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v322)[last(&v6)] as u32));
			return ;
		}
	}
}

/// `state_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2afd13bba77b0fd(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = fla(cx.fp as u64 + 6400, 352);
				v12 = fla(cx.fp as u64 + 17664, 352);
				if v9 {
					ic551e52ca5dde0fe(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, splat(a1 as u32), a2, a3);
					v19 = fla(cx.fp as u64 + 58880, 352);
					cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 58880), iota(0), 352), &v0, 352);
					break 'b6;
				} else {
					i64088c01dd904585(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v5, splat(a1 as u32), a2, a3);
					v23 = fla(cx.fp as u64 + 58880, 352);
					cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 58880), iota(0), 352), &v0, 352);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
			v27 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v11);
			v16 = v27;
			break 'b5;
		} else {
			v14 = i61f172d9a667c4f7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `intern_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2ca860054df80e2(cx: Cx) {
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
	i8933a91cf0bdc21a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_held_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2d05bbfb3b855ba(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v2: R<1>;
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
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v138: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v140: R<1>;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a1)[first(&v2)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a2)[first(&v2)] as u64);
		v29 = eq64(a2, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a3)[first(&v2)] as u64);
		v34 = eq64(a3, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a4)[first(&v2)] as u64);
		v39 = eq64(a4, splat64(v37 as u64));
		v40 = bic_r(v2, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(a5)[first(&v2)] as u64);
		v44 = eq64(a5, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a6)[first(&v2)] as u64);
		v49 = eq64(a6, splat64(v47 as u64));
		v50 = bic_r(v2, v49);
		v51 = orr_r(v46, v50);
		v52 = any(&v51);
		if v52 {
			v57 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v59 = ceq_r(a9, splat(4294967295u32 as u32));
			v60 = and_r(v2, v59);
			v61 = bic_r(v2, v60);
			v62 = any(&v61);
			if v62 {
				'b8: {
					v68 = fla(cx.fp as u64 + 9472, 352);
					v69 = fla(cx.fp as u64 + 20736, 352);
					v70 = (l64(a0)[first(&v61)] as u64);
					v72 = eq64(a0, splat64(v70 as u64));
					v73 = bic_r(v61, v72);
					v74 = any(&v73);
					if v74 {
						ife7495b74a6cefd4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, a0, a9);
						v78 = fla(cx.fp as u64 + 50688, 352);
						cpy(at((cx.fp as u64 + 20736), iota(0), 352), at((cx.fp as u64 + 50688), iota(0), 352), &v61, 352);
						break 'b8;
					} else {
						i96ffa2f04516754e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, v70, a9);
						v82 = fla(cx.fp as u64 + 50688, 352);
						cpy(at((cx.fp as u64 + 20736), iota(0), 352), at((cx.fp as u64 + 50688), iota(0), 352), &v61, 352);
						break 'b8;
					}
				}
				'b11: {
					cpy(at((cx.fp as u64 + 9472), iota(0), 352), at((cx.fp as u64 + 20736), iota(0), 352), &v61, 352);
					v86 = fla(cx.fp as u64 + 9772, 352);
					v88 = clt_r(v57, splat(2u32 as u32));
					v89 = bic_r(v61, v88);
					{ let i = words1(iota(0)); stj_u32(v61, bsl_r(v89, splat(2u32 as u32), v57), |j| (((cx.fp as u64 + 9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v92 = fla(cx.fp as u64 + 9752, 352);
					{ let i = words1(iota(0)); stj_u64(v61, splat64(16u64 as u64), |j| (((cx.fp as u64 + 9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v95 = cgt_r(v57, splat(0u32 as u32));
					v96 = and_r(v61, v95);
					v97 = any(&v96);
					if v97 {
						v99 = fla(cx.fp as u64 + 9736, 352);
						v100 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v96, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
						{ let i = words1(iota(0)); stj_u64(v96, v100, |j| (((cx.fp as u64 + 9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b14: {
					v105 = cgt_r(v57, splat(1u32 as u32));
					v106 = and_r(v61, v105);
					v107 = any(&v106);
					if v107 {
						v109 = fla(cx.fp as u64 + 9744, 352);
						v110 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v106, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
						{ let i = words1(iota(0)); stj_u64(v106, v110, |j| (((cx.fp as u64 + 9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b14;
					} else {
						break 'b14;
					}
				}
				v114 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, v68);
				(v116, v117, v118, v119) = (v61, v114, v60, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v120 = any(&v116);
						if v120 {
							v128 = cne_r(v117, splat(4294967295u32 as u32));
							v129 = and_r(v116, v128);
							v130 = any(&v129);
							if v130 {
								(v135, v136, v137) = (v129, splat(2u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l21: loop {
									'b26: {
										v138 = any(&v135);
										if v138 {
											v151 = and_r(clt_r(v136, v57), v137);
											v152 = and_r(v135, v151);
											v153 = any(&v152);
											if v153 {
												v156 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v152, a0, a9, v117, v136);
												v157 = (words1(v136)[first(&v152)] as u32);
												v158 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v152, a0, a1, a2, a3, a4, a5, a6, a7, a8, v157);
												v160 = bsl_r(v152, eq64(v156, v158), v137);
												v161 = bic_r(v152, v118);
												v162 = any(&v161);
												if v162 {
													v166 = bsl_r(v161, add_r(v136, splat(1u32 as u32)), v136);
													(v135, v136, v137) = (v161, v166, v160);
													continue 'l21;
												} else {
													v140 = v160;
													break 'b26;
												}
											} else {
												v140 = v137;
												break 'b26;
											}
										} else {
											v140 = v137;
											break 'b26;
										}
									}
									v141 = bic_r(v129, v118);
									v142 = v140;
									v143 = and_r(v141, v142);
									v144 = bsl_r(v143, v117, v119);
									v145 = orr_r(v118, v143);
									v146 = bic_r(v129, v145);
									v147 = any(&v146);
									if v147 {
										v169 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v146, v68);
										v170 = bsl_r(v146, v169, v117);
										(v116, v117, v118, v119) = (v146, v170, v145, v144);
										continue 'l15;
									} else {
										(v122, v123) = (v145, v144);
										break 'b20;
									}
								}
							} else {
								(v122, v123) = (v118, v119);
								break 'b20;
							}
						} else {
							(v122, v123) = (v118, v119);
							break 'b20;
						}
					}
					v124 = bic_r(v61, v122);
					v125 = bsl_r(v124, splat(4294967295u32 as u32), v123);
					v66 = v125;
					break 'b5;
				}
			} else {
				v66 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v64 = ia17034f7e0122ea9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, v27, v32, v37, v42, v47, a7, a8, a9);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

/// `merge_encwords`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2dbe2b2a7ccdac4(cx: Cx) {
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
	ice6a8778bf4c2266(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2ed66e7fd9865ef(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v36: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = false;
		v16 = (l64(a0)[first(&v6)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v11 as u32), v9, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v36 = any(&v27);
					if v36 {
						v42 = cne_r(v28, splat(4294967295u32 as u32));
						v43 = and_r(v27, v42);
						v44 = any(&v43);
						if v44 {
							'b12: {
								v47 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, v28);
								v49 = lda_u32(add64(v47, splat64(328u64 as u64)), v43);
								v51 = bsl_r(v43, ceq_r(v49, splat(810440018u32 as u32)), v29);
								v53 = ceq_r(v51, R([vdupq_n_u32(0); 1]));
								v54 = and_r(v43, v53);
								v55 = any(&v54);
								if v55 {
									v58 = ida90f15f9afd2baf(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v54, v47);
									v60 = bsl_r(v54, add_r(v30, v58), v31);
									v61 = orr_r(v32, v54);
									(v64, v65) = (v61, v60);
									break 'b12;
								} else {
									(v64, v65) = (v32, v31);
									break 'b12;
								}
							}
							v66 = bic_r(v43, v64);
							v67 = any(&v66);
							if v67 {
								v70 = lda_u32(add64(v47, splat64(336u64 as u64)), v66);
								v72 = lda_u32(add64(v47, splat64(332u64 as u64)), v66);
								v74 = clt_r(v70, v72);
								v75 = and_r(v66, v74);
								v76 = bic_r(v66, v74);
								v78 = bsl_r(v76, v72, bsl_r(v75, v70, v33));
								v79 = bsl_r(v66, v78, v34);
								v81 = bsl_r(v66, add_r(v30, v79), v30);
								v83 = lda_u32(add64(v47, splat64(64u64 as u64)), v66);
								v84 = ceq_r(v83, splat(809911634u32 as u32));
								v85 = v84;
								v86 = and_r(v66, v85);
								v88 = lda_u32(add64(v47, splat64(68u64 as u64)), v86);
								v91 = and_r(v84, cgt_r(v88, splat(0u32 as u32)));
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v91);
								v95 = lda_u32(add64(v47, splat64(72u64 as u64)), v92);
								v97 = bsl_r(v93, splat(4294967295u32 as u32), bsl_r(v92, v95, v35));
								v98 = bsl_r(v66, v97, v28);
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v98, v51, v81, v65, v64, v78, v79, v97);
								continue 'l3;
							} else {
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v28, v51, v30, v65, v64, v33, v34, v35);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v38 = bic_r(v6, v32);
				v39 = bsl_r(v38, v30, v31);
				v25 = v39;
				break 'b4;
			}
		} else {
			v23 = i1d4ff68fdaf8f8a2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v16, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib33cd8863b3fdf27(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla(cx.fp as u64 + 7936, 352);
					v34 = lda_u32(v21, v26);
					v35 = fla(cx.fp as u64 + 19200, 352);
					v36 = (l64(a0)[first(&v26)] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words1(v34)[first(&v26)] as u32);
						i548eff8819f25350(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, a0, v43, 0u32, a1, 1u32, a2);
						v45 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v26, 352);
						break 'b8;
					} else {
						v48 = (words1(v34)[first(&v26)] as u32);
						iddbec196486f9b91(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, v36, v48, 0u32, a1, 1u32, a2);
						v50 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v26, 352);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 7936), iota(0), 352), at((cx.fp as u64 + 19200), iota(0), 352), &v26, 352);
				v54 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, v33);
				(v56, v57, v58, v59) = (v26, v54, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v60 = any(&v56);
						if v60 {
							v68 = cne_r(v57, splat(4294967295u32 as u32));
							v69 = and_r(v56, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v21, v69);
									v74 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v69, a0, v73, v57, splat(2u32 as u32));
									v75 = eq64(v74, a3);
									v76 = v75;
									v77 = and_r(v69, v76);
									v78 = any(&v77);
									if v78 {
										v81 = lda_u32(v21, v77);
										v82 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v77, a0, v81, v57, splat(3u32 as u32));
										v84 = bsl_r(v77, eq64(v82, a4), v75);
										v87 = v84;
										break 'b17;
									} else {
										v87 = v75;
										break 'b17;
									}
								}
								'b20: {
									v88 = v87;
									v89 = and_r(v69, v88);
									v90 = any(&v89);
									if v90 {
										v92 = lda_u32(v21, v89);
										v93 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v89, a0, v92, v57, splat(4u32 as u32));
										v96 = bsl_r(v89, eq64(v93, cat_w(a5, R([vdupq_n_u32(0); 1]))), v87);
										v99 = v96;
										break 'b20;
									} else {
										v99 = v87;
										break 'b20;
									}
								}
								'b23: {
									v100 = v99;
									v101 = and_r(v69, v100);
									v102 = any(&v101);
									if v102 {
										v104 = lda_u32(v21, v101);
										v105 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v101, a0, v104, v57, splat(5u32 as u32));
										v107 = bsl_r(v101, (lo::<1, 2>(v105)), v58);
										v108 = orr_r(v59, v101);
										(v111, v112) = (v108, v107);
										break 'b23;
									} else {
										(v111, v112) = (v59, v58);
										break 'b23;
									}
								}
								v113 = bic_r(v69, v111);
								v114 = any(&v113);
								if v114 {
									v116 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v113, v33);
									v117 = bsl_r(v113, v116, v57);
									(v56, v57, v58, v59) = (v113, v117, v112, v111);
									continue 'l9;
								} else {
									(v62, v63) = (v111, v112);
									break 'b14;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b14;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b14;
						}
					}
					v64 = bic_r(v26, v62);
					v65 = bsl_r(v64, splat(4294967295u32 as u32), v63);
					v31 = v65;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i4a6a61340aecfc78(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `wv_px_code`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3404b8cd8f3bdeb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: u32;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v131: R<1>;
	'b3: {
		v2 = k;
		v22 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(((v22.wrapping_add(4u32.wrapping_mul(a3)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = i0b22a6ab8b08746c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, splat(v27 as u32), splat(a4 as u32));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = ceq_r(v31, splat(6u32 as u32));
		v34 = orr_r(v32, ceq_r(v31, splat(8u32 as u32)));
		v35 = v34;
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v39 = add_r(v28, splat(12u32 as u32));
			v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v36, v39), 1);
			v45 = bsl_r(v36, cne_r(and_r(v42, splat(255u32 as u32)), splat(255u32 as u32)), v34);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v34;
			break 'b3;
		}
	}
	'b6: {
		v50 = orr_r(v48, ceq_r(v31, splat(7u32 as u32)));
		v52 = orr_r(v50, ceq_r(v31, splat(5u32 as u32)));
		v53 = v52;
		v54 = bic_r(v2, v53);
		v55 = any(&v54);
		if v55 {
			v57 = add_r(v28, splat(12u32 as u32));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v54, v57), 1);
			v64 = bsl_r(v54, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v60.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v52);
			v67 = v64;
			break 'b6;
		} else {
			v67 = v52;
			break 'b6;
		}
	}
	'b11: {
		v68 = v67;
		v69 = and_r(v2, v68);
		v70 = bic_r(v2, v69);
		v71 = any(&v70);
		if v71 {
			v73 = add_r(v28, splat(4u32 as u32));
			v76 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v70, v73), 1);
			v77 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v70, a1, v76);
			v79 = ceq_r(v77, splat(4294967295u32 as u32));
			v80 = and_r(v70, v79);
			v81 = orr_r(v69, v80);
			v82 = bic_r(v70, v81);
			v83 = any(&v82);
			if v83 {
				'b14: {
					v91 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v77), splat(4u32 as u32))));
					v94 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v82, v91), 1);
					v95 = ceq_r(v94, splat(4294967295u32 as u32));
					v96 = v95;
					v97 = bic_r(v82, v96);
					v100 = orr_r(v95, cne_r(R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3)))), splat(a2 as u32)));
					v101 = v100;
					v102 = bic_r(v82, v101);
					v103 = any(&v102);
					if v103 {
						v107 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v110 = add_r(add_r(splat(v107 as u32), mul_r(splat(128u32 as u32), v94)), splat(8u32 as u32));
						v113 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v102, v110), 1);
						v116 = bsl_r(v102, ceq_r(cne_r(v113, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v100);
						v119 = v116;
						break 'b14;
					} else {
						v119 = v100;
						break 'b14;
					}
				}
				v120 = v119;
				v121 = and_r(v82, v120);
				v122 = orr_r(v81, v121);
				v123 = bic_r(v82, v122);
				v124 = any(&v123);
				if v124 {
					v126 = and_r(v94, splat(7));
					v127 = i974d3c2388322481(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v123, a0, v28);
					v131 = bsl_r(v123, add_r(orr_r(v126, R(core::array::from_fn(|r| vshlq_u32(v127.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))), splat(1u32 as u32)), splat(0u32 as u32));
					v86 = v131;
					break 'b11;
				} else {
					v86 = splat(0u32 as u32);
					break 'b11;
				}
			} else {
				v86 = splat(0u32 as u32);
				break 'b11;
			}
		} else {
			v86 = splat(0u32 as u32);
			break 'b11;
		}
	}
	return v86;
}

/// `house_adds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib39252b90de177f7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v49: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v119: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v106: R<1>;
	let mut v133: u64;
	let mut v134: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v148: bool;
	let mut v102: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v202: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v196: R<1>;
	let mut v226: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v192: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v245: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(v24, a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v25, v26);
					'l7: loop {
						'b16: {
							v49 = any(&v44);
							if v49 {
								v63 = clt_r(v45, splat(4u32 as u32));
								v64 = and_r(v44, v63);
								v65 = any(&v64);
								if v65 {
									'b26: {
										v68 = v46;
										v69 = and_r(v64, v68);
										v70 = any(&v69);
										if v70 {
											v74 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v24));
											v75 = mul_r(splat(8u32 as u32), v45);
											v76 = add_r(v74, v75);
											v79 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v76), 1);
											v81 = bsl_w(v69, v79, v47);
											v84 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v75);
											v87 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v84), 1);
											v89 = bsl_w(v69, v87, v48);
											v91 = bsl_r(v69, eq64(v81, v89), v46);
											(v94, v95, v96) = (v91, v81, v89);
											break 'b26;
										} else {
											(v94, v95, v96) = (v46, v47, v48);
											break 'b26;
										}
									}
									v97 = bsl_r(v64, v94, v46);
									v98 = bic_r(v64, v27);
									v99 = any(&v98);
									if v99 {
										v102 = bsl_r(v98, add_r(v45, splat(1u32 as u32)), v45);
										(v44, v45, v46, v47, v48) = (v98, v102, v97, v95, v96);
										continue 'l7;
									} else {
										(v51, v52, v53) = (v97, v95, v96);
										break 'b16;
									}
								} else {
									(v51, v52, v53) = (v46, v47, v48);
									break 'b16;
								}
							} else {
								(v51, v52, v53) = (v46, v47, v48);
								break 'b16;
							}
						}
						v54 = bic_r(v38, v27);
						v55 = v51;
						v56 = and_r(v54, v55);
						v57 = bsl_r(v56, splat(if false { u32::MAX } else { 0 }), v28);
						v58 = orr_r(v27, v56);
						v59 = bic_r(v38, v58);
						v60 = any(&v59);
						if v60 {
							v106 = bsl_r(v59, add_r(v24, splat(1u32 as u32)), v24);
							(v23, v24, v25, v26, v27, v28) = (v59, v106, v52, v53, v58, v57);
							continue 'l1;
						} else {
							(v31, v32) = (v58, v57);
							break 'b6;
						}
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b13: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				(v113, v114, v115, v116, v117, v118) = (v33, splat(0u32 as u32), splat(v20 as u32), splat64(v19 as u64), v31, v32);
				'l12: loop {
					'b25: {
						v119 = any(&v113);
						if v119 {
							v127 = clt_r(v114, a3);
							v128 = and_r(v113, v127);
							v129 = any(&v128);
							if v129 {
								v133 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v134 = mul_r(splat(4u32 as u32), v114);
								v139 = ld_u32((0u64.wrapping_add((v133 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v128, v134), 1);
								v140 = bsl_r(v128, v139, v115);
								v141 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v140.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								(v144, v145, v146, v147) = (v128, splat(0u32 as u32), v141, v116);
								'l27: loop {
									'b38: {
										v148 = any(&v144);
										if v148 {
											v161 = clt_r(v145, splat(4u32 as u32));
											v162 = and_r(v144, v161);
											v163 = any(&v162);
											if v163 {
												'b46: {
													v166 = v146;
													v167 = and_r(v162, v166);
													v168 = any(&v167);
													if v168 {
														v171 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v167, splat64(a2 as u64), v114, v145);
														v173 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
														v175 = add_r(v173, mul_r(splat(8u32 as u32), v145));
														v178 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v167, v175), 1);
														v180 = bsl_w(v167, v178, v147);
														v182 = bsl_r(v167, eq64(v171, v180), v146);
														(v185, v186) = (v182, v180);
														break 'b46;
													} else {
														(v185, v186) = (v146, v147);
														break 'b46;
													}
												}
												v187 = bsl_r(v162, v185, v146);
												v188 = bic_r(v162, v117);
												v189 = any(&v188);
												if v189 {
													v192 = bsl_r(v188, add_r(v145, splat(1u32 as u32)), v145);
													(v144, v145, v146, v147) = (v188, v192, v187, v186);
													continue 'l27;
												} else {
													(v150, v151) = (v187, v186);
													break 'b38;
												}
											} else {
												(v150, v151) = (v146, v147);
												break 'b38;
											}
										} else {
											(v150, v151) = (v146, v147);
											break 'b38;
										}
									}
									v152 = bic_r(v128, v117);
									v153 = v150;
									v154 = and_r(v152, v153);
									v155 = bsl_r(v154, splat(if false { u32::MAX } else { 0 }), v118);
									v156 = orr_r(v117, v154);
									v157 = bic_r(v128, v156);
									v158 = any(&v157);
									if v158 {
										v196 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
										(v113, v114, v115, v116, v117, v118) = (v157, v196, v140, v151, v156, v155);
										continue 'l12;
									} else {
										(v121, v122) = (v156, v155);
										break 'b25;
									}
								}
							} else {
								(v121, v122) = (v117, v118);
								break 'b25;
							}
						} else {
							(v121, v122) = (v117, v118);
							break 'b25;
						}
					}
					v123 = bic_r(v33, v121);
					v124 = any(&v123);
					if v124 {
						if ((a4 == 4294967295u32)) {
							v202 = bsl_r(v123, splat(if true { u32::MAX } else { 0 }), v122);
							v111 = v202;
							break 'b13;
						} else {
							if v124 {
								v205 = fla(cx.fp as u64 + 6912, 352);
								v207 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v208 = add_r(v207, splat(0u32 as u32));
								v211 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v123, v208), 1);
								v212 = v211;
								v213 = fla(cx.fp as u64 + 18176, 352);
								i64088c01dd904585(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v123, a0, splat(a4 as u32), 0u32, v212);
								v215 = fla(cx.fp as u64 + 59904, 352);
								cpy(at((cx.fp as u64 + 18176), iota(0), 352), at((cx.fp as u64 + 59904), iota(0), 352), &v123, 352);
								cpy(at((cx.fp as u64 + 6912), iota(0), 352), at((cx.fp as u64 + 18176), iota(0), 352), &v123, 352);
								v218 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v123, v205);
								(v221, v222, v223, v224, v225) = (v123, v218, splat64(v19 as u64), v121, v122);
								'l45: loop {
									'b53: {
										v226 = any(&v221);
										if v226 {
											v234 = cne_r(v222, splat(4294967295u32 as u32));
											v235 = and_r(v221, v234);
											v236 = any(&v235);
											if v236 {
												(v241, v242, v243, v244) = (v235, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v223);
												'l54: loop {
													'b59: {
														v245 = any(&v241);
														if v245 {
															v258 = clt_r(v242, splat(4u32 as u32));
															v259 = and_r(v241, v258);
															v260 = any(&v259);
															if v260 {
																'b64: {
																	v263 = v243;
																	v264 = and_r(v259, v263);
																	v265 = any(&v264);
																	if v265 {
																		v268 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v264, a0, splat(a4 as u32), v222, v242);
																		v270 = add_r(v207, mul_r(splat(8u32 as u32), v242));
																		v273 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v264, v270), 1);
																		v275 = bsl_w(v264, v273, v244);
																		v277 = bsl_r(v264, eq64(v268, v275), v243);
																		(v280, v281) = (v277, v275);
																		break 'b64;
																	} else {
																		(v280, v281) = (v243, v244);
																		break 'b64;
																	}
																}
																v282 = bsl_r(v259, v280, v243);
																v283 = bic_r(v259, v224);
																v284 = any(&v283);
																if v284 {
																	v287 = bsl_r(v283, add_r(v242, splat(1u32 as u32)), v242);
																	(v241, v242, v243, v244) = (v283, v287, v282, v281);
																	continue 'l54;
																} else {
																	(v247, v248) = (v282, v281);
																	break 'b59;
																}
															} else {
																(v247, v248) = (v243, v244);
																break 'b59;
															}
														} else {
															(v247, v248) = (v243, v244);
															break 'b59;
														}
													}
													v249 = bic_r(v235, v224);
													v250 = v247;
													v251 = and_r(v249, v250);
													v252 = bsl_r(v251, splat(if false { u32::MAX } else { 0 }), v225);
													v253 = orr_r(v224, v251);
													v254 = bic_r(v235, v253);
													v255 = any(&v254);
													if v255 {
														v290 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v254, v205);
														v291 = bsl_r(v254, v290, v222);
														(v221, v222, v223, v224, v225) = (v254, v291, v248, v253, v252);
														continue 'l45;
													} else {
														(v228, v229) = (v253, v252);
														break 'b53;
													}
												}
											} else {
												(v228, v229) = (v224, v225);
												break 'b53;
											}
										} else {
											(v228, v229) = (v224, v225);
											break 'b53;
										}
									}
									v230 = bic_r(v123, v228);
									v231 = bsl_r(v230, splat(if true { u32::MAX } else { 0 }), v229);
									v111 = v231;
									break 'b13;
								}
							} else {
								v111 = v122;
								break 'b13;
							}
						}
					} else {
						v111 = v122;
						break 'b13;
					}
				}
			} else {
				v111 = v32;
				break 'b13;
			}
		}
		return v111;
	}
}

/// `wave_semi_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib39f4caa60ef3d45(cx: Cx) {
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
	i6854a36151a896c4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3bde681a476c17f(cx: Cx) {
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
	i4f438608ee7cae87(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3beaaf757a1ccd0(cx: Cx) {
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
	i38579518d24e51ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3d336feb4e8a23e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v49: u64;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: u64;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: R<2>;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u64;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	v10 = k;
	v49 = 0u64;
	v56 = (l64(a3)[first(&v10)] as u64);
	v58 = eq64(a3, splat64(v56 as u64));
	v59 = bic_r(v10, v58);
	v60 = any(&v59);
	if v60 {
		v62 = (cx.fp as u64 + 7936);
		v63 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v65 = (cx.fp as u64 + 41984);
		{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v63 as u64) as *mut u8, 176); }
		{ let f = [(v63 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
		v68 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
		v70 = ceq_r(v68, splat(4294967295u32 as u32));
		v71 = and_r(v10, v70);
		v72 = bic_r(v10, v71);
		v73 = any(&v72);
		if v73 {
			'b7: {
				v77 = (words1(v68)[first(&v72)] as u32);
				v78 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v72, a5, a3, v77);
				v80 = lda_u32(add64(a3, splat64(12u64 as u64)), v72);
				v85 = bsl_w(v72, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v68, v80), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v87 = lda_u32(add64(a3, splat64(16u64 as u64)), v72);
				v91 = bsl_w(v72, add64(splat64(a2 as u64), cat_w(mul_r(v68, v87), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v97 = mul64(cat_w(mul_r(v68, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v99 = bsl_w(v72, add64(splat64(a4 as u64), v97), splat64(a4 as u64));
				v101 = bsl_w(v72, add64(splat64(a5 as u64), v97), splat64(a5 as u64));
				v104 = add_r(mul_r(sub_r(splat(a27 as u32), v78), splat(16u32 as u32)), a28);
				v105 = lda_u32(a3, v72);
				v110 = lda_u32(add64(v99, mul64(cat_w(add_r(splat(0u32 as u32), v105), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v72);
				v111 = cge_r(v104, v110);
				v112 = v111;
				v113 = bic_r(v72, v112);
				v114 = any(&v113);
				if v114 {
					v118 = lda_u32(add64(v101, splat64(360u64 as u64)), v113);
					v119 = cne_r(v118, splat(0u32 as u32));
					v120 = v119;
					v121 = bic_r(v113, v120);
					v123 = lda_u32(add64(v101, splat64(364u64 as u64)), v121);
					v126 = bsl_r(v113, orr_r(v119, cne_r(v123, splat(0u32 as u32))), v111);
					v129 = v126;
					break 'b7;
				} else {
					v129 = v111;
					break 'b7;
				}
			}
			v130 = v129;
			v131 = and_r(v72, v130);
			v132 = orr_r(v71, v131);
			v133 = bic_r(v72, v132);
			v134 = any(&v133);
			if v134 {
				v137 = lda_u32(add64(v85, splat64(0u64 as u64)), v133);
				v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v62, v137);
				v140 = lda_u32(add64(v85, splat64(4u64 as u64)), v133);
				v141 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v62, v140);
				v143 = lda_u32(add64(v141, splat64(324u64 as u64)), v133);
				v150 = lda_u32(add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v143, v104), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v133);
				v151 = lda_u32(v91, v133);
				v154 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v150.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
				v155 = and_r(v133, v154);
				v156 = orr_r(v132, v155);
				v157 = bic_r(v133, v156);
				v158 = any(&v157);
				if v158 {
					v161 = add64(v85, splat64(20u64 as u64));
					v162 = lda_u32(v161, v157);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v157, v62, v162);
					v164 = (words1(v151)[first(&v157)] as u32);
					v165 = i269bba0499a50528(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v157, v138, v163, v141, v104, v164, 5u32);
					v167 = ceq_r(v165, splat(4294967295u32 as u32));
					v168 = and_r(v157, v167);
					v169 = orr_r(v156, v168);
					v170 = bic_r(v157, v169);
					v171 = any(&v170);
					if v171 {
						'b16: {
							v174 = fla(cx.fp as u64 + 21248, 48);
							v175 = add64(v85, splat64(24u64 as u64));
							v176 = lda_u32(v175, v170);
							v177 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, v62, v176);
							v179 = lda_u32(add64(v85, splat64(64u64 as u64)), v170);
							v180 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, v62, v179);
							v182 = lda_u32(add64(v91, splat64(12u64 as u64)), v170);
							v184 = lda_u32(add64(v91, splat64(8u64 as u64)), v170);
							v185 = fla(cx.fp as u64 + 22784, 48);
							v186 = (l64(v177)[first(&v170)] as u64);
							v188 = eq64(v177, splat64(v186 as u64));
							v189 = bic_r(v170, v188);
							v190 = (l64(v180)[first(&v170)] as u64);
							v192 = eq64(v180, splat64(v190 as u64));
							v193 = bic_r(v170, v192);
							v194 = orr_r(v189, v193);
							v195 = any(&v194);
							if v195 {
								v198 = (l64(v85)[first(&v170)] as u64);
								v199 = (words1(v182)[first(&v170)] as u32);
								v200 = (words1(v184)[first(&v170)] as u32);
								ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, v198, v177, v180, 8u32, v199, v200);
								v202 = fla(cx.fp as u64 + 28160, 48);
								cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 28160), iota(0), 48), &v170, 48);
								break 'b16;
							} else {
								v205 = (l64(v85)[first(&v170)] as u64);
								v206 = (words1(v182)[first(&v170)] as u32);
								v207 = (words1(v184)[first(&v170)] as u32);
								i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, v205, v186, v190, 8u32, v206, v207);
								v209 = (cx.fp as u64 + 28160);
								cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v209 as u64); 16], &v170, 48);
								break 'b16;
							}
						}
						'b19: {
							cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v170, 48);
							v213 = (words1(v151)[first(&v170)] as u32);
							v214 = iff6467649e027df4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, v138, v141, v104, v213);
							v215 = v214;
							v216 = and_r(v170, v215);
							v217 = bic_r(v170, v215);
							v218 = any(&v216);
							if v218 {
								v221 = lda_u32(add64(v85, splat64(28u64 as u64)), v216);
								v222 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v216, v62, v221);
								v225 = v222;
								break 'b19;
							} else {
								v225 = splat64(v49 as u64);
								break 'b19;
							}
						}
						'b22: {
							v226 = any(&v217);
							if v226 {
								v229 = lda_u32(add64(v85, splat64(16u64 as u64)), v217);
								v230 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v217, v62, v229);
								v231 = bsl_w(v217, v230, v225);
								v234 = v231;
								break 'b22;
							} else {
								v234 = v225;
								break 'b22;
							}
						}
						v236 = lda_u32(add64(v85, splat64(8u64 as u64)), v170);
						v237 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, v62, v236);
						v239 = lda_u32(add64(v85, splat64(12u64 as u64)), v170);
						v240 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, v62, v239);
						v241 = lda_u32(v161, v170);
						v242 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, v62, v241);
						v243 = lda_u32(v175, v170);
						v244 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, v62, v243);
						v246 = i0bcf7109291b52fd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v170, splat64(v62 as u64), v138, v237, v240, v242, v244, v174, v141, v104, v165, 5u32, v234, and_r(v150, splat(268435455u32 as u32)));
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
		if000bb8b641bac68(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v56, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3ee712e6a57c5c9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v173: R<1>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66, v67, v68) = (v60, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
		'l3: loop {
			'b8: {
				v69 = any(&v65);
				if v69 {
					v73 = clt_r(v66, splat(v45 as u32));
					v74 = and_r(v65, v73);
					v75 = any(&v74);
					if v75 {
						'b13: {
							v81 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v84 = add64(splat64(a4 as u64), v83);
							v85 = add64(splat64(a5 as u64), v83);
							v88 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v89 = add64(v84, splat64(v88 as u64));
							v90 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))) as *const u8, ix_on(v74, v81), 4);
							v91 = ceq_r(v90, splat(0u32 as u32));
							v92 = v91;
							v93 = bic_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v81), 4);
								v99 = cne_r(v98, splat(0u32 as u32));
								v100 = v99;
								v101 = bic_r(v93, v100);
								v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v81), 4);
								v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
								v109 = v106;
								break 'b13;
							} else {
								v109 = v91;
								break 'b13;
							}
						}
						'b16: {
							v110 = v109;
							v111 = and_r(v74, v110);
							v112 = any(&v111);
							if v112 {
								v114 = (l64(v84)[first(&v111)] as u64);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
								v118 = v111;
								break 'b16;
							} else {
								v118 = v35;
								break 'b16;
							}
						}
						'b21: {
							v119 = bic_r(v74, v118);
							v120 = bic_r(v119, v59);
							v121 = any(&v120);
							if v121 {
								'b22: {
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v130 = (l64(v126)[first(&v120)] as u64);
									v131 = (l64(v129)[first(&v120)] as u64);
									v132 = (l64(v84)[first(&v120)] as u64);
									v133 = (l64(v85)[first(&v120)] as u64);
									v134 = i974dda81cd495e6f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words1(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words1(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v141 {
										v159 = (l64(v126)[first(&v136)] as u64);
										v160 = (l64(v129)[first(&v136)] as u64);
										v161 = (l64(v84)[first(&v136)] as u64);
										v162 = (l64(v85)[first(&v136)] as u64);
										v163 = ib96b08885b1f840e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words1(v168)[first(&v120)] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
								(v144, v145) = (v139, v168);
								break 'b21;
							} else {
								(v144, v145) = (v67, v68);
								break 'b21;
							}
						}
						v146 = bic_r(v74, v59);
						v147 = any(&v146);
						if v147 {
							v173 = bsl_r(v146, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v146, v173, v144, v145);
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
			if v61 {
				i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib400aa23c3d74547(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = icd7435bf086e693c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i107cd3d18178afd2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_seed_seed_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4b9e764dd16c82c(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v45: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a3)[first(&v3)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v24 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v25 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, splat(v24 as u32));
			v27 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v28 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, splat(v27 as u32));
			v30 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v31 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, splat(v30 as u32));
			v33 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v34 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, splat(v33 as u32));
			v36 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v37 = (l64(v25)[first(&v3)] as u64);
			v38 = (l64(v28)[first(&v3)] as u64);
			v39 = (l64(v31)[first(&v3)] as u64);
			v40 = (l64(v34)[first(&v3)] as u64);
			v41 = id13e494baf48569e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, v37, v38, v39, v40, v36);
			v45 = v41;
			break 'b3;
		} else {
			v43 = i95f42ae36ddb9c5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `wv_writer`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4bfce87a7e079fe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v24: u32;
	let mut v40: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v2 = k;
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 != 1610612737u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v28 = i809289ea87ed6e97(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, splat(a3 as u32), a4, a5);
			v29 = cne_r(v28, splat(4294967295u32 as u32));
			v31 = and_r(v29, cne_r(v28, splat(4294967294u32 as u32)));
			v33 = and_r(v31, cne_r(v28, splat(4294967293u32 as u32)));
			v36 = and_r(v33, cne_r(v28, splat(4294967292u32 as u32)));
			v37 = bic_r(v2, v36);
			v38 = bsl_r(v37, splat(4294967295u32 as u32), v28);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}


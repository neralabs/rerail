//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sk_label_grow`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibacecba51bd9fc2c(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v47: u32;
	let mut v39: u32;
	let mut v48: u64;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v73: bool;
	let mut v91: u32;
	let mut v75: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v100: bool;
	let mut v106: u32;
	let mut v114: u32;
	let mut v83: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v126: u32;
	let mut v130: i64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v141: u32;
	let mut v146: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v164: u64;
	let mut v151: bool;
	let mut v168: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						v47 = 0u32;
						'l9: loop {
							'b18: {
								v48 = a0.wrapping_add(18768u64);
								v51 = v48.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
								v55 = (((v51.wrapping_add((((v47 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
								v56 = (v55 as u64);
								v57 = a0.wrapping_add(51536u64);
								v58 = 4u32.wrapping_mul(v37);
								v60 = v58.wrapping_add(2u32.wrapping_mul(v47));
								v63 = v57.wrapping_add((((v60 as u64)).wrapping_mul(4u64)));
								(((v63 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
								v69 = v57.wrapping_add((((v60.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v69 as u64)) as *mut u32).write_unaligned(((v56.wrapping_shr(32u64 as u32) as u32)));
								v73 = any(&v4);
								if v73 {
									v75 = v47.wrapping_add(1u32);
									if v73 {
										if ((v75 < 2u32)) {
											v47 = v75;
											continue 'l9;
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								} else {
									break 'b18;
								}
							}
							if v73 {
								v83 = v37.wrapping_add(1u32);
								if v73 {
									if ((v83 < v23)) {
										v37 = v83;
										continue 'l7;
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
					}
				} else {
					break 'b8;
				}
			}
			'b15: {
				v39 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v39 as u64)));
				if ((0u32 < v39)) {
					v91 = 0u32;
					'l14: loop {
						v92 = a0.wrapping_add(18768u64);
						v95 = v92.wrapping_add((((v91 as u64)).wrapping_mul(16u64)));
						(((v95.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v95.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v100 = any(&v4);
						if v100 {
							v106 = v91.wrapping_add(1u32);
							if v100 {
								if ((v106 < v39)) {
									v91 = v106;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v114 = 0u32;
				'l29: loop {
					'b38: {
						v115 = a0.wrapping_add(51536u64);
						v116 = 4u32.wrapping_mul(v114);
						v120 = (((v115.wrapping_add((((v116 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v121 = (v120 as u64);
						v126 = (((v115.wrapping_add((((v116.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v130 = (((v121 | (((v126 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v135 = (((v115.wrapping_add((((v116.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v136 = (v135 as u64);
						v141 = (((v115.wrapping_add((((v116.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v146 = (((((v136 | (((v141 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v130 == (-1i64 as i64))) {
							break 'b38;
						} else {
							v154 = i1e1d40ff1f57badc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v130);
							v155 = a0.wrapping_add(18768u64);
							v158 = v155.wrapping_add((((v154 as u64)).wrapping_mul(16u64)));
							(((v158.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v130);
							v161 = v158.wrapping_add(8u64);
							(((v161 as u64)) as *mut i64).write_unaligned(((v146 as i64)));
							v164 = (((v24 as u64)) as *const u64).read_unaligned();
							(((v24 as u64)) as *mut u64).write_unaligned(v164.wrapping_add(1u64));
							break 'b38;
						}
					}
					v151 = any(&v4);
					if v151 {
						v168 = v114.wrapping_add(1u32);
						if v151 {
							if ((v168 < v23)) {
								v114 = v168;
								continue 'l29;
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

/// `ix_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb30726431361707(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v87: R<1>;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v99: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v140: u32;
	'b5: {
		v0 = k;
		v18 = add64(a0, splat64(20u64 as u64));
		v19 = lda_u32(v18, v0);
		v20 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v21 = lda_u32(v18, v0);
		v22 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(v21); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v24 = cne_r(v20, v22);
		v25 = and_r(v0, v24);
		v26 = clt_r(v20, v22);
		v27 = bic_r(v0, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(32u64 as u64));
				v31 = lda_u32(v30, v27);
				v33 = cge_r(v20, v31);
				v34 = and_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(add64(a0, splat64(256u64 as u64)), v34);
					v42 = lda_u32(v30, v34);
					v44 = i9e9a4ac86aead0ac(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, v41, sub_r(v20, v42));
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = i51db7ecbf68d84f6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, v45, bsl_r(v34, { let w0 = words1(a1); let w1 = words1(v46); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v44);
					v49 = lda_u32(v18, v34);
					v51 = i51db7ecbf68d84f6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, v45, bsl_r(v34, { let w0 = words1(a2); let w1 = words1(v49); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v44);
					v53 = ne64(v48, v51);
					v54 = bic_r(v34, v53);
					v56 = and_r(lt64s(v48, v51), splat(1));
					v61 = bsl_r(v34, cne_r(bsl_r(v54, and_r(clt_r(a1, a2), splat(1)), v56), R([vdupq_n_u32(0); 1])), v26);
					v62 = orr_r(v25, v34);
					(v65, v66) = (v62, v61);
					break 'b6;
				} else {
					(v65, v66) = (v25, v26);
					break 'b6;
				}
			}
			v67 = bic_r(v27, v65);
			v68 = any(&v67);
			if v68 {
				'b12: {
					v71 = lda_u32(add64(a0, splat64(28u64 as u64)), v67);
					v73 = cge_r(v20, v71);
					v74 = and_r(v67, v73);
					v75 = any(&v74);
					if v75 {
						v79 = lda_u32(add64(a0, splat64(36u64 as u64)), v74);
						v81 = add_r(v79, mul_r(v20, splat(120u32 as u32)));
						v82 = add64(a0, splat64(8u64 as u64));
						v83 = lda_u64(v82, v74);
						v87 = lda_u32(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
						(v95, v96, v97, v98) = (v74, 0u32, v66, v65);
						'l11: loop {
							'b19: {
								v99 = any(&v95);
								if v99 {
									v109 = clt_r(splat(v96 as u32), v87);
									v110 = and_r(v95, v109);
									v111 = any(&v110);
									if v111 {
										v114 = lda_u64(v82, v110);
										v117 = add64(add64(v114, cat_w(v81, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, splat64(((2u32.wrapping_mul(v96) as u64)) as u64)), v110);
										v122 = v121;
										v123 = add64(a0, splat64(40u64 as u64));
										v124 = lda_u32(v18, v110);
										v126 = i51db7ecbf68d84f6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v110, v123, bsl_r(v110, { let w0 = words1(a1); let w1 = words1(v124); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v127 = lda_u32(v18, v110);
										v129 = i51db7ecbf68d84f6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v110, v123, bsl_r(v110, { let w0 = words1(a2); let w1 = words1(v127); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v131 = ne64(v126, v129);
										v132 = and_r(v110, v131);
										v134 = bsl_r(v132, lt64s(v126, v129), v97);
										v135 = orr_r(v98, v132);
										v136 = bic_r(v110, v135);
										v137 = any(&v136);
										if v137 {
											v140 = v96.wrapping_add(1u32);
											(v95, v96, v97, v98) = (v136, v140, v134, v135);
											continue 'l11;
										} else {
											(v101, v102) = (v135, v134);
											break 'b19;
										}
									} else {
										(v101, v102) = (v98, v97);
										break 'b19;
									}
								} else {
									(v101, v102) = (v98, v97);
									break 'b19;
								}
							}
							v103 = bic_r(v74, v101);
							v105 = bsl_r(v103, clt_r(a1, a2), v102);
							v106 = orr_r(v101, v103);
							(v90, v91) = (v106, v105);
							break 'b12;
						}
					} else {
						(v90, v91) = (v65, v66);
						break 'b12;
					}
				}
				v92 = bic_r(v67, v90);
				v93 = any(&v92);
				if v93 {
					v143 = lda_u64(a0, v92);
					v144 = add64(a0, splat64(16u64 as u64));
					v145 = lda_u32(v144, v92);
					v150 = lda_u64(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v92);
					v151 = lo::<1, 2>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v92);
					v162 = lo::<1, 2>(v161);
					v163 = lda_u32(v152, v92);
					v164 = and_r(v162, v163);
					v166 = cne_r(v154, v164);
					v167 = and_r(v92, v166);
					v169 = bsl_r(v167, clt_r(v154, v164), v91);
					v170 = orr_r(v90, v167);
					v171 = bic_r(v92, v170);
					v173 = bsl_r(v171, clt_r(a1, a2), v169);
					v38 = v173;
					break 'b5;
				} else {
					v38 = v91;
					break 'b5;
				}
			} else {
				v38 = v66;
				break 'b5;
			}
		} else {
			v38 = v26;
			break 'b5;
		}
	}
	return v38;
}

/// `atoms_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3286920a987ed7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb39d3ac544f20db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v38: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v38 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, 0u32, a3);
			v36 = v34.wrapping_add(v35);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb5883fa488f4ad4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = ifd3e8c2a9215eed4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb6003859fa024e9(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb62c94455f13716(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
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
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v133: R<1>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v166: u32;
	let mut v170: u32;
	let mut v171: R<1>;
	let mut v173: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v218: u32;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v184: u32;
	let mut v187: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v207: R<1>;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v252: R<1>;
	let mut v188: R<1>;
	let mut v190: u32;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v244: u32;
	v15 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v15, v111);
			v113 = bic_r(v15, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v117 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v113, v64, v117);
					v120 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v113, v64, v120);
					v123 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v113, v64, v123);
					v126 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = v124.wrapping_add(324u64);
					v128 = (((v127 as u64)) as *const u32).read_unaligned();
					v129 = (((v127 as u64)) as *const u32).read_unaligned();
					v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v104), splat(0u32 as u32))));
					if ((v126 == 0u32)) {
						v138 = (((v118.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v138 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v141 = (((v118.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
						v143 = add_r(splat(v141 as u32), mul_r(splat(4u32 as u32), v139));
						v146 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v143), 1);
						v147 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v138 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						(v151, v152, v153) = (v146, v147, splat(0u32 as u32));
						break 'b12;
					} else {
						if ((v126 == 1u32)) {
							v156 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
							v158 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v104));
							v161 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v158), 1);
							(v151, v152, v153) = (v161, splat(0u32 as u32), splat(0u32 as u32));
							break 'b12;
						} else {
							if ((v126 == 2u32)) {
								'b29: {
									v166 = (((v121.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v166 == 1u32)) {
										v184 = (((v118.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
										v187 = v184;
										break 'b29;
									} else {
										v187 = 0u32;
										break 'b29;
									}
								}
								v188 = add_r(splat(v187 as u32), v104);
								v190 = (((v118.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
								v192 = add_r(splat(v190 as u32), mul_r(splat(4u32 as u32), v188));
								v195 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v192), 1);
								(v151, v152, v153) = (v195, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							} else {
								'b30: {
									v170 = (((v118.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
									v171 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v170 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v173 = (((v118.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
									v175 = add_r(splat(v173 as u32), mul_r(splat(4u32 as u32), v171));
									v178 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v175), 1);
									v180 = (((v121.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v180 != 0u32)) {
										v198 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v113, v64, v198);
										v202 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v170 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
										v205 = ld_u32((0u64.wrapping_add((v199 as u64))) as *const u8, ix_on(v113, v202), 1);
										v209 = v205;
										break 'b30;
									} else {
										v207 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v170 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v209 = v207;
										break 'b30;
									}
								}
								v213 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v209), splat(1u32 as u32))));
								v216 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v113, v213), 1);
								(v151, v152, v153) = (v178, v209, v216);
								break 'b12;
							}
						}
					}
				}
				'b21: {
					if v114 {
						if ((0u32 < v128)) {
							v218 = 0u32;
							'l26: loop {
								v219 = 4u32.wrapping_mul(v218);
								v220 = add_r(v133, splat(v219 as u32));
								{ let i = words1(v220); stj_u32(v113, splat(0u32 as u32), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v114 {
									v244 = v218.wrapping_add(1u32);
									if v114 {
										if ((v244 < v128)) {
											v218 = v244;
											continue 'l26;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v225 = add_r(v133, splat(0u32 as u32));
				{ let i = words1(v225); stj_u32(v113, v151, |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v229 = add_r(v133, splat(4u32 as u32));
				{ let i = words1(v229); stj_u32(v113, v152, |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v233 = add_r(v133, splat(8u32 as u32));
				{ let i = words1(v233); stj_u32(v113, splat(1u32 as u32), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				if ((v128 > 4u32)) {
					v252 = add_r(v133, splat(16u32 as u32));
					{ let i = words1(v252); stj_u32(v113, v153, |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb646bef1cf67a7b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v1 = k;
		v20 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
		v23 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v1, v20), 1);
		v24 = i27361be3df1ac005(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
		v26 = ceq_r(v24, splat(4294967295u32 as u32));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add_r(a8, splat(8u32 as u32));
			v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v27, v30), 1);
			v34 = i435f33ec51958403(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, a0, v23, v24);
			v35 = fla((cx.fp as u64).wrapping_add(16640), 80);
			id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, a0, v34);
			v37 = fla((cx.fp as u64).wrapping_add(28672), 80);
			cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v27, 80);
			v39 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, v35, v24, v33);
			v40 = bsl_w(v27, v39, splat64((0i64 as i64) as u64));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v43;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb85d01645621b28(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v20)));
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v34)));
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i253c10dbddb747fa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `ord_a0`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb98d998683cfa20(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v18: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc11714265dae4ab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i980aa7247856ac64(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i7e04307194b12901(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `rr_string`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc21879f421739a5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	'b3: {
		v2 = k;
		v14 = fla((cx.fp as u64).wrapping_add(1536), 24);
		ibc9102e4c078d9da(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
		v16 = fla((cx.fp as u64).wrapping_add(5120), 24);
		cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5120), &v2, 24);
		v19 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
		v23 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
		v24 = i6346835800689f42(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
		v26 = cne_r(and_r(v24, splat(65535u32 as u32)), splat(46u32 as u32));
		v29 = orr_r(v26, clt_r(sub_r(v23, v21), splat(2u32 as u32)));
		v30 = v29;
		v31 = bic_r(v2, v30);
		v34 = lda_u8(add64(v19, cat_w(v21, R([vdupq_n_u32(0); 1]))), v31);
		v37 = orr_r(v29, cne_r(v34, splat((34i64 as i32) as u32)));
		v38 = v37;
		v39 = bic_r(v2, v38);
		v40 = sub_r(v23, splat(1u32 as u32));
		v43 = lda_u8(add64(v19, cat_w(v40, R([vdupq_n_u32(0); 1]))), v39);
		v47 = orr_r(v37, cne_r(v43, splat((34i64 as i32) as u32)));
		v48 = and_r(v2, v47);
		v49 = bic_r(v2, v48);
		v50 = any(&v49);
		if v50 {
			v52 = fla((cx.fp as u64).wrapping_add(2304), 24);
			zrob((cx.fp as u64).wrapping_add(2304), &v49, 24);
			{ let i = words1(iota(0)); stj_u64(v49, v19, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v55 = fla((cx.fp as u64).wrapping_add(2312), 24);
			{ let i = words1(iota(0)); stj_u32(v49, add_r(v21, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v58 = fla((cx.fp as u64).wrapping_add(2316), 24);
			{ let i = words1(iota(0)); stj_u32(v49, v40, |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v60 = fla((cx.fp as u64).wrapping_add(2320), 24);
			{ let i = words1(iota(0)); stj_u8(v49, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			cpy(l64(a2), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v49, 24);
			v63 = i77850310ed8fe2f5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v49, v52);
			v64 = bsl_r(v49, v63, splat(if false { u32::MAX } else { 0 }));
			v67 = v64;
			break 'b3;
		} else {
			v67 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v67;
}

/// `wave_retract_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc69257b7cd71279(cx: Cx) {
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
	i909021044c334f6b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rr_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc9102e4c078d9da(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = lda_u64(a0, v1);
	{ let i = words1(iota(0)); stj_u64(v1, v8, |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = add64(a0, splat64(32u64 as u64));
	v14 = lda_u64(v11, v1);
	v15 = i426935bb81e7096f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = lda_u64(v11, v1);
	v19 = lda_u64(v11, v1);
	v20 = i2c46e3ee67815ac6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibca26b06b49a08db(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<1>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i1338c6a7d2fa28b1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibca2d9015e8fa484(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: u32;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v217: u32;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v241: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v293: R<1>;
	let mut v294: u32;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v295: bool;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v436: u32;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v358: R<1>;
	let mut v359: u32;
	let mut v352: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v314: u32;
	let mut v317: R<2>;
	let mut v360: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v463: u32;
	let mut v464: u64;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v475: R<1>;
	let mut v481: R<1>;
	let mut v487: R<1>;
	let mut v493: R<1>;
	let mut v495: R<2>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v501: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<2>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v397: R<1>;
	let mut v398: u32;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: u64;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v384: R<2>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v362: R<1>;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v371: R<2>;
	let mut v372: i32;
	let mut v376: R<1>;
	let mut v399: bool;
	let mut v395: R<1>;
	let mut v535: R<1>;
	let mut v537: R<2>;
	let mut v542: R<1>;
	let mut v548: R<1>;
	let mut v565: R<1>;
	let mut v569: R<1>;
	let mut v570: R<2>;
	let mut v573: R<1>;
	let mut v574: u32;
	let mut v390: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v553: u32;
	let mut v554: u64;
	let mut v555: R<2>;
	let mut v557: R<1>;
	let mut v575: bool;
	let mut v419: R<2>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v401: R<1>;
	let mut v404: R<2>;
	let mut v563: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v425: u32;
	let mut v588: R<2>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v594: u32;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v616: R<1>;
	let mut v618: R<2>;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v630: u32;
	let mut v631: u64;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v647: u32;
	let mut v648: u64;
	let mut v649: u32;
	let mut v650: u64;
	let mut v652: u32;
	v13 = k;
	v43 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (cx.fp as u64).wrapping_add(7936);
	v79 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v81 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(16u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v13, v125);
			v127 = bic_r(v13, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v131);
				v134 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v134);
				v137 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v137);
				v140 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v140);
				v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v143);
				v146 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v146);
				v148 = v144.wrapping_add(324u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v153 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v149 as u32), v118), splat(3u32 as u32))));
				v156 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v127, v153), 1);
				v159 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v160 = and_r(v127, v159);
				v161 = orr_r(v126, v160);
				v162 = bic_r(v127, v161);
				v163 = any(&v162);
				if v163 {
					v166 = (((v95 as u64)) as *const u32).read_unaligned();
					v168 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = i4597e5d80bf26aaa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v162, v132, v141, v144, v118, v166);
					v170 = ic6d621e58bf38cf0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v162, v132, v141, v144, v118, v166, v168);
					v171 = cne_r(v170, splat(4294967295u32 as u32));
					v173 = and_r(v171, cne_r(v170, splat(4294967294u32 as u32)));
					v175 = and_r(v173, cne_r(v170, splat(4294967293u32 as u32)));
					v179 = ceq_r(and_r(v175, cne_r(v170, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v180 = and_r(v162, v179);
					v181 = orr_r(v161, v180);
					v182 = bic_r(v162, v181);
					v183 = any(&v182);
					if v183 {
						'b18: {
							v186 = (((v148 as u64)) as *const u32).read_unaligned();
							v190 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v186 as u32), v118), splat(0u32 as u32))));
							v193 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v182, v190), 1);
							v194 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v132, v193, v166);
							v195 = and_r(v156, splat(268435455u32 as u32));
							v196 = add_r(v194, splat(8u32 as u32));
							v199 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v182, v196), 1);
							v200 = (cx.fp as u64).wrapping_add(23552);
							v201 = v92.wrapping_add(56u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v78, v202);
							v204 = v92.wrapping_add(60u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v78, v205);
							v207 = (cx.fp as u64).wrapping_add(25088);
							i94b3c83de56f43d4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v92, v203, v206, 5u32, v168, 2u32);
							v209 = (cx.fp as u64).wrapping_add(35840);
							core::ptr::copy((v209 as u64) as *const u8, (v207 as u64) as *mut u8, 48);
							core::ptr::copy((v207 as u64) as *const u8, (v200 as u64) as *mut u8, 48);
							v213 = (((v207.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							v215 = add_r(splat(v168.wrapping_mul(8u32) as u32), v170);
							v217 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v220 = add_r(add_r(splat(v217 as u32), mul_r(splat(128u32 as u32), v215)), splat(8u32 as u32));
							v223 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v182, v220), 1);
							v224 = cne_r(v223, splat(0u32 as u32));
							v225 = i701481a6841ab081(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v132, v141, v144, v118, v166);
							v227 = cne_r(v225, splat(4294967295u32 as u32));
							v228 = and_r(v182, v227);
							v229 = any(&v228);
							if v229 {
								v232 = i5dfaef96c8f85c4d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v228, v78, v132, v135, v138, v141, v200, v144, v147, v118, v166, v168);
								v234 = ceq_r(v232, splat(4294967295u32 as u32));
								v235 = and_r(v228, v234);
								v236 = orr_r(v181, v235);
								v237 = bic_r(v228, v236);
								v238 = any(&v237);
								if v238 {
									'b24: {
										v245 = mul_r(splat(4u32 as u32), v232);
										v248 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v245, splat(2u32 as u32))));
										v251 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v237, v248), 1);
										v252 = cat_w(v251, R([vdupq_n_u32(0); 1]));
										v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v245, splat(1u32 as u32))));
										v258 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v237, v255), 1);
										v261 = add64(v252, sx64(v258));
										v262 = cne_r(v195, splat(268435455u32 as u32));
										v265 = and_r(v262, cne_r(v195, splat(268435454u32 as u32)));
										v266 = and_r(v237, v265);
										v267 = any(&v266);
										if v267 {
											v270 = add_r(splat(5u32 as u32), v170);
											v274 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v266, v270), 4);
											v275 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v266, v78, v274);
											(v293, v294) = (v266, 0u32);
											'l23: loop {
												'b35: {
													v295 = any(&v293);
													if v295 {
														v303 = clt_r(splat(v294 as u32), v199);
														v304 = and_r(v293, v303);
														v305 = any(&v304);
														if v305 {
															v308 = i12d45eb3437aaf00(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v304, v78, v132, v135, v138, v141, v200, v144, v118, v194, v294);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v304, v275, v195, splat(v294 as u32), v308);
															v310 = bic_r(v304, v236);
															v311 = any(&v310);
															if v311 {
																v314 = v294.wrapping_add(1u32);
																(v293, v294) = (v310, v314);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v297 = bic_r(v266, v236);
													v298 = v224;
													v299 = and_r(v297, v298);
													v300 = any(&v299);
													if v300 {
														v317 = i1d4f15e04b455475(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v299, v78, v132, v141, v200, v144, v118);
														iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v299, v275, v195, v199, v317);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v322 = eq64(v252, splat64((0i64 as i64) as u64));
												v323 = bic_r(v297, v322);
												v325 = bsl_r(v323, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v327 = lda_u64(add64(v275, splat64(600u64 as u64)), v297);
												v332 = add64(v275, add64(v327, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 1]))));
												v333 = v325;
												sta_u32(v332, v297, v333);
												if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v297, v275, v195, v333);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v280 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v245, splat(3u32 as u32))));
									v283 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v237, v280), 1);
									v284 = eq64(v252, v261);
									v287 = orr_r(v284, ceq_r(v283, splat(268435455u32 as u32)));
									v288 = and_r(v237, v287);
									v289 = orr_r(v236, v288);
									v290 = bic_r(v237, v289);
									v291 = any(&v290);
									if v291 {
										'b44: {
											v337 = id2baf2ee94f974f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v290, v132, v141, v144, v118, v166);
											v338 = add_r(splat(5u32 as u32), v337);
											v342 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v290, v338), 4);
											v343 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v290, v78, v342);
											v345 = lt64s(splat64((0i64 as i64) as u64), v252);
											v346 = and_r(v290, v345);
											v347 = any(&v346);
											if v347 {
												(v358, v359) = (v346, 0u32);
												'l43: loop {
													'b57: {
														v360 = any(&v358);
														if v360 {
															v379 = clt_r(splat(v359 as u32), v199);
															v380 = and_r(v358, v379);
															v381 = any(&v380);
															if v381 {
																v384 = i12d45eb3437aaf00(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v380, v78, v132, v135, v138, v141, v200, v144, v118, v194, v359);
																iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v380, v343, v283, splat(v359 as u32), v384);
																v386 = bic_r(v380, v289);
																v387 = any(&v386);
																if v387 {
																	v390 = v359.wrapping_add(1u32);
																	(v358, v359) = (v386, v390);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v362 = bic_r(v346, v289);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v362, v343, v283, v199, v252);
													v364 = ((-1i64 as i32) as u32);
													v366 = lda_u64(add64(v343, splat64(600u64 as u64)), v362);
													v371 = add64(v343, add64(v366, cat_w(mul_r(splat(4u32 as u32), v283), R([vdupq_n_u32(0); 1]))));
													v372 = (v364 as i32);
													sta_u32(v371, v362, splat(v372 as u32));
													if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v362, v343, v283, splat(v372 as u32));
													v376 = bsl_r(v362, add_r(v283, splat(1u32 as u32)), v283);
													v352 = v376;
													break 'b44;
												}
											} else {
												v352 = v283;
												break 'b44;
											}
										}
										'b59: {
											v354 = lt64s(splat64((0i64 as i64) as u64), v261);
											v355 = and_r(v290, v354);
											v356 = any(&v355);
											if v356 {
												(v397, v398) = (v355, 0u32);
												'l58: loop {
													'b72: {
														v399 = any(&v397);
														if v399 {
															v414 = clt_r(splat(v398 as u32), v199);
															v415 = and_r(v397, v414);
															v416 = any(&v415);
															if v416 {
																v419 = i12d45eb3437aaf00(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v415, v78, v132, v135, v138, v141, v200, v144, v118, v194, v398);
																iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v415, v343, v352, splat(v398 as u32), v419);
																v421 = bic_r(v415, v289);
																v422 = any(&v421);
																if v422 {
																	v425 = v398.wrapping_add(1u32);
																	(v397, v398) = (v421, v425);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v401 = bic_r(v355, v289);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v401, v343, v352, v199, v261);
													v404 = lda_u64(add64(v343, splat64(600u64 as u64)), v401);
													sta_u32(add64(v343, add64(v404, cat_w(mul_r(splat(4u32 as u32), v352), R([vdupq_n_u32(0); 1])))), v401, splat((1i64 as i32) as u32));
													if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v401, v343, v352, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v395 = orr_r(v289, v290);
										v241 = v395;
										break 'b18;
									} else {
										v241 = v289;
										break 'b18;
									}
								} else {
									v241 = v236;
									break 'b18;
								}
							} else {
								v241 = v181;
								break 'b18;
							}
						}
						v242 = bic_r(v182, v241);
						v243 = any(&v242);
						if v243 {
							v429 = ceq_r(v195, splat(268435455u32 as u32));
							v430 = and_r(v242, v429);
							v431 = orr_r(v241, v430);
							v432 = bic_r(v242, v431);
							v433 = any(&v432);
							if v433 {
								'b38: {
									v436 = (((v148 as u64)) as *const u32).read_unaligned();
									v440 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v436 as u32), v118), splat(2u32 as u32))));
									v443 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v432, v440), 1);
									v445 = v443;
									v447 = and_r(v224, splat(if ((v213 != 0u32)) { u32::MAX } else { 0 }));
									v448 = v447;
									v449 = and_r(v432, v448);
									v450 = any(&v449);
									if v450 {
										v453 = fla((cx.fp as u64).wrapping_add(27392), 128);
										v454 = i79ddfc027663e7a4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v449, v78, v132, v135, v138, v141, v200, v144, v118, v194, v453);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v457 = v445;
									v459 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v457.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v460 = and_r(v432, v459);
									v461 = any(&v460);
									if v461 {
										'b60: {
											v463 = (((v201 as u64)) as *const u32).read_unaligned();
											v464 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v460, v78, v463);
											v465 = i621597adad2bcf9c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v460, v78, v132, v135, v138, v141, v200, v144, v118, v194, v169);
											v466 = mul_r(splat(8u32 as u32), v195);
											v469 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(0u32 as u32))));
											{ let i = words1(v469); stj_u32(v460, v169, |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v475 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(1u32 as u32))));
											{ let i = words1(v475); stj_u32(v460, v465, |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v481 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(2u32 as u32))));
											{ let i = words1(v481); stj_u32(v460, splat(0u32 as u32), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v487 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(3u32 as u32))));
											{ let i = words1(v487); stj_u32(v460, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v493 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(4u32 as u32))));
											v495 = add64(splat64(v464 as u64), cat_w(v493, R([vdupq_n_u32(0); 1])));
											v496 = and_r(v460, v448);
											v497 = bic_r(v460, v448);
											v498 = any(&v496);
											if v498 {
												v505 = mul_r(splat(8u32 as u32), v169);
												v508 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v505, splat(2u32 as u32))));
												v511 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v496, v508), 1);
												v514 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v505, splat(1u32 as u32))));
												v517 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v496, v514), 1);
												v518 = sub_r(v517, splat(1u32 as u32));
												v519 = (cx.fp as u64).wrapping_add(32768);
												core::ptr::copy((v78 as u64) as *const u8, (v519 as u64) as *mut u8, 176);
												v521 = i435f33ec51958403(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v496, v519, v511, v465);
												v522 = fla((cx.fp as u64).wrapping_add(39168), 80);
												id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v496, v519, v521);
												v524 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v496, 80);
												v526 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v496, v522, v465, v518);
												v527 = lo::<1, 2>(v526);
												v530 = v527;
												break 'b60;
											} else {
												v530 = splat(v43 as u32);
												break 'b60;
											}
										}
										'b73: {
											{ let i = words1(v493); stj_u32(v460, bsl_r(v497, splat(0u32 as u32), v530), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v535 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(5u32 as u32))));
											v537 = add64(splat64(v464 as u64), cat_w(v535, R([vdupq_n_u32(0); 1])));
											{ let i = words1(v535); stj_u32(v460, bsl_r(v497, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v542 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(6u32 as u32))));
											{ let i = words1(v542); stj_u32(v460, splat(0u32 as u32), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v548 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(7u32 as u32))));
											{ let i = words1(v548); stj_u32(v460, splat(0u32 as u32), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v498 {
												v553 = (((v204 as u64)) as *const u32).read_unaligned();
												v554 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v496, v78, v553);
												v555 = fla((cx.fp as u64).wrapping_add(27392), 128);
												v557 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												iebf37b8a4410f0c1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v496, v78, v141, v200, v554, v170, v555, v199, splat(if false { u32::MAX } else { 0 }), orr_r(v557, add_r(v195, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v563 = orr_r(v431, v460);
										v501 = v563;
										break 'b54;
									} else {
										v501 = v431;
										break 'b54;
									}
								}
								v502 = bic_r(v432, v501);
								v503 = any(&v502);
								if v503 {
									v565 = add_r(splat(5u32 as u32), v170);
									v569 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v502, v565), 4);
									v570 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v502, v78, v569);
									(v573, v574) = (v502, 0u32);
									'l69: loop {
										'b80: {
											v575 = any(&v573);
											if v575 {
												v583 = clt_r(splat(v574 as u32), v199);
												v584 = and_r(v573, v583);
												v585 = any(&v584);
												if v585 {
													v588 = i12d45eb3437aaf00(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v78, v132, v135, v138, v141, v200, v144, v118, v194, v574);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v570, v195, splat(v574 as u32), v588);
													v590 = bic_r(v584, v501);
													v591 = any(&v590);
													if v591 {
														v594 = v574.wrapping_add(1u32);
														(v573, v574) = (v590, v594);
														continue 'l69;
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
										'b85: {
											v577 = v224;
											v578 = and_r(v502, v577);
											v579 = bic_r(v502, v577);
											v580 = any(&v578);
											if v580 {
												v597 = iea0f021105e72bd6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v578, v132, v141, v144, v118, v166, v168);
												v598 = iebcc572de1f7adac(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v578, v78, v132, v135, v138, v141, v200, v144, v147, v118, v194, v597, v166, v168);
												v601 = v598;
												break 'b85;
											} else {
												v601 = splat(v43 as u32);
												break 'b85;
											}
										}
										'b88: {
											v602 = bsl_r(v579, splat(4294967295u32 as u32), v601);
											if v580 {
												v607 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v602), splat(2u32 as u32))));
												v610 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v578, v607), 1);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v578, v570, v195, v199, cat_w(sub_r(splat(4294967295u32 as u32), v610), R([vdupq_n_u32(0); 1])));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										'b91: {
											v616 = v457;
											v618 = lda_u64(add64(v570, splat64(600u64 as u64)), v502);
											v623 = add64(v570, add64(v618, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 1]))));
											v624 = v616;
											sta_u32(v623, v502, v624);
											if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v502, v570, v195, v624);
											v627 = and_r(v502, v448);
											v628 = any(&v627);
											if v628 {
												v630 = (((v204 as u64)) as *const u32).read_unaligned();
												v631 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v627, v78, v630);
												v632 = fla((cx.fp as u64).wrapping_add(27392), 128);
												v633 = i621597adad2bcf9c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v627, v78, v132, v135, v138, v141, v200, v144, v118, v194, v169);
												v634 = cne_r(v633, splat(4294967295u32 as u32));
												v635 = R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												iebf37b8a4410f0c1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v627, v78, v141, v200, v631, v170, v632, v199, v634, orr_r(v635, add_r(v195, splat(1u32 as u32))));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										v643 = and_r(v447, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v457.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v644 = and_r(v502, v643);
										v645 = any(&v644);
										if v645 {
											v647 = (((v204 as u64)) as *const u32).read_unaligned();
											v648 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v644, v78, v647);
											v649 = (((v201 as u64)) as *const u32).read_unaligned();
											v650 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v644, v78, v649);
											v652 = (((v650.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i67226097cea2f6dc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v644, splat64(v648 as u64), splat(v652 as u32), v170, v570, v195);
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

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcac1157f299e3c9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: u32;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, a2);
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, 0u32, v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(splat(v42 as u32), v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, splat(4u32.wrapping_mul(v42) as u32));
										v67 = cge_r(v65, a2);
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v119 = v42.wrapping_add(1u32);
										(v41, v42, v43, v44, v45) = (v89, v119, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `merge_encruns_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcd297faedca6432(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = iba93a70876954983(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `sk_few_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcf59b45a862d5ba(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64) -> bool {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: u32;
	let mut v22: bool;
	let mut v23: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: i64;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: u64;
	let mut v40: i64;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: u64;
	let mut v65: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v67: bool;
	let mut v51: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v86: bool;
	let mut v54: u64;
	let mut v55: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23) = (0u32, v15, v10);
			'l3: loop {
				'b9: {
					v24 = a0.wrapping_add(1360u64);
					v27 = v24.wrapping_add((((v21 as u64)).wrapping_mul(16u64)));
					v29 = (((v27.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
					if ((v29 == a1)) {
						v39 = v27.wrapping_add(8u64);
						v40 = (((v39 as u64)) as *const i64).read_unaligned();
						(((v39 as u64)) as *mut i64).write_unaligned(v40.wrapping_add(a2));
						v43 = orr_r(v23, v5);
						(v46, v47) = (v43, true);
						break 'b9;
					} else {
						(v46, v47) = (v23, v22);
						break 'b9;
					}
				}
				v48 = bic_r(v5, v46);
				v49 = any(&v48);
				if v49 {
					v51 = v21.wrapping_add(1u32);
					if v49 {
						v54 = (v51 as u64);
						v55 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v54 < v55)) {
							(v21, v22, v23) = (v51, v47, v46);
							continue 'l3;
						} else {
							(v32, v33) = (v46, v47);
							break 'b4;
						}
					} else {
						(v32, v33) = (v46, v47);
						break 'b4;
					}
				} else {
					(v32, v33) = (v46, v47);
					break 'b4;
				}
			}
		} else {
			(v32, v33) = (v10, v15);
			break 'b4;
		}
	}
	'b12: {
		v34 = bic_r(v5, v32);
		v35 = any(&v34);
		if v35 {
			v61 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v61 == 64u64)) {
				v67 = if any(&v34) { false } else { v33 };
				v65 = v67;
				break 'b12;
			} else {
				if v35 {
					v70 = a0.wrapping_add(1360u64);
					v71 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v70.wrapping_add((((v71 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(a1);
					v77 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v70.wrapping_add((((v77 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v83 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v83.wrapping_add(1u64));
					v86 = if any(&v34) { true } else { v33 };
					v65 = v86;
					break 'b12;
				} else {
					v65 = v33;
					break 'b12;
				}
			}
		} else {
			v65 = v33;
			break 'b12;
		}
	}
	return v65;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcf754e960ddb900(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ifdca3be6c4edccc0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i9253a6faae75c185(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd11314ca9fd9750(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) {
	let mut v3: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v79: u32;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v121: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v159: R<1>;
	let mut v161: R<2>;
	let mut v164: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v179: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v180: R<1>;
	let mut v182: R<1>;
	v3 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v23 = (((a1 as u64)) as *const u64).read_unaligned();
	v25 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v26 = (cx.fp as u64).wrapping_add(3584);
	core::ptr::copy((a2 as u64) as *const u8, (v26 as u64) as *mut u8, 472);
	v28 = (cx.fp as u64).wrapping_add(3804);
	v29 = (((v28 as u64)) as *const u32).read_unaligned();
	v30 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(splat(v29 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v31 = (((v28 as u64)) as *const u32).read_unaligned();
	v32 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(splat(v31 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v33 = (((v26 as u64)) as *const u32).read_unaligned();
	v35 = cge_r(v30, splat(v33 as u32));
	v36 = and_r(v3, v35);
	v37 = bic_r(v3, v36);
	v38 = any(&v37);
	if v38 {
		v40 = i021c0209f99900d3(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v37, a0, v26, v30);
		v41 = (cx.fp as u64).wrapping_add(22272);
		core::ptr::copy((v26 as u64) as *const u8, (v41 as u64) as *mut u8, 472);
		v43 = i021c0209f99900d3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v37, a0, v41, v30);
		v44 = add_r(v43, splat(4u32 as u32));
		v47 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v44), 1);
		v49 = cne_r(v47, splat(0u32 as u32));
		v50 = and_r(v37, v49);
		v51 = orr_r(v36, v50);
		v52 = bic_r(v37, v51);
		v53 = any(&v52);
		if v53 {
			v57 = add_r(splat(a3 as u32), mul_r(splat(4u32 as u32), a4));
			v60 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v52, v57), 1);
			v62 = add_r(splat(v25 as u32), mul_r(splat(8u32 as u32), v60));
			v65 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v52, v62), 1);
			v66 = add_r(v40, splat(32u32 as u32));
			v67 = (!3u32);
			v69 = cat_w(and_r(v66, splat(v67 as u32)), R([vdupq_n_u32(0); 1]));
			v72 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v66), 1);
			v76 = lo::<1, 2>(add64(v69, mul64(sx64(v72), splat64((4i64 as i64) as u64))));
			v77 = lo::<1, 2>(v65);
			v78 = (cx.fp as u64).wrapping_add(3812);
			v79 = (((v78 as u64)) as *const u32).read_unaligned();
			v83 = add_r(v76, mul_r(splat(4u32 as u32), and_r(v77, splat(v79.wrapping_sub(1u32) as u32))));
			v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v83), 1);
			v88 = lo::<1, 2>(shr64(v65, (32u64 as u32) % 64));
			v89 = (!1u32);
			v90 = and_r(v88, splat(v89 as u32));
			(v93, v94, v95, v96) = (v52, v32, v10, splat(v9 as u32));
			'l5: loop {
				v97 = any(&v93);
				if v97 {
					v99 = cgt_r(v94, v86);
					v103 = and_r(v99, cgt_r(add_r(v94, splat(8u32 as u32)), v32));
					v104 = and_r(v93, v103);
					v105 = any(&v104);
					if v105 {
						'b14: {
							v108 = (((v28 as u64)) as *const u32).read_unaligned();
							v113 = add_r(splat(a3 as u32), mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v30, splat(v108 as u32)), v94), splat(1u32 as u32))));
							v116 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v104, v113), 1);
							v118 = add_r(splat(v25 as u32), mul_r(splat(8u32 as u32), v116));
							v121 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v104, v118), 1);
							v126 = cne_r(and_r((lo::<1, 2>(shr64(v121, (32u64 as u32) % 64))), splat(v89 as u32)), v90);
							v127 = and_r(v104, v126);
							v128 = bic_r(v104, v95);
							v129 = bic_r(v128, v127);
							v130 = bic_r(v129, v51);
							v131 = any(&v130);
							if v131 {
								'b15: {
									v134 = v26.wrapping_add(232u64);
									v135 = (((v28 as u64)) as *const u32).read_unaligned();
									v136 = bsl_r(v130, { let w0 = words1(v116); let w1 = words1(splat(v135 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v137 = (((v28 as u64)) as *const u32).read_unaligned();
									v138 = bsl_r(v130, { let w0 = words1(v60); let w1 = words1(splat(v137 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v139 = v26.wrapping_add(56u64);
									v140 = cat_w(v30, R([vdupq_n_u32(0); 1]));
									v142 = add64(splat64(v139 as u64), mul64(v140, splat64(32u64 as u64)));
									v143 = v26.wrapping_add(16u64);
									v146 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v130, v30), 4);
									v147 = i4b5056a6579adfd0(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v130, splat64(v134 as u64), v136, v138, v142, v146);
									v148 = v147;
									v149 = and_r(v130, v148);
									v150 = any(&v149);
									if v150 {
										v159 = add_r(v40, splat(48u32 as u32));
										v161 = cat_w(and_r(v159, splat(v67 as u32)), R([vdupq_n_u32(0); 1]));
										v164 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v149, v159), 1);
										v169 = bsl_r(v149, (lo::<1, 2>(add64(v161, mul64(sx64(v164), splat64((4i64 as i64) as u64))))), v96);
										v171 = add_r(v169, mul_r(splat(4u32 as u32), v32));
										v173 = add64(splat64(a0 as u64), cat_w(v171, R([vdupq_n_u32(0); 1])));
										v174 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v149, v171), 1);
										{ let i = words1(v171); stj_u32(v149, orr_r(v174, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v179 = v169;
										break 'b15;
									} else {
										v179 = v96;
										break 'b15;
									}
								}
								v180 = orr_r(v95, v130);
								(v153, v154) = (v180, v179);
								break 'b14;
							} else {
								(v153, v154) = (v95, v96);
								break 'b14;
							}
						}
						v155 = bic_r(v104, v153);
						v156 = bic_r(v155, v51);
						v157 = any(&v156);
						if v157 {
							v182 = sub_r(v94, splat(1u32 as u32));
							(v93, v94, v95, v96) = (v156, v182, v153, v154);
							continue 'l5;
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

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd416fc2529d4948(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v58: u32;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v94: R<1>;
	let mut v98: R<1>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words1(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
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
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words1(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words1(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words1(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 1])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words1(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i4b5a4faf4d8cc5f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `wave_source_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd41cca190c50601(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd779f6dbb644542(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `k0_nodes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd84c6eacd6b073d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `merge_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe429e0d3ac25ba6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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


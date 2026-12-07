//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cd80b7919f33d64(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v84: u64;
	let mut v85: i64;
	let mut v86: R<2>;
	let mut v87: i64;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v82: R<1>;
	let mut v110: u32;
	let mut v102: R<1>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: u32;
	let mut v172: bool;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v187: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v180: R<2>;
	let mut v184: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = (l64(a1)[first(&v7) & 15] as u64);
	v26 = eq64(a1, splat64(v24 as u64));
	v27 = bic_r(v7, v26);
	v28 = any(&v27);
	if v28 {
		v30 = ie37ad4e5f60d5918(cx, fp.wrapping_add(12800), v7, a1);
		(v34, v35) = (v7, 0u32);
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v39 = clt_r(splat(v35 as u32), v30);
				v40 = and_r(v34, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v44 = add_r(splat(v35 as u32), a3);
						v46 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v47 = (v46 as u32);
						v49 = clt_r(v44, v30);
						v50 = and_r(v40, v49);
						v51 = bic_r(v40, v49);
						v52 = any(&v50);
						if v52 {
							v55 = i9bd8a9fd3a0075d9(cx, fp.wrapping_add(12800), v50, a1, v44, splat(a2 as u32));
							v58 = v55;
							break 'b10;
						} else {
							v58 = splat64(v16 as u64);
							break 'b10;
						}
					}
					'b13: {
						v59 = bsl_w(v51, splat64((0i64 as i64) as u64), v58);
						v60 = (v47 == 3u32);
						if v60 {
							v65 = splat(if v60 { u32::MAX } else { 0 });
							break 'b13;
						} else {
							'b20: {
								v63 = (v47 == 1u32);
								if v63 {
									'b22: {
										v75 = cge_r(v44, v30);
										v76 = v75;
										v77 = bic_r(v40, v76);
										v78 = any(&v77);
										if v78 {
											v84 = a0.wrapping_add(24u64);
											v85 = (((v84 as u64)) as *const i64).read_unaligned();
											v86 = sub64(v59, splat64(v85 as u64));
											v87 = (((v84 as u64)) as *const i64).read_unaligned();
											v88 = ge64s(v59, splat64(v87 as u64));
											v90 = and_r(v88, ge64s(v86, splat64((0i64 as i64) as u64)));
											v93 = and_r(v90, lt64s(v86, splat64((4096i64 as i64) as u64)));
											v94 = bic_r(v77, v93);
											v98 = bsl_r(v77, cne_r(bsl_r(v94, splat(4294967295u32 as u32), (lo::<1, 2>(v86))), splat(4294967295u32 as u32)), v75);
											v101 = v98;
											break 'b22;
										} else {
											v101 = v75;
											break 'b22;
										}
									}
									v102 = bsl_r(v40, v101, splat(if v63 { u32::MAX } else { 0 }));
									v81 = v102;
									break 'b20;
								} else {
									v81 = splat(if v63 { u32::MAX } else { 0 });
									break 'b20;
								}
							}
							v82 = bsl_r(v40, v81, splat(if v60 { u32::MAX } else { 0 }));
							v65 = v82;
							break 'b13;
						}
					}
					'b21: {
						v66 = v65;
						v67 = bic_r(v40, v66);
						v69 = i8121e14c9dd2c269(cx, fp.wrapping_add(12800), v40, bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						v71 = ceq_r(a3, splat(0u32 as u32));
						v72 = and_r(v40, v71);
						v73 = any(&v72);
						if v73 {
							(((a5.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v69);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b31: {
						v110 = (((a5.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v110 != 0u32)) {
							'b29: {
								if v52 {
									v118 = i830ecae22678183b(cx, fp.wrapping_add(12800), v50, a0, v59);
									v121 = v118;
									break 'b29;
								} else {
									v121 = splat64(v21 as u64);
									break 'b29;
								}
							}
							v122 = bsl_w(v51, splat64(0u64 as u64), v121);
							v125 = i5c351b337da47a6e(cx, fp.wrapping_add(12800), v40, (lo::<1, 2>(and_r(v122, splat64(65535u64 as u64)))), a3, a4, a5);
							v128 = i5c351b337da47a6e(cx, fp.wrapping_add(12800), v40, (lo::<1, 2>(shr64(v122, (16u64 as u32) % 64))), a3, a4, a5);
							v130 = eq64(v122, splat64(1u64 as u64));
							v131 = bic_r(v40, v130);
							v133 = i5c351b337da47a6e(cx, fp.wrapping_add(12800), v40, bsl_r(v131, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
							if v73 {
								v135 = sub_r(v30, splat(v35 as u32));
								v137 = clt_r(v135, splat(a4 as u32));
								v138 = bic_r(v72, v137);
								v140 = cat_w(bsl_r(v138, splat(a4 as u32), v135), R([vdupq_n_u32(0); 1]));
								v141 = (((a0 as u64)) as *const u64).read_unaligned();
								(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v141 as u64), v140))[last(&v72)] as u64));
								if ((v47 == 1u32)) {
									v147 = a0.wrapping_add(40u64);
									v148 = (v125 as u64);
									v151 = v148.wrapping_add((((v128 as u64)).wrapping_shl(16u64 as u32)));
									v152 = (((v147 as u64)) as *const u64).read_unaligned();
									(((v147 as u64)) as *mut u64).write_unaligned(v152.wrapping_add(v151));
									v155 = a0.wrapping_add(32u64);
									v156 = (v133 as u64);
									v157 = (((v155 as u64)) as *const u64).read_unaligned();
									(((v155 as u64)) as *mut u64).write_unaligned(v157.wrapping_add(v156));
									break 'b31;
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						} else {
							if v73 {
								v164 = clt_r(sub_r(v30, splat(v35 as u32)), splat(a4 as u32));
								v165 = bic_r(v72, v164);
								v167 = bsl_r(v165, splat(v35.wrapping_add(a4) as u32), v30);
								(v170, v171) = (v72, v35);
								'l30: loop {
									v172 = any(&v170);
									if v172 {
										v175 = clt_r(splat(v171 as u32), v167);
										v176 = and_r(v170, v175);
										v177 = any(&v176);
										if v177 {
											v180 = i9bd8a9fd3a0075d9(cx, fp.wrapping_add(22528), v176, a1, splat(v171 as u32), splat(a2 as u32));
											i5ab01d86d2191a9f(cx, fp.wrapping_add(22528), v176, a0, v180, 1u64);
											if v177 {
												v184 = v171.wrapping_add(1u32);
												(v170, v171) = (v176, v184);
												continue 'l30;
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
							} else {
								break 'b31;
							}
						}
					}
					if v41 {
						v187 = v35.wrapping_add(a4);
						(v34, v35) = (v40, v187);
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
		iff0f9e929bd1ec87(cx, fp.wrapping_add(0), v7, a0, v24, a2, a3, a4, a5);
		return ;
	}
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ceddcc5d65d18d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v136: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v5);
		v32 = lda_u32_o(add64(v29, cat_w(a2, R([vdupq_n_u32(0); 1]))), v5);
		v33 = fla((fp as u64).wrapping_add(10752), 4);
		{ let p = ((fp as u64).wrapping_add(10752)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v5.0[r], v.0[r], o)); } }
		v35 = ceq_r(v32, splat(2u32 as u32));
		v36 = v35;
		v37 = and_r(v5, v36);
		v38 = bic_r(v5, v36);
		v39 = any(&v37);
		if v39 {
			v41 = fla((fp as u64).wrapping_add(10496), 4);
			v42 = if53464d6ededf89d(cx, fp.wrapping_add(11776), v37, a0, a2, v41, v33);
			v45 = v42;
			break 'b3;
		} else {
			v45 = splat(v15 as u32);
			break 'b3;
		}
	}
	'b6: {
		v46 = bsl_r(v38, splat(4294967295u32 as u32), v45);
		v48 = cne_r(v46, splat(4294967295u32 as u32));
		v49 = and_r(v5, v48);
		v50 = any(&v49);
		if v50 {
			v52 = i172217ca266a6c99(cx, fp.wrapping_add(11776), v49, a0, a2, v46, a3, a4);
			(v55, v56) = (v49, v52);
			break 'b6;
		} else {
			(v55, v56) = (v12, splat(v15 as u32));
			break 'b6;
		}
	}
	'b11: {
		v57 = bic_r(v5, v55);
		v58 = any(&v57);
		if v58 {
			'b12: {
				v62 = orr_r(ceq_r(v32, splat(1u32 as u32)), v35);
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v69 = i9fc4efcad2a63cc5(cx, fp.wrapping_add(11776), v63, a0, a2, false, a3, a4);
					v70 = bsl_r(v63, v69, v56);
					v71 = orr_r(v55, v63);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v55, v56);
					break 'b12;
				}
			}
			v76 = bic_r(v57, v74);
			v77 = any(&v76);
			if v77 {
				'b17: {
					v80 = ceq_r(v32, splat(7u32 as u32));
					v81 = and_r(v76, v80);
					v82 = bic_r(v76, v80);
					v83 = any(&v81);
					if v83 {
						v86 = fla((fp as u64).wrapping_add(10496), 4);
						v87 = i3906a04a3ee5e9d0(cx, fp.wrapping_add(11776), v81, a0, a1, a2);
						v88 = v87;
						v89 = bic_r(v81, v88);
						{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<1> = bsl_r(v89, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v81.0[r], v.0[r], o)); } }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b22: {
					v94 = any(&v82);
					if v94 {
						'b23: {
							v96 = ceq_r(v32, splat(4u32 as u32));
							v97 = v96;
							v98 = and_r(v82, v97);
							v99 = any(&v98);
							if v99 {
								v111 = lda_u64(v28, v98);
								v115 = lda_u32_o(add64(v111, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v98);
								v119 = bsl_r(v98, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v115.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32)), v96);
								v122 = v119;
								break 'b23;
							} else {
								v122 = v96;
								break 'b23;
							}
						}
						'b31: {
							v123 = v122;
							v124 = and_r(v82, v123);
							v125 = bic_r(v82, v123);
							v126 = any(&v124);
							if v126 {
								'b32: {
									v128 = fla((fp as u64).wrapping_add(10496), 4);
									v129 = i74813fbc0e392f4d(cx, fp.wrapping_add(11776), v124, a0, a2, 0u32);
									v130 = ceq_r(v129, R([vdupq_n_u32(0); 1]));
									v131 = v130;
									v132 = and_r(v124, v131);
									v133 = any(&v132);
									if v133 {
										v138 = i74813fbc0e392f4d(cx, fp.wrapping_add(11776), v132, a0, a2, 1u32);
										v140 = bsl_r(v132, ceq_r(v138, R([vdupq_n_u32(0); 1])), v130);
										v143 = v140;
										break 'b32;
									} else {
										v143 = v130;
										break 'b32;
									}
								}
								v144 = v143;
								v145 = bic_r(v124, v144);
								{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<1> = bsl_r(v145, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v124.0[r], v.0[r], o)); } }
								break 'b31;
							} else {
								break 'b31;
							}
						}
						v136 = any(&v125);
						if v136 {
							'b37: {
								v151 = orr_r(ceq_r(v32, splat(3u32 as u32)), v96);
								v152 = and_r(v125, v151);
								v153 = bic_r(v125, v151);
								v154 = any(&v152);
								if v154 {
									v157 = fla((fp as u64).wrapping_add(10496), 4);
									v158 = i9fc4efcad2a63cc5(cx, fp.wrapping_add(11776), v152, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
									v159 = cgt_r(v158, splat(0u32 as u32));
									v160 = lda_u64(v28, v152);
									v164 = lda_u32_o(add64(v160, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v152);
									v168 = and_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v171 = cne_r(and_r(v159, splat(1)), v168);
									v172 = bic_r(v152, v171);
									{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<1> = bsl_r(v172, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v177 = any(&v153);
							if v177 {
								v179 = fla((fp as u64).wrapping_add(10496), 4);
								v180 = lda_u64(v28, v153);
								v184 = lda_u32_o(add64(v180, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v153);
								v185 = and_r(v184, splat(255u32 as u32));
								v187 = id1cdb97323e49ded(cx, fp.wrapping_add(11776), v153, a0, add_r(a2, splat(32u32 as u32)));
								v189 = id1cdb97323e49ded(cx, fp.wrapping_add(11776), v153, a0, add_r(a2, splat(48u32 as u32)));
								v190 = i5e82050e2c4a9c00(cx, fp.wrapping_add(11776), v153, v185, v187, v189);
								v191 = v190;
								v192 = bic_r(v153, v191);
								{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<1> = bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v153.0[r], v.0[r], o)); } }
								break 'b22;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b28: {
					v102 = fla((fp as u64).wrapping_add(10496), 4);
					v103 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(16 * r)) }]);
					v104 = ceq_r(v103, splat(1u32 as u32));
					v107 = and_r(v104, ne64(a3, splat64(0u64 as u64)));
					v108 = and_r(v76, v107);
					v109 = any(&v108);
					if v109 {
						v198 = lda_u64(add64(a0, splat64(192u64 as u64)), v108);
						v200 = lda_u32(add64(a0, splat64(200u64 as u64)), v108);
						iaa66aa3270be5a65(cx, fp.wrapping_add(11776), v108, v198, v200, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v204 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(16 * r)) }]);
				v205 = bsl_r(v76, v204, v75);
				v67 = v205;
				break 'b11;
			} else {
				v67 = v75;
				break 'b11;
			}
		} else {
			v67 = v56;
			break 'b11;
		}
	}
	return v67;
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d14f22803fa8a75(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v8: R<1>;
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = if157af20bb01d583(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = if157af20bb01d583(cx, fp.wrapping_add(20480), v127, v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = if157af20bb01d583(cx, fp.wrapping_add(20480), v127, v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

/// `anti_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d244117858279e8(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v8: R<1>;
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = if157af20bb01d583(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = if157af20bb01d583(cx, fp.wrapping_add(20480), v127, v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = if157af20bb01d583(cx, fp.wrapping_add(20480), v127, v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

/// `ch_negates_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d61a906e8f71952(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v49: bool;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v64: R<1>;
	let mut v86: u32;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v79: bool;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v69: R<1>;
	let mut v98: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v22 = a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49) = (v39, v8, 0u32, v18);
			'l3: loop {
				'b12: {
					'b9: {
						v53 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v57 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v57.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v57 & 255u32)) == 255u32)) {
								'b13: {
									if ((v53 == v32)) {
										break 'b13;
									} else {
										v79 = id62a91a6c4ae993a(cx, fp.wrapping_add(3584), v3, a0, a1, a2, v53, v32);
										if v79 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v69 = orr_r(v47, v3);
								(v92, v93, v94) = (v69, v46, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v86 = (((a0.wrapping_add(((v46.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v90 = v46.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v86))));
					(v92, v93, v94) = (v47, v90, v49);
					break 'b12;
				}
				v95 = bic_r(v3, v92);
				v96 = any(&v95);
				if v96 {
					v98 = v48.wrapping_add(1u32);
					if v96 {
						if ((v98 < v43)) {
							(v46, v47, v48, v49) = (v93, v92, v98, v94);
							continue 'l3;
						} else {
							(v62, v63) = (v92, v94);
							break 'b4;
						}
					} else {
						(v62, v63) = (v92, v94);
						break 'b4;
					}
				} else {
					(v62, v63) = (v92, v94);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v8, v18);
			break 'b4;
		}
	}
	v64 = bic_r(v3, v62);
	return (if any(&v64) { false } else { v63 });
}

/// `merge_place_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7db23efe809ef07b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(39936), v6);
	v54 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = iaa5f307f01ec3341(cx, fp.wrapping_add(39936), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = id1ba8af78dbc54b1(cx, fp.wrapping_add(39936), v6, v57);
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
			v120 = fla((fp as u64).wrapping_add(20992), 216);
			v121 = fla((fp as u64).wrapping_add(27904), 216);
			ic6a5475b0c9c1c51(cx, fp.wrapping_add(39936), v6, v51, v65, v68, false);
			v123 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = if157af20bb01d583(cx, fp.wrapping_add(39936), v6, v51, v130);
			v132 = fla((fp as u64).wrapping_add(36864), 64);
			i1219f4e163914fc0(cx, fp.wrapping_add(39936), v6, v131, v127);
			v134 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = if157af20bb01d583(cx, fp.wrapping_add(39936), v6, v51, v137);
			i04aff9a3527778c2(cx, fp.wrapping_add(39936), v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `wv_xknown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e4c954b4d65e018(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: bool;
	let mut v17: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(264u64) as u64)) as *const u32).read_unaligned();
		v22 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v23 = add_r(a1, splat(v22 as u32));
		v25 = add64(splat64(v17 as u64), cat_w(v23, R([vdupq_n_u32(0); 1])));
		v26 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v23), 1);
		v28 = ceq_r(v26, splat(1u32 as u32));
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = id0ccf4934dee7ccf(cx, fp.wrapping_add(10752), v29, a0, a2);
			v33 = (v32 != 4294967295u32);
			(v36, v37) = (v29, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, v11);
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v1, v36);
		v39 = any(&v38);
		if v39 {
			v41 = ceq_r(v26, splat(2u32 as u32));
			v42 = v41;
			v43 = and_r(v38, v42);
			v44 = add_r(v23, splat(4u32 as u32));
			v47 = ldg_u32_o(base_on(&v43, 0u64.wrapping_add((v17 as u64))), ix_on(v43, v44), 1);
			v51 = and_r(v41, ceq_r(and_r(v47, splat(255u32 as u32)), splat(v19 as u32)));
			v52 = and_r(v38, v51);
			v53 = bsl_r(v52, splat(if false { u32::MAX } else { 0 }), splat(if v37 { u32::MAX } else { 0 }));
			v54 = orr_r(v36, v52);
			v55 = bic_r(v38, v54);
			v56 = any(&v55);
			if v56 {
				v61 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v55, v23), 1);
				v62 = ceq_r(v61, splat(2u32 as u32));
				v64 = orr_r(v62, ceq_r(v61, splat(4u32 as u32)));
				v67 = bsl_r(v55, orr_r(v64, ceq_r(v61, splat(5u32 as u32))), v53);
				v59 = v67;
				break 'b8;
			} else {
				v59 = v53;
				break 'b8;
			}
		} else {
			v59 = splat(if v37 { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v59;
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5ccd59aef532bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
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
	let mut v226: u64;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v228: u64;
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
	let mut v230: u64;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v232: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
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
	let mut v109: R<2>;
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
				v23 = fla((fp as u64).wrapping_add(18944), 4);
				v24 = (v22 as u64);
				v26 = a0.wrapping_add(v24.wrapping_mul(80u64));
				v27 = fla((fp as u64).wrapping_add(19200), 4);
				i0df8575047346e7f(cx, fp.wrapping_add(20480), v3, v26, a2);
				v29 = fla((fp as u64).wrapping_add(24064), 4);
				cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(24064), &v3, 8);
				cpyw((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(19200), &v3, 8);
				v32 = fla((fp as u64).wrapping_add(1536), 4);
				v33 = v24.wrapping_mul(4u64);
				v226 = v33.wrapping_shl(5u64 as u32);
				v34 = add64(v32, splat64(v226 as u64));
				v35 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let v = v35; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v226 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v226 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v37 = fla((fp as u64).wrapping_add(9984), 4);
				v228 = v33.wrapping_shl(5u64 as u32);
				v38 = add64(v37, splat64(v228 as u64));
				v39 = fla((fp as u64).wrapping_add(19072), 4);
				v40 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19072)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let v = v40; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v228 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v228 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
							v63 = fla((fp as u64).wrapping_add(1536), 4);
							v64 = (v61 as u64);
							v65 = v64.wrapping_mul(4u64);
							v230 = v65.wrapping_shl(5u64 as u32);
							v66 = add64(v63, splat64(v230 as u64));
							v67 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v230 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v68 = fla((fp as u64).wrapping_add(9984), 4);
							v232 = v65.wrapping_shl(5u64 as u32);
							v70 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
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
										v105 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v230 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
										v106 = cat_w(v62, R([vdupq_n_u32(0); 1]));
										v108 = add64(splat64(a0 as u64), mul64(v106, splat64(80u64 as u64)));
										v109 = mul64(v106, splat64(4u64 as u64));
										v111 = lda_u32(add64(v63, shl64(v109, (5u64 as u32) % 64)), v92);
										v112 = ice6d7ff1f6ac62ec(cx, fp.wrapping_add(20480), v92, splat64(v104 as u64), v105, v108, v111);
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
					v127 = fla((fp as u64).wrapping_add(1536), 4);
					v128 = cat_w(v76, R([vdupq_n_u32(0); 1]));
					v129 = mul64(v128, splat64(4u64 as u64));
					v130 = add64(v127, shl64(v129, (5u64 as u32) % 64));
					v131 = lda_u32(v130, v83);
					{ let v = add_r(v131, splat(1u32 as u32)); sta_u32(v130, v83, v); }
					v135 = add64(splat64(a0 as u64), mul64(v128, splat64(80u64 as u64)));
					v137 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v83, v76), 80), R([vdupq_n_u32(0); 1]));
					v138 = v137;
					v139 = and_r(v83, v138);
					v140 = any(&v139);
					if v140 {
						'b35: {
							v147 = fla((fp as u64).wrapping_add(20480), 80);
							cpy(at((fp as u64).wrapping_add(20480), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v76, 80), &v139, 80);
							v149 = fla((fp as u64).wrapping_add(20540), 80);
							v150 = ld_u32(((fp as u64).wrapping_add(20540)) as *const u8, iota(0), 80);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v139, v152);
							v154 = any(&v153);
							if v154 {
								v164 = ld_u32(((fp as u64).wrapping_add(20540)) as *const u8, iota(0), 80);
								v165 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(24064), v153, v147, v131, v164);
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
					v173 = i0b2efd591fc3c238(cx, fp.wrapping_add(20480), v161, a0, v76, a2, v131);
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
												v214 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(20480), v209, v135, v131, splat(v191 as u32));
												i9f8eb48817896c13(cx, fp.wrapping_add(20480), v209, a3, v213, v191, v214);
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
									icccbad4366cbed26(cx, fp.wrapping_add(22016), v178, a3, v194, a5);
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

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e719a2ff4134d8a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		id11e73bba8df579b(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = if157af20bb01d583(cx, fp.wrapping_add(26112), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		ied4c8e84d0501ad2(cx, fp.wrapping_add(26112), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = if157af20bb01d583(cx, fp.wrapping_add(26112), v2, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e826db6c579e7b7(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i50c97ffc5a80bd65(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e964546c9340a2a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ie6480a4d38257a2c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7edf38176cad2c80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	v1 = k;
	v8 = iab6a4a441abbd52e(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
	v10 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = if9f4068936606fb6(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f86adc128f90f51(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v3: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	'b3: {
		v3 = k;
		v20 = add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64));
		v22 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v3);
		v23 = lo::<1, 2>(v22);
		v25 = lda_u32(add64(a0, splat64(212u64 as u64)), v3);
		v26 = fla((fp as u64).wrapping_add(15104), 64);
		v27 = (l64(a1)[first(&v3) & 15] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = any(&v30);
		if v31 {
			if4fcbb9a6900d5af(cx, fp.wrapping_add(25600), v3, a1, v25);
			v34 = fla((fp as u64).wrapping_add(28672), 64);
			cpyb((fp as u64).wrapping_add(15104), (fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		} else {
			i1219f4e163914fc0(cx, fp.wrapping_add(25600), v3, v27, v25);
			v38 = fla((fp as u64).wrapping_add(28672), 64);
			cpyb((fp as u64).wrapping_add(15104), (fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		}
	}
	v42 = ld_u32(((fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	v44 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v46 = lda_u32_o(add64(v44, splat64(12u64 as u64)), v3);
	v47 = cne_r(v46, splat(0u32 as u32));
	v48 = fla((fp as u64).wrapping_add(7168), 248);
	v49 = add64(v48, splat64(32u64 as u64));
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	v51 = fla((fp as u64).wrapping_add(17408), 248);
	cpy(at((fp as u64).wrapping_add(17408).wrapping_add(32u64), iota(0), 248), at((fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), &v3, 216);
	stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(17408).wrapping_add(0u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u64(v3, v20, |j| (((fp as u64).wrapping_add(17408).wrapping_add(8u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v23, |j| (((fp as u64).wrapping_add(17408).wrapping_add(16u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v42, |j| (((fp as u64).wrapping_add(17408).wrapping_add(20u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u8(v3, and_r(v47, splat(1)), |j| (((fp as u64).wrapping_add(17408).wrapping_add(24u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	return ;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f92ef7d32c74d8d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = ic90a20b75212083c(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = id7f0179b6aeeb19b(cx, fp.wrapping_add(0), v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f9fed0719c75ea8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v18: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v18 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = i2a7a6c6232f44cb5(cx, fp.wrapping_add(8192), v0, a0, v8, 0u32, a1);
			v14 = ceq_r(v12, splat(4294967295u32 as u32));
			v15 = bic_r(v0, v14);
			v16 = any(&v15);
			if v16 {
				v20 = i640592dc22b9c892(cx, fp.wrapping_add(17920), v15, a0, v8, v12);
				v21 = fla((fp as u64).wrapping_add(14592), 80);
				i2396c7b44d56350e(cx, fp.wrapping_add(17920), v15, a0, v20);
				v23 = fla((fp as u64).wrapping_add(26624), 80);
				cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v15, 80);
				v25 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(17920), v15, v21, v12, splat(1u32 as u32));
				v27 = bsl_r(v15, (lo::<1, 2>(v25)), splat(4294967295u32 as u32));
				v18 = v27;
				break 'b3;
			} else {
				v18 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v18;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fddc18670e74f31(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u64;
	let mut v58: bool;
	let mut v94: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v67: bool;
	let mut v82: bool;
	let mut v85: bool;
	let mut v69: u32;
	let mut v70: u32;
	'b3: {
		v2 = k;
		v13 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = (fp as u64).wrapping_add(1280);
		(((v14 as u64)) as *mut u32).write_unaligned(v13);
		v16 = (fp as u64).wrapping_add(1536);
		v17 = i0f42f1be6be85d72(cx, fp.wrapping_add(3072), v2, a0, v14, v16);
		v18 = (v17 != 0u32);
		if v18 {
			v32 = (v17 != 4294967295u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v35 {
			(v20, v21, v22, v23) = (v17, 0u32, 0u64, 2611923443488327891u64);
			'l6: loop {
				'b13: {
					if ((0u32 < v20)) {
						(v39, v40, v41, v42) = (0u32, v21, v22, v23);
						'l12: loop {
							'b19: {
								v43 = (((v16 as u64)) as *const u32).read_unaligned();
								v47 = (((v43.wrapping_shr(8u32.wrapping_mul(v39) as u32) & 255u32)) as u64);
								v48 = v40.checked_rem(8u32).unwrap_or(0);
								v52 = (v41 | v47.wrapping_shl(((8u32.wrapping_mul(v48) as u64)) as u32));
								if ((v48 == 7u32)) {
									v62 = if2b98c307ce79191(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v42, v52);
									(v65, v66) = (0u64, v62);
									break 'b19;
								} else {
									(v65, v66) = (v52, v42);
									break 'b19;
								}
							}
							v67 = any(&v2);
							if v67 {
								v69 = v39.wrapping_add(1u32);
								v70 = v40.wrapping_add(1u32);
								if v67 {
									if ((v69 < v20)) {
										(v39, v40, v41, v42) = (v69, v70, v65, v66);
										continue 'l12;
									} else {
										(v55, v56, v57) = (v70, v65, v66);
										break 'b13;
									}
								} else {
									(v55, v56, v57) = (v70, v65, v66);
									break 'b13;
								}
							} else {
								(v55, v56, v57) = (v40, v65, v66);
								break 'b13;
							}
						}
					} else {
						(v55, v56, v57) = (v21, v22, v23);
						break 'b13;
					}
				}
				v58 = any(&v2);
				if v58 {
					'b24: {
						v78 = i0f42f1be6be85d72(cx, fp.wrapping_add(3072), v2, a0, v14, v16);
						v79 = (v78 != 0u32);
						if v79 {
							v82 = (v78 != 4294967295u32);
							v85 = v82;
							break 'b24;
						} else {
							v85 = v79;
							break 'b24;
						}
					}
					if v85 {
						(v20, v21, v22, v23) = (v78, v55, v56, v57);
						continue 'l6;
					} else {
						(v26, v27, v28) = (v55, v57, v56);
						break 'b7;
					}
				} else {
					(v26, v27, v28) = (v55, v57, v56);
					break 'b7;
				}
			}
		} else {
			(v26, v27, v28) = (0u32, 2611923443488327891u64, 0u64);
			break 'b7;
		}
	}
	'b14: {
		if ((v26.checked_rem(8u32).unwrap_or(0) != 0u32)) {
			v89 = if2b98c307ce79191(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v27, v28);
			v92 = v89;
			break 'b14;
		} else {
			v92 = v27;
			break 'b14;
		}
	}
	v94 = if2b98c307ce79191(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v92, ((v26 as u64)));
	return v94;
}

/// `po_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fe31b9c6f5ca60b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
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
	let mut v39: u32;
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
	let mut v88: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v46: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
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
	let mut v94: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v83: u32;
	let mut v114: R<1>;
	let mut v122: R<1>;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v126: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v153: u32;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: u32;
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
			v30 = icc28323ecb52073e(cx, fp.wrapping_add(11264), v4, a0, splat64(v22 as u64), splat64(v24 as u64), splat64(v29 as u64), splat64(v29 as u64));
			(v38, v39, v40, v41) = (v4, 0u32, splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v42 = any(&v38);
					if v42 {
						v49 = clt_r(splat(v39 as u32), v30);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							'b20: {
								v55 = i8d8fc4ebc4c5ce5c(cx, fp.wrapping_add(11264), v50, a0, splat64(v22 as u64), splat64(v24 as u64), splat64(v29 as u64), splat64(v29 as u64), splat64(((v39 as i64)) as u64));
								v56 = cne_r(v55, splat(4294967295u32 as u32));
								v57 = v56;
								v58 = and_r(v50, v57);
								v59 = any(&v58);
								if v59 {
									v62 = cat_w(v55, R([vdupq_n_u32(0); 1]));
									v63 = fla((fp as u64).wrapping_add(10240), 8);
									v64 = i0f5e8075edaead55(cx, fp.wrapping_add(11264), v58, a0, splat64(v22 as u64), v62, v63);
									v66 = bsl_r(v58, ceq_r(v64, splat(1u32 as u32)), v56);
									v69 = v66;
									break 'b20;
								} else {
									v69 = v56;
									break 'b20;
								}
							}
							v70 = v69;
							v71 = and_r(v50, v70);
							v72 = fla((fp as u64).wrapping_add(10240), 8);
							v73 = ld64n((fp as u64).wrapping_add(10240) as u64);
							v76 = and_r(v69, eq64(v73, a2));
							v77 = and_r(v50, v76);
							v78 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v40);
							v79 = orr_r(v41, v77);
							v80 = bic_r(v50, v79);
							v81 = any(&v80);
							if v81 {
								v83 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v80, v83, v78, v79);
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
	'b14: {
		v36 = any(&v33);
		if v36 {
			'b19: {
				if v36 {
					if ((0u32 < v26)) {
						(v90, v91, v92, v93) = (v33, 0u32, v34, v35);
						'l21: loop {
							'b27: {
								v94 = (v91 as u64);
								v98 = eq64(and_r(shr64(a3, (v94 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v99 = and_r(v90, v98);
								v100 = bic_r(v90, v99);
								v101 = bic_r(v100, v92);
								v102 = any(&v101);
								if v102 {
									v114 = i06a9f006513ed901(cx, fp.wrapping_add(11264), v101, a0, splat64(a1 as u64), splat(v91 as u32));
									(v122, v123, v124, v125) = (v101, 0u32, v93, v92);
									'l26: loop {
										v126 = any(&v122);
										if v126 {
											v129 = clt_r(splat(v123 as u32), v114);
											v130 = and_r(v122, v129);
											v131 = any(&v130);
											if v131 {
												v134 = fla((fp as u64).wrapping_add(10240), 8);
												v135 = i8aa2a3e2a2e04bec(cx, fp.wrapping_add(11264), v130, a0, splat64(a1 as u64), splat(v91 as u32), v123, v134);
												v136 = ceq_r(v135, splat(1u32 as u32));
												v137 = v136;
												v138 = and_r(v130, v137);
												v139 = ld64n((fp as u64).wrapping_add(10240) as u64);
												v142 = and_r(v136, eq64(v139, a2));
												v143 = and_r(v130, v142);
												v144 = bsl_r(v143, splat(if true { u32::MAX } else { 0 }), v124);
												v145 = orr_r(v125, v143);
												v146 = bic_r(v130, v145);
												v147 = any(&v146);
												if v147 {
													v150 = v123.wrapping_add(1u32);
													(v122, v123, v124, v125) = (v146, v150, v144, v145);
													continue 'l26;
												} else {
													(v117, v118) = (v145, v144);
													break 'b27;
												}
											} else {
												(v117, v118) = (v125, v124);
												break 'b27;
											}
										} else {
											(v117, v118) = (v125, v124);
											break 'b27;
										}
									}
								} else {
									(v117, v118) = (v92, v93);
									break 'b27;
								}
							}
							v119 = bic_r(v90, v117);
							v120 = any(&v119);
							if v120 {
								v153 = v91.wrapping_add(1u32);
								if v120 {
									if ((v153 < v26)) {
										(v90, v91, v92, v93) = (v119, v153, v117, v118);
										continue 'l21;
									} else {
										(v104, v105) = (v117, v118);
										break 'b19;
									}
								} else {
									(v104, v105) = (v117, v118);
									break 'b19;
								}
							} else {
								(v104, v105) = (v117, v118);
								break 'b19;
							}
						}
					} else {
						(v104, v105) = (v34, v35);
						break 'b19;
					}
				} else {
					(v104, v105) = (v34, v35);
					break 'b19;
				}
			}
			v106 = bic_r(v33, v104);
			v107 = bsl_r(v106, splat(if false { u32::MAX } else { 0 }), v105);
			v88 = v107;
			break 'b14;
		} else {
			v88 = v35;
			break 'b14;
		}
	}
	return v88;
}

/// `intern_hash`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8008caa05205e3ab(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ied8d10e27c0dea54(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i804296ec793ea88e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v19: R<1>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R([{ let r = 0usize; vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80a362078ce52d91(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v66: bool;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<1>;
	let mut v168: u32;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v326: u64;
	let mut v329: R<1>;
	let mut v331: R<2>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v337: bool;
	let mut v247: R<1>;
	let mut v248: u32;
	let mut v250: u32;
	let mut v252: u32;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: u32;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v356: R<1>;
	let mut v266: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v362: u64;
	let mut v365: R<1>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v504: u32;
	let mut v508: R<1>;
	let mut v281: u32;
	let mut v282: R<1>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v291: u32;
	let mut v312: u32;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v402: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v416: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v419: u64;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v417: bool;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v483: u64;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v501: R<1>;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v502: R<1>;
	let mut v443: u64;
	let mut v445: u64;
	let mut v447: u64;
	let mut v448: u64;
	let mut v449: u32;
	let mut v450: R<1>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v457: R<1>;
	let mut v459: R<2>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v66 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(33792), v17);
	v79 = (fp as u64).wrapping_add(50688);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = iaa5f307f01ec3341(cx, fp.wrapping_add(33792), v17, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = id1ba8af78dbc54b1(cx, fp.wrapping_add(33792), v17, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v103 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v104 = (v103 != 0u32);
			if v104 {
				v111 = v104;
				break 'b5;
			} else {
				v108 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v109 = (v108 != 0u32);
				v111 = v109;
				break 'b5;
			}
		}
		if v111 {
			return ;
		} else {
			v116 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(16u32) as u32), a28);
			v121 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v116, splat(v121 as u32));
			v124 = and_r(v17, v123);
			v125 = bic_r(v17, v124);
			v126 = any(&v125);
			if v126 {
				v129 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = if157af20bb01d583(cx, fp.wrapping_add(33792), v125, v76, v129);
				v132 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = if157af20bb01d583(cx, fp.wrapping_add(33792), v125, v76, v132);
				v135 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = if157af20bb01d583(cx, fp.wrapping_add(33792), v125, v76, v135);
				v138 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v139 = if157af20bb01d583(cx, fp.wrapping_add(33792), v125, v76, v138);
				v141 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = if157af20bb01d583(cx, fp.wrapping_add(33792), v125, v76, v141);
				v144 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v145 = if157af20bb01d583(cx, fp.wrapping_add(33792), v125, v76, v144);
				v146 = v142.wrapping_add(324u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v147 as u32), v116), splat(3u32 as u32))));
				v154 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v125, v151), 1);
				v157 = cne_r(R([{ let r = 0usize; vshlq_u32(v154.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v158 = and_r(v125, v157);
				v159 = orr_r(v124, v158);
				v160 = bic_r(v125, v159);
				v161 = any(&v160);
				if v161 {
					'b16: {
						v164 = (((v93 as u64)) as *const u32).read_unaligned();
						v166 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = i125c112105e79c55(cx, fp.wrapping_add(33792), v160, v130, v139, v142, v116, v164);
						v168 = (((v146 as u64)) as *const u32).read_unaligned();
						v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v168 as u32), v116), splat(0u32 as u32))));
						v175 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v172), 1);
						v176 = icb3a7474af1c4043(cx, fp.wrapping_add(33792), v160, v130, v175, v164);
						v177 = v145.wrapping_add(320u64);
						v178 = (((v177 as u64)) as *const u32).read_unaligned();
						v179 = v178.wrapping_sub(1u32);
						v180 = (fp as u64).wrapping_add(22784);
						v182 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v183 = if157af20bb01d583(cx, fp.wrapping_add(33792), v160, v76, v182);
						v185 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v186 = if157af20bb01d583(cx, fp.wrapping_add(33792), v160, v76, v185);
						v188 = (((v90.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v189 = if157af20bb01d583(cx, fp.wrapping_add(33792), v160, v76, v188);
						v190 = (fp as u64).wrapping_add(24576);
						i6424614b7686e908(cx, fp.wrapping_add(33792), v160, v90, v183, v186, 5u32, v166, 2u32, v189);
						v192 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v192 as u64) as *const u8, (v190 as u64) as *mut u8, 56);
						core::ptr::copy((v190 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						v196 = (((v190.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v197 = (((v146 as u64)) as *const u32).read_unaligned();
						v201 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v197 as u32), v116), splat(2u32 as u32))));
						v204 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v201), 1);
						v205 = v204;
						v206 = i178169222efc7fcd(cx, fp.wrapping_add(33792), v160, v130, v139, v142, v116, v164);
						v207 = cne_r(v206, splat(4294967295u32 as u32));
						v208 = ic7ff6b4a36b5dcb7(cx, fp.wrapping_add(33792), v160, v130, v139, v142, v116, v164, v166);
						v209 = i8312a44e33bd80dc(cx, fp.wrapping_add(33792), v160, v76, v130, v133, v136, v139, v180, v142, v116, v176, v208);
						v210 = and_r(v209, splat(v179 as u32));
						if v161 {
							if ((0u32 <= v179)) {
								(v213, v214, v215, v216, v217) = (v160, v210, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
								'l17: loop {
									'b24: {
										v218 = v145.wrapping_add(384u64);
										v219 = mul_r(splat(16u32 as u32), v214);
										v221 = add64(splat64(v218 as u64), cat_w(v219, R([vdupq_n_u32(0); 1])));
										v222 = { let mut b = bits(&v213); let mut o = [0; 16]; if b != 0 { let _ix = words1(v219); let _ab: u64 = 0u64.wrapping_add((v218 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v224 = ceq_r(v222, splat(0u32 as u32));
										v225 = and_r(v213, v224);
										v226 = any(&v225);
										if v226 {
											v237 = { let mut b = bits(&v225); let mut o = [0; 16]; if b != 0 { let _ix = words1(v219); let _ab: u64 = 0u64.wrapping_add((v218 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v116, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v238 = bsl_r(v225, v237, v222);
											v241 = v238;
											break 'b24;
										} else {
											v241 = v222;
											break 'b24;
										}
									}
									'b31: {
										v243 = ceq_r(v241, splat(0u32 as u32));
										v244 = and_r(v213, v243);
										v245 = any(&v244);
										if v245 {
											v247 = bsl_r(v244, splat(if true { u32::MAX } else { 0 }), v215);
											v248 = (((v177 as u64)) as *const u32).read_unaligned();
											v250 = 384u32.wrapping_add(16u32.wrapping_mul(v248));
											v252 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v253 = 8u32.wrapping_mul(v252);
											v255 = add_r(splat(v250 as u32), mul_r(splat(v253 as u32), v214));
											(v264, v265) = (v244, 0u32);
											'l30: loop {
												'b44: {
													v266 = any(&v264);
													if v266 {
														v271 = add_r(v176, splat(8u32 as u32));
														v274 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v264, v271), 1);
														v276 = clt_r(splat(v265 as u32), v274);
														v277 = and_r(v264, v276);
														v278 = any(&v277);
														if v278 {
															v281 = 8u32.wrapping_mul(v265);
															v282 = add_r(v255, splat(v281 as u32));
															v284 = add64(splat64(v145 as u64), cat_w(v282, R([vdupq_n_u32(0); 1])));
															v285 = i5db69cb26416265b(cx, fp.wrapping_add(33792), v277, v76, v130, v133, v136, v139, v180, v142, v116, v176, v265);
															{ let i = words1(v282); stj_u64(v277, v285, |j| ((0u64.wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v287 = bic_r(v277, v159);
															v288 = any(&v287);
															if v288 {
																v291 = v265.wrapping_add(1u32);
																(v264, v265) = (v287, v291);
																continue 'l30;
															} else {
																break 'b44;
															}
														} else {
															break 'b44;
														}
													} else {
														break 'b44;
													}
												}
												v268 = bic_r(v244, v159);
												v269 = orr_r(v216, v268);
												(v258, v259) = (v269, v247);
												break 'b31;
											}
										} else {
											(v258, v259) = (v216, v215);
											break 'b31;
										}
									}
									'b45: {
										v260 = bic_r(v213, v258);
										v261 = bic_r(v260, v159);
										v262 = any(&v261);
										if v262 {
											v295 = iad048f410ec8fa49(cx, fp.wrapping_add(33792), v261, v76, v130, v133, v136, v139, v180, v142, v116, v176, v208, sub_r(v241, splat(1u32 as u32)), v164, v166);
											v296 = v295;
											v297 = and_r(v261, v296);
											v298 = orr_r(v258, v297);
											v299 = bic_r(v261, v298);
											v300 = bic_r(v299, v159);
											v303 = bsl_r(v300, and_r(add_r(v214, splat(1u32 as u32)), splat(v179 as u32)), v214);
											(v306, v307) = (v298, v303);
											break 'b45;
										} else {
											(v306, v307) = (v258, v214);
											break 'b45;
										}
									}
									v308 = bic_r(v213, v306);
									v309 = bic_r(v308, v159);
									v310 = any(&v309);
									if v310 {
										v312 = v217.wrapping_add(1u32);
										if v310 {
											if ((v312 <= v179)) {
												(v213, v214, v215, v216, v217) = (v309, v307, v259, v306, v312);
												continue 'l17;
											} else {
												(v228, v229) = (v307, v259);
												break 'b16;
											}
										} else {
											(v228, v229) = (v307, v259);
											break 'b16;
										}
									} else {
										(v228, v229) = (v307, v259);
										break 'b16;
									}
								}
							} else {
								(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v161 {
						'b25: {
							v320 = v207;
							v321 = and_r(v160, v320);
							v322 = bic_r(v160, v320);
							v323 = any(&v321);
							if v323 {
								v326 = v145.wrapping_add(384u64);
								v329 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(1u32 as u32)));
								v331 = add64(splat64(v326 as u64), cat_w(v329, R([vdupq_n_u32(0); 1])));
								{ let mut b = bits(&v321); if b != 0 { let _ix = words1(v329); let _ab: u64 = 0u64.wrapping_add((v326 as u64)); let xs = words1(v205);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
								v336 = v229;
								break 'b25;
							} else {
								v336 = splat(if v66 { u32::MAX } else { 0 });
								break 'b25;
							}
						}
						'b34: {
							v337 = any(&v322);
							if v337 {
								'b39: {
									v339 = and_r(v208, splat(2147483647u32 as u32));
									v341 = add_r(splat(v166.wrapping_mul(8u32) as u32), v339);
									v343 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v346 = add_r(add_r(splat(v343 as u32), mul_r(splat(128u32 as u32), v341)), splat(8u32 as u32));
									v349 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v322, v346), 1);
									v350 = cne_r(v349, splat(0u32 as u32));
									v351 = v350;
									v352 = and_r(v322, v351);
									v353 = any(&v352);
									if v353 {
										v362 = v145.wrapping_add(384u64);
										v365 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(2u32 as u32)));
										v367 = add64(splat64(v362 as u64), cat_w(v365, R([vdupq_n_u32(0); 1])));
										v368 = ia01e08e1d8b2c6b5(cx, fp.wrapping_add(33792), v352, v76, v130, v139, v180, v142, v116);
										{ let mut b = bits(&v352); if b != 0 { let _ix = words1(v365); let _ab: u64 = 0u64.wrapping_add((v362 as u64)); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v368))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
										break 'b39;
									} else {
										break 'b39;
									}
								}
								v375 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
								v376 = and_r(v322, v375);
								v377 = bic_r(v322, v375);
								v378 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v336);
								v379 = any(&v377);
								if v379 {
									'b58: {
										v383 = and_r(v350, splat(if ((v196 != 0u32)) { u32::MAX } else { 0 }));
										v384 = and_r(v377, v383);
										v385 = bic_r(v377, v383);
										v386 = any(&v384);
										if v386 {
											v389 = fla((fp as u64).wrapping_add(28416), 128);
											v390 = i622fdb4a3f27bc0c(cx, fp.wrapping_add(33792), v384, splat64(v76 as u64), splat64(v130 as u64), splat64(v133 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v180 as u64), splat64(v142 as u64), v116, v176, v389);
											v391 = i13e946e0ad24c92e(cx, fp.wrapping_add(33792), v384, splat64(v76 as u64), splat64(v139 as u64), splat64(v180 as u64), v339, v389, v390);
											v393 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v394 = and_r(v384, v393);
											v395 = bic_r(v384, v393);
											v396 = ceq_r(v391, splat(0u32 as u32));
											v397 = bsl_r(v394, v396, v378);
											v398 = any(&v395);
											if v398 {
												'b67: {
													v404 = v396;
													v405 = and_r(v395, v404);
													v406 = bic_r(v395, v404);
													v407 = any(&v405);
													if v407 {
														'b70: {
															v410 = ceq_r(v167, splat(4294967295u32 as u32));
															v411 = v410;
															v412 = bic_r(v405, v411);
															v413 = any(&v412);
															if v413 {
																v419 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v76 as u64) as *const u8, (v419 as u64) as *mut u8, 176);
																v424 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v167), splat(2u32 as u32))));
																v427 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v412, v424), 1);
																v428 = i7b9e89f6d9c877be(cx, fp.wrapping_add(41472), v412, v419, v145, v228, v390, v427);
																v430 = bsl_r(v412, ceq_r(v428, splat(4294967295u32 as u32)), v410);
																v433 = v430;
																break 'b70;
															} else {
																v433 = v410;
																break 'b70;
															}
														}
														v434 = bsl_r(v405, v433, v397);
														v416 = v434;
														break 'b67;
													} else {
														v416 = v397;
														break 'b67;
													}
												}
												v417 = any(&v406);
												if v417 {
													'b76: {
														v437 = ceq_r(and_r(v391, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v438 = v437;
														v439 = and_r(v406, v438);
														v440 = any(&v439);
														if v440 {
															v443 = (fp as u64).wrapping_add(33792);
															core::ptr::copy((v76 as u64) as *const u8, (v443 as u64) as *mut u8, 176);
															v445 = (fp as u64).wrapping_add(39424);
															core::ptr::copy((v180 as u64) as *const u8, (v445 as u64) as *mut u8, 56);
															v447 = (((v445 as u64)) as *const u64).read_unaligned();
															v448 = (fp as u64).wrapping_add(39456);
															v449 = (((v448 as u64)) as *const u32).read_unaligned();
															v450 = add_r(splat(v449 as u32), v339);
															v454 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v447 as u64))) as *const u32, v450.0[r], v439.0[r]) }]);
															v455 = i0b84bdd3a2245e88(cx, fp.wrapping_add(41984), v439, v443, v454);
															v457 = sub_r(and_r(v391, splat(268435455u32 as u32)), splat(1u32 as u32));
															v459 = lda_u64_o(add64(v455, splat64(600u64 as u64)), v439);
															v465 = lda_u32_o(add64(v455, add64(v459, cat_w(mul_r(splat(4u32 as u32), v457), R([vdupq_n_u32(0); 1])))), v439);
															v467 = bsl_r(v439, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v465.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v437);
															v470 = v467;
															break 'b76;
														} else {
															v470 = v437;
															break 'b76;
														}
													}
													v471 = bsl_r(v406, v470, v416);
													v401 = v471;
													break 'b58;
												} else {
													v401 = v416;
													break 'b58;
												}
											} else {
												v401 = v397;
												break 'b58;
											}
										} else {
											v401 = v378;
											break 'b58;
										}
									}
									v402 = any(&v385);
									if v402 {
										'b73: {
											v473 = ceq_r(v167, splat(4294967295u32 as u32));
											v474 = v473;
											v475 = bic_r(v385, v474);
											v476 = any(&v475);
											if v476 {
												v479 = add_r(v176, splat(8u32 as u32));
												v482 = ldg_u32_o((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v475, v479), 1);
												v483 = (fp as u64).wrapping_add(33792);
												core::ptr::copy((v76 as u64) as *const u8, (v483 as u64) as *mut u8, 176);
												v488 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v167), splat(2u32 as u32))));
												v491 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v475, v488), 1);
												v492 = i7b9e89f6d9c877be(cx, fp.wrapping_add(41472), v475, v483, v145, v228, v482, v491);
												v493 = cne_r(v492, splat(4294967295u32 as u32));
												v494 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v495 = and_r(v493, splat(1));
												v498 = bsl_r(v475, ceq_r(v495, and_r(v494, splat(1))), v473);
												v501 = v498;
												break 'b73;
											} else {
												v501 = v473;
												break 'b73;
											}
										}
										v502 = bsl_r(v385, v501, v401);
										v356 = v502;
										break 'b34;
									} else {
										v356 = v401;
										break 'b34;
									}
								} else {
									v356 = v378;
									break 'b34;
								}
							} else {
								v356 = v336;
								break 'b34;
							}
						}
						v358 = ceq_r(v356, R([vdupq_n_u32(0); 1]));
						v359 = and_r(v160, v358);
						v360 = any(&v359);
						if v360 {
							v504 = (((v146 as u64)) as *const u32).read_unaligned();
							v508 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v504 as u32), v116), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v142 as u64))) as *mut u8, v508, 1, v359, splat(1879048191u32 as u32));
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
		}
	}
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80f13000e2847632(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v16 = add64(a0, splat64(8u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32_o(add64(v17, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v25 = add64(a0, splat64(52u64 as u64));
		v26 = lda_u32(v25, v0);
		v27 = ceq_r(v26, splat(4u32 as u32));
		v28 = v27;
		v29 = and_r(v0, v28);
		v31 = lda_u32(add64(a0, splat64(44u64 as u64)), v29);
		v34 = and_r(v27, ceq_r(v31, splat(1u32 as u32)));
		v35 = and_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = ceq_r(v24, splat(1u32 as u32));
			v39 = v38;
			v40 = and_r(v35, v39);
			v41 = lda_u64(v16, v40);
			v47 = lda_u32_o(add64(v41, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v40);
			v49 = lda_u32(add64(a0, splat64(48u64 as u64)), v40);
			v51 = and_r(v38, ceq_r(v47, v49));
			(v54, v55) = (v35, v51);
			break 'b3;
		} else {
			(v54, v55) = (v9, splat(if v13 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	'b6: {
		v56 = bic_r(v0, v54);
		v57 = any(&v56);
		if v57 {
			v59 = lda_u32(v25, v56);
			v61 = ceq_r(v59, splat(4u32 as u32));
			v62 = and_r(v56, v61);
			v64 = bsl_r(v62, ceq_r(v24, splat(3u32 as u32)), v55);
			v65 = orr_r(v54, v62);
			v66 = bic_r(v56, v65);
			v68 = bsl_r(v66, ceq_r(v24, splat(0u32 as u32)), v64);
			v71 = v68;
			break 'b6;
		} else {
			v71 = v55;
			break 'b6;
		}
	}
	return v71;
}


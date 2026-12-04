//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a30aea56613ba7e(cx: Cx) {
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
	i611fb1b691eb478c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a3698e93a8de238(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v130 = lda_u32(add64(v84, splat64(36u64 as u64)), v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
				v156 = and_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					v159 = add64(v78, splat64(8u64 as u64));
					v160 = lda_u32(v159, v156);
					v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
					v162 = lda_u32(v159, v156);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
					v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
					sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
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
		i53633ed43315ffdd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3abbf7a014f09c6c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = if44dc716e2041591(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `chains_names`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aed3a5f5c5c4067(cx: Cx) {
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
	icc622e3b1674a4a4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3af155f1ca04b394(cx: Cx) {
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
	ice161175e27be761(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b29b7fc226c3a2d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
	let mut v12: R<1>;
	let mut v18: R<1>;
	let mut v23: u8;
	let mut v25: bool;
	let mut v30: i64;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v65: R<1>;
	let mut v66: u8;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v102: R<1>;
	let mut v103: u8;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v125: u64;
	let mut v127: u64;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v171: u64;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v199: u32;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v222: R<1>;
	let mut v161: u32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v223: bool;
	let mut v230: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v288: u64;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v239: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: u64;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v308: R<1>;
	let mut v304: bool;
	let mut v267: R<1>;
	let mut v316: bool;
	let mut v309: u64;
	let mut v310: u64;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v344: bool;
	let mut v407: R<2>;
	let mut v415: R<1>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v326: u64;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v318: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v420: bool;
	let mut v413: bool;
	let mut v336: R<1>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v373: R<2>;
	let mut v374: u64;
	let mut v377: R<2>;
	let mut v380: u64;
	let mut v383: R<2>;
	let mut v384: u64;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v453: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v391: R<2>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v514: u32;
	let mut v536: bool;
	let mut v475: bool;
	let mut v515: u64;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v523: u32;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: i64;
	let mut v487: u64;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v565: u64;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v494: R<2>;
	let mut v576: R<2>;
	'b3: {
		v12 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v23 = 0u8;
		v25 = false;
		v30 = 0i64;
		v43 = fla(cx.fp as u64 + 1280, 24);
		zro(at((cx.fp as u64 + 1280), iota(0), 24), &v12, 24);
		{ let i = words1(iota(0)); stj_u64(v12, splat64(a1 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v46 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words1(iota(0)); stj_u32(v12, splat(a2 as u32), |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v48 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words1(iota(0)); stj_u32(v12, splat(a3 as u32), |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v50 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words1(iota(0)); stj_u8(v12, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v52 = add64(v43, splat64(8u64 as u64));
		v53 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
		v54 = add64(v43, splat64(12u64 as u64));
		v55 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(12u64)) as *const u8, iota(0), 24);
		v57 = cge_r(v53, v55);
		v58 = and_r(v12, v57);
		v59 = any(&v58);
		if v59 {
			{ let i = words1(iota(0)); stj_u8(v58, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1280).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			(v65, v66) = (v58, 0u8);
			break 'b3;
		} else {
			(v65, v66) = (v18, v23);
			break 'b3;
		}
	}
	'b6: {
		v67 = bic_r(v12, v65);
		v68 = any(&v67);
		if v68 {
			v70 = ld_u64(((cx.fp as u64 + 1280)) as *const u8, iota(0), 24);
			v71 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v67, add_r(v71, splat(1u32 as u32)), |j| (((cx.fp as u64 + 1280).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v76 = lda_u8(add64(v70, cat_w(v71, R([vdupq_n_u32(0); 1]))), v67);
			v77 = bsl_r(v67, v76, splat(v66 as u32));
			v80 = v77;
			break 'b6;
		} else {
			v80 = splat(v66 as u32);
			break 'b6;
		}
	}
	'b11: {
		v83 = cne_r(v80, splat(1u32 as u32));
		v84 = and_r(v12, v83);
		v85 = bic_r(v12, v84);
		v86 = any(&v85);
		if v86 {
			'b12: {
				v88 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
				v89 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(12u64)) as *const u8, iota(0), 24);
				v91 = cge_r(v88, v89);
				v92 = and_r(v85, v91);
				v93 = any(&v92);
				if v93 {
					{ let i = words1(iota(0)); stj_u8(v92, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1280).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					(v102, v103) = (v92, 0u8);
					break 'b12;
				} else {
					(v102, v103) = (v18, v23);
					break 'b12;
				}
			}
			'b15: {
				v104 = bic_r(v85, v102);
				v105 = any(&v104);
				if v105 {
					v107 = ld_u64(((cx.fp as u64 + 1280)) as *const u8, iota(0), 24);
					v108 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
					{ let i = words1(iota(0)); stj_u32(v104, add_r(v108, splat(1u32 as u32)), |j| (((cx.fp as u64 + 1280).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v113 = lda_u8(add64(v107, cat_w(v108, R([vdupq_n_u32(0); 1]))), v104);
					v114 = bsl_r(v104, v113, splat(v103 as u32));
					v117 = v114;
					break 'b15;
				} else {
					v117 = splat(v103 as u32);
					break 'b15;
				}
			}
			'b19: {
				v118 = v117;
				ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, a0);
				v120 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, v43);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v120)[last(&v85)] as u64));
				if v86 {
					(v123, v124) = (0u32, splat(v23 as u32));
					'l18: loop {
						'b24: {
							v125 = a0.wrapping_add(80u64);
							v127 = v125.wrapping_add(((v123 as u64)));
							v128 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
							v129 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(12u64)) as *const u8, iota(0), 24);
							v131 = cge_r(v128, v129);
							v132 = and_r(v85, v131);
							v133 = any(&v132);
							if v133 {
								{ let i = words1(iota(0)); stj_u8(v132, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1280).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
								v140 = bsl_r(v132, splat(0u8 as u32), v124);
								(v143, v144) = (v132, v140);
								break 'b24;
							} else {
								(v143, v144) = (v18, v124);
								break 'b24;
							}
						}
						'b33: {
							v145 = bic_r(v85, v143);
							v146 = any(&v145);
							if v146 {
								v148 = ld_u64(((cx.fp as u64 + 1280)) as *const u8, iota(0), 24);
								v149 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
								{ let i = words1(iota(0)); stj_u32(v145, add_r(v149, splat(1u32 as u32)), |j| (((cx.fp as u64 + 1280).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
								v154 = lda_u8(add64(v148, cat_w(v149, R([vdupq_n_u32(0); 1]))), v145);
								v155 = bsl_r(v145, v154, v144);
								v158 = v155;
								break 'b33;
							} else {
								v158 = v144;
								break 'b33;
							}
						}
						(((v127 as u64)) as *mut u8).write_unaligned((words1(v158)[last(&v85)] as u8));
						if v86 {
							v161 = v123.wrapping_add(1u32);
							if v86 {
								if ((v161 < 256u32)) {
									(v123, v124) = (v161, v158);
									continue 'l18;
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
				} else {
					break 'b19;
				}
			}
			'b26: {
				if v86 {
					(v169, v170) = (0u32, splat64(v30 as u64));
					'l25: loop {
						v171 = a0.wrapping_add(336u64);
						v174 = v171.wrapping_add((((v169 as u64)).wrapping_mul(4u64)));
						v175 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, v43);
						v177 = v175;
						v179 = shr64(v177, (1u64 as u32) % 64);
						v184 = bsl_w(v85, eor_r(v179, sub64(R([vdupq_n_u32(0); 2]), and_r(v177, splat64(1u64 as u64)))), v170);
						(((v174 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(v184)))[last(&v85)] as i32));
						if v86 {
							v199 = v169.wrapping_add(1u32);
							if v86 {
								if ((v199 < 256u32)) {
									(v169, v170) = (v199, v184);
									continue 'l25;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
				} else {
					break 'b26;
				}
			}
			v188 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, v43);
			v189 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v191 = ceq_r(v189, R([vdupq_n_u32(0); 1]));
			v192 = and_r(v85, v191);
			v193 = orr_r(v84, v192);
			v194 = bic_r(v85, v193);
			v195 = any(&v194);
			if v195 {
				'b44: {
					v208 = ceq_r(v118, splat(0u32 as u32));
					v209 = and_r(v194, v208);
					v210 = bic_r(v194, v208);
					v211 = any(&v209);
					if v211 {
						v215 = lt64(splat64(64u64 as u64), v188);
						v216 = and_r(v209, v215);
						v217 = orr_r(v193, v216);
						v218 = bic_r(v209, v217);
						v219 = any(&v218);
						if v219 {
							(v227, v228, v229) = (v218, splat(0u32 as u32), splat64(v30 as u64));
							'l47: loop {
								v230 = any(&v227);
								if v230 {
									v234 = lt64(cat_w(v228, R([vdupq_n_u32(0); 1])), v188);
									v235 = and_r(v227, v234);
									v236 = any(&v235);
									if v236 {
										v239 = a0.wrapping_add(1360u64);
										v242 = add64(splat64(v239 as u64), mul64(cat_w(v228, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
										v243 = add64(v242, splat64(0u64 as u64));
										v244 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v235, v43);
										v246 = v244;
										v248 = shr64(v246, (1u64 as u32) % 64);
										v253 = bsl_w(v235, eor_r(v248, sub64(R([vdupq_n_u32(0); 2]), and_r(v246, splat64(1u64 as u64)))), v229);
										{ let i = words1(v228); stj_u64(v235, v253, |j| ((0u64.wrapping_add((v239 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v255 = add64(v242, splat64(8u64 as u64));
										v256 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v235, v43);
										{ let i = words1(v228); stj_u64(v235, v256, |j| ((0u64.wrapping_add((v239 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v259 = a0.wrapping_add(16u64);
										v260 = add_r(v228, splat(1u32 as u32));
										(((v259 as u64)) as *mut u64).write_unaligned((l64(cat_w(v260, R([vdupq_n_u32(0); 1])))[last(&v235)] as u64));
										v263 = bic_r(v235, v217);
										v264 = any(&v263);
										if v264 {
											v267 = bsl_r(v263, v260, v228);
											(v227, v228, v229) = (v263, v267, v253);
											continue 'l47;
										} else {
											v222 = v217;
											break 'b44;
										}
									} else {
										v222 = v217;
										break 'b44;
									}
								} else {
									v222 = v217;
									break 'b44;
								}
							}
						} else {
							v222 = v217;
							break 'b44;
						}
					} else {
						v222 = v193;
						break 'b44;
					}
				}
				'b56: {
					v223 = any(&v210);
					if v223 {
						'b61: {
							v271 = ceq_r(v118, splat(1u32 as u32));
							v272 = and_r(v210, v271);
							v273 = bic_r(v210, v271);
							v274 = any(&v272);
							if v274 {
								'b65: {
									v288 = a0.wrapping_add(24u64);
									v289 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v272, v43);
									v291 = v289;
									v293 = shr64(v291, (1u64 as u32) % 64);
									(((v288 as u64)) as *mut i64).write_unaligned((l64(eor_r(v293, sub64(R([vdupq_n_u32(0); 2]), and_r(v291, splat64(1u64 as u64)))))[last(&v272)] as i64));
									if ((!a4)) {
										(v314, v315) = (v272, splat(0u32 as u32));
										'l64: loop {
											'b75: {
												v316 = any(&v314);
												if v316 {
													v321 = clt_r(v315, splat(4096u32 as u32));
													v322 = and_r(v314, v321);
													v323 = any(&v322);
													if v323 {
														v326 = a0.wrapping_add(2384u64);
														{ let i = words1(v315); stj_u32(v322, splat(0u32 as u32), |j| ((0u64.wrapping_add((v326 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v331 = bic_r(v322, v222);
														v332 = any(&v331);
														if v332 {
															v336 = bsl_r(v331, add_r(v315, splat(1u32 as u32)), v315);
															(v314, v315) = (v331, v336);
															continue 'l64;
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
											v318 = bic_r(v272, v222);
											v308 = v318;
											break 'b65;
										}
									} else {
										v308 = v272;
										break 'b65;
									}
								}
								v309 = a0.wrapping_add(32u64);
								v310 = a0.wrapping_add(40u64);
								if any(&v308) { (((v310 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v308) { (((v309 as u64)) as *mut u64).write_unaligned(0u64); }
								(v339, v340, v341, v342, v343) = (v308, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v222);
								'l70: loop {
									'b84: {
										v344 = any(&v339);
										if v344 {
											v352 = lt64(v340, v188);
											v353 = and_r(v339, v352);
											v354 = any(&v353);
											if v354 {
												'b98: {
													v357 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v353, v43);
													v359 = bsl_w(v353, add64(v341, v357), v341);
													v360 = lt64(splat64(0u64 as u64), v340);
													v362 = and_r(v360, eq64(v357, splat64(0u64 as u64)));
													v365 = orr_r(v362, ge64(v359, splat64(4096u64 as u64)));
													v366 = and_r(v353, v365);
													v367 = bsl_r(v366, splat(if false { u32::MAX } else { 0 }), v342);
													v368 = orr_r(v343, v366);
													v369 = bic_r(v353, v368);
													v370 = any(&v369);
													if v370 {
														v373 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v369, v43);
														v374 = a0.wrapping_add(2384u64);
														v377 = add64(splat64(v374 as u64), mul64(v359, splat64(4u64 as u64)));
														sta_u32(v377, v369, (lo::<1, 2>(v373)));
														v380 = (((v309 as u64)) as *const u64).read_unaligned();
														(((v309 as u64)) as *mut u64).write_unaligned(v380.wrapping_add(1u64));
														v383 = mul64(v373, v373);
														v384 = (((v310 as u64)) as *const u64).read_unaligned();
														(((v310 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v384 as u64), v383))[last(&v369)] as u64));
														break 'b98;
													} else {
														break 'b98;
													}
												}
												if v370 {
													v391 = bsl_w(v369, add64(v340, splat64(1u64 as u64)), v340);
													(v339, v340, v341, v342, v343) = (v369, v391, v359, v367, v368);
													continue 'l70;
												} else {
													(v346, v347) = (v368, v367);
													break 'b84;
												}
											} else {
												(v346, v347) = (v343, v342);
												break 'b84;
											}
										} else {
											(v346, v347) = (v343, v342);
											break 'b84;
										}
									}
									v348 = bic_r(v308, v346);
									v349 = any(&v348);
									if v349 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v302, v303) = (v347, v346);
										break 'b61;
									} else {
										(v302, v303) = (v347, v346);
										break 'b61;
									}
								}
							} else {
								(v302, v303) = (splat(if false { u32::MAX } else { 0 }), v222);
								break 'b61;
							}
						}
						v304 = any(&v273);
						if v304 {
							'b79: {
								v401 = ceq_r(v118, splat(2u32 as u32));
								v402 = and_r(v273, v401);
								v403 = bic_r(v273, v401);
								v404 = any(&v402);
								if v404 {
									v407 = fla(cx.fp as u64 + 2560, 24);
									cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 1280), iota(0), 24), &v402, 24);
									(v415, v416, v417, v418, v419) = (v402, splat64(0u64 as u64), splat(if v25 { u32::MAX } else { 0 }), v302, v303);
									'l78: loop {
										'b95: {
											v420 = any(&v415);
											if v420 {
												v428 = lt64(v416, v188);
												v429 = and_r(v415, v428);
												v430 = any(&v429);
												if v430 {
													v433 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v429, v43);
													v434 = v433;
													v435 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v429, v43);
													v437 = v434;
													v438 = ge64s(v437, splat64((0i64 as i64) as u64));
													v442 = bsl_r(v429, and_r(v438, lt64(v437, splat64(4294967296u64 as u64))), v417);
													v444 = ceq_r(v442, R([vdupq_n_u32(0); 1]));
													v445 = and_r(v429, v444);
													v446 = bsl_r(v445, splat(if false { u32::MAX } else { 0 }), v418);
													v447 = orr_r(v419, v445);
													v448 = bic_r(v429, v447);
													v449 = any(&v448);
													if v449 {
														v453 = bsl_w(v448, add64(v416, splat64(1u64 as u64)), v416);
														(v415, v416, v417, v418, v419) = (v448, v453, v442, v446, v447);
														continue 'l78;
													} else {
														(v422, v423) = (v447, v446);
														break 'b95;
													}
												} else {
													(v422, v423) = (v419, v418);
													break 'b95;
												}
											} else {
												(v422, v423) = (v419, v418);
												break 'b95;
											}
										}
										v424 = bic_r(v402, v422);
										v425 = any(&v424);
										if v425 {
											v456 = lt64(splat64(1024u64 as u64), v188);
											v457 = v456;
											v458 = bic_r(v424, v457);
											v459 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v462 = orr_r(v456, ceq_r(v459, R([vdupq_n_u32(0); 1])));
											v463 = and_r(v424, v462);
											v464 = bsl_r(v463, splat(if false { u32::MAX } else { 0 }), v423);
											v465 = orr_r(v422, v463);
											v466 = bic_r(v424, v465);
											v467 = any(&v466);
											if v467 {
												ib9eb7e5df3c8910b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v466, a0);
												(v473, v474) = (v466, splat64(0u64 as u64));
												'l113: loop {
													v475 = any(&v473);
													if v475 {
														v478 = lt64(v474, v188);
														v479 = and_r(v473, v478);
														v480 = any(&v479);
														if v480 {
															v483 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v479, v407);
															v484 = v483;
															v485 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v479, v407);
															v486 = (l64(v484)[first(&v479)] as i64);
															v487 = (l64(v485)[first(&v479)] as u64);
															i90dd40ddba607d7e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v479, a0, v486, v487);
															v489 = bic_r(v479, v465);
															v490 = any(&v489);
															if v490 {
																v494 = bsl_w(v489, add64(v474, splat64(1u64 as u64)), v474);
																(v473, v474) = (v489, v494);
																continue 'l113;
															} else {
																(v411, v412) = (v464, v465);
																break 'b79;
															}
														} else {
															(v411, v412) = (v464, v465);
															break 'b79;
														}
													} else {
														(v411, v412) = (v464, v465);
														break 'b79;
													}
												}
											} else {
												(v411, v412) = (v464, v465);
												break 'b79;
											}
										} else {
											(v411, v412) = (v423, v422);
											break 'b79;
										}
									}
								} else {
									(v411, v412) = (v302, v303);
									break 'b79;
								}
							}
							v413 = any(&v403);
							if v413 {
								'b105: {
									v498 = ceq_r(v118, splat(3u32 as u32));
									v499 = and_r(v403, v498);
									v500 = bic_r(v403, v498);
									v501 = any(&v499);
									if v501 {
										'b112: {
											if ((!a4)) {
												if v501 {
													v514 = 0u32;
													'l114: loop {
														v515 = a0.wrapping_add(51536u64);
														(((v515.wrapping_add((((v514 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v501 {
															v523 = v514.wrapping_add(1u32);
															if v501 {
																if ((v523 < 8192u32)) {
																	v514 = v523;
																	continue 'l114;
																} else {
																	(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
																	break 'b112;
																}
															} else {
																(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
																break 'b112;
															}
														} else {
															(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
															break 'b112;
														}
													}
												} else {
													(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
													break 'b112;
												}
											} else {
												(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
												break 'b112;
											}
										}
										'l112: loop {
											'b123: {
												v536 = any(&v531);
												if v536 {
													v544 = lt64(v532, v188);
													v545 = and_r(v531, v544);
													v546 = any(&v545);
													if v546 {
														'b136: {
															v549 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v545, v43);
															v551 = bsl_w(v545, add64(v533, v549), v533);
															v552 = lt64(splat64(0u64 as u64), v532);
															v554 = and_r(v552, eq64(v549, splat64(0u64 as u64)));
															v557 = orr_r(v554, ge64(v551, splat64(8192u64 as u64)));
															v558 = and_r(v545, v557);
															v559 = bsl_r(v558, splat(if false { u32::MAX } else { 0 }), v534);
															v560 = orr_r(v535, v558);
															v561 = bic_r(v545, v560);
															v562 = any(&v561);
															if v562 {
																v565 = a0.wrapping_add(51536u64);
																v568 = add64(splat64(v565 as u64), mul64(v551, splat64(4u64 as u64)));
																v569 = ida2215ba7f72da32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v561, v43);
																sta_u32(v568, v561, (lo::<1, 2>(v569)));
																break 'b136;
															} else {
																break 'b136;
															}
														}
														if v562 {
															v576 = bsl_w(v561, add64(v532, splat64(1u64 as u64)), v532);
															(v531, v532, v533, v534, v535) = (v561, v576, v551, v559, v560);
															continue 'l112;
														} else {
															(v538, v539) = (v560, v559);
															break 'b123;
														}
													} else {
														(v538, v539) = (v535, v534);
														break 'b123;
													}
												} else {
													(v538, v539) = (v535, v534);
													break 'b123;
												}
											}
											v540 = bic_r(v499, v538);
											v541 = any(&v540);
											if v541 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v507, v508) = (v539, v538);
												break 'b105;
											} else {
												(v507, v508) = (v539, v538);
												break 'b105;
											}
										}
									} else {
										(v507, v508) = (v411, v412);
										break 'b105;
									}
								}
								v509 = bsl_r(v500, splat(if false { u32::MAX } else { 0 }), v507);
								v510 = orr_r(v508, v500);
								(v277, v278) = (v510, v509);
								break 'b56;
							} else {
								(v277, v278) = (v412, v411);
								break 'b56;
							}
						} else {
							(v277, v278) = (v303, v302);
							break 'b56;
						}
					} else {
						(v277, v278) = (v222, splat(if false { u32::MAX } else { 0 }));
						break 'b56;
					}
				}
				v279 = bic_r(v194, v277);
				v280 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v281 = v280;
				v282 = and_r(v279, v281);
				v283 = ld_u32(((cx.fp as u64 + 1288)) as *const u8, iota(0), 24);
				v286 = bsl_r(v279, and_r(v280, ceq_r(v283, splat(a3 as u32))), v278);
				v96 = v286;
				break 'b11;
			} else {
				v96 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v96 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v96;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b6d8cb8aa8ef176(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}


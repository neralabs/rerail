//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25fa4ddd6d9dd261(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v56: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: R<1>;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<1>;
	v11 = k;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v11, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v11, v108);
		v110 = bic_r(v11, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v91), splat(3u32 as u32))));
			v136 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v110, v133), 1);
			v137 = (((v80 as u64)) as *const u32).read_unaligned();
			v140 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v141 = and_r(v110, v140);
			v142 = orr_r(v109, v141);
			v143 = bic_r(v110, v142);
			v144 = any(&v143);
			if v144 {
				v147 = v77.wrapping_add(20u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v149 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v63, v148);
				v150 = i851cf85990411c7e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v124, v149, v127, v91, v137, 5u32);
				v152 = ceq_r(v150, splat(4294967295u32 as u32));
				v153 = and_r(v143, v152);
				v154 = orr_r(v142, v153);
				v155 = bic_r(v143, v154);
				v156 = any(&v155);
				if v156 {
					'b17: {
						v159 = (cx.fp as u64).wrapping_add(21248);
						v160 = v77.wrapping_add(24u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v161);
						v164 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v165 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v164);
						v167 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v171 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v172 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v171);
						v173 = (cx.fp as u64).wrapping_add(23040);
						idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v77, v162, v165, 8u32, v167, v169, v172);
						v175 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v175 as u64) as *const u8, (v173 as u64) as *mut u8, 56);
						core::ptr::copy((v173 as u64) as *const u8, (v159 as u64) as *mut u8, 56);
						v178 = ie5978937455a7d8a(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v124, v127, v91, v137);
						v179 = v178;
						v180 = and_r(v155, v179);
						v181 = bic_r(v155, v179);
						v182 = any(&v180);
						if v182 {
							v186 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v187 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v63, v186);
							v190 = v187;
							break 'b17;
						} else {
							v190 = v56;
							break 'b17;
						}
					}
					'b20: {
						v191 = any(&v181);
						if v191 {
							v194 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v195 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v181, v63, v194);
							v196 = bsl_w(v181, splat64(v195 as u64), splat64(v190 as u64));
							v199 = v196;
							break 'b20;
						} else {
							v199 = splat64(v190 as u64);
							break 'b20;
						}
					}
					v200 = and_r(v136, splat(268435455u32 as u32));
					v201 = v77.wrapping_add(8u64);
					v202 = (((v201 as u64)) as *const u32).read_unaligned();
					v203 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v202);
					v204 = v77.wrapping_add(12u64);
					v205 = (((v204 as u64)) as *const u32).read_unaligned();
					v206 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v205);
					v207 = (((v147 as u64)) as *const u32).read_unaligned();
					v208 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v207);
					v209 = (((v160 as u64)) as *const u32).read_unaligned();
					v210 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v209);
					v211 = i020be71db22708b0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v124, v203, v206, v208, v210, v159, v127, v91, v150, 5u32);
					v212 = (((v201 as u64)) as *const u32).read_unaligned();
					v213 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v212);
					v214 = (((v204 as u64)) as *const u32).read_unaligned();
					v215 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v214);
					v216 = (((v147 as u64)) as *const u32).read_unaligned();
					v217 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v216);
					v218 = (((v160 as u64)) as *const u32).read_unaligned();
					v219 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v218);
					v220 = i1718587147af35a9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, splat64(v63 as u64), splat64(v124 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v159 as u64), splat64(v127 as u64), v91, v150, 5u32, v199, v200);
					v221 = add_r(v200, v220);
					(v223, v224) = (v155, v221);
					'l21: loop {
						v225 = any(&v223);
						if v225 {
							v229 = clt_r(v224, add_r(v200, v211));
							v230 = and_r(v223, v229);
							v231 = any(&v230);
							if v231 {
								ie5dbecbf21aba421(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v230, v199, v224);
								v235 = bic_r(v230, v154);
								v236 = any(&v235);
								if v236 {
									v239 = add_r(v224, splat(1u32 as u32));
									(v223, v224) = (v235, v239);
									continue 'l21;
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
			return ;
		}
	}
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i262e810b82b21ba5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(24u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = if480bb4bb632a60d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a1, v14, v22, a3);
		sta_u64(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 1]))), v1, splat64(0u64 as u64));
		return ;
	}
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i267f180106432f8b(cx: Cx) {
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
	i0ab81b49c42fc4c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26bfa36b7222e239(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26cc46f02dbcf344(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26d1419eb06187d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: i64;
	let mut v37: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(((a5 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((a0.wrapping_add(((a5.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = i72ef50c6580e8aa0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((a0.wrapping_add(((a5.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((a0.wrapping_add(((a5.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26dddb1f33c1f419(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i33bf7f0ff1a0f57a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, splat64(a0 as u64), splat(v55.wrapping_add(40u32) as u32), splat(v97 as u32), splat(a3 as u32));
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i4fe92e828fdc3d22(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26df8393a0ad4dc0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v171: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v186: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v29 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v30 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v31 = add64(a0, splat64(248u64 as u64));
		v32 = add64(a0, splat64(316u64 as u64));
		v33 = lda_u32(v32, v1);
		v34 = add_r(v33, v28);
		v35 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v36 = (l64(v31)[first(&v1) & 15] as u64);
		v38 = eq64(v31, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			i3218fb40e1b0df12(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v31, v34, splat(0u32 as u32), splat(0u32 as u32));
			v43 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		} else {
			i7078fd65f5d1afa1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v36, v34, splat(0u32 as u32), 0u32);
			v47 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v1, 32);
		v52 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v53 = mul_r(splat(4u32 as u32), v28);
		v54 = add64(a0, splat64(312u64 as u64));
		v55 = lda_u32(v54, v1);
		v58 = add_r(v52, mul_r(v53, add_r(v55, splat(1u32 as u32))));
		v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v61 = mul_r(splat(8u32 as u32), v28);
		v62 = lda_u32(v54, v1);
		v64 = add_r(v60, mul_r(v61, v62));
		v66 = ceq_r(v29, splat(0u32 as u32));
		v67 = and_r(v1, v66);
		v68 = any(&v67);
		if v68 {
			v70 = lda_u64(v31, v67);
			v71 = lda_u64(v31, v67);
			v72 = lda_u32(v32, v67);
			v73 = add_r(v72, v28);
			v74 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v67, 104);
			v76 = fla((cx.fp as u64).wrapping_add(17448), 104);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v78 = fla((cx.fp as u64).wrapping_add(17504), 104);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v89 = lda_u32(add64(v71, cat_w(add_r(add_r(v77, mul_r(add_r(mul_r(add_r(mul_r(v73, v79), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v67);
			v93 = add64(v70, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 1])));
			v94 = lda_u32(v54, v67);
			sta_u32(v93, v67, v94);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v98 = mul_r(v29, splat(128u32 as u32));
	v99 = lda_u32(v54, v1);
	v100 = add_r(v98, splat(128u32 as u32));
	v102 = clt_r(v99, v100);
	v103 = bic_r(v1, v102);
	v104 = bsl_r(v103, v100, v99);
	v106 = cge_r(v98, v104);
	v107 = and_r(v1, v106);
	v108 = bic_r(v1, v107);
	v109 = any(&v108);
	if v109 {
		'b11: {
			v111 = lda_u64(v31, v108);
			v112 = lda_u32(v32, v108);
			v113 = add_r(v112, v28);
			v114 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v108, 104);
			v116 = fla((cx.fp as u64).wrapping_add(17444), 104);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v118 = fla((cx.fp as u64).wrapping_add(17496), 104);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v129 = lda_u32(add64(v111, cat_w(add_r(add_r(v117, mul_r(add_r(mul_r(add_r(mul_r(v113, v119), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
			v131 = cgt_r(v98, splat(0u32 as u32));
			v132 = and_r(v108, v131);
			v133 = bic_r(v108, v131);
			v134 = any(&v132);
			if v134 {
				v138 = ib56c39be8efdb2a4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v132, a0, v30, sub_r(v98, splat(1u32 as u32)));
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v133, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v108, v98, v142, v129);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v104);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = ib56c39be8efdb2a4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v152, a0, v30, v145);
						v157 = ceq_r(v145, splat(0u32 as u32));
						v160 = orr_r(v157, ne64(v156, v146));
						v161 = and_r(v152, v160);
						v162 = any(&v161);
						if v162 {
							v165 = lda_u64(v31, v161);
							sta_u32(add64(v165, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 1]))), v161, v145);
							v171 = lda_u64(v31, v161);
							sta_u64(add64(v171, cat_w(add_r(v64, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 1]))), v161, v156);
							v178 = bsl_r(v161, add_r(v147, splat(1u32 as u32)), v147);
							v181 = v178;
							break 'b19;
						} else {
							v181 = v147;
							break 'b19;
						}
					}
					v182 = bsl_w(v152, v156, v146);
					v183 = bic_r(v152, v107);
					v184 = any(&v183);
					if v184 {
						v186 = add_r(v145, splat(1u32 as u32));
						(v144, v145, v146, v147) = (v183, v186, v182, v181);
						continue 'l12;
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

/// `ch_kterm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26e40f68b04ec694(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: R<1>;
	let mut v16: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v66: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b5: {
		v1 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v23 = cne_r(a5, splat(4294967295u32 as u32));
		v26 = and_r(v23, clt_r(a6, splat(64u32 as u32)));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v26);
		v33 = lda_u8(add64(a4, cat_w(add_r(add_r(a5, splat(256u32 as u32)), a6), R([vdupq_n_u32(0); 1]))), v27);
		v35 = bsl_r(v28, splat(255u32 as u32), v33);
		sta_u64(a9, v1, splat64((0i64 as i64) as u64));
		v38 = cne_r(v35, splat(255u32 as u32));
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v43 = cge_r(a8, v35);
			v44 = and_r(v39, v43);
			v45 = bic_r(v39, v44);
			v46 = any(&v45);
			if v46 {
				v58 = lda_u8(add64(a4, cat_w(add_r(add_r(a5, splat(320u32 as u32)), a6), R([vdupq_n_u32(0); 1]))), v45);
				v60 = add_r(v58, a8);
				v61 = add_r(a5, splat(512u32 as u32));
				v66 = lda_u64(add64(a4, cat_w(add_r(v61, mul_r(splat(8u32 as u32), v60)), R([vdupq_n_u32(0); 1]))), v45);
				sta_u64(a9, v45, v66);
				v72 = lda_u8(add64(a4, cat_w(add_r(add_r(a5, splat(384u32 as u32)), v60), R([vdupq_n_u32(0); 1]))), v45);
				v74 = bsl_r(v45, v72, splat(254u32 as u32));
				v75 = orr_r(v44, v45);
				(v49, v50) = (v75, v74);
				break 'b5;
			} else {
				(v49, v50) = (v44, splat(254u32 as u32));
				break 'b5;
			}
		} else {
			(v49, v50) = (v13, splat(v16 as u32));
			break 'b5;
		}
	}
	'b10: {
		v51 = bic_r(v1, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v78 = i3b00c6e591daa592(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v51, a0, a1, a2, a3, a7, a8);
				v80 = ceq_r(v78, splat(4294967295u32 as u32));
				v81 = bic_r(v51, v80);
				v82 = any(&v81);
				if v82 {
					v88 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v81, a0, a2, cat_w(v78, R([vdupq_n_u32(0); 1])), a9);
					v89 = bsl_r(v81, v88, splat(254u32 as u32));
					v92 = v89;
					break 'b11;
				} else {
					v92 = splat(254u32 as u32);
					break 'b11;
				}
			}
			v93 = bsl_r(v51, v92, v50);
			v85 = v93;
			break 'b10;
		} else {
			v85 = v50;
			break 'b10;
		}
	}
	return v85;
}

/// `ch_kderived`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26e5d6bb365bfb02(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = cne_r(a2, splat(4294967295u32 as u32));
				v24 = and_r(v21, clt_r(a3, splat(64u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = bic_r(v0, v24);
				v31 = lda_u8(add64(a1, cat_w(add_r(add_r(a2, splat(2712u32 as u32)), a3), R([vdupq_n_u32(0); 1]))), v25);
				v34 = and_r(cne_r(v31, splat(0u32 as u32)), splat(1));
				v35 = any(&v26);
				if v35 {
					v41 = i2ac3e7c9c42b55a2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v26, a0, a4);
					v43 = bsl_r(v26, and_r(v41, splat(1)), v34);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v34;
					break 'b6;
				}
			}
			v47 = cne_r(v46, R([vdupq_n_u32(0); 1]));
			v39 = v47;
			break 'b5;
		} else {
			v37 = iff544273093748d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26f3e75f9c704aff(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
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
				v22 = if4976e744c3f9ba0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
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
					v43 = lda_u32(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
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
			v34 = i3a5b404992617db9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2709d344b428b86f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v26: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v53: u32;
	v1 = k;
	v19 = eor_r(splat(2654435769u32 as u32), a9);
	(v21, v22, v23) = (v1, 0u32, v19);
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v30 = add_r(a8, splat(8u32 as u32));
				v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v30), 1);
				v35 = clt_r(splat(v22 as u32), v33);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v40 = ic8cae113eed056f4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v36, a0, a1, a2, a3, a4, a5, a6, a7, a8, v22);
					v41 = v40;
					v45 = bsl_r(v36, mul_r(eor_r(v23, (lo::<1, 2>(v41))), splat(2246822519u32 as u32)), v23);
					v50 = bsl_r(v36, mul_r(eor_r(v45, (lo::<1, 2>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v23);
					if v37 {
						v53 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v36, v53, v50);
						continue 'l1;
					} else {
						v26 = v50;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		return eor_r(v26, R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2717b7885307557f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v25: R<2>;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v45: u32;
	let mut v49: R<2>;
	'b3: {
		v3 = k;
		v14 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v17 = fla((cx.fp as u64).wrapping_add(7168), 248);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v19 = fla((cx.fp as u64).wrapping_add(7176), 248);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v25 = fla((cx.fp as u64).wrapping_add(7184), 248);
		v27 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v3, splat(((v27 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(7188), 248);
		v31 = fla((cx.fp as u64).wrapping_add(15104), 64);
		i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, splat(v14 as u32));
		v33 = fla((cx.fp as u64).wrapping_add(28672), 64);
		cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
		v36 = ld_u32(((cx.fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
		{ let i = words1(iota(0)); stj_u32(v3, v36, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v38 = fla((cx.fp as u64).wrapping_add(7192), 248);
		v40 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v40 != 0u32)) {
			v45 = 1u32;
			break 'b3;
		} else {
			v45 = 0u32;
			break 'b3;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v3, splat(v45 as u32), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), [(a0 as u64); 16], &v3, 216);
	v49 = fla((cx.fp as u64).wrapping_add(17408), 248);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(7168), &v3, 248);
	return ;
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i273e792f1d6bd079(cx: Cx) {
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
	i77fa7068bc66b1a2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2748db4f2d84bf73(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<1, 2>(v17);
			v20 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
			v21 = R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v23 = orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v24 = R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v26 = orr_r(v24, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
			v36 = eor_r(v32, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
			v38 = eor_r(v34, R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v40 = eor_r(v36, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 1]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `rows_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27653806b75e39bd(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words1(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words1(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v39 = add_r(a1, splat(8u32 as u32));
	{ let i = words1(v39); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(20u32 as u32));
	{ let i = words1(v43); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `wv_px_code`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27ac92e985202ef3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a3);
		v21 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = i0c8e23a0641fea0e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = i2202bf09c9b36511(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27afbbdd299cd232(cx: Cx) {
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
	ie4b318ec51c0348d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27caa8ef4f6d86dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v176: R<1>;
	let mut v182: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v241: R<2>;
	let mut v243: u64;
	let mut v280: u32;
	let mut v282: R<2>;
	let mut v287: R<2>;
	let mut v288: i32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v268: R<1>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: u64;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: u64;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: u32;
	let mut v336: R<2>;
	let mut v339: u64;
	let mut v340: u32;
	let mut v341: u32;
	let mut v343: u64;
	let mut v347: R<1>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v364: R<1>;
	v8 = k;
	v60 = (cx.fp as u64).wrapping_add(7936);
	v61 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = i7ba4b6e0ce22ac45(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, a27);
	v68 = ceq_r(v66, splat(4294967295u32 as u32));
	v69 = and_r(v8, v68);
	v70 = bic_r(v8, v69);
	v71 = any(&v70);
	if v71 {
		'b5: {
			v73 = (words1(v66)[first(&v70) & 15] as u32);
			v74 = if1262ca77a0d9f08(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v70, a5, a3, v73);
			v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v70);
			v77 = mul_r(v66, v76);
			v80 = add64(splat64(a1 as u64), mul64(cat_w(v77, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v82 = lda_u32(add64(a3, splat64(16u64 as u64)), v70);
			v83 = mul_r(v66, v82);
			v85 = add64(splat64(a2 as u64), cat_w(v83, R([vdupq_n_u32(0); 1])));
			v89 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v91 = mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v92 = add64(splat64(a4 as u64), v91);
			v93 = add64(splat64(a5 as u64), v91);
			v96 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(16u32 as u32)), a28);
			v97 = lda_u32(a3, v70);
			v102 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
			v103 = cge_r(v96, v102);
			v104 = v103;
			v105 = bic_r(v70, v104);
			v106 = any(&v105);
			if v106 {
				v110 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v105, v89), 4);
				v111 = cne_r(v110, splat(0u32 as u32));
				v112 = v111;
				v113 = bic_r(v105, v112);
				v115 = ld_u32(base_on(&v113, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v113, v89), 4);
				v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
				v121 = v118;
				break 'b5;
			} else {
				v121 = v103;
				break 'b5;
			}
		}
		v122 = v121;
		v123 = and_r(v70, v122);
		v124 = orr_r(v69, v123);
		v125 = bic_r(v70, v124);
		v126 = any(&v125);
		if v126 {
			v129 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v125, v77), 4);
			v130 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v60, v129);
			v132 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v125, v77), 4);
			v133 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v60, v132);
			v135 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v125, v83), 1);
			v137 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v125, v83), 1);
			v138 = (words1(v135)[first(&v125) & 15] as u32);
			v139 = (words1(v137)[first(&v125) & 15] as u32);
			v140 = i329e58e02a050a24(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v130, v133, v96, v138, v139);
			v141 = mul_r(splat(8u32 as u32), v96);
			v147 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v125);
			v148 = ceq_r(v140, splat(4294967295u32 as u32));
			v151 = orr_r(v148, ceq_r(v147, splat(268435455u32 as u32)));
			v152 = and_r(v125, v151);
			v153 = orr_r(v124, v152);
			v154 = bic_r(v125, v153);
			v155 = any(&v154);
			if v155 {
				v162 = add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
				v163 = lda_u32(v162, v154);
				v169 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v170 = mul_r(splat(8u32 as u32), v169);
				v176 = lda_u32(add64(v130, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v170, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v182 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v188 = lda_u32(add64(v130, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v170, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v189 = cne_r(v163, splat(6u32 as u32));
				v190 = ceq_r(v163, splat(6u32 as u32));
				v191 = ceq_r(v163, splat(7u32 as u32));
				v192 = orr_r(v190, v191);
				v193 = v191;
				v194 = and_r(v154, v193);
				v195 = bic_r(v154, v193);
				v201 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v194);
				v202 = bsl_r(v195, v147, v201);
				v204 = ceq_r(v202, splat(268435455u32 as u32));
				v205 = and_r(v154, v204);
				v206 = orr_r(v153, v205);
				v207 = bic_r(v154, v206);
				v208 = any(&v207);
				if v208 {
					v215 = lda_u32(add64(v80, mul64(cat_w(add_r(splat(2u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v207);
					v216 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v207, v60, v215);
					(v219, v220) = (v207, 0u32);
					'l12: loop {
						'b17: {
							v221 = any(&v219);
							if v221 {
								v228 = clt_r(splat(v220 as u32), v188);
								v229 = and_r(v219, v228);
								v230 = any(&v229);
								if v230 {
									'b22: {
										v233 = idc32a63bafe44b84(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v229, v60, v176, v182, v220);
										v234 = v220.wrapping_add(1u32);
										v236 = clt_r(splat(v234 as u32), v188);
										v237 = and_r(v229, v236);
										v238 = any(&v237);
										if v238 {
											v241 = fla((cx.fp as u64).wrapping_add(23808), 128);
											v243 = ((v220 as u64)).wrapping_mul(8u64);
											{ let i = words1(iota(0)); stj_u64(v237, v233, |j| (((cx.fp as u64).wrapping_add(23808).wrapping_add((v243 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
											break 'b22;
										} else {
											break 'b22;
										}
									}
									'b28: {
										v248 = v189;
										v249 = and_r(v229, v248);
										v250 = any(&v249);
										if v250 {
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v249, v216, v147, splat(v220 as u32), v233);
											break 'b28;
										} else {
											break 'b28;
										}
									}
									'b34: {
										v255 = v192;
										v256 = and_r(v229, v255);
										v257 = any(&v256);
										if v257 {
											v260 = ceq_r(splat(v234 as u32), v188);
											v261 = and_r(v256, v260);
											v262 = bic_r(v256, v260);
											v268 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v261);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v256, v216, v202, splat(v220 as u32), bsl_w(v262, v233, cat_w(sub_r(splat(4294967295u32 as u32), v268), R([vdupq_n_u32(0); 1]))));
											break 'b34;
										} else {
											break 'b34;
										}
									}
									v275 = bic_r(v229, v206);
									v276 = any(&v275);
									if v276 {
										(v219, v220) = (v275, v234);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						'b23: {
							v223 = v189;
							v224 = and_r(v207, v223);
							v225 = any(&v224);
							if v225 {
								v280 = ((-1i64 as i32) as u32);
								v282 = lda_u64(add64(v216, splat64(600u64 as u64)), v224);
								v287 = add64(v216, add64(v282, cat_w(mul_r(splat(4u32 as u32), v147), R([vdupq_n_u32(0); 1]))));
								v288 = (v280 as i32);
								sta_u32(v287, v224, splat(v288 as u32));
								i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v224, v216, v147, splat(v288 as u32));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						'b29: {
							v293 = v192;
							v294 = and_r(v207, v293);
							v295 = any(&v294);
							if v295 {
								v298 = lda_u64(add64(v216, splat64(600u64 as u64)), v294);
								sta_u32(add64(v216, add64(v298, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 1])))), v294, splat((1i64 as i32) as u32));
								i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v294, v216, v202, splat((1i64 as i32) as u32));
								break 'b29;
							} else {
								break 'b29;
							}
						}
						v309 = cne_r(v137, splat(4u32 as u32));
						v310 = and_r(v207, v309);
						v311 = orr_r(v206, v310);
						v312 = bic_r(v207, v311);
						v313 = any(&v312);
						if v313 {
							'b39: {
								v315 = fla((cx.fp as u64).wrapping_add(27904), 56);
								v316 = add64(v80, splat64(40u64 as u64));
								v317 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v312, v77), 4);
								v318 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v60, v317);
								v319 = fla((cx.fp as u64).wrapping_add(29696), 56);
								v320 = (l64(v133)[first(&v312) & 15] as u64);
								v322 = eq64(v133, splat64(v320 as u64));
								v323 = bic_r(v312, v322);
								v324 = (l64(v318)[first(&v312) & 15] as u64);
								v326 = eq64(v318, splat64(v324 as u64));
								v327 = bic_r(v312, v326);
								v328 = orr_r(v323, v327);
								v329 = any(&v328);
								if v329 {
									v332 = (l64(v80)[first(&v312) & 15] as u64);
									v333 = (words1(v135)[first(&v312) & 15] as u32);
									v334 = (words1(v137)[first(&v312) & 15] as u32);
									i0c55db8ec0da99a8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v332, v133, v318, 2u32, v333, v334, splat64(0u64 as u64));
									v336 = fla((cx.fp as u64).wrapping_add(35840), 56);
									cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(35840), &v312, 56);
									break 'b39;
								} else {
									v339 = (l64(v80)[first(&v312) & 15] as u64);
									v340 = (words1(v135)[first(&v312) & 15] as u32);
									v341 = (words1(v137)[first(&v312) & 15] as u32);
									idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v339, v320, v324, 2u32, v340, v341, 0u64);
									v343 = (cx.fp as u64).wrapping_add(35840);
									cpy(at((cx.fp as u64).wrapping_add(29696), iota(0), 56), [(v343 as u64); 16], &v312, 56);
									break 'b39;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(29696), &v312, 56);
							v347 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v312, v77), 4);
							v348 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v60, v347);
							v349 = fla((cx.fp as u64).wrapping_add(23808), 128);
							v350 = sub_r(v188, splat(1u32 as u32));
							v351 = R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i3cd3db4692e65c6e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, splat64(v60 as u64), v130, v315, v348, v140, v349, v350, splat(if true { u32::MAX } else { 0 }), orr_r(v351, add_r(v202, splat(1u32 as u32))));
							v355 = bic_r(v312, v293);
							sta_u32(v162, v312, bsl_r(v355, splat(3u32 as u32), splat(4u32 as u32)));
							v358 = and_r(v312, v293);
							v359 = any(&v358);
							if v359 {
								v361 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v358, v77), 4);
								v362 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v358, v60, v361);
								v364 = lda_u32(add64(v133, splat64(360u64 as u64)), v358);
								i839150ee747cbbc7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v358, v362, v364, v140, v216, v202);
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


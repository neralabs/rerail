//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `named_blocks_named_blocks_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id9439b8b51141e02(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v106: R<2>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: u32;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v123: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v120: R<2>;
	let mut v139: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v208: u32;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: u64;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v239: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v252: u32;
	let mut v253: R<4>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v258: R<4>;
	let mut v260: R<4>;
	let mut v262: R<2>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v241: u32;
	let mut v278: R<2>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(8704);
	v55 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = a29.wrapping_sub(v64);
			v82 = ceq_r(a30, splat(0u32 as u32));
			v83 = and_r(v6, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v86 = a27.wrapping_add(0u64);
					v91 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v80 >= v91);
					if v92 {
						v106 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v103 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								v119 = splat(if v104 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v115 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v117 = bsl_r(v83, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
								v119 = v117;
								break 'b13;
							}
						}
						v120 = bsl_r(v83, v119, splat(if v92 { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b8;
					}
				}
				v107 = v106;
				v108 = bic_r(v83, v107);
				v110 = (words2(bsl_r(v108, splat(0u32 as u32), splat(1u32 as u32)))[first(&v83) & 7] as u32);
				(((v86 as u64)) as *mut u32).write_unaligned(v110);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v97 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v98 = (v97 != 0u32);
		if v98 {
			return ;
		} else {
			v123 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v71 as u64) as *const u8, (v123 as u64) as *mut u8, 40);
			v126 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v127 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v54, v126);
			v129 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v54, v129);
			v131 = (((v123 as u64)) as *const u64).read_unaligned();
			v132 = (v131 as u32);
			v133 = i069a5191d1910473(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v54, v132);
			(v135, v136, v137, v138) = (v6, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v139 = any(&v135);
					if v139 {
						v150 = clt_r(v136, v133);
						v151 = and_r(v135, v150);
						v152 = any(&v151);
						if v152 {
							'b22: {
								v155 = add_r(v136, a30);
								v156 = fla((cx.fp as u64).wrapping_add(24320), 12);
								zrob((cx.fp as u64).wrapping_add(24320), &v151, 12);
								{ let i = words2(iota(0)); stj_u32(v151, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24320)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v159 = fla((cx.fp as u64).wrapping_add(24324), 12);
								{ let i = words2(iota(0)); stj_u32(v151, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24324)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v161 = fla((cx.fp as u64).wrapping_add(24328), 12);
								{ let i = words2(iota(0)); stj_u32(v151, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24328)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v163 = clt_r(v155, v133);
								v164 = v163;
								v165 = and_r(v151, v164);
								v166 = any(&v165);
								if v166 {
									v169 = ib70d983309965724(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v165, v54, v132, v155);
									v170 = bsl_r(v165, v169, v163);
									v173 = v170;
									break 'b22;
								} else {
									v173 = v163;
									break 'b22;
								}
							}
							'b25: {
								v174 = v173;
								v175 = and_r(v151, v174);
								v176 = any(&v175);
								if v176 {
									v178 = ia9abe40796eb02cd(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v175, splat64(v54 as u64), splat64(v123 as u64), v155, v156);
									v179 = bsl_r(v175, v178, splat(0u32 as u32));
									v182 = v179;
									break 'b25;
								} else {
									v182 = splat(0u32 as u32);
									break 'b25;
								}
							}
							'b29: {
								v183 = and_r(v182, splat(1u32 as u32));
								v186 = add_r(v183, and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
								v189 = add_r(v186, and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
								v192 = and_r(v173, cne_r(and_r(v182, splat(3u32 as u32)), splat(3u32 as u32)));
								v193 = fla((cx.fp as u64).wrapping_add(25856), 8);
								v194 = fla((cx.fp as u64).wrapping_add(26112), 8);
								i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v151, v189, a30, a31, a27);
								v196 = fla((cx.fp as u64).wrapping_add(31232), 8);
								cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(31232), &v151, 8);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(26112), &v151, 8);
								v199 = fla((cx.fp as u64).wrapping_add(26368), 8);
								v200 = v192;
								v201 = bic_r(v151, v200);
								v202 = bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32));
								v203 = fla((cx.fp as u64).wrapping_add(26624), 8);
								i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v151, v202, a30, a31, a27);
								cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(31232), &v151, 8);
								cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(26624), &v151, 8);
								if v152 {
									(v208, v209) = (0u32, splat(0u32 as u32));
									'l28: loop {
										'b34: {
											v213 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((v208 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
											v214 = and_r(v151, v213);
											v215 = any(&v214);
											if v215 {
												v222 = ld_u32(((cx.fp as u64).wrapping_add(25856)) as *const u8, iota(0), 8);
												v223 = add_r(v137, v222);
												v225 = bsl_r(v214, add_r(v209, splat(1u32 as u32)), v209);
												v226 = add_r(v223, v209);
												v228 = ((v208 as u64)).wrapping_mul(4u64);
												v230 = ld_u32(((cx.fp as u64).wrapping_add(24320).wrapping_add((v228 as u64))) as *const u8, iota(0), 12);
												v231 = cat_w(v230, R([vdupq_n_u32(0); 2]));
												v233 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v226));
												{ let i = words2(v233); stj_u64(v214, v231, |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v239 = v225;
												break 'b34;
											} else {
												v239 = v209;
												break 'b34;
											}
										}
										if v152 {
											v241 = v208.wrapping_add(1u32);
											if v152 {
												if ((v241 < 3u32)) {
													(v208, v209) = (v241, v239);
													continue 'l28;
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
								} else {
									break 'b29;
								}
							}
							'b35: {
								v217 = and_r(v151, v200);
								v218 = any(&v217);
								if v218 {
									v249 = ld_u32(((cx.fp as u64).wrapping_add(26368)) as *const u8, iota(0), 8);
									v250 = add_r(v138, v249);
									v251 = (cx.fp as u64).wrapping_add(21012);
									v252 = (((v251 as u64)) as *const u32).read_unaligned();
									v253 = fla((cx.fp as u64).wrapping_add(28160), 176);
									cpy(at((cx.fp as u64).wrapping_add(28160), iota(0), 176), [(v54 as u64); 8], &v217, 176);
									v255 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v217, v253, splat(v132 as u32), v155);
									v256 = fla((cx.fp as u64).wrapping_add(34560), 80);
									idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v217, v253, v255);
									v258 = fla((cx.fp as u64).wrapping_add(46592), 80);
									cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v217, 80);
									v260 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v217, v256, v155, splat(v252 as u32));
									v262 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v250));
									{ let i = words2(v262); stj_u64(v217, v260, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b35;
								} else {
									break 'b35;
								}
							}
							v268 = fla((cx.fp as u64).wrapping_add(25860), 8);
							v269 = ld_u32(((cx.fp as u64).wrapping_add(25860)) as *const u8, iota(0), 8);
							v271 = bsl_r(v151, add_r(v137, v269), v137);
							v272 = fla((cx.fp as u64).wrapping_add(26372), 8);
							v273 = ld_u32(((cx.fp as u64).wrapping_add(26372)) as *const u8, iota(0), 8);
							v275 = bsl_r(v151, add_r(v138, v273), v138);
							if v152 {
								v278 = bsl_r(v151, add_r(v136, splat(a31 as u32)), v136);
								(v135, v136, v137, v138) = (v151, v278, v271, v275);
								continue 'l14;
							} else {
								(v141, v142) = (v271, v275);
								break 'b19;
							}
						} else {
							(v141, v142) = (v137, v138);
							break 'b19;
						}
					} else {
						(v141, v142) = (v137, v138);
						break 'b19;
					}
				}
				v144 = (words2(v141)[first(&v6) & 7] as u32);
				v145 = id9344a364dcd6f62(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v127, v144, a30, a31, a27);
				v146 = (words2(v142)[first(&v6) & 7] as u32);
				v147 = id9344a364dcd6f62(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v130, v146, a30, a31, a27);
				return ;
			}
		}
	}
}

/// `phase_sketch`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id94fb681c5142019(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<2>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: bool;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v160: R<4>;
	let mut v164: u64;
	let mut v154: R<2>;
	let mut v168: R<2>;
	let mut v169: u32;
	let mut v171: R<2>;
	let mut v173: u64;
	let mut v174: R<2>;
	let mut v180: u32;
	let mut v184: R<2>;
	let mut v186: u32;
	let mut v189: i64;
	let mut v192: i32;
	let mut v196: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(208u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v36, a0, v39);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<2, 4>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v51 = lda_u32(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 2]))), v36);
				v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v94 = lda_u32(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 2]))), v86);
				v99 = bsl_r(v86, (lo::<2, 4>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 7] as u64);
			v109 = (words2(v67)[first(&v72) & 7] as u32);
			v110 = (words2(v69)[first(&v72) & 7] as u32);
			ia22072843c19b272(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, v31, v108, v109, v110, a4, a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				i70bec564e3b5fb91(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v123, v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v139 = (l64(v68)[first(&v127) & 7] as u64);
						v140 = (words2(v67)[first(&v127) & 7] as u32);
						v141 = (words2(v69)[first(&v127) & 7] as u32);
						v142 = ia2f68df2367ca9d8(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v127, v31, v139, v140, v141, true);
						v143 = (!v142);
						if v143 {
							i70bec564e3b5fb91(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v127, v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v154 = bsl_r(v127, splat(if v143 { u32::MAX } else { 0 }), v70);
					v146 = v154;
					break 'b19;
				} else {
					v146 = v70;
					break 'b19;
				}
			}
			v147 = v146;
			v148 = and_r(v123, v147);
			v149 = any(&v148);
			if v149 {
				i70bec564e3b5fb91(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v148, v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((cx.fp as u64).wrapping_add(10496), 248);
		v133 = (l64(a0)[first(&v6) & 7] as u64);
		v135 = eq64(a0, splat64(v133 as u64));
		v136 = bic_r(v6, v135);
		v137 = any(&v136);
		if v137 {
			i28847b04e41c5ab6(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, a0, splat64(a1 as u64));
			v160 = fla((cx.fp as u64).wrapping_add(36864), 248);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(36864), &v6, 248);
			break 'b25;
		} else {
			i518a86484e136029(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v133, a1);
			v164 = (cx.fp as u64).wrapping_add(36864);
			cpy(at((cx.fp as u64).wrapping_add(10496), iota(0), 248), [(v164 as u64); 8], &v6, 248);
			break 'b25;
		}
	}
	'b28: {
		ifb42dcf61f4cca61(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, v132, a3, a4, a5, a6);
		v168 = lda_u32(v32, v6);
		v169 = (words2(v168)[first(&v6) & 7] as u32);
		i27d620cda9c6be59(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, a0, v169, a1, v120, a3, a4, a5, a6);
		v171 = ib792d96ab4cc6e45(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, 0u64, 0u32, a4, a5, a6);
		if v124 {
			v173 = a7.wrapping_add(0u64);
			v174 = i4976b91971f7a07a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v123, a8, 1u32, v171, 8u32);
			(((v173 as u64)) as *mut u32).write_unaligned((words2(v174)[last(&v123)] as u32));
			break 'b28;
		} else {
			break 'b28;
		}
	}
	v180 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v180 == 4294967295u32)) {
		return ;
	} else {
		v184 = ib792d96ab4cc6e45(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, a1, v180, a4, a5, a6);
		if v124 {
			v186 = v117.wrapping_add(216u32);
			v189 = (((v186 & ((!0u32)))) as i64);
			v192 = (((a1.wrapping_add(((v186 as u64))) as u64)) as *const i32).read_unaligned();
			v196 = (v189.wrapping_add((((v192 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			iacbc5fa88eda1024(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v123, a1, v196.wrapping_add(8u32.wrapping_mul(a3)), v180, v171, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id950551e4fc2d07d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ie636a1264b153202(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id950f2a8e2b9ac4b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `cache_index_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id9824d48c01f5f33(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
						continue 'l4;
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
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i851870aae5ce4888(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `enc_join`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id99a46ad47527968(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v4: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: i64;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v74: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v173: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v196: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v225: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	v4 = k;
	v33 = lda_u64(add64(a0, splat64(248u64 as u64)), v4);
	v34 = fla((cx.fp as u64).wrapping_add(13056), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(13064), 88);
	v37 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	{ let i = words2(iota(0)); stj_u64(v4, splat64(v37 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(13072), 88);
	v40 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
	{ let i = words2(iota(0)); stj_u64(v4, v40, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v42 = add64(v34, splat64(40u64 as u64));
	v43 = (cx.fp as u64).wrapping_add(21504);
	(((v43 as u64)) as *mut u64).write_unaligned(((!0u64)));
	v46 = (cx.fp as u64).wrapping_add(21512);
	(((v46 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v48 = (cx.fp as u64).wrapping_add(22016);
	core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
	v50 = (cx.fp as u64).wrapping_add(15872);
	core::ptr::copy((v48 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v50 as u64); 8], &v4, 16);
	v53 = add64(v34, splat64(56u64 as u64));
	(((v43 as u64)) as *mut u64).write_unaligned(0u64);
	(((v46 as u64)) as *mut i64).write_unaligned(v37);
	core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
	v57 = (cx.fp as u64).wrapping_add(16384);
	core::ptr::copy((v48 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v57 as u64); 8], &v4, 16);
	v60 = fla((cx.fp as u64).wrapping_add(13128), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(13136), 88);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(13140), 88);
	v65 = add64(a1, splat64(20u64 as u64));
	v66 = lda_u32(v65, v4);
	{ let i = words2(iota(0)); stj_u32(v4, v66, |j| (((cx.fp as u64).wrapping_add(13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	(v69, v70, v71) = (v4, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v72 = any(&v69);
			if v72 {
				v82 = mul_r(v70, splat(128u32 as u32));
				v83 = lda_u32(v65, v69);
				v85 = clt_r(v82, v83);
				v86 = and_r(v69, v85);
				v87 = any(&v86);
				if v87 {
					v91 = lda_u32(add64(a1, splat64(24u64 as u64)), v86);
					v93 = lda_u32(add64(a1, splat64(28u64 as u64)), v86);
					v95 = add_r(v91, mul_r(v70, v93));
					v96 = lda_u32(v65, v86);
					v97 = sub_r(v96, v82);
					v99 = clt_r(splat(128u32 as u32), v97);
					v100 = bic_r(v86, v99);
					v101 = bsl_r(v100, v97, splat(128u32 as u32));
					v104 = lda_u64(add64(v33, cat_w(v95, R([vdupq_n_u32(0); 2]))), v86);
					v108 = lda_u64(add64(v33, cat_w(add_r(v95, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					v109 = fla((cx.fp as u64).wrapping_add(18432), 16);
					v113 = lda_u64(add64(v33, cat_w(add_r(v95, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v113, |j| (((cx.fp as u64).wrapping_add(18432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v115 = fla((cx.fp as u64).wrapping_add(18440), 16);
					v119 = lda_u64(add64(v33, cat_w(add_r(v95, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v119, |j| (((cx.fp as u64).wrapping_add(18440)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v121 = fla((cx.fp as u64).wrapping_add(18944), 16);
					v125 = lda_u64(add64(v33, cat_w(add_r(v95, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v125, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v127 = fla((cx.fp as u64).wrapping_add(18952), 16);
					v131 = lda_u64(add64(v33, cat_w(add_r(v95, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v131, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v136 = lda_u32(add64(v33, cat_w(add_r(v95, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					v139 = add64(v33, cat_w(add_r(v95, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
					v140 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					sta_u64(v139, v86, v140);
					v144 = add64(v33, cat_w(add_r(v95, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
					v145 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					sta_u32(v144, v86, v145);
					v147 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					v149 = lt64s(v104, v147);
					v150 = bic_r(v86, v149);
					v151 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v150, v151, v104), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v154 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					v156 = lt64s(v154, v108);
					v157 = bic_r(v86, v156);
					v158 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v157, v158, v108), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v161 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					v163 = lt64s(v161, v104);
					v164 = bic_r(v86, v163);
					v165 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v164, v165, v104), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v168 = fla((cx.fp as u64).wrapping_add(19712), 16);
					i03c065b3183d2f67(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, v42, v109);
					v170 = fla((cx.fp as u64).wrapping_add(23040), 16);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(23040), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19712), iota(0), 16), &v86, 16);
					v173 = fla((cx.fp as u64).wrapping_add(20224), 16);
					ieb11ef3804b5602b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, v53, v121);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(23040), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(20224), iota(0), 16), &v86, 16);
					v177 = and_r(v136, splat(65535u32 as u32));
					v178 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u32(v86, add_r(v178, v177), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v181 = cat_w(v101, R([vdupq_n_u32(0); 2]));
					v182 = v108;
					v184 = sub64(v182, v104);
					v185 = { let w0 = l64(v184); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v189 = mul64(v181, cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v185))), R([vdupq_n_u32(0); 2])));
					v190 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, add64(v190, v189), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v196 = bsl_r(v86, orr_r(v71, cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v71);
					if v87 {
						v200 = bsl_r(v86, add_r(v70, splat(1u32 as u32)), v70);
						(v69, v70, v71) = (v86, v200, v196);
						continue 'l1;
					} else {
						v74 = v196;
						break 'b6;
					}
				} else {
					v74 = v71;
					break 'b6;
				}
			} else {
				v74 = v71;
				break 'b6;
			}
		}
		'b11: {
			v75 = fla((cx.fp as u64).wrapping_add(13080), 88);
			v76 = lda_u32(v65, v4);
			v78 = ceq_r(v76, splat(0u32 as u32));
			v79 = bic_r(v4, v78);
			v80 = any(&v79);
			if v80 {
				v203 = idbcdedb253cad107(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v79, a0, a1, splat(0u32 as u32));
				v204 = bsl_w(v79, v203, splat64((0i64 as i64) as u64));
				v207 = v204;
				break 'b11;
			} else {
				v207 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			{ let i = words2(iota(0)); stj_u64(v4, v207, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v209 = fla((cx.fp as u64).wrapping_add(13088), 88);
			v210 = lda_u32(v65, v4);
			v212 = ceq_r(v210, splat(0u32 as u32));
			v213 = bic_r(v4, v212);
			v214 = any(&v213);
			if v214 {
				v216 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
				v217 = lda_u32(v65, v213);
				v219 = idbcdedb253cad107(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v213, a0, a1, sub_r(v217, splat(1u32 as u32)));
				v220 = lda_u32(v65, v213);
				v221 = i2fd3b6484b37c108(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v213, v216, v219, v220);
				v222 = bsl_w(v213, v221, splat64((0i64 as i64) as u64));
				v225 = v222;
				break 'b14;
			} else {
				v225 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		{ let i = words2(iota(0)); stj_u64(v4, v225, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v228 = add64(v33, cat_w(a2, R([vdupq_n_u32(0); 2])));
		v229 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
		sta_u64(v228, v4, v229);
		v233 = add64(v33, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
		v234 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
		sta_u64(v233, v4, v234);
		v238 = add64(v33, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v239 = fla((cx.fp as u64).wrapping_add(13096), 88);
		v240 = ld_u64(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64(v238, v4, v240);
		v244 = add64(v33, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v245 = fla((cx.fp as u64).wrapping_add(13104), 88);
		v246 = ld_u64(((cx.fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64(v244, v4, v246);
		v250 = add64(v33, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v251 = fla((cx.fp as u64).wrapping_add(13112), 88);
		v252 = ld_u64(((cx.fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64(v250, v4, v252);
		v256 = add64(v33, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v257 = fla((cx.fp as u64).wrapping_add(13120), 88);
		v258 = ld_u64(((cx.fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64(v256, v4, v258);
		v262 = add64(v33, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
		v263 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
		sta_u64(v262, v4, v263);
		v267 = add64(v33, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
		v268 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
		sta_u32(v267, v4, v268);
		v272 = add64(v33, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
		v273 = ld_u32(((cx.fp as u64).wrapping_add(13140)) as *const u8, iota(0), 88);
		sta_u32(v272, v4, v273);
		v277 = add64(v33, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2])));
		v278 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
		sta_u64(v277, v4, v278);
		v282 = add64(v33, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2])));
		v283 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
		sta_u64(v282, v4, v283);
		v287 = add64(v33, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2])));
		v288 = ld_u64(((cx.fp as u64).wrapping_add(13088)) as *const u8, iota(0), 88);
		sta_u64(v287, v4, v288);
		v292 = add64(v33, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v293 = v74;
		v294 = bic_r(v4, v293);
		sta_u32(v292, v4, bsl_r(v294, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `delta_net_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id9acb3c14e09afaa(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v8: R<2>;
	let mut v16: i32;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v36: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v38: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v66: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v95: bool;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v97: R<2>;
	let mut v133: R<2>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v122: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v17 = (l64(a0)[first(&v4) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a1)[first(&v4) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			(v33, v34, v35) = (v4, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v36 = any(&v33);
					if v36 {
						v52 = lda_u32(add64(a1, splat64(56u64 as u64)), v33);
						v54 = clt_r(v34, v52);
						v55 = and_r(v33, v54);
						v56 = any(&v55);
						if v56 {
							v59 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, a1, a2, v34);
							v61 = i6707d5b2d76dc0e7(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, 0u64, 0u32, v35, v59);
							v62 = bsl_w(v55, v61, v35);
							if v56 {
								v66 = bsl_r(v55, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35) = (v55, v66, v62);
								continue 'l3;
							} else {
								v38 = v62;
								break 'b9;
							}
						} else {
							v38 = v35;
							break 'b9;
						}
					} else {
						v38 = v35;
						break 'b9;
					}
				}
				v39 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v38, 24301u64);
				v40 = lda_u64(a0, v4);
				v42 = lda_u64(add64(v40, splat64(616u64 as u64)), v4);
				v44 = add64(v40, v42);
				v45 = lda_u64(a0, v4);
				v47 = lda_u32(add64(v45, splat64(632u64 as u64)), v4);
				v49 = and_r((lo::<2, 4>(v39)), v47);
				(v69, v70, v71, v72) = (v4, v49, splat(v16 as u32), v8);
				'l12: loop {
					'b16: {
						v76 = { let a = l64(add64(v44, mul64(cat_w(v70, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v69); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v78 = ceq_r(v76, splat(0u32 as u32));
						v79 = and_r(v69, v78);
						v80 = bsl_r(v79, splat((0i64 as i32) as u32), v71);
						v81 = orr_r(v72, v79);
						v82 = bic_r(v69, v81);
						v83 = any(&v82);
						if v83 {
							(v92, v93, v94) = (v82, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l15: loop {
								'b23: {
									v95 = any(&v92);
									if v95 {
										v103 = lda_u32(add64(a1, splat64(56u64 as u64)), v92);
										v106 = and_r(clt_r(v93, v103), v94);
										v107 = and_r(v92, v106);
										v108 = any(&v107);
										if v108 {
											v111 = lda_u64(a0, v107);
											v113 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, v111, sub_r(v76, splat(1u32 as u32)), v93);
											v114 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, a1, a2, v93);
											v116 = bsl_r(v107, eq64(v113, v114), v94);
											v117 = bic_r(v107, v81);
											v118 = any(&v117);
											if v118 {
												v122 = bsl_r(v117, add_r(v93, splat(1u32 as u32)), v93);
												(v92, v93, v94) = (v117, v122, v116);
												continue 'l15;
											} else {
												v97 = v116;
												break 'b23;
											}
										} else {
											v97 = v94;
											break 'b23;
										}
									} else {
										v97 = v94;
										break 'b23;
									}
								}
								v98 = v97;
								v99 = and_r(v82, v98);
								v100 = any(&v99);
								if v100 {
									v125 = lda_u64(a0, v99);
									v126 = i5bb59a85d1c98932(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v99, v125, v70);
									v127 = bsl_r(v99, v126, v80);
									v128 = orr_r(v81, v99);
									(v87, v88) = (v128, v127);
									break 'b16;
								} else {
									(v87, v88) = (v81, v80);
									break 'b16;
								}
							}
						} else {
							(v87, v88) = (v81, v80);
							break 'b16;
						}
					}
					v89 = bic_r(v69, v87);
					v90 = any(&v89);
					if v90 {
						v133 = bsl_r(v89, and_r(add_r(v70, splat(1u32 as u32)), v47), v70);
						if v90 {
							(v69, v70, v71, v72) = (v89, v133, v88, v87);
							continue 'l12;
						} else {
							v31 = v88;
							break 'b4;
						}
					} else {
						v31 = v88;
						break 'b4;
					}
				}
			}
		} else {
			v29 = ice3fba3536f7f22c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, v21, a2);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `layer_kept`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id9bc019f67e2c2f6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> bool {
	let mut v5: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v25: bool;
	let mut v22: u32;
	let mut v33: u32;
	let mut v35: i64;
	let mut v37: i32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: i64;
	let mut v55: i32;
	let mut v61: u32;
	'b3: {
		v5 = k;
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		if v17 {
			v25 = false;
			break 'b3;
		} else {
			v22 = (((v18.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v25 = false;
				break 'b3;
			} else {
				if ((8u32.wrapping_mul(a1.wrapping_add(1u32)) > v22)) {
					v25 = false;
					break 'b3;
				} else {
					v33 = (!0u32);
					v35 = (((216u32 & v33)) as i64);
					v37 = (((v18.wrapping_add(216u64) as u64)) as *const i32).read_unaligned();
					v41 = (v35.wrapping_add((((v37 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v43 = v41.wrapping_add(8u32.wrapping_mul(a1));
					v47 = (((v18.wrapping_add(((v43.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 == 0u32)) {
						v25 = false;
						break 'b3;
					} else {
						v52 = (((v43 & v33)) as i64);
						v55 = (((v18.wrapping_add(((v43 as u64))) as u64)) as *const i32).read_unaligned();
						(((a2 as u64)) as *mut u32).write_unaligned(((v52.wrapping_add((((v55 as i64)).wrapping_mul((1i64 as i64)))) as u32)));
						v61 = (((a2 as u64)) as *const u32).read_unaligned();
						(((a3 as u64)) as *mut u32).write_unaligned(v61.wrapping_add(v47));
						v25 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v25;
}

/// `rl_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ida273122fc8d0723(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `wv_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ida31f755c971c697(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ida3859570897d8ad(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v46: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v115: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v192: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v151: R<4>;
	let mut v196: R<2>;
	'b5: {
		v5 = k;
		v24 = (l64(a0)[first(&v5) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v5, v26);
		v28 = (l64(a1)[first(&v5) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v5, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v5) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v5, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			'b6: {
				v40 = 4u32.wrapping_mul(a3);
				v46 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v52 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v54 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
				v55 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v52, v54, 4u32);
				v56 = lo::<2, 4>(v55);
				v58 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v52, add_r(v54, splat(4u32 as u32)), 4u32);
				v59 = lo::<2, 4>(v58);
				v64 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v67 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v64, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v54);
				v69 = clt_r(splat(4u32 as u32), v67);
				v70 = bic_r(v5, v69);
				v71 = bsl_r(v70, v67, splat(4u32 as u32));
				v73 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v75 = ceq_r(v73, splat(0u32 as u32));
				v76 = bic_r(v5, v75);
				v77 = any(&v76);
				if v77 {
					v85 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v73, splat(1u32 as u32))));
					v87 = clt_r(v85, v59);
					v88 = bic_r(v76, v87);
					v90 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v76, a0, v46, bsl_r(v88, v59, v85), 2u32);
					v92 = bsl_r(v76, (lo::<2, 4>(v90)), splat(0u32 as u32));
					v95 = v92;
					break 'b6;
				} else {
					v95 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v97 = add_r(v56, mul_r(splat(2u32 as u32), v73));
			v99 = clt_r(v97, v59);
			v100 = bic_r(v5, v99);
			v102 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v46, bsl_r(v100, v59, v97), 2u32);
			v103 = lo::<2, 4>(v102);
			v105 = add_r(v56, mul_r(splat(2u32 as u32), v71));
			v108 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
			(v110, v111, v112) = (v5, v95, v95);
			'l7: loop {
				'b12: {
					v113 = any(&v110);
					if v113 {
						v154 = clt_r(v111, v103);
						v155 = and_r(v110, v154);
						v156 = any(&v155);
						if v156 {
							v159 = add_r(v105, v111);
							v161 = clt_r(v159, v59);
							v162 = bic_r(v155, v161);
							v164 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v155, a0, v46, bsl_r(v162, v59, v159), 8u32);
							v165 = orr_r(v164, splat64(9259542123273814144u64 as u64));
							v168 = sub64(v165, and_r(v108, splat64(((!9259542123273814144u64)) as u64)));
							v170 = and_r(mvn_r(v164), v108);
							v172 = mvn_r(eor_r(v164, v108));
							v176 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v170, and_r(v172, mvn_r(v168))));
							v177 = sub_r(v103, v111);
							v179 = cge_r(v177, splat(8u32 as u32));
							v180 = bic_r(v155, v179);
							v188 = bsl_w(v180, and_r(v176, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v177), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v176);
							v189 = { let w0 = l64(v188); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v192 = bsl_r(v155, add_r(v112, (lo::<2, 4>(v189))), v112);
							if v156 {
								v196 = bsl_r(v155, add_r(v111, splat(8u32 as u32)), v111);
								(v110, v111, v112) = (v155, v196, v192);
								continue 'l7;
							} else {
								v115 = v192;
								break 'b12;
							}
						} else {
							v115 = v112;
							break 'b12;
						}
					} else {
						v115 = v112;
						break 'b12;
					}
				}
				v120 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v122 = (v40.wrapping_add(16u32) & 31u32);
				v124 = and_r(R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-(((v122 as u32) % 32) as i32))))), splat(15u32 as u32));
				v127 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v71, splat(1u32 as u32))));
				v129 = clt_r(v127, v59);
				v130 = bic_r(v5, v129);
				v132 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v46, bsl_r(v130, v59, v127), 2u32);
				v134 = add_r(v105, (lo::<2, 4>(v132)));
				v136 = add_r(v134, mul_r(v115, v124));
				v138 = clt_r(v136, v59);
				v139 = bic_r(v5, v138);
				v141 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v46, bsl_r(v139, v59, v136), 8u32);
				v143 = cge_r(v124, splat(8u32 as u32));
				v144 = bic_r(v5, v143);
				v145 = (!0u64);
				v151 = and_r(v141, bsl_w(v144, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v124, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v145 as u64)));
				v81 = v151;
				break 'b5;
			}
		} else {
			v79 = i262b5bbf80279374(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v24, v28, v33, a3, a4);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `drop_parts_drop_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idad32ca280028b09(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v122: R<2>;
	let mut v144: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v146: R<2>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v147: u32;
	let mut v167: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v177: u32;
	let mut v182: R<2>;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v202: R<2>;
	let mut v205: R<4>;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v232: i64;
	let mut v233: i32;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(8704);
	v57 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(208384);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v7, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words2(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 7] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			v125 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
			v128 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v128);
			v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v131);
			v133 = (((v125 as u64)) as *const u64).read_unaligned();
			v134 = (v133 as u32);
			v135 = fla((cx.fp as u64).wrapping_add(22016), 5200);
			v136 = ifeefb2d7a83eb95e(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, splat64(v56 as u64), v134, v135);
			v138 = (((v129.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v139 = (v138 as u32);
			(v141, v142, v143) = (v7, a30, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v144 = any(&v141);
					if v144 {
						v150 = clt_r(v142, splat(v139 as u32));
						v151 = and_r(v141, v150);
						v152 = any(&v151);
						if v152 {
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v142));
							v159 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v151, v156), 1);
							v160 = (words2(v136)[first(&v151) & 7] as u32);
							v161 = i331898400ab5eb3e(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v151, v135, v160, v159, 0u64, splat(0u32 as u32), (0i64 as i32));
							v163 = bsl_r(v151, add_r(v143, v161), v143);
							if v152 {
								v167 = bsl_r(v151, add_r(v142, splat(a31 as u32)), v142);
								(v141, v142, v143) = (v151, v167, v163);
								continue 'l14;
							} else {
								v146 = v163;
								break 'b19;
							}
						} else {
							v146 = v143;
							break 'b19;
						}
					} else {
						v146 = v143;
						break 'b19;
					}
				}
				'b24: {
					v147 = if08e4cb8928bc00b(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v146, a30, a31, a27);
					if v86 {
						v170 = a28.wrapping_add(0u64);
						v171 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v85, v132, v147);
						(((v170 as u64)) as *mut u32).write_unaligned(v171);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v177 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v177 == 4294967295u32)) {
					return ;
				} else {
					(v182, v183, v184) = (v7, 0u32, splat(0u32 as u32));
					'l27: loop {
						v185 = any(&v182);
						if v185 {
							v188 = splat(if ((v183 < v139)) { u32::MAX } else { 0 });
							v189 = and_r(v182, v188);
							v190 = any(&v189);
							if v190 {
								'b34: {
									v193 = add_r(splat(v183 as u32), a30);
									v195 = clt_r(v193, splat(v139 as u32));
									v196 = and_r(v189, v195);
									v197 = bic_r(v189, v195);
									v198 = any(&v196);
									if v198 {
										v202 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v193));
										v205 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v196, v202), 1);
										v206 = (words2(v136)[first(&v196) & 7] as u32);
										v207 = i331898400ab5eb3e(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v196, v135, v206, v205, 0u64, splat(0u32 as u32), (0i64 as i32));
										v210 = v207;
										break 'b34;
									} else {
										v210 = splat(v48 as u32);
										break 'b34;
									}
								}
								'b37: {
									v211 = bsl_r(v197, splat(0u32 as u32), v210);
									v212 = fla((cx.fp as u64).wrapping_add(190464), 8);
									v213 = fla((cx.fp as u64).wrapping_add(190720), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v189, v211, a30, a31, a27);
									v215 = fla((cx.fp as u64).wrapping_add(194560), 8);
									cpyb((cx.fp as u64).wrapping_add(190720), (cx.fp as u64).wrapping_add(194560), &v189, 8);
									cpyb((cx.fp as u64).wrapping_add(190464), (cx.fp as u64).wrapping_add(190720), &v189, 8);
									v219 = cne_r(v211, splat(0u32 as u32));
									v220 = and_r(v189, v219);
									v221 = any(&v220);
									if v221 {
										v224 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v193));
										v227 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v220, v224), 1);
										v228 = add_r(splat(v177 as u32), v184);
										v229 = ld_u32(((cx.fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
										v230 = add_r(v228, v229);
										v231 = (cx.fp as u64).wrapping_add(21000);
										v232 = (((v231 as u64)) as *const i64).read_unaligned();
										v233 = (v232 as i32);
										v234 = (words2(v136)[first(&v220) & 7] as u32);
										v235 = i331898400ab5eb3e(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v220, v135, v234, v227, v132, v230, v233);
										break 'b37;
									} else {
										break 'b37;
									}
								}
								v238 = fla((cx.fp as u64).wrapping_add(190468), 8);
								v239 = ld_u32(((cx.fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
								v241 = bsl_r(v189, add_r(v184, v239), v184);
								if v190 {
									v244 = if any(&v189) { v183.wrapping_add(a31) } else { v183 };
									(v182, v183, v184) = (v189, v244, v241);
									continue 'l27;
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
		}
	}
}

/// `atoms_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idad9016da917c4dc(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<2>;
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

/// `wv_xemit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idb14c0939fae482c(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			ic3303a9196824a96(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `sk_vput`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idb674370dd17b410(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v13: R<2>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v36: R<4>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v10); stj_u8(v22, and_r(lo::<2, 4>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v13); stj_u8(v2, and_r(lo::<2, 4>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `wv_row_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idb7b1faccea68cd9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v26: R<2>;
	let mut v40: u32;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	v1 = k;
	v19 = eor_r(splat(2654435769u32 as u32), a9);
	(v21, v22, v23) = (v1, splat(0u32 as u32), v19);
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v30 = add_r(a8, splat(8u32 as u32));
				v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v30), 1);
				v35 = clt_r(v22, v33);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v40 = (words2(v22)[first(&v36) & 7] as u32);
					v41 = i67459dc28d63977d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v36, a0, a1, a2, a3, a4, a5, a6, a7, a8, v40);
					v42 = v41;
					v46 = bsl_r(v36, mul_r(eor_r(v23, (lo::<2, 4>(v42))), splat(2246822519u32 as u32)), v23);
					v51 = bsl_r(v36, mul_r(eor_r(v46, (lo::<2, 4>(shr64(v42, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v23);
					if v37 {
						v55 = bsl_r(v36, add_r(v22, splat(1u32 as u32)), v22);
						(v21, v22, v23) = (v36, v55, v51);
						continue 'l1;
					} else {
						v26 = v51;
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

/// `phase_digests`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idb8052e2fbbaabe4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v2: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: bool;
	let mut v91: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v2 = k;
	v19 = lda_u64(a1, v2);
	v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v2);
	(v23, v24) = (0u32, splat64(0u64 as u64));
	'l1: loop {
		'b4: {
			v27 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v23) as u32), a4);
			v29 = clt_r(add_r(splat(v23 as u32), a4), splat(64u32 as u32));
			v32 = and_r(v29, clt_r(v27, v21));
			v33 = and_r(v2, v32);
			v34 = any(&v33);
			if v34 {
				v41 = lda_u64(a1, v33);
				v43 = lda_u32(add64(a1, splat64(36u64 as u64)), v33);
				v44 = mul_r(splat(4u32 as u32), v27);
				v48 = lda_u32(add64(v41, cat_w(add_r(v43, v44), R([vdupq_n_u32(0); 2]))), v33);
				v49 = ibf91a70004ac28f8(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v33, a0, v48);
				v50 = bsl_w(v33, v49, splat64(0u64 as u64));
				v51 = lda_u64(a1, v33);
				v53 = lda_u32(add64(a1, splat64(40u64 as u64)), v33);
				v57 = lda_u32(add64(v51, cat_w(add_r(v53, v44), R([vdupq_n_u32(0); 2]))), v33);
				v59 = ceq_r(v57, splat(1u32 as u32));
				v60 = bic_r(v33, v59);
				v63 = bsl_w(v33, bsl_w(v60, sub64(splat64(0u64 as u64), v50), v50), splat64(0u64 as u64));
				v66 = v63;
				break 'b4;
			} else {
				v66 = splat64(0u64 as u64);
				break 'b4;
			}
		}
		'b7: {
			v67 = fla((cx.fp as u64).wrapping_add(14848), 16);
			v68 = fla((cx.fp as u64).wrapping_add(15360), 16);
			i9e825af2328fb40c(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v2, v66, a4, a5, a6);
			v70 = fla((cx.fp as u64).wrapping_add(19456), 16);
			cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(19456), &v2, 16);
			cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(15360), &v2, 16);
			if v34 {
				v74 = lda_u64(a2, v33);
				v76 = lda_u32(add64(a2, splat64(8u64 as u64)), v33);
				v80 = add64(v74, cat_w(add_r(v76, mul_r(splat(8u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
				v81 = ld_u64(((cx.fp as u64).wrapping_add(14848)) as *const u8, iota(0), 16);
				sta_u64(v80, v33, add64(v24, v81));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v86 = fla((cx.fp as u64).wrapping_add(14856), 16);
			v87 = ld_u64(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 16);
			v88 = add64(v24, v87);
			v89 = any(&v2);
			if v89 {
				v91 = v23.wrapping_add(a5);
				if v89 {
					if ((v91 < 64u32)) {
						(v23, v24) = (v91, v88);
						continue 'l1;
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
		v37 = ceq_r(a4, splat(0u32 as u32));
		v38 = and_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v99 = lda_u64(a2, v38);
			v101 = lda_u32(add64(a2, splat64(12u64 as u64)), v38);
			sta_u64(add64(v99, cat_w(add_r(v101, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 2]))), v38, v88);
			return ;
		} else {
			return ;
		}
	}
}

/// `ch_next_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idba3e241d524708e(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v27: R<2>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((cx.fp as u64).wrapping_add(8960), 368);
			v20 = (cx.fp as u64).wrapping_add(20736);
			ibb008a732c028f64(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = (cx.fp as u64).wrapping_add(64512);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8960), iota(0), 368), [(v20 as u64); 8], &v1, 368);
			v25 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v15, v30);
							v43 = fla((cx.fp as u64).wrapping_add(40192), 80);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v42);
							v45 = fla((cx.fp as u64).wrapping_add(52224), 80);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v38, 80);
							v47 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, v43, v30, splat(2u32 as u32));
							v48 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v15, v30);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v48);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v38, 80);
							v51 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, v43, v30, splat(3u32 as u32));
							v52 = (!a3);
							if v52 {
								v55 = lt64s(splat64(a4 as u64), v47);
								v56 = eq64(splat64(a4 as u64), v47);
								v61 = bsl_r(v38, ceq_r(orr_r(v55, and_r(v56, lt64s(splat64(a5 as u64), v51))), R([vdupq_n_u32(0); 2])), splat(if v52 { u32::MAX } else { 0 }));
								v64 = v61;
								break 'b11;
							} else {
								v64 = splat(if v52 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v65 = v64;
							v66 = and_r(v38, v65);
							v67 = bic_r(v38, v66);
							v68 = any(&v67);
							if v68 {
								'b17: {
									v70 = ceq_r(v31, splat(4294967295u32 as u32));
									v71 = v70;
									v72 = bic_r(v67, v71);
									v73 = any(&v72);
									if v73 {
										v80 = lt64s(v47, v32);
										v81 = eq64(v47, v32);
										v85 = bsl_r(v72, orr_r(v80, and_r(v81, lt64s(v51, v33))), v70);
										v88 = v85;
										break 'b17;
									} else {
										v88 = v70;
										break 'b17;
									}
								}
								v89 = v88;
								v90 = and_r(v67, v89);
								v91 = bsl_r(v90, v30, v31);
								v92 = bsl_w(v90, v47, v32);
								v93 = bsl_w(v90, v51, v33);
								(v76, v77, v78) = (v91, v92, v93);
								break 'b16;
							} else {
								(v76, v77, v78) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v95 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v96 = bsl_r(v38, v95, v30);
							(v29, v30, v31, v32, v33) = (v38, v96, v76, v77, v78);
							continue 'l4;
						} else {
							v27 = v76;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `ch_reads_none`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idbc3a17b39b1c668(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	'b3: {
		v2 = k;
		v6 = (((a0.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v8 = eq64(a1, splat64(((v6 as i64)) as u64));
		v9 = v8;
		v10 = bic_r(v2, v9);
		v11 = any(&v10);
		if v11 {
			v14 = (((a0.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v17 = bsl_r(v10, eq64(a1, splat64(((v14 as i64)) as u64)), v8);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v8;
			break 'b3;
		}
	}
	return v20;
}

/// `seq_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idbcdedb253cad107(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v7: i64;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	'b5: {
		v0 = k;
		v7 = 0i64;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i4a70cf9c438eefa4(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2);
				v20 = lda_u32(a1, v0);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v0, v22);
				v24 = bic_r(v0, v22);
				v25 = any(&v23);
				if v25 {
					v31 = add64(a1, splat64(8u64 as u64));
					v32 = lda_u32(v31, v23);
					v33 = lda_u32(v31, v23);
					v35 = i11ab66068b8845ce(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, a0, a1, a2, cge_r(v33, splat(3u32 as u32)));
					v36 = i7cfad3b4ed3a4bc8(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, v32, v19, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = bsl_w(v24, v19, v39);
			v29 = v40;
			break 'b5;
		} else {
			v27 = icf0e32ebaf69cbd9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `delta_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idbcea5fda0a4eb3e(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, splat(a1 as u32), splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i4862526078395e82(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, v32);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `probe_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idbd1402f3c2dc0ea(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v44: u32;
	let mut v45: bool;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v59: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u64;
	let mut v74: u32;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v97: u32;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v175: R<2>;
	let mut v172: u32;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v111: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v176: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v195: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v343: u32;
	let mut v122: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v225: u32;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: u64;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v134: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v327: u32;
	let mut v328: u32;
	let mut v246: u32;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: u64;
	let mut v279: R<2>;
	let mut v285: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v288: R<2>;
	let mut v291: u32;
	let mut v293: u32;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v301: u64;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v312: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: u64;
	let mut v324: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v20 = 0u32;
	(v31, v32, v33) = (v2, v4, splat(v20 as u32));
	'l1: loop {
		(v35, v36, v37) = (v31, v32, v33);
		'l2: loop {
			'b7: {
				v38 = any(&v35);
				if v38 {
					'b8: {
						v44 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v45 = (v44 == 3u32);
						if v45 {
							v49 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v51 = bsl_r(v35, splat(if ((v49 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v54 = v51;
							break 'b8;
						} else {
							v54 = splat(if v45 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v55 = v54;
					v56 = and_r(v35, v55);
					v57 = any(&v56);
					if v57 {
						'b23: {
							v59 = a0.wrapping_add(328u64);
							v60 = (((v59 as u64)) as *const u32).read_unaligned();
							v61 = v60.wrapping_sub(1u32);
							v62 = a0.wrapping_add(184u64);
							v64 = (((v62.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v65 = v64.wrapping_add(v61);
							v66 = (((v62 as u64)) as *const u64).read_unaligned();
							v68 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v74 = (((v66.wrapping_add(((v68.wrapping_add(((4u32.wrapping_mul(v61) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v59 as u64)) as *mut u32).write_unaligned(v74);
							v77 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v78 = ie2c59c294d2eab5d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v56, a0, v62, v65, v77);
							v79 = cne_r(v78, splat((0i64 as i32) as u32));
							v80 = v79;
							v81 = bic_r(v56, v80);
							v82 = any(&v81);
							if v82 {
								v85 = ib2ccd270b518bf25(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v81, a0, v62, v65);
								v86 = bsl_r(v81, v85, v79);
								v89 = v86;
								break 'b23;
							} else {
								v89 = v79;
								break 'b23;
							}
						}
						'b35: {
							v90 = v89;
							v91 = and_r(v56, v90);
							v92 = bic_r(v56, v91);
							v93 = bic_r(v92, v36);
							v94 = any(&v93);
							if v94 {
								'b43: {
									v97 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v99 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v100 = i38b86c3324cafb42(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v93, a0, v97, v99, v62, v65);
									v101 = v100;
									v102 = and_r(v93, v101);
									v103 = any(&v102);
									if v103 {
										'b48: {
											v111 = (((v62.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v111 != 0u64)) {
												{ let b = bits(&v102); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v111.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v125 = bsl_r(v102, splat(v65 as u32), v37);
										v126 = orr_r(v36, v102);
										(v115, v116) = (v126, v125);
										break 'b43;
									} else {
										(v115, v116) = (v36, v37);
										break 'b43;
									}
								}
								v117 = bic_r(v93, v91);
								v118 = bic_r(v117, v115);
								v119 = any(&v118);
								if v119 {
									v129 = (((v62.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v129 != 0u64)) {
										{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v106, v107) = (v115, v116);
										break 'b35;
									} else {
										(v106, v107) = (v115, v116);
										break 'b35;
									}
								} else {
									(v106, v107) = (v115, v116);
									break 'b35;
								}
							} else {
								(v106, v107) = (v36, v37);
								break 'b35;
							}
						}
						v108 = bic_r(v56, v106);
						(v35, v36, v37) = (v108, v106, v107);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v40 = bic_r(v31, v36);
				v41 = any(&v40);
				if v41 {
					'b20: {
						if v41 {
							v156 = a0.wrapping_add(328u64);
							v157 = (((v156 as u64)) as *const u32).read_unaligned();
							v158 = a0.wrapping_add(332u64);
							v159 = (((v158 as u64)) as *const u32).read_unaligned();
							if ((v157 < v159)) {
								(v144, v145, v146) = (v40, v36, v37);
								'l24: loop {
									'b36: {
										v147 = a0.wrapping_add(320u64);
										v148 = (((base_on(&v144, (v147 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v148 == 1u32)) {
											v166 = (((base_on(&v144, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v168 = (((base_on(&v144, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v169 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
											v170 = i15e823d6cb53f30d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v144, v166, 0u32, v168, v169);
											v175 = splat(v170 as u32);
											break 'b36;
										} else {
											v172 = (((base_on(&v144, (v147 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v172 == 4u32)) {
												v195 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
												v197 = (((base_on(&v144, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
												v199 = (((base_on(&v144, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v204 = (((base_on(&v144, (v197.wrapping_add(((v199.wrapping_add(4u32.wrapping_mul(v195)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v175 = splat(v204 as u32);
												break 'b36;
											} else {
												v206 = (((base_on(&v144, (v147 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v206 == 5u32)) {
													v209 = a0.wrapping_add(184u64);
													v211 = (((base_on(&v144, (v209.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
													v213 = (((base_on(&v144, (v209.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
													v215 = (((base_on(&v144, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v217 = v213.wrapping_add(((v215 as u64)));
													v218 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
													v219 = id4c560c1ec0cf16e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v144, v217, v218);
													v221 = add_r(splat(v211 as u32), (lo::<2, 4>(v219)));
													v175 = v221;
													break 'b36;
												} else {
													v223 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
													v175 = splat(v223 as u32);
													break 'b36;
												}
											}
										}
									}
									'b53: {
										v176 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v144) { (((v156 as u64)) as *mut u32).write_unaligned(v176.wrapping_add(1u32)); }
										v179 = a0.wrapping_add(184u64);
										v181 = (((base_on(&v144, (v179.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v182 = clt_r(v175, splat(v181 as u32));
										v183 = v182;
										v184 = bic_r(v144, v183);
										v186 = (((base_on(&v184, (v179.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v189 = orr_r(v182, cge_r(v175, splat(v186 as u32)));
										v190 = and_r(v144, v189);
										v191 = bic_r(v144, v190);
										v192 = bic_r(v191, v145);
										v193 = any(&v192);
										if v193 {
											'b56: {
												v225 = (((v147 as u64)) as *const u32).read_unaligned();
												v226 = (v225 == 0u32);
												if v226 {
													v235 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v236 = i2f205ec9e46c1241(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v192, a0, v179, v175, v235);
													v238 = bsl_r(v192, cne_r(v236, splat((0i64 as i32) as u32)), splat(if v226 { u32::MAX } else { 0 }));
													v241 = v238;
													break 'b56;
												} else {
													v241 = splat(if v226 { u32::MAX } else { 0 });
													break 'b56;
												}
											}
											'b63: {
												v242 = v241;
												v243 = and_r(v192, v242);
												v244 = any(&v243);
												if v244 {
													v246 = (((v158 as u64)) as *const u32).read_unaligned();
													(((v156 as u64)) as *mut u32).write_unaligned(v246);
													v248 = orr_r(v190, v243);
													v251 = v248;
													break 'b63;
												} else {
													v251 = v190;
													break 'b63;
												}
											}
											v252 = bic_r(v192, v251);
											v253 = bic_r(v252, v145);
											v254 = any(&v253);
											if v254 {
												'b68: {
													v257 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v258 = i2f205ec9e46c1241(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v253, a0, v179, v175, v257);
													v259 = cne_r(v258, splat((0i64 as i32) as u32));
													v260 = v259;
													v261 = bic_r(v253, v260);
													v262 = any(&v261);
													if v262 {
														v265 = i8689bc3e2419a2df(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v261, a0, v179, v175);
														v266 = bsl_r(v261, v265, v259);
														v269 = v266;
														break 'b68;
													} else {
														v269 = v259;
														break 'b68;
													}
												}
												'b73: {
													v270 = v269;
													v271 = and_r(v253, v270);
													v272 = any(&v271);
													if v272 {
														'b74: {
															v275 = (((v179.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v275 != 0u64)) {
																{ let b = bits(&v271); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v275.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b74;
															} else {
																break 'b74;
															}
														}
														v288 = orr_r(v251, v271);
														v279 = v288;
														break 'b73;
													} else {
														v279 = v251;
														break 'b73;
													}
												}
												v280 = bic_r(v253, v279);
												v281 = bic_r(v280, v145);
												v282 = any(&v281);
												if v282 {
													'b81: {
														v291 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v293 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v294 = ib6b407559973e174(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v281, a0, v291, v293, v179, v175);
														v295 = v294;
														v296 = and_r(v281, v295);
														v297 = any(&v296);
														if v297 {
															'b82: {
																v301 = (((v179.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v301 != 0u64)) {
																	{ let b = bits(&v296); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v301.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b82;
																} else {
																	break 'b82;
																}
															}
															v315 = bsl_r(v296, v175, v146);
															v316 = orr_r(v145, v296);
															(v305, v306) = (v316, v315);
															break 'b81;
														} else {
															(v305, v306) = (v145, v146);
															break 'b81;
														}
													}
													v307 = bic_r(v281, v279);
													v308 = bic_r(v307, v305);
													v309 = any(&v308);
													if v309 {
														v319 = (((v179.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v319 != 0u64)) {
															{ let b = bits(&v308); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v319.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v229, v230) = (v305, v306);
															break 'b53;
														} else {
															(v229, v230) = (v305, v306);
															break 'b53;
														}
													} else {
														(v229, v230) = (v305, v306);
														break 'b53;
													}
												} else {
													(v229, v230) = (v145, v146);
													break 'b53;
												}
											} else {
												(v229, v230) = (v145, v146);
												break 'b53;
											}
										} else {
											(v229, v230) = (v145, v146);
											break 'b53;
										}
									}
									v231 = bic_r(v144, v229);
									v232 = any(&v231);
									if v232 {
										v327 = (((v156 as u64)) as *const u32).read_unaligned();
										v328 = (((v158 as u64)) as *const u32).read_unaligned();
										if ((v327 < v328)) {
											(v144, v145, v146) = (v231, v229, v230);
											continue 'l24;
										} else {
											(v151, v152) = (v229, v230);
											break 'b20;
										}
									} else {
										(v151, v152) = (v229, v230);
										break 'b20;
									}
								}
							} else {
								(v151, v152) = (v36, v37);
								break 'b20;
							}
						} else {
							(v151, v152) = (v36, v37);
							break 'b20;
						}
					}
					v153 = bic_r(v40, v151);
					v154 = any(&v153);
					if v154 {
						v334 = a0.wrapping_add(316u64);
						v335 = (((v334 as u64)) as *const u32).read_unaligned();
						if ((v335 == 4294967295u32)) {
							v339 = bsl_r(v153, splat(4294967295u32 as u32), v152);
							v340 = orr_r(v151, v153);
							(v139, v140) = (v340, v339);
							break 'b15;
						} else {
							if v154 {
								v343 = (((v334 as u64)) as *const u32).read_unaligned();
								i036404954860aa53(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v153, a0, v343);
								(v139, v140) = (v151, v152);
								break 'b15;
							} else {
								(v139, v140) = (v151, v152);
								break 'b15;
							}
						}
					} else {
						(v139, v140) = (v151, v152);
						break 'b15;
					}
				} else {
					(v139, v140) = (v36, v37);
					break 'b15;
				}
			}
			v141 = bic_r(v31, v139);
			v142 = any(&v141);
			if v142 {
				(v31, v32, v33) = (v141, v139, v140);
				continue 'l1;
			} else {
				return v140;
			}
		}
	}
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idbdf029f8e08e235(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v65 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}


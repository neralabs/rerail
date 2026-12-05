//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_tape_parent`, called.
pub(super) unsafe fn i8bc56c46371154e7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i626585b792511a79(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i62f39eadaca80d8d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wave_seed_seed_inner`, called.
pub(super) unsafe fn i8bd29c861a5852eb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v16: R<2>;
	let mut v46: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u32;
	let mut v141: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v164: u32;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v238: bool;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v192: u32;
	let mut v193: R<2>;
	let mut v195: u32;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v202: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v221: bool;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	v16 = k;
	v46 = 0u32;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 39936);
	{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v16)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v16)] as *const u8, (v65 as u64) as *mut u8, 176); }
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v16, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v16, v110);
		v112 = bic_r(v16, v111);
		v113 = any(&v112);
		if v113 {
			'b13: {
				v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v112, v65, v125);
				v128 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v112, v65, v128);
				v131 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v112, v65, v131);
				v134 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = v132.wrapping_add(324u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = (((v135 as u64)) as *const u32).read_unaligned();
				v141 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v137 as u32), v93), splat(0u32 as u32))));
				if ((v134 == 0u32)) {
					v146 = (((v126.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v147 = bsl_r(v112, { let w0 = words2(v93); let w1 = words2(splat(v146 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v149 = (((v126.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v151 = add_r(splat(v149 as u32), mul_r(splat(4u32 as u32), v147));
					v154 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v112, v151), 1);
					v155 = bsl_r(v112, { let w0 = words2(v93); let w1 = words2(splat(v146 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					(v159, v160, v161) = (v154, v155, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v134 == 1u32)) {
						v164 = (((v126.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v166 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v93));
						v169 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v112, v166), 1);
						(v159, v160, v161) = (v169, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v134 == 2u32)) {
							v174 = (((v129.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v176 = splat(if ((v174 == 1u32)) { u32::MAX } else { 0 });
							v177 = and_r(v112, v176);
							v178 = bic_r(v112, v176);
							v180 = (((base_on(&v177, (v126.wrapping_add(536u64) as u64)) as u64)) as *const u32).read_unaligned();
							v182 = add_r(bsl_r(v178, splat(0u32 as u32), splat(v180 as u32)), v93);
							v184 = (((v126.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v186 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), v182));
							v189 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v112, v186), 1);
							(v159, v160, v161) = (v189, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b26: {
								v192 = (((v126.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v193 = bsl_r(v112, { let w0 = words2(v93); let w1 = words2(splat(v192 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
								v195 = (((v126.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v197 = add_r(splat(v195 as u32), mul_r(splat(4u32 as u32), v193));
								v200 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v112, v197), 1);
								v202 = (((v129.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v204 = splat(if ((v202 != 0u32)) { u32::MAX } else { 0 });
								v205 = and_r(v112, v204);
								v206 = bic_r(v112, v204);
								v207 = any(&v205);
								if v207 {
									v210 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v205, v65, v210);
									v214 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v205, { let w0 = words2(v93); let w1 = words2(splat(v192 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
									v217 = ld_u32((0u64.wrapping_add((v211 as u64))) as *const u8, ix_on(v205, v214), 1);
									v220 = v217;
									break 'b26;
								} else {
									v220 = splat(v46 as u32);
									break 'b26;
								}
							}
							'b33: {
								v221 = any(&v206);
								if v221 {
									v224 = bsl_r(v206, bsl_r(v206, { let w0 = words2(v93); let w1 = words2(splat(v192 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v220);
									v227 = v224;
									break 'b33;
								} else {
									v227 = v220;
									break 'b33;
								}
							}
							v231 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v227), splat(1u32 as u32))));
							v234 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v112, v231), 1);
							(v159, v160, v161) = (v200, v227, v234);
							break 'b13;
						}
					}
				}
			}
			(v236, v237) = (v112, splat(0u32 as u32));
			'l16: loop {
				'b25: {
					v238 = any(&v236);
					if v238 {
						v258 = clt_r(v237, splat(v136 as u32));
						v259 = and_r(v236, v258);
						v260 = any(&v259);
						if v260 {
							v264 = add_r(v141, mul_r(splat(4u32 as u32), v237));
							{ let i = words2(v264); stj_u32(v259, splat(0u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v268 = bic_r(v259, v111);
							v269 = any(&v268);
							if v269 {
								v273 = bsl_r(v268, add_r(v237, splat(1u32 as u32)), v237);
								(v236, v237) = (v268, v273);
								continue 'l16;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					} else {
						break 'b25;
					}
				}
				v240 = add_r(v141, splat(0u32 as u32));
				{ let i = words2(v240); stj_u32(v112, v159, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v244 = add_r(v141, splat(4u32 as u32));
				{ let i = words2(v244); stj_u32(v112, v160, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v248 = add_r(v141, splat(8u32 as u32));
				{ let i = words2(v248); stj_u32(v112, splat(1u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v253 = splat(if ((v136 > 4u32)) { u32::MAX } else { 0 });
				v254 = and_r(v112, v253);
				v255 = any(&v254);
				if v255 {
					v276 = add_r(v141, splat(16u32 as u32));
					{ let i = words2(v276); stj_u32(v254, v161, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `src_diff`, called.
pub(super) unsafe fn i8bd5728d44a4bf8c(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: i32;
	let mut v11: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v36: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	'b3: {
		v2 = k;
		v7 = 0i32;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((v11 != 0u64)) {
			v15 = (((v11.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
			v16 = mul_r(splat(4u32 as u32), a1);
			v21 = ld_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v2, v16), 1);
			v36 = v21;
			break 'b3;
		} else {
			v23 = fla(cx.fp as u64 + 7424, 80);
			v24 = fla(cx.fp as u64 + 6912, 4);
			v25 = fla(cx.fp as u64 + 7168, 1);
			v26 = fla(cx.fp as u64 + 9984, 80);
			i1fed7cd3ce0c76e9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v2, splat64(a0 as u64), a1, v24, v25);
			v28 = fla(cx.fp as u64 + 29184, 80);
			cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 29184), &v2, 80);
			cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 9984), &v2, 80);
			v31 = cne_r(ld_u8(((cx.fp as u64 + 7168)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
			v32 = v31;
			v33 = bic_r(v2, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v38 = fla(cx.fp as u64 + 7488, 80);
					v39 = cne_r(ld_u8(((cx.fp as u64 + 7488)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v40 = v39;
					v41 = and_r(v33, v40);
					v42 = bic_r(v33, v40);
					v43 = any(&v41);
					if v43 {
						v46 = ld_u64(((cx.fp as u64 + 7424)) as *const u8, iota(0), 80);
						v47 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 6912)) as *const u32).add(4 * r))));
						v48 = fla(cx.fp as u64 + 7468, 80);
						v49 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
						v50 = sub_r(v47, v49);
						v52 = lda_u64(add64(v46, splat64(600u64 as u64)), v41);
						v58 = lda_u32(add64(v46, add64(v52, cat_w(mul_r(splat(4u32 as u32), v50), R([vdupq_n_u32(0); 2])))), v41);
						v61 = v58;
						break 'b8;
					} else {
						v61 = splat(v7 as u32);
						break 'b8;
					}
				}
				v63 = bsl_r(v33, bsl_r(v42, splat((1i64 as i32) as u32), v61), splat((-1i64 as i32) as u32));
				v36 = v63;
				break 'b3;
			} else {
				v36 = splat((-1i64 as i32) as u32);
				break 'b3;
			}
		}
	}
	return v36;
}

/// `ch_measure`, called.
pub(super) unsafe fn i8c10b402fa0d1896(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v4: R<2>;
	let mut v16: i64;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v138: R<4>;
	let mut v142: R<4>;
	let mut v206: i64;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	v4 = k;
	v16 = 0i64;
	v26 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v28 = add64(a1, cat_w(v26, R([vdupq_n_u32(0); 2])));
	sta_u32(v28, v4, splat(0u32 as u32));
	v32 = add64(a1, cat_w(add_r(v26, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
	sta_u32(v32, v4, splat(0u32 as u32));
	v36 = add64(a1, cat_w(add_r(v26, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
	sta_u32(v36, v4, splat(0u32 as u32));
	v40 = add64(a1, cat_w(add_r(v26, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
	sta_u32(v40, v4, splat(0u32 as u32));
	v42 = i34f3ae61bb6b8b08(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v44 = ceq_r(v42, splat(4294967295u32 as u32));
	v45 = and_r(v4, v44);
	v46 = bic_r(v4, v45);
	v47 = any(&v46);
	if v47 {
		'b5: {
			v49 = add64(a0, splat64(176u64 as u64));
			v50 = lda_u32(v49, v46);
			v51 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v46, a0, v50, a2);
			v52 = fla(cx.fp as u64 + 18176, 80);
			v53 = (l64(a0)[first(&v46)] as u64);
			v55 = eq64(a0, splat64(v53 as u64));
			v56 = bic_r(v46, v55);
			v57 = any(&v56);
			if v57 {
				i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v46, a0, v51);
				v61 = fla(cx.fp as u64 + 30208, 80);
				cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 30208), &v46, 80);
				break 'b5;
			} else {
				i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v46, v53, v51);
				v65 = fla(cx.fp as u64 + 30208, 80);
				cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 30208), &v46, 80);
				break 'b5;
			}
		}
		'b8: {
			v68 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v46, v52, a2, splat(0u32 as u32));
			v69 = lda_u32(v49, v46);
			v70 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v46, a0, v69, a2);
			if v57 {
				i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v46, a0, v70);
				v73 = fla(cx.fp as u64 + 30208, 80);
				cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 30208), &v46, 80);
				break 'b8;
			} else {
				i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v46, v53, v70);
				v77 = fla(cx.fp as u64 + 30208, 80);
				cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 30208), &v46, 80);
				break 'b8;
			}
		}
		v80 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v46, v52, a2, splat(1u32 as u32));
		v81 = i4630fa32c93c56b8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, a1, v68, v80);
		v82 = i44061156e1680c75(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, v68, v80, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
		(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96) = (v46, v82, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat64(v16 as u64), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v97 = any(&v84);
				if v97 {
					v106 = cne_r(v85, splat(4294967295u32 as u32));
					v107 = and_r(v84, v106);
					v108 = any(&v107);
					if v108 {
						'b19: {
							v111 = ie1907edaaddceec1(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v107, a0, v85);
							v112 = bsl_w(v107, v111, v86);
							v113 = i683bb328a00336d4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v107, a0, v85);
							v114 = bsl_w(v107, v113, v87);
							v115 = bsl_r(v107, splat(if false { u32::MAX } else { 0 }), v88);
							v116 = ib7fe1752a53fe684(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v107, a0, v68, v80, v112, v114);
							v118 = bsl_r(v107, add_r(v89, splat(1u32 as u32)), v89);
							v120 = bsl_r(v107, add_r(v90, v116), v90);
							v121 = cgt_r(v116, splat(16u32 as u32));
							v124 = and_r(v121, ceq_r(v91, splat(0u32 as u32)));
							v125 = and_r(v107, v124);
							v126 = bsl_r(v125, splat(2u32 as u32), v91);
							v127 = add64(a0, splat64(180u64 as u64));
							v128 = lda_u32(v127, v107);
							v129 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v107, a0, v128, v85);
							v130 = (l64(a0)[first(&v107)] as u64);
							v132 = eq64(a0, splat64(v130 as u64));
							v133 = bic_r(v107, v132);
							v134 = any(&v133);
							if v134 {
								i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v107, a0, v129);
								v138 = fla(cx.fp as u64 + 30208, 80);
								cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 30208), &v107, 80);
								break 'b19;
							} else {
								i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v107, v130, v129);
								v142 = fla(cx.fp as u64 + 30208, 80);
								cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 30208), &v107, 80);
								break 'b19;
							}
						}
						'b27: {
							v145 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v107, v52, v85, splat(4u32 as u32));
							v146 = bsl_w(v107, v145, v92);
							v148 = lda_u32(add64(a1, splat64(412u64 as u64)), v107);
							v150 = bsl_w(v107, cat_w(v148, R([vdupq_n_u32(0); 2])), v93);
							v152 = eq64(v146, v150);
							v153 = and_r(v107, v152);
							v154 = bic_r(v107, v153);
							v155 = bic_r(v154, v45);
							v156 = any(&v155);
							if v156 {
								'b30: {
									v159 = bsl_r(v155, add_r(v94, splat(1u32 as u32)), v94);
									v160 = lda_u32(v127, v155);
									v161 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v155, a0, v160, v85);
									v162 = (l64(a0)[first(&v155)] as u64);
									v164 = eq64(a0, splat64(v162 as u64));
									v165 = bic_r(v155, v164);
									v166 = any(&v165);
									if v166 {
										i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v155, a0, v161);
										v177 = fla(cx.fp as u64 + 30208, 80);
										cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 30208), &v155, 80);
										break 'b30;
									} else {
										i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v155, v162, v161);
										v181 = fla(cx.fp as u64 + 30208, 80);
										cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 30208), &v155, 80);
										break 'b30;
									}
								}
								v184 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v155, v52, v85, splat(5u32 as u32));
								v185 = bsl_w(v155, v184, v95);
								v186 = i71158c144c92c19e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a1, v185, v116);
								v188 = ceq_r(v186, splat(4294967295u32 as u32));
								v189 = and_r(v155, v188);
								v190 = bic_r(v155, v188);
								v192 = bsl_r(v189, add_r(v96, splat(1u32 as u32)), v96);
								v193 = ceq_r(v81, R([vdupq_n_u32(0); 2]));
								v195 = and_r(v193, cne_r(v186, splat(6u32 as u32)));
								v198 = and_r(v195, ceq_r(v126, splat(0u32 as u32)));
								v199 = and_r(v190, v198);
								v200 = bsl_r(v199, splat(3u32 as u32), v126);
								(v169, v170, v171, v172) = (v200, v159, v185, v192);
								break 'b27;
							} else {
								(v169, v170, v171, v172) = (v126, v94, v95, v96);
								break 'b27;
							}
						}
						v173 = bic_r(v107, v45);
						v174 = any(&v173);
						if v174 {
							v202 = i44061156e1680c75(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v173, a0, v68, v80, v115, v112, v114);
							v203 = bsl_r(v173, v202, v85);
							(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96) = (v173, v203, v112, v114, v115, v118, v120, v169, v146, v150, v170, v171, v172);
							continue 'l9;
						} else {
							(v99, v100, v101, v102, v103) = (v118, v169, v120, v170, v172);
							break 'b14;
						}
					} else {
						(v99, v100, v101, v102, v103) = (v89, v91, v90, v94, v96);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102, v103) = (v89, v91, v90, v94, v96);
					break 'b14;
				}
			}
			if v47 {
				'b24: {
					v206 = ((-1i64 as i32) as i64);
					v207 = ib7fe1752a53fe684(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, v68, v80, splat64(v206 as u64), splat64(v206 as u64));
					v209 = cgt_r(v99, splat(64u32 as u32));
					v210 = and_r(v46, v209);
					v211 = bic_r(v46, v209);
					v212 = bsl_r(v210, splat(1u32 as u32), v100);
					v213 = cgt_r(v207, splat(16u32 as u32));
					v216 = and_r(v213, ceq_r(v212, splat(0u32 as u32)));
					v217 = and_r(v211, v216);
					v218 = bsl_r(v217, splat(2u32 as u32), v212);
					v220 = cne_r(v218, splat(0u32 as u32));
					v221 = and_r(v46, v220);
					v222 = any(&v221);
					if v222 {
						sta_u32(v40, v221, v218);
						v226 = orr_r(v45, v221);
						v229 = v226;
						break 'b24;
					} else {
						v229 = v45;
						break 'b24;
					}
				}
				v230 = bic_r(v46, v229);
				v231 = any(&v230);
				if v231 {
					v233 = v81;
					v234 = bic_r(v230, v233);
					v236 = add_r(v99, bsl_r(v234, splat(1u32 as u32), splat(0u32 as u32)));
					v239 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v236, splat(1u32 as u32))));
					sta_u32(v28, v230, add_r(v239, mul_r(splat(4u32 as u32), add_r(v101, v207))));
					sta_u32(v32, v230, bsl_r(v234, add_r(splat(2u32 as u32), v102), splat(1u32 as u32)));
					sta_u32(v36, v230, orr_r(v236, R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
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

/// `state_has`, called.
pub(super) unsafe fn i8c8f1ad272c390e0(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<4>;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla(cx.fp as u64 + 13568, 352);
				v13 = fla(cx.fp as u64 + 24832, 352);
				if v10 {
					id836e1564423a6d6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, a0, splat(a1 as u32), a2, a3);
					v20 = fla(cx.fp as u64 + 66048, 352);
					cpyb((cx.fp as u64 + 24832), (cx.fp as u64 + 66048), &v0, 352);
					break 'b6;
				} else {
					i4ed09a5e4418fb86(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v6, a1, a2, a3);
					v24 = fla(cx.fp as u64 + 66048, 352);
					cpyb((cx.fp as u64 + 24832), (cx.fp as u64 + 66048), &v0, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64 + 13568), (cx.fp as u64 + 24832), &v0, 352);
			v28 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v12);
			v29 = cne_r(v28, splat(4294967295u32 as u32));
			v17 = v29;
			break 'b5;
		} else {
			v15 = i936be0309267f067(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1, a2, a3);
			v17 = v15;
			break 'b5;
		}
	}
	return v17;
}

/// `wave_join_scan_items_inner`, called.
pub(super) unsafe fn i8c95a1f79b447436(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `shape_ix_key`, called.
pub(super) unsafe fn i8d13937e45f0f3db(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v29: u32;
	let mut v31: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<4>;
	let mut v50: R<2>;
	let mut v56: R<2>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, splat(0u32 as u32));
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(v34, v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, mul64(cat_w(v34, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v50 = lda_u8(add64(a0, cat_w(add_r(splat(v23.wrapping_add(8u32) as u32), v34), R([vdupq_n_u32(0); 2]))), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v56 = bsl_r(v39, add_r(v34, splat(1u32 as u32)), v34);
							(v33, v34) = (v39, v56);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = i0143bb682166a169(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `enc_forms`, called.
pub(super) unsafe fn i8d21c0addb9fc3f2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = ib277e25f142f5ed5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = ib77c9eae1029ec0f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn i8d2b5ca2bb1c90d1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v14 as u32), splat(1u32 as u32));
			v18 = lo::<2, 4>(v16);
			v19 = i6229144da768993e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, a2, v18);
			v20 = (cx.fp as u64 + 14592);
			i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
			v22 = fla(cx.fp as u64 + 26624, 80);
			{ let f = at((cx.fp as u64 + 26624), iota(0), 80); core::ptr::copy(f[first(&v1)] as *const u8, (v20 as u64) as *mut u8, 80); }
			v24 = ie3e0c57619ec52da(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, a5);
			i930a3cf9add95bf9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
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

/// `probe_of_cols`, called.
pub(super) unsafe fn i8d47c694be2cc770(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<4>, a5: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 352);
	v8 = fla(cx.fp as u64 + 18176, 352);
	i8267b0ce0565af18(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = fla(cx.fp as u64 + 58368, 352);
	cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
	cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v0, 352);
	v13 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words2(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words2(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words2(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v0, 352);
	return ;
}

/// `ic_get`, called.
pub(super) unsafe fn i8d5e749cd19053fb(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v17: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<4>;
	let mut v44: u64;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: R<4>;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v77: R<4>;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v160: R<4>;
	let mut v155: u64;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: R<2>;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v231: u64;
	let mut v232: R<4>;
	let mut v233: u64;
	let mut v234: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v94: u64;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: R<4>;
	let mut v165: i64;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v173: R<4>;
	let mut v177: R<4>;
	let mut v179: i64;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v207: R<4>;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v260: R<4>;
	let mut v261: u64;
	let mut v263: R<4>;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v368: R<4>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: R<4>;
	let mut v374: u64;
	let mut v377: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v143: R<4>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v286: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v297: u64;
	let mut v298: R<4>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v303: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v314: R<4>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v326: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v338: R<4>;
	let mut v340: u64;
	let mut v343: u64;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v404: R<4>;
	let mut v406: u64;
	let mut v409: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = cat_w(a1, R([vdupq_n_u32(0); 2]));
					v46 = (v32 as u64);
					v47 = mul64(v45, splat64(v46 as u64));
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = lo::<2, 4>(shr64(v47, (6u64 as u32) % 64));
				v59 = lo::<2, 4>(and_r(v47, splat64(63u64 as u64)));
				v60 = mul_r(splat(8u32 as u32), v57);
				v63 = ld_u64((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v60), 1);
				v64 = add_r(v60, splat(8u32 as u32));
				v67 = ld_u64((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v64), 1);
				v69 = shrv64(v63, and_r(lo::<2, 4>(cat_w(v59, R([vdupq_n_u32(0); 2]))), splat(63)));
				v70 = shl64(v67, (1u64 as u32) % 64);
				v77 = add64(splat64(v36 as u64), and_r(orr_r(v69, shlv64(v70, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v59), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v55 as u64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = i72aba71fea4cf335(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, splat64(a0 as u64), v108);
									v111 = cle_r(v109, a1);
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 2]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<2, 4>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<2, 4>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<2, 4>(cat_w(v125, R([vdupq_n_u32(0); 2]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = splat64(0u64 as u64);
								break 'b25;
							} else {
								'b34: {
									v155 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v156 = cat_w(a1, R([vdupq_n_u32(0); 2]));
									v157 = (v32 as u64);
									v158 = mul64(v156, splat64(v157 as u64));
									if v150 {
										v187 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b34;
										} else {
											v212 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b34;
										}
									}
								}
								v189 = lo::<2, 4>(shr64(v158, (6u64 as u32) % 64));
								v191 = lo::<2, 4>(and_r(v158, splat64(63u64 as u64)));
								v192 = mul_r(splat(8u32 as u32), v189);
								v195 = ld_u64((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v192), 1);
								v196 = add_r(v192, splat(8u32 as u32));
								v199 = ld_u64((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v196), 1);
								v201 = shrv64(v195, and_r(lo::<2, 4>(cat_w(v191, R([vdupq_n_u32(0); 2]))), splat(63)));
								v202 = shl64(v199, (1u64 as u32) % 64);
								v207 = and_r(orr_r(v201, shlv64(v202, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v191), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v187 as u64));
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v165 = (v163 as i64);
						v168 = mul64(v164, splat64(((((v165 as u32)) as u64)) as u64));
						v169 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v173 = shl64(mul64(v169, splat64(v165.wrapping_shr((32i64 as i64) as u32) as u64)), (16u64 as u32) % 64);
						v177 = add64(splat64(v36 as u64), add64(v173, shr64(v168, (16u64 as u32) % 64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = add64(v177, splat64(v179 as u64));
						v182 = add64(v180, v160);
						v42 = v182;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v215 = (v214 as u64);
								v216 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = cat_w(v216, R([vdupq_n_u32(0); 2]));
								v228 = mul64(v227, splat64(v220 as u64));
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b37;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b37;
									}
								}
							}
							'b50: {
								v242 = lo::<2, 4>(shr64(v228, (6u64 as u32) % 64));
								v244 = lo::<2, 4>(and_r(v228, splat64(63u64 as u64)));
								v245 = mul_r(splat(8u32 as u32), v242);
								v248 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v245), 1);
								v249 = add_r(v245, splat(8u32 as u32));
								v252 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v249), 1);
								v254 = shrv64(v248, and_r(lo::<2, 4>(cat_w(v244, R([vdupq_n_u32(0); 2]))), splat(63)));
								v255 = shl64(v252, (1u64 as u32) % 64);
								v260 = and_r(orr_r(v254, shlv64(v255, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v244), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v240 as u64));
								v261 = (v34 as u64);
								v263 = add64(splat64(v225 as u64), mul64(v227, splat64(v261 as u64)));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v340 = (!0u64);
										v274 = v340;
										break 'b50;
									} else {
										v343 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v343;
										break 'b50;
									}
								}
							}
							v276 = lo::<2, 4>(shr64(v263, (6u64 as u32) % 64));
							v278 = lo::<2, 4>(and_r(v263, splat64(63u64 as u64)));
							v279 = mul_r(splat(8u32 as u32), v276);
							v282 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v279), 1);
							v283 = add_r(v279, splat(8u32 as u32));
							v286 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v283), 1);
							v288 = shrv64(v282, and_r(lo::<2, 4>(cat_w(v278, R([vdupq_n_u32(0); 2]))), splat(63)));
							v289 = shl64(v286, (1u64 as u32) % 64);
							v294 = and_r(orr_r(v288, shlv64(v289, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v278), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v274 as u64));
							v296 = lo::<2, 4>(and_r(v294, splat64(127u64 as u64)));
							v297 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v298 = shr64(v294, (7u64 as u32) % 64);
							v300 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
							v301 = cat_w(v296, R([vdupq_n_u32(0); 2]));
							v303 = add64(v298, mul64(v300, v301));
							v305 = ceq_r(v296, splat(0u32 as u32));
							v306 = bic_r(v17, v305);
							v308 = cge_r(v296, splat(64u32 as u32));
							v309 = bic_r(v306, v308);
							v310 = (!0u64);
							v314 = bsl_w(v306, bsl_w(v309, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v301), splat(63))), splat64(1u64 as u64)), splat64(v310 as u64)), splat64(0u64 as u64));
							v316 = lo::<2, 4>(shr64(v303, (6u64 as u32) % 64));
							v318 = lo::<2, 4>(and_r(v303, splat64(63u64 as u64)));
							v319 = mul_r(splat(8u32 as u32), v316);
							v322 = ld_u64((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v319), 1);
							v323 = add_r(v319, splat(8u32 as u32));
							v326 = ld_u64((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v323), 1);
							v328 = shrv64(v322, and_r(lo::<2, 4>(cat_w(v318, R([vdupq_n_u32(0); 2]))), splat(63)));
							v329 = shl64(v326, (1u64 as u32) % 64);
							v334 = and_r(orr_r(v328, shlv64(v329, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v318), R([vdupq_n_u32(0); 2]))), splat(63)))), v314);
							v336 = add64(splat64(v36 as u64), v260);
							v338 = add64(v336, v334);
							v42 = v338;
							break 'b3;
						} else {
							'b40: {
								v231 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v232 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v233 = (v34 as u64);
								v234 = mul64(v232, splat64(v233 as u64));
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b40;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b40;
									}
								}
							}
							'b53: {
								v350 = lo::<2, 4>(shr64(v234, (6u64 as u32) % 64));
								v352 = lo::<2, 4>(and_r(v234, splat64(63u64 as u64)));
								v353 = mul_r(splat(8u32 as u32), v350);
								v356 = ld_u64((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v353), 1);
								v357 = add_r(v353, splat(8u32 as u32));
								v360 = ld_u64((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v357), 1);
								v362 = shrv64(v356, and_r(lo::<2, 4>(cat_w(v352, R([vdupq_n_u32(0); 2]))), splat(63)));
								v363 = shl64(v360, (1u64 as u32) % 64);
								v368 = and_r(orr_r(v362, shlv64(v363, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v352), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v348 as u64));
								v369 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v370 = (v32 as u64);
								v371 = mul64(v368, splat64(v370 as u64));
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b53;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b53;
									}
								}
							}
							v384 = lo::<2, 4>(shr64(v371, (6u64 as u32) % 64));
							v386 = lo::<2, 4>(and_r(v371, splat64(63u64 as u64)));
							v387 = mul_r(splat(8u32 as u32), v384);
							v390 = ld_u64((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v387), 1);
							v391 = add_r(v387, splat(8u32 as u32));
							v394 = ld_u64((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v391), 1);
							v396 = shrv64(v390, and_r(lo::<2, 4>(cat_w(v386, R([vdupq_n_u32(0); 2]))), splat(63)));
							v397 = shl64(v394, (1u64 as u32) % 64);
							v404 = add64(splat64(v36 as u64), and_r(orr_r(v396, shlv64(v397, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v386), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v382 as u64)));
							v42 = v404;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `consolidate_xpasses_items_n`, called.
pub(super) unsafe fn i8d6bf3a51e1957ff(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		i250a55ad7b21dd60(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 58880, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v4, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v4, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
			break 'b3;
		} else {
			ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v38);
		v40 = fla(cx.fp as u64 + 39424, 64);
		cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v4, 64);
		v42 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v4);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			v50 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v47, 64);
			v52 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v47);
			v56 = lda_u32(add64(v50, splat64(24u64 as u64)), v47);
			v58 = clt_r(v56, v54);
			v59 = bic_r(v47, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v54);
			v61 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v62 = fla(cx.fp as u64 + 25088, 216);
			i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v11);
			v64 = fla(cx.fp as u64 + 54784, 216);
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v47, 216);
			v66 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
			v67 = fla(cx.fp as u64 + 32000, 216);
			i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v11);
			cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v47, 216);
			v71 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v72 = add_r(v66, v71);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v47, 64);
			v74 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v76 = lda_u32(add64(v74, splat64(4u64 as u64)), v47);
			v77 = mul_r(v72, v76);
			v79 = lda_u32(add64(v61, splat64(32u64 as u64)), v47);
			v81 = clt_r(v79, v77);
			v82 = bic_r(v47, v81);
			v85 = bsl_r(v47, add_r(v60, bsl_r(v82, splat(0u32 as u32), v77)), splat(0u32 as u32));
			v88 = v85;
			break 'b6;
		} else {
			v88 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v88;
}

/// `wave_source_write_items`'s chunk of every lane.
pub(super) unsafe fn i8d91b11794a837c2(cx: Cx) {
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
	i5256c995c7dd820b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `scan_item`, called.
pub(super) unsafe fn i8dd57d203f4ec155(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<4>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v186: R<4>;
	let mut v190: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v207: R<4>;
	let mut v211: R<4>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words2(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
			v36 = fla(cx.fp as u64 + 2304, 24);
			v37 = (l64(v35)[first(&v30)] as u64);
			idc424677789c8c9d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v37, a4);
			v39 = fla(cx.fp as u64 + 11264, 24);
			cpyb((cx.fp as u64 + 2304), (cx.fp as u64 + 11264), &v30, 24);
			cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2304), iota(0), 24), &v30, 24);
			v42 = fla(cx.fp as u64 + 7680, 32);
			cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v30, 32);
			v46 = v30;
			break 'b3;
		} else {
			v46 = v11;
			break 'b3;
		}
	}
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		'b8: {
			v51 = bsl_r(v47, sub_r(a4, a3), a4);
			v53 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v55 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v57 = ceq_r(v51, splat(0u32 as u32));
			v58 = and_r(v47, v57);
			v59 = any(&v58);
			if v59 {
				v62 = fla(cx.fp as u64 + 1280, 32);
				v63 = 328u32.wrapping_add(v53);
				v64 = fla(cx.fp as u64 + 9472, 24);
				zrob((cx.fp as u64 + 9472), &v58, 24);
				{ let i = words2(iota(0)); stj_u64(v58, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v67 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words2(iota(0)); stj_u32(v58, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v69 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words2(iota(0)); stj_u32(v58, splat(v63 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v71 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words2(iota(0)); stj_u8(v58, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v73 = fla(cx.fp as u64 + 10240, 24);
				cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 9472), &v58, 24);
				v75 = fla(cx.fp as u64 + 2816, 24);
				cpyb((cx.fp as u64 + 2816), (cx.fp as u64 + 10240), &v58, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v58, 24);
				{ let i = words2(iota(0)); stj_u32(v58, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v79 = fla(cx.fp as u64 + 7680, 32);
				cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v58, 32);
				v81 = orr_r(v46, v58);
				v84 = v81;
				break 'b8;
			} else {
				v84 = v46;
				break 'b8;
			}
		}
		v85 = bic_r(v47, v84);
		v86 = any(&v85);
		if v86 {
			'b13: {
				v89 = ceq_r(v51, splat(1u32 as u32));
				v90 = and_r(v85, v89);
				v91 = any(&v90);
				if v91 {
					v94 = fla(cx.fp as u64 + 1280, 32);
					v95 = 328u32.wrapping_add(v53);
					v96 = v95.wrapping_add(v55);
					v97 = fla(cx.fp as u64 + 9472, 24);
					zrob((cx.fp as u64 + 9472), &v90, 24);
					{ let i = words2(iota(0)); stj_u64(v90, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v100 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words2(iota(0)); stj_u32(v90, splat(v95 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v102 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words2(iota(0)); stj_u32(v90, splat(v96 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v104 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words2(iota(0)); stj_u8(v90, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v106 = fla(cx.fp as u64 + 10240, 24);
					cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 9472), &v90, 24);
					v108 = fla(cx.fp as u64 + 2816, 24);
					cpyb((cx.fp as u64 + 2816), (cx.fp as u64 + 10240), &v90, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v90, 24);
					{ let i = words2(iota(0)); stj_u32(v90, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v112 = fla(cx.fp as u64 + 7680, 32);
					cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v90, 32);
					v114 = orr_r(v84, v90);
					v117 = v114;
					break 'b13;
				} else {
					v117 = v84;
					break 'b13;
				}
			}
			v118 = bic_r(v85, v117);
			v119 = any(&v118);
			if v119 {
				'b18: {
					v121 = sub_r(v51, splat(2u32 as u32));
					v122 = R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-1))));
					v124 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v122));
					v125 = and_r(v121, splat(1));
					v127 = add_r(v124, mul_r(splat(4u32 as u32), v125));
					v130 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v118, v127), 1);
					v131 = ceq_r(v125, splat(1u32 as u32));
					v132 = v131;
					v133 = bic_r(v118, v132);
					{ let i = words2(iota(0)); stj_u32(v118, add_r(v124, bsl_r(v133, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v137 = ceq_r(v130, splat(4294967295u32 as u32));
					v138 = and_r(v137, splat(1));
					{ let i = words2(iota(0)); stj_u8(v118, and_r(cne_r(bsl_r(v133, and_r(orr_r(v137, ceq_r(v130, splat(4294967294u32 as u32))), splat(1)), v138), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v145 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
					v147 = ceq_r(v145, R([vdupq_n_u32(0); 2]));
					v148 = and_r(v118, v147);
					v149 = any(&v148);
					if v149 {
						v152 = fla(cx.fp as u64 + 1280, 32);
						v153 = fla(cx.fp as u64 + 9472, 24);
						zrob((cx.fp as u64 + 9472), &v148, 24);
						{ let i = words2(iota(0)); stj_u64(v148, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v156 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words2(iota(0)); stj_u32(v148, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v158 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words2(iota(0)); stj_u32(v148, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v160 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words2(iota(0)); stj_u8(v148, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v162 = fla(cx.fp as u64 + 10240, 24);
						cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 9472), &v148, 24);
						v164 = fla(cx.fp as u64 + 3840, 24);
						cpyb((cx.fp as u64 + 3840), (cx.fp as u64 + 10240), &v148, 24);
						cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 24), &v148, 24);
						v167 = fla(cx.fp as u64 + 7680, 32);
						cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v148, 32);
						v169 = orr_r(v117, v148);
						v172 = v169;
						break 'b18;
					} else {
						v172 = v117;
						break 'b18;
					}
				}
				v173 = bic_r(v118, v172);
				v174 = any(&v173);
				if v174 {
					'b23: {
						v176 = fla(cx.fp as u64 + 3840, 56);
						v177 = fla(cx.fp as u64 + 5632, 56);
						v178 = (l64(a0)[first(&v173)] as u64);
						v180 = eq64(a0, splat64(v178 as u64));
						v181 = bic_r(v173, v180);
						v182 = any(&v181);
						if v182 {
							if6f6c59ff1d5f62b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v173, a0, v122);
							v186 = fla(cx.fp as u64 + 12288, 56);
							cpyb((cx.fp as u64 + 5632), (cx.fp as u64 + 12288), &v173, 56);
							break 'b23;
						} else {
							i847b23de8c95288d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v173, v178, v122);
							v190 = fla(cx.fp as u64 + 12288, 56);
							cpyb((cx.fp as u64 + 5632), (cx.fp as u64 + 12288), &v173, 56);
							break 'b23;
						}
					}
					cpyb((cx.fp as u64 + 3840), (cx.fp as u64 + 5632), &v173, 56);
					v194 = and_r(v173, v132);
					v195 = bic_r(v173, v132);
					v196 = fla(cx.fp as u64 + 3890, 56);
					v197 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v198 = and_r(v197, splat(1));
					v199 = fla(cx.fp as u64 + 3888, 56);
					v200 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u8(v173, and_r(cne_r(bsl_r(v195, and_r(v200, splat(1)), v198), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u8(v173, and_r(orr_r(v131, v137), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v207 = fla(cx.fp as u64 + 1280, 32);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), l64(bsl_w(v195, v176, add64(v176, splat64(24u64 as u64)))), &v173, 24);
					v211 = fla(cx.fp as u64 + 7680, 32);
					cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v173, 32);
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

/// `wave_join_scan_inner`, called.
pub(super) unsafe fn i8e09fc579e4609ae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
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
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v208: u32;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v219: u32;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v204: R<2>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v225: u32;
	let mut v230: u64;
	let mut v231: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v243: u64;
	let mut v244: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v369: u64;
	let mut v370: R<4>;
	let mut v371: u64;
	let mut v374: u64;
	let mut v375: R<4>;
	let mut v376: u64;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v326: R<2>;
	let mut v328: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v339: bool;
	let mut v358: R<2>;
	let mut v341: u32;
	let mut v342: R<2>;
	let mut v347: R<2>;
	let mut v349: R<4>;
	let mut v354: R<2>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 41984);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				v132 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v132);
				v135 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v135);
				v138 = (((v136.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v140 = (((v133.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v141 = 4u32.wrapping_add(v140);
				v142 = (((v81 as u64)) as *const u32).read_unaligned();
				(v145, v146, v147, v148, v149, v150, v151) = (v127, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v152 = any(&v145);
						if v152 {
							v159 = clt_r(v146, splat(v138 as u32));
							v160 = and_r(v145, v159);
							v161 = any(&v160);
							if v161 {
								'b23: {
									v165 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v160, splat(v165 as u32), v147);
									v171 = bsl_r(v160, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v146), splat(3u32 as u32)))), v148);
									v174 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v160, v171), 1);
									v177 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v178 = and_r(v160, v177);
									v179 = bic_r(v160, v178);
									v180 = bic_r(v179, v126);
									v181 = any(&v180);
									if v181 {
										v184 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v180, splat64(v133 as u64), splat64(v136 as u64), v146, v142);
										v185 = v184;
										v186 = and_r(v180, v185);
										v187 = bic_r(v180, v185);
										v188 = and_r(v174, splat(268435455u32 as u32));
										v190 = bsl_r(v186, add_r(v149, v188), v149);
										v192 = bsl_r(v187, add_r(v150, v188), v150);
										v194 = bsl_r(v187, add_r(v151, splat(1u32 as u32)), v151);
										(v197, v198, v199) = (v190, v192, v194);
										break 'b23;
									} else {
										(v197, v198, v199) = (v149, v150, v151);
										break 'b23;
									}
								}
								v200 = bic_r(v160, v126);
								v201 = any(&v200);
								if v201 {
									v204 = bsl_r(v200, add_r(v146, splat(1u32 as u32)), v146);
									(v145, v146, v147, v148, v149, v150, v151) = (v200, v204, v166, v171, v197, v198, v199);
									continue 'l13;
								} else {
									(v154, v155, v156) = (v198, v197, v199);
									break 'b18;
								}
							} else {
								(v154, v155, v156) = (v150, v149, v151);
								break 'b18;
							}
						} else {
							(v154, v155, v156) = (v150, v149, v151);
							break 'b18;
						}
					}
					if v128 {
						'b28: {
							v208 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v208 != 0u32)) {
								v219 = 0u32;
								break 'b28;
							} else {
								v214 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v214);
								v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v219 = v217;
								break 'b28;
							}
						}
						v220 = v78.wrapping_add(28u64);
						v221 = (((v220 as u64)) as *const u32).read_unaligned();
						v222 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v221);
						v224 = (((v222.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v225 = 4u32.wrapping_mul(v141);
						v230 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v219 as u32), v154))), R([vdupq_n_u32(0); 2])))[first(&v127)] as u64);
						v231 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v89, 4u32, v230);
						v233 = splat(if ((!v231)) { u32::MAX } else { 0 });
						v234 = and_r(v127, v233);
						v235 = orr_r(v126, v234);
						v236 = bic_r(v127, v235);
						v237 = any(&v236);
						if v237 {
							v243 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v224 as u32), v155))), R([vdupq_n_u32(0); 2])))[first(&v236)] as u64);
							v244 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v236, v89, 7u32, v243);
							v246 = splat(if ((!v244)) { u32::MAX } else { 0 });
							v247 = and_r(v236, v246);
							v248 = orr_r(v235, v247);
							v249 = bic_r(v236, v248);
							v250 = any(&v249);
							if v250 {
								v254 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v254);
								v256 = (((v220 as u64)) as *const u32).read_unaligned();
								v257 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v256);
								v259 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v260 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v259);
								(v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v249, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v224 as u32), splat(v43 as u32), splat(v43 as u32), splat(v219 as u32));
								'l33: loop {
									'b38: {
										v273 = any(&v263);
										if v273 {
											v279 = clt_r(v264, splat(v138 as u32));
											v280 = and_r(v263, v279);
											v281 = any(&v280);
											if v281 {
												'b45: {
													v284 = v136.wrapping_add(324u64);
													v285 = (((v284 as u64)) as *const u32).read_unaligned();
													v286 = bsl_r(v280, splat(v285 as u32), v265);
													v291 = bsl_r(v280, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, v264), splat(3u32 as u32)))), v266);
													v294 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v280, v291), 1);
													v297 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
													v298 = and_r(v280, v297);
													v299 = bic_r(v280, v298);
													v300 = bic_r(v299, v248);
													v301 = any(&v300);
													if v301 {
														'b46: {
															v304 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v300, splat64(v133 as u64), splat64(v136 as u64), v264, v142);
															v305 = v304;
															v306 = and_r(v300, v305);
															v307 = bic_r(v300, v305);
															v308 = any(&v306);
															if v308 {
																v320 = (((v284 as u64)) as *const u32).read_unaligned();
																v321 = bsl_r(v306, splat(v320 as u32), v267);
																v326 = bsl_r(v306, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v321, v264), splat(3u32 as u32)))), v268);
																v328 = add64(splat64(v136 as u64), cat_w(v326, R([vdupq_n_u32(0); 2])));
																{ let i = words2(v326); stj_u32(v306, orr_r(splat(536870912u32 as u32), v269), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v333 = bsl_r(v306, add_r(v269, and_r(v294, splat(268435455u32 as u32))), v269);
																(v336, v337, v338) = (v321, v326, v333);
																break 'b46;
															} else {
																(v336, v337, v338) = (v267, v268, v269);
																break 'b46;
															}
														}
														v339 = any(&v307);
														if v339 {
															v341 = (((v284 as u64)) as *const u32).read_unaligned();
															v342 = bsl_r(v307, splat(v341 as u32), v270);
															v347 = bsl_r(v307, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v342, v264), splat(3u32 as u32)))), v271);
															v349 = add64(splat64(v136 as u64), cat_w(v347, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v347); stj_u32(v307, orr_r(splat(536870912u32 as u32), v272), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v354 = bsl_r(v307, add_r(v272, and_r(v294, splat(268435455u32 as u32))), v272);
															(v311, v312, v313, v314, v315, v316) = (v336, v337, v338, v342, v347, v354);
															break 'b45;
														} else {
															(v311, v312, v313, v314, v315, v316) = (v336, v337, v338, v270, v271, v272);
															break 'b45;
														}
													} else {
														(v311, v312, v313, v314, v315, v316) = (v267, v268, v269, v270, v271, v272);
														break 'b45;
													}
												}
												v317 = bic_r(v280, v248);
												v318 = any(&v317);
												if v318 {
													v358 = bsl_r(v317, add_r(v264, splat(1u32 as u32)), v264);
													(v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v317, v358, v286, v291, v311, v312, v313, v314, v315, v316);
													continue 'l33;
												} else {
													(v275, v276) = (v316, v313);
													break 'b38;
												}
											} else {
												(v275, v276) = (v272, v269);
												break 'b38;
											}
										} else {
											(v275, v276) = (v272, v269);
											break 'b38;
										}
									}
									if v250 {
										(((v255.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v275)[last(&v249)] as u32));
										(((v255.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										(((v257.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v276)[last(&v249)] as u32));
										(((v257.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										v369 = v260.wrapping_add(336u64);
										v370 = cat_w(v156, R([vdupq_n_u32(0); 2]));
										v371 = (((v369 as u64)) as *const u64).read_unaligned();
										(((v369 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v371 as u64), v370))[last(&v249)] as u64));
										v374 = v260.wrapping_add(328u64);
										v375 = cat_w(v154, R([vdupq_n_u32(0); 2]));
										v376 = (((v374 as u64)) as *const u64).read_unaligned();
										(((v374 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v376 as u64), v375))[last(&v249)] as u64));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_digests`'s chunk of every lane.
pub(super) unsafe fn i8e164bca1b709fc6(cx: Cx) {
	let mut v10: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u32;
	let mut v52: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<2>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<2>;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<2>;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<4>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v208: R<4>;
	let mut v210: R<4>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: u64;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: u32;
	let mut v270: R<4>;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v288: R<4>;
	let mut v290: R<4>;
	let mut v292: R<2>;
	let mut v294: R<4>;
	let mut v295: u32;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v303: R<2>;
	let mut v306: R<4>;
	let mut v309: R<2>;
	let mut v312: R<4>;
	let mut v321: u32;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: u64;
	let mut v349: R<4>;
	let mut v350: u64;
	let mut v351: R<4>;
	let mut v325: u32;
	let mut v330: u32;
	let mut v332: u64;
	let mut v336: u32;
	let mut v338: u64;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v345: u64;
	let mut v346: u32;
	let mut v353: R<4>;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v361: R<4>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v383: u64;
	let mut v384: u64;
	let mut v385: u32;
	let mut v390: R<4>;
	let mut v391: u64;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v394: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 528);
		v45 = 0u32;
		v52 = 0u64;
		v56 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v80 >= v85)) {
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
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v93 = (cx.fp as u64 + 16896);
	v94 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v96 = (cx.fp as u64 + 71168);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v16, v14, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v16, v14, v99);
			v107 = v12.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v13.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v15.wrapping_add(v116);
			v118 = v16.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v43.wrapping_add(0u64);
					v129 = (((v117.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = (v119 >= v129);
					if v130 {
						v144 = splat(if v130 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v141 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v153 = splat(if v142 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v149 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v151 = bsl_r(v121, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
								v153 = v151;
								break 'b24;
							}
						}
						v155 = (words2(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words2(v144)[first(&v121)] != 0);
					if v145 {
						v161 = 1u32;
						break 'b27;
					} else {
						v161 = 0u32;
						break 'b27;
					}
				}
				(((v124 as u64)) as *mut u32).write_unaligned(v161);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v135 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b28: {
				v165 = fla(cx.fp as u64 + 29184, 208);
				v166 = fla(cx.fp as u64 + 35840, 208);
				i250a55ad7b21dd60(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v93, v107, v110, false);
				v168 = fla(cx.fp as u64 + 73728, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 73728), &v10, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v10, 208);
				v171 = fla(cx.fp as u64 + 42496, 64);
				v172 = v107.wrapping_add(4u64);
				v173 = (((v172 as u64)) as *const u32).read_unaligned();
				v174 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v93, v173);
				v175 = fla(cx.fp as u64 + 29388, 208);
				v176 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v177 = fla(cx.fp as u64 + 44544, 64);
				v179 = splat(if ((v174 == v174)) { u32::MAX } else { 0 });
				v180 = bic_r(v10, v179);
				v181 = any(&v180);
				if v181 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, splat64(v174 as u64), v176);
					v184 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v10, 64);
					break 'b28;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v174, v176);
					v188 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v10, 64);
					break 'b28;
				}
			}
			cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v10, 64);
			v192 = (((v172 as u64)) as *const u32).read_unaligned();
			v193 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v93, v192);
			v194 = fla(cx.fp as u64 + 46848, 104);
			v196 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v197 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, v93, v196);
			v198 = fla(cx.fp as u64 + 54272, 64);
			cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v10, 64);
			v200 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v202 = lda_u32(add64(v200, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
			v203 = fla(cx.fp as u64 + 50176, 104);
			i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v10, splat64(v197 as u64), v165, v202);
			v205 = fla(cx.fp as u64 + 79872, 104);
			cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v10, 104);
			cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v10, 104);
			v208 = fla(cx.fp as u64 + 54272, 208);
			cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 29184), &v10, 208);
			v210 = fla(cx.fp as u64 + 60928, 64);
			cpyb((cx.fp as u64 + 60928), (cx.fp as u64 + 42496), &v10, 64);
			v212 = fla(cx.fp as u64 + 62976, 104);
			cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 46848), &v10, 104);
			v214 = fla(cx.fp as u64 + 70656, 64);
			cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 60928), &v10, 64);
			v216 = ld_u64(((cx.fp as u64 + 70656)) as *const u8, iota(0), 64);
			v218 = lda_u32(add64(v216, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
			(v220, v221, v222, v223, v224, v225) = (0u32, splat64(v52 as u64), splat(v45 as u32), splat(v45 as u32), splat64(v52 as u64), 0u64);
			'l29: loop {
				'b32: {
					v228 = add_r(splat(v119.wrapping_mul(64u32).wrapping_add(v220) as u32), v91);
					v230 = clt_r(add_r(splat(v220 as u32), v91), splat(64u32 as u32));
					v233 = and_r(v230, clt_r(v228, v218));
					v234 = any(&v233);
					if v234 {
						v236 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v237 = fla(cx.fp as u64 + 60964, 64);
						v238 = ld_u32(((cx.fp as u64 + 60964)) as *const u8, iota(0), 64);
						v239 = mul_r(splat(4u32 as u32), v228);
						v243 = lda_u32(add64(v236, cat_w(add_r(v238, v239), R([vdupq_n_u32(0); 2]))), v233);
						v244 = i0fe0bd6a10be4a85(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v233, v208, v243);
						v245 = bsl_w(v233, v244, splat64(0u64 as u64));
						v246 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v247 = fla(cx.fp as u64 + 60968, 64);
						v248 = ld_u32(((cx.fp as u64 + 60968)) as *const u8, iota(0), 64);
						v252 = lda_u32(add64(v246, cat_w(add_r(v248, v239), R([vdupq_n_u32(0); 2]))), v233);
						v254 = ceq_r(v252, splat(1u32 as u32));
						v255 = and_r(v233, v254);
						v256 = bic_r(v233, v254);
						v257 = bsl_w(v255, v245, v221);
						v259 = bsl_w(v256, sub64(splat64(0u64 as u64), v245), v257);
						v260 = bsl_w(v233, v259, splat64(0u64 as u64));
						(v263, v264) = (v260, v259);
						break 'b32;
					} else {
						(v263, v264) = (splat64(0u64 as u64), v221);
						break 'b32;
					}
				}
				v265 = fla(cx.fp as u64 + 68864, 16);
				v266 = and_r(v91, splat(7));
				v267 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
				v268 = v92.checked_div(8u32).unwrap_or(0);
				(v270, v271, v272, v273) = (v263, 1u32, v222, v223);
				'l33: loop {
					v274 = lo::<2, 4>(v270);
					v275 = { let v = words2(v274); let l = words2(splat(v271 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
					v276 = iota(cx.lid0 % 32);
					v278 = cge_r(v276, splat(v271 as u32));
					v279 = bic_r(v10, v278);
					v281 = bsl_r(v279, v274, bsl_r(v278, v275, v272));
					v283 = lo::<2, 4>(shr64(v270, (32u64 as u32) % 64));
					v284 = { let v = words2(v283); let l = words2(splat(v271 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
					v286 = bsl_r(v279, v283, bsl_r(v278, v284, v273));
					v288 = shl64(cat_w(v286, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
					v290 = orr_r(v288, cat_w(v281, R([vdupq_n_u32(0); 2])));
					v292 = cge_r(v266, splat(v271 as u32));
					v294 = bsl_w(v292, add64(v270, v290), v270);
					v295 = v271.wrapping_shl(1u32 as u32);
					if ((v295 < 8u32)) {
						(v270, v271, v272, v273) = (v294, v295, v281, v286);
						continue 'l33;
					} else {
						'b38: {
							v300 = ceq_r(v266, splat(7u32 as u32));
							v301 = any(&v300);
							if v301 {
								v303 = mul_r(splat(2u32 as u32), v267);
								v306 = add64(splat64(v44 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								{ let i = words2(v303); stj_u32(v300, (lo::<2, 4>(v294)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v309 = add_r(v303, splat(1u32 as u32));
								v312 = add64(splat64(v44 as u64), mul64(cat_w(v309, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								{ let i = words2(v309); stj_u32(v300, (lo::<2, 4>(shr64(v294, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b38;
							} else {
								break 'b38;
							}
						}
						'b42: {
							if ((0u32 < v268)) {
								(v321, v322, v323, v324) = (0u32, v224, splat64(0u64 as u64), 0u64);
								'l41: loop {
									v325 = 2u32.wrapping_mul(v321);
									v330 = (((v44.wrapping_add((((v325.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v332 = ((v330 as u64)).wrapping_shl(32u64 as u32);
									v336 = (((v44.wrapping_add((((v325 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v338 = (v332 | ((v336 as u64)));
									v340 = clt_r(splat(v321 as u32), v267);
									v341 = bic_r(v10, v340);
									v343 = bsl_w(v341, splat64(0u64 as u64), bsl_w(v340, splat64(v338 as u64), v322));
									v344 = add64(v323, v343);
									v345 = v324.wrapping_add(v338);
									v346 = v321.wrapping_add(1u32);
									if ((v346 < v268)) {
										(v321, v322, v323, v324) = (v346, v343, v344, v345);
										continue 'l41;
									} else {
										(v349, v350, v351) = (v344, v345, v343);
										break 'b42;
									}
								}
							} else {
								(v349, v350, v351) = (splat64(0u64 as u64), 0u64, v224);
								break 'b42;
							}
						}
						'b47: {
							v353 = fla(cx.fp as u64 + 73216, 16);
							{ let i = words2(iota(0)); stjf_u64(sub64(add64(v349, v294), v263), |j| (((cx.fp as u64 + 73216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v357 = fla(cx.fp as u64 + 73224, 16);
							{ let i = words2(iota(0)); stjf_u64(splat64(v350 as u64), |j| (((cx.fp as u64 + 73224)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v359 = fla(cx.fp as u64 + 73728, 16);
							cpyb((cx.fp as u64 + 73728), (cx.fp as u64 + 73216), &v10, 16);
							v361 = fla(cx.fp as u64 + 69376, 16);
							cpyb((cx.fp as u64 + 69376), (cx.fp as u64 + 73728), &v10, 16);
							cpyb((cx.fp as u64 + 68864), (cx.fp as u64 + 69376), &v10, 16);
							if v234 {
								v369 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v370 = fla(cx.fp as u64 + 62984, 104);
								v371 = ld_u32(((cx.fp as u64 + 62984)) as *const u8, iota(0), 104);
								v375 = add64(v369, cat_w(add_r(v371, mul_r(splat(8u32 as u32), v228)), R([vdupq_n_u32(0); 2])));
								v376 = ld_u64(((cx.fp as u64 + 68864)) as *const u8, iota(0), 16);
								sta_u64(v375, v233, add64(splat64(v225 as u64), v376));
								break 'b47;
							} else {
								break 'b47;
							}
						}
						v381 = fla(cx.fp as u64 + 68872, 16);
						v382 = ld_u64(((cx.fp as u64 + 68872)) as *const u8, iota(0), 16);
						v383 = (((cx.fp as u64 + 68872).wrapping_add(first(&v10) as u64 * 16)) as *const u64).read_unaligned();
						v384 = v225.wrapping_add(v383);
						v385 = v220.wrapping_add(v92);
						if ((v385 < 64u32)) {
							(v220, v221, v222, v223, v224, v225) = (v385, v264, v281, v286, v351, v384);
							continue 'l29;
						} else {
							if v122 {
								v390 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v391 = (((cx.fp as u64 + 62976).wrapping_add(first(&v121) as u64 * 104)) as *const u64).read_unaligned();
								v392 = fla(cx.fp as u64 + 62988, 104);
								v393 = ld_u32(((cx.fp as u64 + 62988)) as *const u8, iota(0), 104);
								v394 = (((cx.fp as u64 + 62988).wrapping_add(first(&v121) as u64 * 104)) as *const u32).read_unaligned();
								(((v391.wrapping_add(((v394.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *mut u64).write_unaligned(v384);
								return;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `span_set`, called.
pub(super) unsafe fn i8f04f6fd7a8904ad(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<2>;
	let mut v20: R<4>;
	let mut v21: i64;
	let mut v23: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<2, 4>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}


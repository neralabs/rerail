//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ix_of`, called.
pub(super) unsafe fn ib5f0a2436a199448(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<4>;
	let mut v21: u64;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: u64;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v8 = fla((cx.fp as u64).wrapping_add(7168), 480);
		v9 = fla((cx.fp as u64).wrapping_add(22528), 216);
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0);
			v17 = fla((cx.fp as u64).wrapping_add(68608), 216);
			cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		} else {
			ie3e7d449ac665097(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v10);
			v21 = (cx.fp as u64).wrapping_add(68608);
			cpy(at((cx.fp as u64).wrapping_add(22528), iota(0), 216), [(v21 as u64); 8], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64).wrapping_add(7168), iota(0), 480), at((cx.fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v25 = fla((cx.fp as u64).wrapping_add(7384), 480);
		v27 = lda_u64(add64(a1, splat64(336u64 as u64)), v1);
		{ let i = words2(iota(0)); stj_u32(v1, (lo::<2, 4>(v27)), |j| (((cx.fp as u64).wrapping_add(7384)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
		v30 = add64(v8, splat64(232u64 as u64));
		v31 = fla((cx.fp as u64).wrapping_add(29440), 248);
		v32 = (l64(a1)[first(&v1) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v1, v34);
		v36 = orr_r(v13, v35);
		v37 = any(&v36);
		if v37 {
			i45c94b9b732fbed0(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0, a1);
			v40 = fla((cx.fp as u64).wrapping_add(70144), 248);
			cpyb((cx.fp as u64).wrapping_add(29440), (cx.fp as u64).wrapping_add(70144), &v1, 248);
			break 'b6;
		} else {
			i37a886ff9c5eaee6(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v10, v32);
			v44 = (cx.fp as u64).wrapping_add(70144);
			cpy(at((cx.fp as u64).wrapping_add(29440), iota(0), 248), [(v44 as u64); 8], &v1, 248);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((cx.fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v48 = fla((cx.fp as u64).wrapping_add(7388), 480);
	v49 = i2fead3e76ef900ac(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v30);
	{ let i = words2(iota(0)); stj_u32(v1, v49, |j| (((cx.fp as u64).wrapping_add(7388)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(7392), 480);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(7384)) as *const u8, iota(0), 480);
	v56 = lda_u32(add64(a1, cat_w(add_r(v52, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(7392)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(7396), 480);
	{ let i = words2(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(7396)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
	v61 = v1;
	'l7: loop {
		'b12: {
			v62 = any(&v61);
			if v62 {
				v67 = ld_u32(((cx.fp as u64).wrapping_add(7396)) as *const u8, iota(0), 480);
				v68 = ld_u32(((cx.fp as u64).wrapping_add(7388)) as *const u8, iota(0), 480);
				v70 = clt_r(v67, v68);
				v71 = and_r(v61, v70);
				v72 = any(&v71);
				if v72 {
					v75 = ld_u32(((cx.fp as u64).wrapping_add(7396)) as *const u8, iota(0), 480);
					{ let i = words2(iota(0)); stj_u32(v71, mul_r(v75, splat(2u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7396)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
					v61 = v71;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v64 = fla((cx.fp as u64).wrapping_add(37376), 480);
		cpyb((cx.fp as u64).wrapping_add(37376), (cx.fp as u64).wrapping_add(7168), &v1, 480);
		return ;
	}
}

/// `wave_seed_seed_inner`, called.
pub(super) unsafe fn ib6118f3e54a2a5d0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v15: R<2>;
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
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v139: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v162: u32;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v218: bool;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v185: u32;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v192: u32;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v205: R<2>;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	v15 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v15, v98);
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
		v109 = and_r(v15, v108);
		v110 = bic_r(v15, v109);
		v111 = any(&v110);
		if v111 {
			'b13: {
				v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v63, v123);
				v126 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v63, v126);
				v129 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v63, v129);
				v132 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = v130.wrapping_add(324u64);
				v134 = (((v133 as u64)) as *const u32).read_unaligned();
				v135 = (((v133 as u64)) as *const u32).read_unaligned();
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v135 as u32), v91), splat(0u32 as u32))));
				if ((v132 == 0u32)) {
					v144 = (((v124.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v145 = bsl_r(v110, { let w0 = words2(v91); let w1 = words2(splat(v144 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v147 = (((v124.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v145));
					v152 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v110, v149), 1);
					v153 = bsl_r(v110, { let w0 = words2(v91); let w1 = words2(splat(v144 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					(v157, v158, v159) = (v152, v153, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v132 == 1u32)) {
						v162 = (((v124.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v164 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v91));
						v167 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v110, v164), 1);
						(v157, v158, v159) = (v167, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v132 == 2u32)) {
							v171 = i724deeee184ef1e7(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v124, v127);
							v172 = add_r(splat(v171 as u32), v91);
							v174 = (((v124.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v176 = add_r(splat(v174 as u32), mul_r(splat(4u32 as u32), v172));
							v179 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v110, v176), 1);
							(v157, v158, v159) = (v179, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b26: {
								v182 = (((v124.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v183 = bsl_r(v110, { let w0 = words2(v91); let w1 = words2(splat(v182 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
								v185 = (((v124.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v187 = add_r(splat(v185 as u32), mul_r(splat(4u32 as u32), v183));
								v190 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v110, v187), 1);
								v192 = (((v127.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v192 != 0u32)) {
									v196 = (((v77.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v197 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v110, v63, v196);
									v200 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v110, { let w0 = words2(v91); let w1 = words2(splat(v182 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
									v203 = ld_u32((0u64.wrapping_add((v197 as u64))) as *const u8, ix_on(v110, v200), 1);
									v207 = v203;
									break 'b26;
								} else {
									v205 = bsl_r(v110, { let w0 = words2(v91); let w1 = words2(splat(v182 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v207 = v205;
									break 'b26;
								}
							}
							v211 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v207), splat(1u32 as u32))));
							v214 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v110, v211), 1);
							(v157, v158, v159) = (v190, v207, v214);
							break 'b13;
						}
					}
				}
			}
			(v216, v217) = (v110, splat(0u32 as u32));
			'l16: loop {
				'b25: {
					v218 = any(&v216);
					if v218 {
						v235 = clt_r(v217, splat(v134 as u32));
						v236 = and_r(v216, v235);
						v237 = any(&v236);
						if v237 {
							v241 = add_r(v139, mul_r(splat(4u32 as u32), v217));
							{ let i = words2(v241); stj_u32(v236, splat(0u32 as u32), |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v245 = bic_r(v236, v109);
							v246 = any(&v245);
							if v246 {
								v250 = bsl_r(v245, add_r(v217, splat(1u32 as u32)), v217);
								(v216, v217) = (v245, v250);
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
				v220 = add_r(v139, splat(0u32 as u32));
				{ let i = words2(v220); stj_u32(v110, v157, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v224 = add_r(v139, splat(4u32 as u32));
				{ let i = words2(v224); stj_u32(v110, v158, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v228 = add_r(v139, splat(8u32 as u32));
				{ let i = words2(v228); stj_u32(v110, splat(1u32 as u32), |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				if ((v134 > 4u32)) {
					v253 = add_r(v139, splat(16u32 as u32));
					{ let i = words2(v253); stj_u32(v110, v159, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `ch_view_of`, called.
pub(super) unsafe fn ib62d0b154d4782c4(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v25: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, splat(0u32 as u32), splat(v11 as u32), v6);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = clt_r(v18, splat(7u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v35 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v18));
						v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
						v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v35), 1);
						v40 = ne64(cat_w(v38, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
						v41 = v40;
						v42 = and_r(v30, v41);
						v43 = any(&v42);
						if v43 {
							v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v35), 1);
							v49 = bsl_r(v42, eq64(cat_w(v46, R([vdupq_n_u32(0); 2])), a1), v40);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v40;
							break 'b9;
						}
					}
					'b12: {
						v53 = v52;
						v54 = and_r(v30, v53);
						v55 = any(&v54);
						if v55 {
							v58 = ceq_r(v18, splat(0u32 as u32));
							v59 = bic_r(v54, v58);
							v60 = ceq_r(v18, splat(2u32 as u32));
							v63 = orr_r(v60, ceq_r(v18, splat(3u32 as u32)));
							v64 = bic_r(v59, v63);
							v68 = bsl_r(v54, ceq_r(bsl_r(v59, bsl_r(v64, splat(3u32 as u32), splat(4u32 as u32)), splat(5u32 as u32)), a2), v52);
							v71 = v68;
							break 'b12;
						} else {
							v71 = v52;
							break 'b12;
						}
					}
					v72 = v71;
					v73 = and_r(v30, v72);
					v74 = bsl_r(v73, v18, v19);
					v75 = orr_r(v20, v73);
					v76 = bic_r(v30, v75);
					v77 = any(&v76);
					if v77 {
						v80 = bsl_r(v76, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v76, v80, v74, v75);
						continue 'l1;
					} else {
						(v23, v24) = (v75, v74);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v1, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `square_map_items_inner`, called.
pub(super) unsafe fn ib63d4015d595ffb3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: u32;
	let mut v154: u32;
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
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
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
								v142 = (((v138.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u64(add64(v143, splat64(328u64 as u64)), v111);
								v146 = lo::<2, 4>(v145);
								v149 = v146;
								break 'b25;
							} else {
								v149 = splat(v42 as u32);
								break 'b25;
							}
						}
						v151 = (words2(bsl_r(v133, splat(0u32 as u32), v149))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v151);
						if v58 {
							v154 = v81.wrapping_add(1u32);
							if v58 {
								if ((v154 < v45)) {
									v81 = v154;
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

/// `wv_xv`, called.
pub(super) unsafe fn ib642e54db1a03125(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v13: i64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v23 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v25 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
				v28 = lda_u32(add64(v25, cat_w(v23, R([vdupq_n_u32(0); 2]))), v0);
				v30 = ceq_r(v28, splat(1u32 as u32));
				v31 = and_r(v0, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u64(add64(a0, splat64(184u64 as u64)), v31);
					v41 = lda_u32(add64(a0, splat64(272u64 as u64)), v31);
					v43 = lda_u32(add64(a0, splat64(276u64 as u64)), v31);
					v45 = lda_u32(add64(a0, splat64(280u64 as u64)), v31);
					v46 = i3c8546cf75789a02(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, a2);
					v47 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, v39, v41, v43, v45, v46);
					(v50, v51) = (v31, v47);
					break 'b6;
				} else {
					(v50, v51) = (v4, splat64(v13 as u64));
					break 'b6;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = any(&v52);
			if v53 {
				v55 = i47258e557e2d96e8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v52, a0, v23);
				v56 = bsl_w(v52, v55, v51);
				v36 = v56;
				break 'b5;
			} else {
				v36 = v51;
				break 'b5;
			}
		} else {
			v34 = i4720ac28812adcf6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `plan_lines_fold_inner`, called.
pub(super) unsafe fn ib64b545cc4d9c3d0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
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
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			if ((v113 != 0u64)) {
				v118 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v118);
				ifba4bf7b49acecd5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v119, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v81)));
				return ;
			} else {
				if v101 {
					v125 = (cx.fp as u64).wrapping_add(19968);
					i31b7000185c274f1(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v70);
					v127 = (cx.fp as u64).wrapping_add(43008);
					core::ptr::copy((v127 as u64) as *const u8, (v125 as u64) as *mut u8, 216);
					v130 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v130);
					v133 = (((v67.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v133);
					v136 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v136);
					ibe96fc798220ce3c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v125, v131, v134, v137, v81);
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

/// `clif_f17_number`, called.
pub(super) unsafe fn ib656031be4f94f77(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = lo::<2, 4>(v17);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v25 = clt_r(v18, splat(v23 as u32));
		v26 = and_r(v1, v25);
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = sub_r(v18, splat(v23 as u32));
			v35 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v37 = add_r(splat(v23 as u32), mul_r(v30, splat(v35 as u32)));
			v38 = i206b6e5b6b94e018(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, a1, a2, 0u32, a3);
			v40 = bsl_r(v27, add_r(v37, v38), v18);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v18;
			break 'b3;
		}
	}
	return v43;
}

/// `wave_source_scan`'s chunk of every lane.
pub(super) unsafe fn ib65cffd894daadc5(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i71c7dd7b76afc5dc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_measure`, called.
pub(super) unsafe fn ib664b43e7e6d1354(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v5: R<2>;
	let mut v15: R<2>;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: bool;
	let mut v54: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v132: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v231: i64;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v184: R<4>;
	let mut v186: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	'b3: {
		v5 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v32 = add_r(splat(2624u32 as u32), mul_r(splat(16u32 as u32), a2));
		v34 = add64(splat64(a1 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v32); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v36 = add_r(v32, splat(4u32 as u32));
		v38 = add64(splat64(a1 as u64), cat_w(v36, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v36); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v40 = add_r(v32, splat(8u32 as u32));
		v42 = add64(splat64(a1 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v40); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v44 = add_r(v32, splat(12u32 as u32));
		v46 = add64(splat64(a1 as u64), cat_w(v44, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v44); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v48 = (v28 == 4294967295u32);
		if v48 {
			v54 = splat(if v48 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v51 = ia28861ce82a7fdd3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v5, a0, v28);
			v52 = cge_r(a2, v51);
			v54 = v52;
			break 'b3;
		}
	}
	'b6: {
		v55 = v54;
		v56 = bic_r(v5, v55);
		v57 = any(&v56);
		if v57 {
			v59 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v56, a0, v28, a2);
			v61 = bsl_r(v56, ceq_r(v59, R([vdupq_n_u32(0); 2])), v54);
			v64 = v61;
			break 'b6;
		} else {
			v64 = v54;
			break 'b6;
		}
	}
	v65 = v64;
	v66 = and_r(v5, v65);
	v67 = bic_r(v5, v66);
	v70 = ceq_r(bsl_r(v67, a2, splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
	v71 = and_r(v5, v70);
	v72 = bic_r(v5, v71);
	v73 = any(&v72);
	if v73 {
		v75 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v28, a2);
		v76 = fla((cx.fp as u64).wrapping_add(18688), 80);
		ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v75);
		v78 = fla((cx.fp as u64).wrapping_add(30720), 80);
		cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v72, 80);
		v80 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, v76, a2, splat(0u32 as u32));
		v81 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v28, a2);
		ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v81);
		cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v72, 80);
		v84 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, v76, a2, splat(1u32 as u32));
		v85 = ie0261464fcbba622(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v72, a0, a1, v80, v84);
		v86 = ia0867e30c7c0f04f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v72, a0, v80, v84, true, (0i64 as i64), (0i64 as i64));
		(v89, v90, v91, v92, v93, v94, v95, v96, v97, v98) = (v72, v86, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v99 = any(&v89);
				if v99 {
					v108 = cne_r(v90, splat(4294967295u32 as u32));
					v109 = and_r(v89, v108);
					v110 = any(&v109);
					if v110 {
						'b21: {
							v113 = i888f2e8d36c8078e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v109, a0, v90);
							v114 = bsl_w(v109, v113, v91);
							v115 = i1cf0ff684439e4b4(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v109, a0, v90);
							v116 = bsl_w(v109, v115, v92);
							v117 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v93);
							v118 = i8a466901cc97258a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v109, a0, v80, v84, v114, v116);
							v120 = bsl_r(v109, add_r(v94, splat(1u32 as u32)), v94);
							v121 = cgt_r(v118, splat(16u32 as u32));
							v124 = and_r(v121, ceq_r(v95, splat(0u32 as u32)));
							v125 = and_r(v109, v124);
							v126 = bsl_r(v125, splat(2u32 as u32), v95);
							v127 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v109, a0, v30, v90);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v109, a0, v127);
							cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v109, 80);
							v130 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v109, v76, v90, splat(4u32 as u32));
							v132 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
							v135 = eq64(v130, splat64(((v132 as i64)) as u64));
							v136 = and_r(v109, v135);
							v137 = any(&v136);
							if v137 {
								'b24: {
									v140 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v136, a0, v30, v90);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v136, a0, v140);
									cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v136, 80);
									v143 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v136, v76, v90, splat(5u32 as u32));
									v145 = ceq_r(v118, splat(0u32 as u32));
									v146 = bic_r(v136, v145);
									v149 = if87f96002f485b13(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v136, a1, v143, bsl_r(v146, sub_r(v118, splat(1u32 as u32)), splat(0u32 as u32)));
									v151 = cne_r(v149, splat(4294967295u32 as u32));
									v152 = and_r(v136, v151);
									v153 = bic_r(v136, v151);
									v154 = any(&v152);
									if v154 {
										v164 = i0b57bf1c520b7b8d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v152, a1, v149);
										v166 = cgt_r(v164, v118);
										v167 = bic_r(v152, v166);
										v170 = bsl_r(v152, add_r(v96, bsl_r(v167, v118, v164)), v96);
										v173 = v170;
										break 'b24;
									} else {
										v173 = v96;
										break 'b24;
									}
								}
								v175 = ceq_r(v126, splat(0u32 as u32));
								v176 = and_r(v153, v175);
								v177 = bsl_r(v176, splat(10u32 as u32), v126);
								(v157, v158, v159) = (v136, v173, v177);
								break 'b21;
							} else {
								(v157, v158, v159) = (v15, v96, v126);
								break 'b21;
							}
						}
						'b30: {
							v160 = bic_r(v109, v157);
							v161 = bic_r(v160, v71);
							v162 = any(&v161);
							if v162 {
								v180 = bsl_r(v161, add_r(v158, v118), v158);
								v181 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v161, a0, v30, v90);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v161, a0, v181);
								cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v161, 80);
								v184 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v161, v76, v90, splat(4u32 as u32));
								v186 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
								v189 = eq64(v184, splat64(((v186 as i64)) as u64));
								v190 = and_r(v161, v189);
								v191 = orr_r(v157, v190);
								v192 = bic_r(v161, v191);
								v193 = bic_r(v192, v71);
								v194 = any(&v193);
								if v194 {
									v205 = bsl_r(v193, add_r(v97, splat(1u32 as u32)), v97);
									v206 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v193, a0, v30, v90);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v193, a0, v206);
									cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v193, 80);
									v209 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v193, v76, v90, splat(5u32 as u32));
									v210 = ib62d0b154d4782c4(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v193, a1, v209, v118);
									v212 = ceq_r(v210, splat(4294967295u32 as u32));
									v213 = and_r(v193, v212);
									v214 = bic_r(v193, v212);
									v216 = bsl_r(v213, add_r(v98, splat(1u32 as u32)), v98);
									v217 = ceq_r(v85, R([vdupq_n_u32(0); 2]));
									v219 = and_r(v217, cne_r(v210, splat(6u32 as u32)));
									v222 = and_r(v219, ceq_r(v159, splat(0u32 as u32)));
									v223 = and_r(v214, v222);
									v224 = bsl_r(v223, splat(3u32 as u32), v159);
									(v197, v198, v199, v200) = (v224, v180, v205, v216);
									break 'b30;
								} else {
									(v197, v198, v199, v200) = (v159, v180, v97, v98);
									break 'b30;
								}
							} else {
								(v197, v198, v199, v200) = (v159, v158, v97, v98);
								break 'b30;
							}
						}
						v201 = bic_r(v109, v71);
						v202 = any(&v201);
						if v202 {
							v227 = iff89a64e3e6ac74d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v201, a0, v80, v84, v117, v114, v116);
							v228 = bsl_r(v201, v227, v90);
							(v89, v90, v91, v92, v93, v94, v95, v96, v97, v98) = (v201, v228, v114, v116, v117, v120, v197, v198, v199, v200);
							continue 'l9;
						} else {
							(v101, v102, v103, v104, v105) = (v120, v197, v198, v199, v200);
							break 'b14;
						}
					} else {
						(v101, v102, v103, v104, v105) = (v94, v95, v96, v97, v98);
						break 'b14;
					}
				} else {
					(v101, v102, v103, v104, v105) = (v94, v95, v96, v97, v98);
					break 'b14;
				}
			}
			if v73 {
				'b27: {
					v231 = ((-1i64 as i32) as i64);
					v232 = ia02f6f41be149642(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v72, a0, v80, v84, v231, v231);
					v234 = cgt_r(v101, splat(64u32 as u32));
					v235 = and_r(v72, v234);
					v236 = bic_r(v72, v234);
					v237 = bsl_r(v235, splat(1u32 as u32), v102);
					v238 = cgt_r(v232, splat(16u32 as u32));
					v241 = and_r(v238, ceq_r(v237, splat(0u32 as u32)));
					v242 = and_r(v236, v241);
					v243 = bsl_r(v242, splat(2u32 as u32), v237);
					v245 = cne_r(v243, splat(0u32 as u32));
					v246 = and_r(v72, v245);
					v247 = any(&v246);
					if v247 {
						{ let i = words2(v44); stj_u32(v246, v243, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v251 = orr_r(v71, v246);
						v254 = v251;
						break 'b27;
					} else {
						v254 = v71;
						break 'b27;
					}
				}
				v255 = bic_r(v72, v254);
				v256 = any(&v255);
				if v256 {
					v258 = v85;
					v259 = bic_r(v255, v258);
					v261 = add_r(v101, bsl_r(v259, splat(1u32 as u32), splat(0u32 as u32)));
					v264 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v261, splat(1u32 as u32))));
					{ let i = words2(v32); stj_u32(v255, add_r(v264, mul_r(splat(4u32 as u32), add_r(v103, v232))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v36); stj_u32(v255, bsl_r(v259, add_r(splat(2u32 as u32), v104), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v40); stj_u32(v255, orr_r(v261, R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `ch_next_step`, called.
pub(super) unsafe fn ib66f5f13fd976fc4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: u32;
	let mut v44: R<4>;
	let mut v47: u32;
	let mut v49: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v62: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v63: R<2>;
	let mut v82: R<4>;
	let mut v86: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(180u64 as u64));
			v21 = lda_u32(v20, v1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v1, v23);
			v25 = bic_r(v1, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((cx.fp as u64).wrapping_add(8960), 368);
					v33 = lda_u32(v20, v25);
					v34 = fla((cx.fp as u64).wrapping_add(20736), 368);
					v35 = (l64(a0)[first(&v25) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v25, v37);
					v39 = any(&v38);
					if v39 {
						v42 = (words2(v33)[first(&v25) & 7] as u32);
						i86cec2aef3dffb70(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v25, a0, v42, 0u32, a1, 1u32, a2);
						v44 = fla((cx.fp as u64).wrapping_add(64512), 368);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v25, 368);
						break 'b8;
					} else {
						v47 = (words2(v33)[first(&v25) & 7] as u32);
						i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v25, v35, v47, 0u32, a1, 1u32, a2);
						v49 = fla((cx.fp as u64).wrapping_add(64512), 368);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v25, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20736), &v25, 368);
				v53 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v25, v32);
				(v55, v56, v57, v58, v59) = (v25, v53, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v60 = any(&v55);
						if v60 {
							v66 = cne_r(v56, splat(4294967295u32 as u32));
							v67 = and_r(v55, v66);
							v68 = any(&v67);
							if v68 {
								'b17: {
									v71 = lda_u32(v20, v67);
									v72 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v67, a0, v71, v56);
									v73 = fla((cx.fp as u64).wrapping_add(40192), 80);
									v74 = (l64(a0)[first(&v67) & 7] as u64);
									v76 = eq64(a0, splat64(v74 as u64));
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v67, a0, v72);
										v82 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v67, 80);
										break 'b17;
									} else {
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v67, v74, v72);
										v86 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v67, 80);
										break 'b17;
									}
								}
								'b20: {
									v89 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v67, v73, v56, splat(2u32 as u32));
									v90 = lda_u32(v20, v67);
									v91 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v67, a0, v90, v56);
									if v78 {
										i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v67, a0, v91);
										v94 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v67, 80);
										break 'b20;
									} else {
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v67, v74, v91);
										v98 = fla((cx.fp as u64).wrapping_add(52224), 80);
										cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v67, 80);
										break 'b20;
									}
								}
								'b23: {
									v101 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v67, v73, v56, splat(3u32 as u32));
									v102 = ceq_r(a3, R([vdupq_n_u32(0); 2]));
									v103 = v102;
									v104 = and_r(v67, v103);
									v105 = any(&v104);
									if v105 {
										v107 = lt64s(a4, v89);
										v108 = eq64(a4, v89);
										v113 = bsl_r(v104, ceq_r(orr_r(v107, and_r(v108, lt64s(a5, v101))), R([vdupq_n_u32(0); 2])), v102);
										v116 = v113;
										break 'b23;
									} else {
										v116 = v102;
										break 'b23;
									}
								}
								'b28: {
									v117 = v116;
									v118 = and_r(v67, v117);
									v119 = bic_r(v67, v118);
									v120 = bic_r(v119, v24);
									v121 = any(&v120);
									if v121 {
										'b29: {
											v123 = ceq_r(v57, splat(4294967295u32 as u32));
											v124 = v123;
											v125 = bic_r(v120, v124);
											v126 = any(&v125);
											if v126 {
												v135 = lt64s(v89, v58);
												v136 = eq64(v89, v58);
												v140 = bsl_r(v125, orr_r(v135, and_r(v136, lt64s(v101, v59))), v123);
												v143 = v140;
												break 'b29;
											} else {
												v143 = v123;
												break 'b29;
											}
										}
										v144 = v143;
										v145 = and_r(v120, v144);
										v146 = bsl_r(v145, v56, v57);
										v147 = bsl_w(v145, v89, v58);
										v148 = bsl_w(v145, v101, v59);
										(v129, v130, v131) = (v146, v147, v148);
										break 'b28;
									} else {
										(v129, v130, v131) = (v57, v58, v59);
										break 'b28;
									}
								}
								v132 = bic_r(v67, v24);
								v133 = any(&v132);
								if v133 {
									v150 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v132, v32);
									v151 = bsl_r(v132, v150, v56);
									(v55, v56, v57, v58, v59) = (v132, v151, v129, v130, v131);
									continue 'l9;
								} else {
									v62 = v129;
									break 'b14;
								}
							} else {
								v62 = v57;
								break 'b14;
							}
						} else {
							v62 = v57;
							break 'b14;
						}
					}
					v63 = bsl_r(v25, v62, splat(4294967295u32 as u32));
					v30 = v63;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = iff89a64e3e6ac74d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn ib68167b2ee884640(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v46: R<4>;
	let mut v50: R<4>;
	let mut v48: R<4>;
	'b3: {
		v3 = k;
		v13 = (l64(a0)[first(&v3) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v3) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = iaf628212e35bb8a7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
			v31 = i525c3542e902ffc7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
			v36 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v31, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v29), 8u32);
			v38 = cge_r(v29, splat(8u32 as u32));
			v39 = bic_r(v3, v38);
			v40 = (!0u64);
			v46 = and_r(v36, bsl_w(v39, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v40 as u64)));
			v50 = v46;
			break 'b3;
		} else {
			v48 = i0b12af8cc09235ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, v22, a3);
			v50 = v48;
			break 'b3;
		}
	}
	return v50;
}

/// `merge_stats_items_inner`, called.
pub(super) unsafe fn ib6b853bc876c6537(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = i3ecf240295065e72(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_stmts`'s chunk of every lane.
pub(super) unsafe fn ib6c98fd45e20bf06(cx: Cx) {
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
	i7397fcbaeccf925f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f16_number`, called.
pub(super) unsafe fn ib6dabbe5215827b4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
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
		v14 = ib8dfcadc18c108ab(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = ie1b724098354ba17(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3);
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

/// `named_blocks_named_blocks_inner`, called.
pub(super) unsafe fn ib6ea4db8b690ba38(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, v60);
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
			v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v54, v126);
			v129 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v54, v129);
			v131 = (((v123 as u64)) as *const u64).read_unaligned();
			v132 = (v131 as u32);
			v133 = i43ae2ce8a0ee6715(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v54, v132);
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
									v169 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v165, v54, v132, v155);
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
									v178 = i0644ca2082667f87(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v175, splat64(v54 as u64), splat64(v123 as u64), v155, v156);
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
								ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v151, v189, a30, a31, a27);
								v196 = fla((cx.fp as u64).wrapping_add(31232), 8);
								cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(31232), &v151, 8);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(26112), &v151, 8);
								v199 = fla((cx.fp as u64).wrapping_add(26368), 8);
								v200 = v192;
								v201 = bic_r(v151, v200);
								v202 = bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32));
								v203 = fla((cx.fp as u64).wrapping_add(26624), 8);
								ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v151, v202, a30, a31, a27);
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
									v255 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v217, v253, splat(v132 as u32), v155);
									v256 = fla((cx.fp as u64).wrapping_add(34560), 80);
									i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v217, v253, v255);
									v258 = fla((cx.fp as u64).wrapping_add(46592), 80);
									cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v217, 80);
									v260 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v217, v256, v155, splat(v252 as u32));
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
				v145 = ibfc94ce243a3715c(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v127, v144, a30, a31, a27);
				v146 = (words2(v142)[first(&v6) & 7] as u32);
				v147 = ibfc94ce243a3715c(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v130, v146, a30, a31, a27);
				return ;
			}
		}
	}
}

/// `semi_change_header`'s chunk of every lane.
pub(super) unsafe fn ib729c7318bc37850(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ic3979f6a9c66d7ee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_step`, called.
pub(super) unsafe fn ib74899e5b7bf94cf(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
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

/// `consolidate_sort_items`'s chunk of every lane.
pub(super) unsafe fn ib7688dc81f259c1b(cx: Cx) {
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
	i45d3afa24491cab4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_col`, called.
pub(super) unsafe fn ib7805452aa38d351(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = ia5366a055fbbec10(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `k0_pass_clear_items_n`, called.
pub(super) unsafe fn ib7a655649a6d2460(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `i128_max`, called.
pub(super) unsafe fn ib7aa8e6ee3102187(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla((cx.fp as u64).wrapping_add(3328), 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3336), 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(3328), &v0, 16);
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `po_term`, called.
pub(super) unsafe fn ib7d77e01b0b07331(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: i64;
	let mut v15: i64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u64).read_unaligned();
		v13 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v15 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v16 = i54b5719970ad2a13(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v13, v15, a2);
		v17 = i82e1d648559bb3f9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v11, v13, v15, v16, a3);
		(((a4 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v20 = ceq_r(v17, splat(4294967295u32 as u32));
		v21 = and_r(v1, v20);
		v22 = bic_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v26 = ieb4c31335e295be9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v22, a0, v13, cat_w(v17, R([vdupq_n_u32(0); 2])), a4);
			v27 = bsl_r(v22, v26, splat(0u32 as u32));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v30;
}

/// `wv_live`, called.
pub(super) unsafe fn ib7e92f042f8b83fc(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = cle_r(a1, splat(1u32 as u32));
			v26 = and_r(v2, v25);
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				'b10: {
					v35 = ceq_r(a1, splat(2u32 as u32));
					v36 = and_r(v27, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = i4e059ede5928e9a4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v36, a0, a2);
							v44 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v40, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
							v45 = v44;
							v46 = and_r(v36, v45);
							v47 = any(&v46);
							if v47 {
								v55 = i3de1869b9da57bc0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v46, a0, a2);
								v57 = bsl_r(v46, cne_r(v55, splat(4294967295u32 as u32)), v44);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v44;
								break 'b11;
							}
						}
						v61 = bsl_r(v36, v60, splat(if true { u32::MAX } else { 0 }));
						v62 = orr_r(v26, v36);
						(v50, v51) = (v62, v61);
						break 'b10;
					} else {
						(v50, v51) = (v26, splat(if true { u32::MAX } else { 0 }));
						break 'b10;
					}
				}
				v52 = bic_r(v27, v50);
				v53 = any(&v52);
				if v53 {
					'b18: {
						v65 = ceq_r(a1, splat(3u32 as u32));
						v66 = and_r(v52, v65);
						v67 = any(&v66);
						if v67 {
							'b19: {
								v70 = ib52a55dbf4c327fe(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a2);
								v71 = v70;
								v72 = and_r(v66, v71);
								v73 = any(&v72);
								if v73 {
									v81 = i3de1869b9da57bc0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v72, a0, a2);
									v83 = bsl_r(v72, cne_r(v81, splat(4294967295u32 as u32)), v70);
									v86 = v83;
									break 'b19;
								} else {
									v86 = v70;
									break 'b19;
								}
							}
							v87 = bsl_r(v66, v86, v51);
							v88 = orr_r(v50, v66);
							(v76, v77) = (v88, v87);
							break 'b18;
						} else {
							(v76, v77) = (v50, v51);
							break 'b18;
						}
					}
					v78 = bic_r(v52, v76);
					v79 = any(&v78);
					if v79 {
						'b24: {
							v91 = ceq_r(a1, splat(4u32 as u32));
							v92 = and_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = lda_u64(add64(a0, splat64(16u64 as u64)), v92);
								v102 = lda_u32(add64(v97, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
								v104 = bsl_r(v92, cne_r(v102, splat(0u32 as u32)), v77);
								v105 = orr_r(v76, v92);
								(v108, v109) = (v105, v104);
								break 'b24;
							} else {
								(v108, v109) = (v76, v77);
								break 'b24;
							}
						}
						v110 = bic_r(v78, v108);
						v111 = any(&v110);
						if v111 {
							'b31: {
								v114 = ceq_r(a1, splat(5u32 as u32));
								v115 = and_r(v110, v114);
								v116 = any(&v115);
								if v116 {
									'b32: {
										v119 = fla((cx.fp as u64).wrapping_add(768), 8);
										{ let i = words2(iota(0)); stj_u64(v115, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v121 = i6f9c82587df881fd(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, a0, a2, v119);
										v122 = v121;
										v123 = bic_r(v115, v122);
										v124 = any(&v123);
										if v124 {
											v133 = fla((cx.fp as u64).wrapping_add(1024), 24);
											v134 = i1bfa9519fc91a070(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, a0, a2, v133);
											v135 = bsl_r(v123, v134, v121);
											v138 = v135;
											break 'b32;
										} else {
											v138 = v121;
											break 'b32;
										}
									}
									v139 = bsl_r(v115, v138, v109);
									v140 = orr_r(v108, v115);
									(v127, v128) = (v140, v139);
									break 'b31;
								} else {
									(v127, v128) = (v108, v109);
									break 'b31;
								}
							}
							v129 = bic_r(v110, v127);
							v131 = bsl_r(v129, ceq_r(a2, splat(0u32 as u32)), v128);
							v32 = v131;
							break 'b5;
						} else {
							v32 = v109;
							break 'b5;
						}
					} else {
						v32 = v77;
						break 'b5;
					}
				} else {
					v32 = v51;
					break 'b5;
				}
			} else {
				v32 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = i2f9017db7689ff1b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `sk_byte`, called.
pub(super) unsafe fn ib82afb036c59f16c(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v8: u8;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u8;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: u8;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b5: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u8;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(8u64 as u64));
				v17 = lda_u32(v16, v2);
				v19 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
				v21 = cge_r(v17, v19);
				v22 = and_r(v2, v21);
				v23 = any(&v22);
				if v23 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v22, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					(v33, v34) = (v22, 0u8);
					break 'b6;
				} else {
					(v33, v34) = (v4, v8);
					break 'b6;
				}
			}
			v35 = bic_r(v2, v33);
			v36 = any(&v35);
			if v36 {
				v38 = lda_u64(a0, v35);
				v39 = lda_u32(v16, v35);
				sta_u32(v16, v35, add_r(v39, splat(1u32 as u32)));
				v44 = lda_u8(add64(v38, cat_w(v39, R([vdupq_n_u32(0); 2]))), v35);
				v45 = bsl_r(v35, v44, splat(v34 as u32));
				v27 = v45;
				break 'b5;
			} else {
				v27 = splat(v34 as u32);
				break 'b5;
			}
		} else {
			v25 = ib048dce55672c92e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `wv_index`, called.
pub(super) unsafe fn ib874fba782827c92(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v1);
			v18 = add64(a0, splat64(40u64 as u64));
			v19 = lda_u64(v16, v1);
			v20 = i563dfa148b9776ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v17, v18, v19, a1);
			(v26, v27, v28, v29) = (v1, v20, v5, splat64((0i64 as i64) as u64));
			'l3: loop {
				v30 = any(&v26);
				if v30 {
					v33 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v26, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v39 = ceq_r(v27, a2);
							v40 = and_r(v34, v39);
							v41 = orr_r(v28, v40);
							v42 = bic_r(v34, v41);
							v43 = any(&v42);
							if v43 {
								v46 = ib52a55dbf4c327fe(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, v27);
								v47 = v46;
								v48 = and_r(v42, v47);
								v50 = bsl_w(v48, add64(v29, splat64((1i64 as i64) as u64)), v29);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v29;
								break 'b11;
							}
						}
						if v43 {
							v55 = i1d7ce24a119485ea(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, a1, v27);
							v56 = bsl_r(v42, v55, v27);
							(v26, v27, v28, v29) = (v42, v56, v41, v53);
							continue 'l3;
						} else {
							v24 = v53;
							break 'b4;
						}
					} else {
						v24 = v29;
						break 'b4;
					}
				} else {
					v24 = v29;
					break 'b4;
				}
			}
		} else {
			v22 = i0fe649c5abed68ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `xctx`, called.
pub(super) unsafe fn ib8b5440f4f0ec24d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18944), 288);
	v16 = lda_u64(a0, v2);
	{ let i = words2(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18952), 288);
	{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18960), 288);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18960)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18964), 288);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18964)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18968), 288);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18968)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18972), 288);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18972)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18976), 288);
	v38 = lda_u32(a1, v2);
	{ let i = words2(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18976)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18980), 288);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 2]))), v2);
	{ let i = words2(iota(0)); stj_u32(v2, (lo::<2, 4>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18980)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), l64(add64(a1, splat64(232u64 as u64))), &v2, 248);
	v58 = fla((cx.fp as u64).wrapping_add(28160), 288);
	cpyb((cx.fp as u64).wrapping_add(28160), (cx.fp as u64).wrapping_add(18944), &v2, 288);
	return ;
}


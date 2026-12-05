//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_docs_inner`, called.
pub(super) unsafe fn i63db5d2257677d5b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v11: R<2>;
	let mut v43: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v112: R<2>;
	let mut v109: u32;
	let mut v110: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v126: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v165: R<4>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: R<4>;
	let mut v172: R<4>;
	let mut v174: u32;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: u32;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v239: bool;
	let mut v203: R<4>;
	let mut v205: u32;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v241: R<2>;
	let mut v232: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v265: R<2>;
	v11 = k;
	v43 = 0u32;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64).wrapping_add(8704);
	v61 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(51200);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, a29);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v86 = a29.wrapping_sub(v70);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = v87;
			v89 = and_r(v11, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v92 = a27.wrapping_add(0u64);
					v97 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v98 = (v86 >= v97);
					if v98 {
						v112 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v109 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v110 = (v109 != 0u32);
							if v110 {
								v125 = splat(if v110 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v121 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v123 = bsl_r(v89, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
								v125 = v123;
								break 'b13;
							}
						}
						v126 = bsl_r(v89, v125, splat(if v98 { u32::MAX } else { 0 }));
						v112 = v126;
						break 'b8;
					}
				}
				v113 = v112;
				v114 = bic_r(v89, v113);
				v116 = (words2(bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)))[first(&v89) & 7] as u32);
				(((v92 as u64)) as *mut u32).write_unaligned(v116);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v103 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (v103 != 0u32);
		if v104 {
			return ;
		} else {
			v130 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v130);
			v132 = (cx.fp as u64).wrapping_add(34304);
			core::ptr::copy((v60 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
			v134 = (((v77 as u64)) as *const u64).read_unaligned();
			v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v11, v132, ((v134 as u32)));
			v138 = (((v74.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v138);
			v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v147 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v85, 2u32, splat64(((400u32.wrapping_add(4u32.wrapping_mul((((v141 as u32)).wrapping_add(1u32)))) as u64)) as u64));
			v149 = ceq_r(v147, R([vdupq_n_u32(0); 2]));
			v150 = and_r(v11, v149);
			v151 = bic_r(v11, v150);
			v152 = any(&v151);
			if v152 {
				'b18: {
					v154 = (v86 == 0u32);
					if v154 {
						v157 = bsl_r(v151, v87, splat(if v154 { u32::MAX } else { 0 }));
						v160 = v157;
						break 'b18;
					} else {
						v160 = splat(if v154 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b22: {
					v161 = v160;
					v162 = and_r(v151, v161);
					v163 = any(&v162);
					if v163 {
						v165 = fla((cx.fp as u64).wrapping_add(22016), 16);
						v167 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v162, v60, v167);
						v169 = fla((cx.fp as u64).wrapping_add(34560), 16);
						zrob((cx.fp as u64).wrapping_add(34560), &v162, 16);
						{ let i = words2(iota(0)); stj_u64(v162, splat64(v168 as u64), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v172 = fla((cx.fp as u64).wrapping_add(34568), 16);
						v174 = (((v168.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words2(iota(0)); stj_u32(v162, splat(v174 as u32), |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v176 = fla((cx.fp as u64).wrapping_add(35328), 16);
						cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(34560), &v162, 16);
						v178 = fla((cx.fp as u64).wrapping_add(22528), 16);
						cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(35328), &v162, 16);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22528), &v162, 16);
						(v191, v192, v193, v194) = (v162, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32));
						'l21: loop {
							v195 = any(&v191);
							if v195 {
								v198 = clt_r(v192, splat(3u32 as u32));
								v199 = and_r(v191, v198);
								v200 = any(&v199);
								if v200 {
									v203 = fla((cx.fp as u64).wrapping_add(23296), 24);
									v205 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
									v206 = bsl_r(v199, splat(v205 as u32), v193);
									v208 = add_r(sub_r(v206, splat(3u32 as u32)), v192);
									v209 = fla((cx.fp as u64).wrapping_add(24064), 24);
									i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v199, v139, v208);
									v211 = fla((cx.fp as u64).wrapping_add(36864), 24);
									cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(36864), &v199, 24);
									cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(24064), &v199, 24);
									v214 = i66d832fc927040ed(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v199, v203);
									v215 = i18beaed0f1209355(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v199, v165, v203, v214);
									v217 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v192));
									v219 = add64(splat64(v131 as u64), cat_w(v217, R([vdupq_n_u32(0); 2])));
									v221 = ceq_r(v215, splat(4294967295u32 as u32));
									v222 = and_r(v199, v221);
									v223 = bic_r(v199, v221);
									v225 = bsl_r(v223, v215, bsl_r(v222, splat(0u32 as u32), v194));
									{ let i = words2(v217); stj_u32(v199, v225, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v227 = bic_r(v199, v150);
									v228 = any(&v227);
									if v228 {
										v232 = bsl_r(v227, add_r(v192, splat(1u32 as u32)), v192);
										(v191, v192, v193, v194) = (v227, v232, v206, v225);
										continue 'l21;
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
					} else {
						break 'b22;
					}
				}
				v183 = fla((cx.fp as u64).wrapping_add(22016), 168);
				v184 = fla((cx.fp as u64).wrapping_add(27392), 168);
				i607663bbedcfcbdf(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v151, v60, v136, v139, v86);
				v186 = fla((cx.fp as u64).wrapping_add(46080), 168);
				cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(46080), &v151, 168);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(27392), &v151, 168);
				v189 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v151, v60, v136, v86);
				(v235, v236, v237, v238) = (v151, a30, splat(v43 as u32), splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v239 = any(&v235);
						if v239 {
							v247 = clt_r(v236, splat(v189 as u32));
							v248 = and_r(v235, v247);
							v249 = any(&v248);
							if v249 {
								v252 = ib2ad8876e5aca71c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v248, v183, v236);
								v253 = v252;
								v254 = and_r(v248, v253);
								v255 = bic_r(v248, v253);
								v257 = bsl_r(v255, splat(0u32 as u32), bsl_r(v254, splat(1u32 as u32), v237));
								v259 = bsl_r(v248, add_r(v238, v257), v238);
								v260 = bic_r(v248, v150);
								v261 = any(&v260);
								if v261 {
									v265 = bsl_r(v260, add_r(v236, splat(a31 as u32)), v236);
									(v235, v236, v237, v238) = (v260, v265, v257, v259);
									continue 'l25;
								} else {
									v241 = v259;
									break 'b34;
								}
							} else {
								v241 = v238;
								break 'b34;
							}
						} else {
							v241 = v238;
							break 'b34;
						}
					}
					v242 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v151, v241, a30, a31, a27);
					v243 = and_r(v151, v88);
					v244 = any(&v243);
					if v244 {
						(((v131.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v86)) as u64))) as u64)) as *mut u32).write_unaligned(v242);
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
}

/// `clif_tape_parent`, called.
pub(super) unsafe fn i647e94852b3e58af(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i0fcba925b152c242(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i6be459a7c190c0e7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i3c8bd56d65bac9dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wave_semi_count_items`'s chunk of every lane.
pub(super) unsafe fn i653af637c9d679b9(cx: Cx) {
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
	i33333c0beb39d348(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `member_kills_n`, called.
pub(super) unsafe fn i656a630378dcdbc5(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v1 = k;
		v8 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v9 = v8;
		v10 = and_r(v1, v9);
		v11 = bic_r(v1, v9);
		v13 = lda_u32(add64(a0, splat64(48u64 as u64)), v10);
		v15 = lda_u32(add64(a0, splat64(44u64 as u64)), v10);
		v16 = sub_r(v13, v15);
		v17 = any(&v11);
		if v17 {
			v19 = add64(a0, splat64(16u64 as u64));
			v20 = lda_u64(v19, v11);
			v21 = ic8d575705eb9a92a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, v20);
			v22 = lda_u64(v19, v11);
			v24 = lda_u32(add64(v22, splat64(8u64 as u64)), v11);
			v26 = bsl_r(v11, sub_r(v21, v24), v16);
			v29 = v26;
			break 'b3;
		} else {
			v29 = v16;
			break 'b3;
		}
	}
	return v29;
}

/// `house_clear_inner`, called.
pub(super) unsafe fn i656d007e82081f0e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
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
			'b13: {
				v113 = (((v70.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `src_cmp`, called.
pub(super) unsafe fn i65c06abac0050d68(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v60: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v12 = 0i32;
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v17 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v19, v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(v12 as u32), splat(v12 as u32), v6);
	'l1: loop {
		'b6: {
			v24 = any(&v19);
			if v24 {
				v32 = clt_r(v20, splat(v17 as u32));
				v33 = and_r(v19, v32);
				v34 = any(&v33);
				if v34 {
					v37 = add_r(splat(48u32 as u32), v20);
					v40 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v33, v37), 1);
					v41 = v40;
					v42 = i808da88a5a4934b6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a1, v41);
					v43 = i808da88a5a4934b6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a2, v41);
					v45 = ne64(v42, v43);
					v46 = and_r(v33, v45);
					v48 = lt64s(v42, v43);
					v49 = and_r(v46, v48);
					v50 = bic_r(v46, v48);
					v52 = bsl_r(v50, splat((1i64 as i32) as u32), bsl_r(v49, splat((-1i64 as i32) as u32), v21));
					v53 = bsl_r(v46, v52, v22);
					v54 = orr_r(v23, v46);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23) = (v55, v60, v52, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v1, v26);
		return bsl_r(v28, splat((0i64 as i32) as u32), v27);
	}
}

/// `runs_set`, called.
pub(super) unsafe fn i6631ff387c6dd902(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<4>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 7] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
			sta_u32(v48, v29, (lo::<2, 4>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `semi_change_semi_items`'s chunk of every lane.
pub(super) unsafe fn i66380f30668381a4(cx: Cx) {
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
	i9be13b63b3e4e5d2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_compare`, called.
pub(super) unsafe fn i666126ce3a9f4857(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `merge_count_items_inner`, called.
pub(super) unsafe fn i6676ff62f606bf1f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = iec00180515112214(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61) & 7] as u32);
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

/// `consolidate_passes_items`'s chunk of every lane.
pub(super) unsafe fn i66a092962ad1ffa2(cx: Cx) {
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
	i4521654238c28f69(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
pub(super) unsafe fn i66d5e34f63844ff7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v68: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v102: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v121: R<2>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i0b12af8cc09235ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<2, 4>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i3ae9730b566e7f97(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v121 = bsl_r(v116, add_r(v98, splat(1u32 as u32)), v98);
									(v97, v98, v99) = (v116, v121, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<2, 4>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `atom_hash`, called.
pub(super) unsafe fn i66d832fc927040ed(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v94: R<4>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	v2 = k;
	v7 = 0u32;
	v13 = fla((cx.fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v15, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = i5f0f5db04d6594a0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(v45, v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(4 * r))));
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v45).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 2]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v83 = bsl_r(v53, add_r(v45, splat(1u32 as u32)), v45);
									v85 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v83, v85, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v88 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v89 = bsl_w(v28, v88, v22);
				v92 = v89;
				break 'b12;
			} else {
				v92 = v22;
				break 'b12;
			}
		}
		v94 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, cat_w(v20, R([vdupq_n_u32(0); 2])));
		return v94;
	}
}

/// `delta_batch_in`'s chunk of every lane.
pub(super) unsafe fn i66fbf38f0a95d0bd(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i0586aa4f98b03d5d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `wave_gate_lowest_inner`, called.
pub(super) unsafe fn i67202110bf354f63(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: R<2>;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v100: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v101: R<2>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v68 = a4.wrapping_add(v67);
			v69 = a5.wrapping_add(v67);
			v72 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v77 = (((v68.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v78 = cge_r(v72, splat(v77 as u32));
			v79 = v78;
			v80 = bic_r(v5, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v84 = (((v69.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v85 = (v84 != 0u32);
					if v85 {
						v100 = splat(if v85 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v96 = (((v69.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v98 = bsl_r(v80, splat(if ((v96 != 0u32)) { u32::MAX } else { 0 }), splat(if v85 { u32::MAX } else { 0 }));
						v100 = v98;
						break 'b8;
					}
				}
				v101 = bsl_r(v80, v100, v78);
				v88 = v101;
				break 'b7;
			} else {
				v88 = v78;
				break 'b7;
			}
		}
		v89 = v88;
		v90 = and_r(v5, v89);
		v91 = bic_r(v5, v90);
		v92 = any(&v91);
		if v92 {
			v104 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v105 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v91, v47, v104);
			v106 = mul_r(splat(8u32 as u32), v72);
			v109 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(5u32 as u32))));
			v112 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v91, v109), 1);
			v114 = ceq_r(v112, splat(1u32 as u32));
			v115 = and_r(v91, v114);
			v116 = any(&v115);
			if v116 {
				v119 = v105.wrapping_add(372u64);
				v122 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(4u32 as u32))));
				v125 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v115, v122), 1);
				{ let b = bits(&v115); let xs = words2(sub_r(splat(4294967295u32 as u32), v125)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v119 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i67b4eb5f18b84580(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v23: R<4>;
	let mut v25: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v78: R<4>;
	let mut v79: bool;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v91: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<4>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v111: bool;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v119: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v135: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v167: R<2>;
	let mut v149: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v217: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 2]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 2]));
		v25 = (((a2 & 63u32)) as u64);
		v27 = add64(shr64(v23, (v25 as u32) % 64), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v28)));
		v36 = sub64(v23, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v25 as u32) % 64));
		v37 = add_r(splat(a2 as u32), v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<2, 4>(shrv64(v36, and_r(lo::<2, 4>(cat_w(v40, R([vdupq_n_u32(0); 2]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<2, 4>(v36)), v53);
		v58 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i89f6d1db711224bf(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(splat(a1 as u32), and_r((lo::<2, 4>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, splat(a1 as u32), splat(a2 as u32), a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				if ((((((v83 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v95 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
						v96 = bsl_r(v68, v95, splat(0u32 as u32));
						v98 = bsl_w(v68, cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
						v102 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v68, splat(v102 as u32), splat(0u32 as u32));
						v107 = cne_r(and_r(ceq_r(v103, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v108 = and_r(v68, v107);
						v109 = bic_r(v68, v107);
						v110 = bsl_w(v108, v98, splat64(0u64 as u64));
						v111 = any(&v109);
						if v111 {
							'b17: {
								v125 = cne_r(and_r(ceq_r(v103, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v126 = and_r(v109, v125);
								v127 = bic_r(v109, v125);
								v130 = bsl_w(v126, sx64(v96), splat64(0u64 as u64));
								v131 = any(&v127);
								if v131 {
									'b19: {
										v141 = bsl_r(v127, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v144 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v141), 1);
										v145 = bsl_r(v127, v144, splat(0u32 as u32));
										if v131 {
											(v151, v152, v153, v154, v155, v156, v157, v158) = (v127, splat(0u32 as u32), v145, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v162 = cne_r(and_r(clt_r(v152, v153), splat(1)), splat((0i64 as i32) as u32));
													v163 = and_r(v151, v162);
													v164 = bic_r(v151, v162);
													v165 = any(&v163);
													if v165 {
														v173 = add_r(v152, R(core::array::from_fn(|r| vshlq_u32(sub_r(v153, v152).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v175 = bsl_r(v163, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v154);
														v177 = add_r(add_r(v141, v175), splat(8u32 as u32));
														v180 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v163, v177), 1);
														v182 = and_r(cle_r(v180, a3), splat(1));
														v183 = add_r(v173, splat(1u32 as u32));
														v185 = cne_r(v182, splat((0i64 as i32) as u32));
														v186 = and_r(v163, v185);
														v187 = bic_r(v163, v185);
														v189 = bsl_r(v187, v152, bsl_r(v186, v183, v155));
														v191 = bsl_r(v187, v173, bsl_r(v186, v153, v156));
														v192 = bsl_r(v163, v189, v152);
														v193 = bsl_r(v163, v191, v153);
														(v196, v197, v198, v199, v200) = (v192, v193, v175, v189, v191);
														break 'b24;
													} else {
														(v196, v197, v198, v199, v200) = (v152, v153, v154, v155, v156);
														break 'b24;
													}
												}
												v201 = bsl_r(v164, v196, v157);
												v202 = orr_r(v158, v164);
												v203 = bic_r(v151, v202);
												v204 = any(&v203);
												if v204 {
													(v151, v152, v153, v154, v155, v156, v157, v158) = (v203, v196, v197, v198, v199, v200, v201, v202);
													continue 'l18;
												} else {
													v167 = v201;
													break 'b19;
												}
											}
										} else {
											v167 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v131 {
										v210 = add_r(add_r(v141, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v213 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v210), 1);
										v217 = bsl_w(v127, orr_r(shl64(cat_w(v213, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v98), v130);
										v148 = v217;
										break 'b17;
									} else {
										v148 = v130;
										break 'b17;
									}
								} else {
									v148 = v130;
									break 'b17;
								}
							}
							v149 = bsl_w(v109, v148, v110);
							v134 = v149;
							break 'b14;
						} else {
							v134 = v110;
							break 'b14;
						}
					}
					v135 = bsl_w(v68, v134, splat64(0u64 as u64));
					v118 = v135;
					break 'b11;
				} else {
					v115 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
					v116 = bsl_w(v68, v115, splat64(0u64 as u64));
					v118 = v116;
					break 'b11;
				}
			}
			v119 = bsl_w(v68, v118, v78);
			v91 = v119;
			break 'b8;
		} else {
			v91 = v78;
			break 'b8;
		}
	}
	return v91;
}

/// `wave_join_count_items_inner`, called.
pub(super) unsafe fn i67cdda1110d8b6c6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_row_hash`, called.
pub(super) unsafe fn i6817b9f8a0ec3a96(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v28: R<2>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	v1 = k;
	v13 = 0u32;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24, v25) = (v1, splat(0u32 as u32), splat(v13 as u32), v20);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v32 = add_r(a8, splat(8u32 as u32));
				v35 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v22, v32), 1);
				v36 = bsl_r(v22, v35, v24);
				v38 = clt_r(v23, v36);
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					v43 = (words2(v23)[first(&v39) & 7] as u32);
					v44 = i22738fc79bb0941e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v43);
					v45 = v44;
					v49 = bsl_r(v39, mul_r(eor_r(v25, (lo::<2, 4>(v45))), splat(2246822519u32 as u32)), v25);
					v54 = bsl_r(v39, mul_r(eor_r(v49, (lo::<2, 4>(shr64(v45, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v25);
					if v40 {
						v58 = bsl_r(v39, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23, v24, v25) = (v39, v58, v36, v54);
						continue 'l1;
					} else {
						v28 = v54;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		return eor_r(v28, R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `consolidate_digests_items`'s chunk of every lane.
pub(super) unsafe fn i685d4a273e2dfc12(cx: Cx) {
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
	ibb59ccab65e3ce77(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i68b8f5183f51c510(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 2]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 2])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<2, 4>(cat_w(v57, R([vdupq_n_u32(0); 2]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 2]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `ch_sk`, called.
pub(super) unsafe fn i6916faab33c77e34(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: R<2>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v6, a1);
	v8 = fla((cx.fp as u64).wrapping_add(14080), 80);
	i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v7);
	v10 = fla((cx.fp as u64).wrapping_add(26112), 80);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
	v12 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v8, a1, splat(2u32 as u32));
	return v12;
}

/// `merge_sketch`'s chunk of every lane.
pub(super) unsafe fn i691ba710834a1ba9(cx: Cx) {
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
	i97971a27934ef44f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_sketch_items`'s chunk of every lane.
pub(super) unsafe fn i692f330dfb14660e(cx: Cx) {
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
	i89146c36f9c3a8b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_rel`, called.
pub(super) unsafe fn i6940116a4d157558(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v36: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v19 = ceq_r(a2, splat(0u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				(v30, v31, v32, v33) = (v21, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v34 = any(&v30);
						if v34 {
							v51 = clt_r(a1, splat(8u32 as u32));
							v52 = and_r(v30, v51);
							v53 = bic_r(v30, v51);
							v55 = bsl_r(v53, splat(8u32 as u32), bsl_r(v52, a1, v32));
							v57 = clt_r(v31, v55);
							v58 = and_r(v30, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v33;
								v63 = bic_r(v58, v62);
								v67 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v31), R([vdupq_n_u32(0); 2]))), v63);
								v71 = bsl_r(v58, orr_r(v33, ceq_r(v67, a2)), v33);
								v72 = bic_r(v58, v20);
								v73 = any(&v72);
								if v73 {
									v77 = bsl_r(v72, add_r(v31, splat(1u32 as u32)), v31);
									(v30, v31, v32, v33) = (v72, v77, v55, v71);
									continue 'l6;
								} else {
									v36 = v71;
									break 'b11;
								}
							} else {
								v36 = v33;
								break 'b11;
							}
						} else {
							v36 = v33;
							break 'b11;
						}
					}
					v38 = ceq_r(v36, R([vdupq_n_u32(0); 2]));
					v39 = bic_r(v21, v38);
					v41 = lda_u8(add64(a0, splat64(48u64 as u64)), v39);
					v44 = ceq_r(v41, splat(0u32 as u32));
					v45 = bic_r(v39, v44);
					v48 = bsl_r(v21, bsl_r(v39, bsl_r(v45, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v26 = v48;
					break 'b5;
				}
			} else {
				v26 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v24 = i6bf9a12ce3f51c76(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `merge_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i695ab5d17e575099(cx: Cx) {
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
	i4db4a80aa7283919(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `unheld_one`, called.
pub(super) unsafe fn i698cfb00b3c79450(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<4>, a4: u32, a5: u32, a6: R<4>, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v15: i64;
	let mut v20: i32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<4>;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v104: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: bool;
	let mut v144: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v154: R<4>;
	let mut v159: R<4>;
	let mut v160: i32;
	let mut v179: R<4>;
	let mut v183: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v15 = 0i64;
		v20 = 0i32;
		v22 = (l64(a0)[first(&v4) & 7] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = (l64(a3)[first(&v4) & 7] as u64);
		v28 = eq64(a3, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a6)[first(&v4) & 7] as u64);
		v33 = eq64(a6, splat64(v31 as u64));
		v34 = bic_r(v4, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i94818beb03ed6172(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(a1 as u32), a2);
			v40 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
			v41 = and_r(v4, v40);
			v42 = bic_r(v4, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v49 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v42, a0, splat(a1 as u32), a2);
					v50 = fla((cx.fp as u64).wrapping_add(15616), 80);
					v51 = (l64(a0)[first(&v42) & 7] as u64);
					v53 = eq64(a0, splat64(v51 as u64));
					v54 = bic_r(v42, v53);
					v55 = any(&v54);
					if v55 {
						i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v42, a0, v49);
						v59 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v42, 80);
						break 'b8;
					} else {
						i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v42, v51, v49);
						v63 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v42, 80);
						break 'b8;
					}
				}
				v66 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v42, v50, a2, splat(a5 as u32));
				v68 = lda_u32(add64(a3, splat64(336u64 as u64)), v42);
				v70 = lda_u32(add64(a3, splat64(332u64 as u64)), v42);
				v72 = clt_r(v68, v70);
				v73 = bic_r(v42, v72);
				v74 = bsl_r(v73, v70, v68);
				(v76, v77, v78, v79, v80, v81, v82) = (v42, splat(0u32 as u32), v74, splat(v20 as u32), splat(0u32 as u32), v41, v13);
				'l9: loop {
					'b14: {
						v83 = any(&v76);
						if v83 {
							v89 = clt_r(v77, v78);
							v90 = and_r(v76, v89);
							v91 = any(&v90);
							if v91 {
								'b19: {
									v95 = R(core::array::from_fn(|r| vshlq_u32(add_r(v77, v78).0[r], vdupq_n_s32(-1))));
									v96 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v90, a3, v95, splat(0u32 as u32));
									v98 = eq64(v96, v66);
									v99 = and_r(v90, v98);
									v100 = any(&v99);
									if v100 {
										v104 = lda_u64(add64(a3, splat64(600u64 as u64)), v99);
										v110 = lda_u32(add64(a3, add64(v104, cat_w(mul_r(splat(4u32 as u32), v95), R([vdupq_n_u32(0); 2])))), v99);
										v111 = bsl_r(v99, v110, v79);
										v113 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v111.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v114 = and_r(v99, v113);
										v115 = bsl_r(v114, splat(0u32 as u32), v80);
										v116 = orr_r(v81, v114);
										v117 = bic_r(v99, v82);
										v118 = bic_r(v117, v116);
										v119 = orr_r(v82, v118);
										(v122, v123, v124, v125) = (v119, v116, v111, v115);
										break 'b19;
									} else {
										(v122, v123, v124, v125) = (v82, v81, v79, v80);
										break 'b19;
									}
								}
								v126 = bic_r(v90, v122);
								v127 = bic_r(v126, v123);
								v129 = lt64s(v96, v66);
								v130 = and_r(v127, v129);
								v131 = bic_r(v127, v129);
								v133 = bsl_r(v130, add_r(v95, splat(1u32 as u32)), v77);
								v134 = bsl_r(v131, v95, v78);
								(v76, v77, v78, v79, v80, v81, v82) = (v127, v133, v134, v124, v125, v123, v122);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
					v85 = bic_r(v42, v81);
					v86 = any(&v85);
					if v86 {
						'b23: {
							v137 = ne64(a6, splat64(0u64 as u64));
							v138 = and_r(v85, v137);
							v139 = any(&v138);
							if v139 {
								(v146, v147, v148) = (v138, splat(0u32 as u32), splat64(v15 as u64));
								'l22: loop {
									'b28: {
										v149 = any(&v146);
										if v149 {
											v165 = clt_r(v147, splat(a4 as u32));
											v166 = and_r(v146, v165);
											v167 = any(&v166);
											if v167 {
												'b31: {
													v170 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v166, a0, splat(a1 as u32), a2);
													v171 = (l64(a0)[first(&v166) & 7] as u64);
													v173 = eq64(a0, splat64(v171 as u64));
													v174 = bic_r(v166, v173);
													v175 = any(&v174);
													if v175 {
														i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v166, a0, v170);
														v179 = fla((cx.fp as u64).wrapping_add(27648), 80);
														cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v166, 80);
														break 'b31;
													} else {
														i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v166, v171, v170);
														v183 = fla((cx.fp as u64).wrapping_add(27648), 80);
														cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v166, 80);
														break 'b31;
													}
												}
												v186 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v166, v50, a2, v147);
												v187 = bsl_w(v166, v186, v148);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v166, a6, a7, v147, v187);
												v189 = bic_r(v166, v81);
												v190 = any(&v189);
												if v190 {
													v193 = bsl_r(v189, add_r(v147, splat(1u32 as u32)), v147);
													(v146, v147, v148) = (v189, v193, v187);
													continue 'l22;
												} else {
													break 'b28;
												}
											} else {
												break 'b28;
											}
										} else {
											break 'b28;
										}
									}
									v151 = bic_r(v138, v81);
									v152 = ((-1i64 as i32) as u32);
									v154 = lda_u64(add64(a6, splat64(600u64 as u64)), v151);
									v159 = add64(a6, add64(v154, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 2]))));
									v160 = (v152 as i32);
									sta_u32(v159, v151, splat(v160 as u32));
									i274f3b13a6c53506(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v151, a6, a7, splat(v160 as u32));
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
						v144 = bsl_r(v85, splat(1u32 as u32), v80);
						v47 = v144;
						break 'b5;
					} else {
						v47 = v80;
						break 'b5;
					}
				}
			} else {
				v47 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v45 = iabaf7463e6a650e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v22, a1, a2, v26, a4, a5, v31, a7);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `merge_digests`'s chunk of every lane.
pub(super) unsafe fn i69919521de508584(cx: Cx) {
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
	icfea073ca7120c75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe fn i6999476bd510268c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53) & 7] as u32);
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

/// `wv_rhead`, called.
pub(super) unsafe fn i69f6fca42b27f1ab(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = fla((cx.fp as u64).wrapping_add(9728), 48);
				cpy(at((cx.fp as u64).wrapping_add(9728), iota(0), 48), [(v43 as u64); 8], &v40, 48);
				v46 = fla((cx.fp as u64).wrapping_add(9760), 48);
				v47 = ld_u32(((cx.fp as u64).wrapping_add(9760)) as *const u8, iota(0), 48);
				v48 = cle_r(v47, splat(1u32 as u32));
				v49 = v48;
				v50 = bic_r(v40, v49);
				v51 = fla((cx.fp as u64).wrapping_add(9764), 48);
				v52 = ld_u32(((cx.fp as u64).wrapping_add(9764)) as *const u8, iota(0), 48);
				v56 = ceq_r(orr_r(v48, ceq_r(v52, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v68 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v57, v65), 1);
					v69 = bsl_r(v57, v68, v39);
					v70 = orr_r(v38, v57);
					(v73, v74) = (v70, v69);
					break 'b9;
				} else {
					(v73, v74) = (v38, v39);
					break 'b9;
				}
			}
			v75 = bic_r(v40, v73);
			v76 = any(&v75);
			if v76 {
				v78 = i621eb1366089a0b3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v75, v17, a1, a2, a3);
				v79 = bsl_r(v75, v78, v74);
				v61 = v79;
				break 'b8;
			} else {
				v61 = v74;
				break 'b8;
			}
		} else {
			v61 = v39;
			break 'b8;
		}
	}
	return v61;
}


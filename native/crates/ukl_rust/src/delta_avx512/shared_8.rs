//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19ef96eed711795b(cx: Cx) {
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
	id36d30eca501b68f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19f1748a36f80a9a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i43d8794126475c5c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id07fc45f1eb37766(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `probe_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a368038e9663342(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v23: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v46: u32;
	let mut v47: bool;
	let mut v51: u32;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v70: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v87: R<2>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v104: i64;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v163: u64;
	let mut v164: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v115: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v191: R<1>;
	let mut v188: u32;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v127: u64;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v124: R<1>;
	let mut v192: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v211: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v373: u32;
	let mut v138: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v241: u32;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v239: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: u64;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v150: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v357: u32;
	let mut v358: u32;
	let mut v262: u32;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v273: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v293: u32;
	let mut v294: R<2>;
	let mut v296: i64;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v302: R<1>;
	let mut v305: u64;
	let mut v309: R<1>;
	let mut v315: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v318: R<1>;
	let mut v321: u32;
	let mut v323: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v331: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v342: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v349: u64;
	let mut v354: R<1>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v23 = 0u32;
	(v33, v34, v35) = (v2, v4, splat(v23 as u32));
	'l1: loop {
		(v37, v38, v39) = (v33, v34, v35);
		'l2: loop {
			'b7: {
				v40 = any(&v37);
				if v40 {
					'b8: {
						v46 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v47 = (v46 == 3u32);
						if v47 {
							v51 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v53 = bsl_r(v37, splat(if ((v51 != 0u32)) { u32::MAX } else { 0 }), splat(if v47 { u32::MAX } else { 0 }));
							v56 = v53;
							break 'b8;
						} else {
							v56 = splat(if v47 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v57 = v56;
					v58 = and_r(v37, v57);
					v59 = any(&v58);
					if v59 {
						'b25: {
							v61 = a0.wrapping_add(328u64);
							v62 = (((v61 as u64)) as *const u32).read_unaligned();
							v63 = v62.wrapping_sub(1u32);
							v64 = a0.wrapping_add(184u64);
							v66 = (((v64.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v67 = v66.wrapping_add(v63);
							v68 = (((v64 as u64)) as *const u64).read_unaligned();
							v70 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v76 = (((v68.wrapping_add(((v70.wrapping_add(((4u32.wrapping_mul(v63) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v61 as u64)) as *mut u32).write_unaligned(v76);
							v79 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v80 = ia66cf021fd925ee6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v58, a0, v64, v67, v79);
							v81 = cne_r(v80, splat((0i64 as i32) as u32));
							v82 = v81;
							v83 = bic_r(v58, v82);
							v84 = any(&v83);
							if v84 {
								'b29: {
									v87 = fla((cx.fp as u64).wrapping_add(1792), 80);
									cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v64 as u64); 16], &v83, 80);
									v89 = a0.wrapping_add(352u64);
									v90 = (((v89 as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 4294967295u32);
									if v91 {
										v101 = (((v89 as u64)) as *const u32).read_unaligned();
										v102 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v83, v87, splat(v67 as u32), splat(v101 as u32));
										v104 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
										v106 = bsl_r(v83, ge64s(v102, splat64(v104 as u64)), splat(if v91 { u32::MAX } else { 0 }));
										v109 = v106;
										break 'b29;
									} else {
										v109 = splat(if v91 { u32::MAX } else { 0 });
										break 'b29;
									}
								}
								v110 = bsl_r(v83, v109, v81);
								v94 = v110;
								break 'b25;
							} else {
								v94 = v81;
								break 'b25;
							}
						}
						'b38: {
							v95 = v94;
							v96 = and_r(v58, v95);
							v97 = bic_r(v58, v96);
							v98 = bic_r(v97, v38);
							v99 = any(&v98);
							if v99 {
								'b46: {
									v113 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v115 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v116 = i08df9405d831d624(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v98, a0, v113, v115, v64, v67);
									v117 = v116;
									v118 = and_r(v98, v117);
									v119 = any(&v118);
									if v119 {
										'b51: {
											v127 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v127 != 0u64)) {
												{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v141 = bsl_r(v118, splat(v67 as u32), v39);
										v142 = orr_r(v38, v118);
										(v131, v132) = (v142, v141);
										break 'b46;
									} else {
										(v131, v132) = (v38, v39);
										break 'b46;
									}
								}
								v133 = bic_r(v98, v96);
								v134 = bic_r(v133, v131);
								v135 = any(&v134);
								if v135 {
									v145 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v145 != 0u64)) {
										{ let b = bits(&v134); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v122, v123) = (v131, v132);
										break 'b38;
									} else {
										(v122, v123) = (v131, v132);
										break 'b38;
									}
								} else {
									(v122, v123) = (v131, v132);
									break 'b38;
								}
							} else {
								(v122, v123) = (v38, v39);
								break 'b38;
							}
						}
						v124 = bic_r(v58, v122);
						(v37, v38, v39) = (v124, v122, v123);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v42 = bic_r(v33, v38);
				v43 = any(&v42);
				if v43 {
					'b20: {
						if v43 {
							v172 = a0.wrapping_add(328u64);
							v173 = (((v172 as u64)) as *const u32).read_unaligned();
							v174 = a0.wrapping_add(332u64);
							v175 = (((v174 as u64)) as *const u32).read_unaligned();
							if ((v173 < v175)) {
								(v160, v161, v162) = (v42, v38, v39);
								'l26: loop {
									'b39: {
										v163 = a0.wrapping_add(320u64);
										v164 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v164 == 1u32)) {
											v182 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v184 = (((base_on(&v160, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v185 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
											v186 = ie42adf4d993a2a7e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v182, 0u32, v184, v185);
											v191 = splat(v186 as u32);
											break 'b39;
										} else {
											v188 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v188 == 4u32)) {
												v211 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
												v213 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
												v215 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v220 = (((base_on(&v160, (v213.wrapping_add(((v215.wrapping_add(4u32.wrapping_mul(v211)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v191 = splat(v220 as u32);
												break 'b39;
											} else {
												v222 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v222 == 5u32)) {
													v225 = a0.wrapping_add(184u64);
													v227 = (((base_on(&v160, (v225.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
													v229 = (((base_on(&v160, (v225.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
													v231 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v233 = v229.wrapping_add(((v231 as u64)));
													v234 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v235 = i6343dfc94fc508ed(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v233, v234);
													v237 = add_r(splat(v227 as u32), (lo::<1, 2>(v235)));
													v191 = v237;
													break 'b39;
												} else {
													v239 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v191 = splat(v239 as u32);
													break 'b39;
												}
											}
										}
									}
									'b56: {
										v192 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v160) { (((v172 as u64)) as *mut u32).write_unaligned(v192.wrapping_add(1u32)); }
										v195 = a0.wrapping_add(184u64);
										v197 = (((base_on(&v160, (v195.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v198 = clt_r(v191, splat(v197 as u32));
										v199 = v198;
										v200 = bic_r(v160, v199);
										v202 = (((base_on(&v200, (v195.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v205 = orr_r(v198, cge_r(v191, splat(v202 as u32)));
										v206 = and_r(v160, v205);
										v207 = bic_r(v160, v206);
										v208 = bic_r(v207, v161);
										v209 = any(&v208);
										if v209 {
											'b59: {
												v241 = (((v163 as u64)) as *const u32).read_unaligned();
												v242 = (v241 == 0u32);
												if v242 {
													v251 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v252 = if3a59d1ad4cb7ecd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v208, a0, v195, v191, v251);
													v254 = bsl_r(v208, cne_r(v252, splat((0i64 as i32) as u32)), splat(if v242 { u32::MAX } else { 0 }));
													v257 = v254;
													break 'b59;
												} else {
													v257 = splat(if v242 { u32::MAX } else { 0 });
													break 'b59;
												}
											}
											'b66: {
												v258 = v257;
												v259 = and_r(v208, v258);
												v260 = any(&v259);
												if v260 {
													v262 = (((v174 as u64)) as *const u32).read_unaligned();
													(((v172 as u64)) as *mut u32).write_unaligned(v262);
													v264 = orr_r(v206, v259);
													v267 = v264;
													break 'b66;
												} else {
													v267 = v206;
													break 'b66;
												}
											}
											v268 = bic_r(v208, v267);
											v269 = bic_r(v268, v161);
											v270 = any(&v269);
											if v270 {
												'b73: {
													v273 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v274 = if3a59d1ad4cb7ecd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v269, a0, v195, v191, v273);
													v275 = cne_r(v274, splat((0i64 as i32) as u32));
													v276 = v275;
													v277 = bic_r(v269, v276);
													v278 = any(&v277);
													if v278 {
														'b74: {
															v281 = fla((cx.fp as u64).wrapping_add(1792), 80);
															cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v195 as u64); 16], &v277, 80);
															v283 = a0.wrapping_add(352u64);
															v284 = (((v283 as u64)) as *const u32).read_unaligned();
															v285 = (v284 != 4294967295u32);
															if v285 {
																v293 = (((v283 as u64)) as *const u32).read_unaligned();
																v294 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v277, v281, v191, splat(v293 as u32));
																v296 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v298 = bsl_r(v277, ge64s(v294, splat64(v296 as u64)), splat(if v285 { u32::MAX } else { 0 }));
																v301 = v298;
																break 'b74;
															} else {
																v301 = splat(if v285 { u32::MAX } else { 0 });
																break 'b74;
															}
														}
														v302 = bsl_r(v277, v301, v275);
														v288 = v302;
														break 'b73;
													} else {
														v288 = v275;
														break 'b73;
													}
												}
												'b79: {
													v289 = v288;
													v290 = and_r(v269, v289);
													v291 = any(&v290);
													if v291 {
														'b80: {
															v305 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v305 != 0u64)) {
																{ let b = bits(&v290); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v305.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b80;
															} else {
																break 'b80;
															}
														}
														v318 = orr_r(v267, v290);
														v309 = v318;
														break 'b79;
													} else {
														v309 = v267;
														break 'b79;
													}
												}
												v310 = bic_r(v269, v309);
												v311 = bic_r(v310, v161);
												v312 = any(&v311);
												if v312 {
													'b87: {
														v321 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v323 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v324 = i54db965a82bfe00f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v311, a0, v321, v323, v195, v191);
														v325 = v324;
														v326 = and_r(v311, v325);
														v327 = any(&v326);
														if v327 {
															'b88: {
																v331 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v331 != 0u64)) {
																	{ let b = bits(&v326); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v331.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b88;
																} else {
																	break 'b88;
																}
															}
															v345 = bsl_r(v326, v191, v162);
															v346 = orr_r(v161, v326);
															(v335, v336) = (v346, v345);
															break 'b87;
														} else {
															(v335, v336) = (v161, v162);
															break 'b87;
														}
													}
													v337 = bic_r(v311, v309);
													v338 = bic_r(v337, v335);
													v339 = any(&v338);
													if v339 {
														v349 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v349 != 0u64)) {
															{ let b = bits(&v338); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v349.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v245, v246) = (v335, v336);
															break 'b56;
														} else {
															(v245, v246) = (v335, v336);
															break 'b56;
														}
													} else {
														(v245, v246) = (v335, v336);
														break 'b56;
													}
												} else {
													(v245, v246) = (v161, v162);
													break 'b56;
												}
											} else {
												(v245, v246) = (v161, v162);
												break 'b56;
											}
										} else {
											(v245, v246) = (v161, v162);
											break 'b56;
										}
									}
									v247 = bic_r(v160, v245);
									v248 = any(&v247);
									if v248 {
										v357 = (((v172 as u64)) as *const u32).read_unaligned();
										v358 = (((v174 as u64)) as *const u32).read_unaligned();
										if ((v357 < v358)) {
											(v160, v161, v162) = (v247, v245, v246);
											continue 'l26;
										} else {
											(v167, v168) = (v245, v246);
											break 'b20;
										}
									} else {
										(v167, v168) = (v245, v246);
										break 'b20;
									}
								}
							} else {
								(v167, v168) = (v38, v39);
								break 'b20;
							}
						} else {
							(v167, v168) = (v38, v39);
							break 'b20;
						}
					}
					v169 = bic_r(v42, v167);
					v170 = any(&v169);
					if v170 {
						v364 = a0.wrapping_add(316u64);
						v365 = (((v364 as u64)) as *const u32).read_unaligned();
						if ((v365 == 4294967295u32)) {
							v369 = bsl_r(v169, splat(4294967295u32 as u32), v168);
							v370 = orr_r(v167, v169);
							(v155, v156) = (v370, v369);
							break 'b15;
						} else {
							if v170 {
								v373 = (((v364 as u64)) as *const u32).read_unaligned();
								ib230587e44e8d2ca(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v169, a0, v373);
								(v155, v156) = (v167, v168);
								break 'b15;
							} else {
								(v155, v156) = (v167, v168);
								break 'b15;
							}
						}
					} else {
						(v155, v156) = (v167, v168);
						break 'b15;
					}
				} else {
					(v155, v156) = (v38, v39);
					break 'b15;
				}
			}
			v157 = bic_r(v33, v155);
			v158 = any(&v157);
			if v158 {
				(v33, v34, v35) = (v157, v155, v156);
				continue 'l1;
			} else {
				return v156;
			}
		}
	}
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a48d7a03644c58d(cx: Cx) {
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
	idf423106d2e0258c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a51cf1283de8d1c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = iba4ab236561a9ab3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = iba4ab236561a9ab3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = i52bb14808ccc6398(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i52bb14808ccc6398(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `sort_items`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a55896e7f2b2002(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i306df88aa2c96434(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a704ed83bc03067(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v124: u64;
	let mut v179: u32;
	let mut v183: u64;
	let mut v185: u64;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v215: u32;
	let mut v298: u64;
	let mut v300: R<1>;
	let mut v164: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v221: u8;
	let mut v223: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v304: R<2>;
	let mut v305: u64;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v317: R<1>;
	let mut v234: R<1>;
	let mut v240: R<1>;
	let mut v238: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: u64;
	let mut v250: u64;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: R<1>;
	let mut v260: u64;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: R<1>;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v277: R<1>;
	let mut v280: u64;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v287: R<1>;
	let mut v290: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = idd134f4c1151d033(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<1, 2>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v48); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v58); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = i52f74d54cf634409(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, a0, a1, v119);
											v144 = and_r((lo::<1, 2>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v110); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v150 = (v135 as u64);
											v157 = v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words1(v103); stj_u32(v110, v149, |j| ((0u64.wrapping_add((v157 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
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
			v117 = any(&v18);
			if v117 {
				'b26: {
					v173 = R(core::array::from_fn::<_, 1, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v174 = and_r(v18, v173);
					v175 = any(&v174);
					if v175 {
						v179 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v175 {
							if ((0u32 < v179)) {
								v215 = 0u32;
								'l36: loop {
									'b44: {
										v216 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v174, splat64(a0 as u64), a1, splat(v215 as u32));
										v217 = v216;
										v221 = (((a0.wrapping_add(((376u32.wrapping_add(v215) as u64))) as u64)) as *const u8).read_unaligned();
										v223 = (((v221 as u32)) == 1u32);
										v224 = v217;
										v226 = eor_r(v224, splat64(9223372036854775808u64 as u64));
										if v223 {
											v234 = lo::<1, 2>(v226);
											v240 = v234;
											break 'b44;
										} else {
											v238 = eor_r(((lo::<1, 2>(v224))), splat(2147483648u32 as u32));
											v240 = v238;
											break 'b44;
										}
									}
									'b47: {
										if v223 {
											v243 = lo::<1, 2>(shr64(v226, (32u64 as u32) % 64));
											v246 = v243;
											break 'b47;
										} else {
											v246 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v247 = a0.wrapping_add(776u64);
										v250 = v247.wrapping_add(((16u32.wrapping_mul(v215) as u64)));
										v251 = { let a = [(v250 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v174); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v253 = clt_r(v240, v251);
										v254 = and_r(v174, v253);
										v255 = any(&v254);
										if v255 {
											{ let b = bits(&v254); let xs = words1(v240); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v250 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v260 = v250.wrapping_add(4u64);
										v261 = { let a = [(v260 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v174); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v263 = cgt_r(v240, v261);
										v264 = and_r(v174, v263);
										v265 = any(&v264);
										if v265 {
											{ let b = bits(&v264); let xs = words1(v240); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v260 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v270 = v250.wrapping_add(8u64);
										v271 = { let a = [(v270 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v174); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v273 = clt_r(v246, v271);
										v274 = and_r(v174, v273);
										v275 = any(&v274);
										if v275 {
											{ let b = bits(&v274); let xs = words1(v246); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v270 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v280 = v250.wrapping_add(12u64);
										v281 = { let a = [(v280 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v174); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v283 = cgt_r(v246, v281);
										v284 = and_r(v174, v283);
										v285 = any(&v284);
										if v285 {
											{ let b = bits(&v284); let xs = words1(v246); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v280 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v175 {
										v290 = v215.wrapping_add(1u32);
										if v175 {
											if ((v290 < v179)) {
												v215 = v290;
												continue 'l36;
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
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v183 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v185 = a0.wrapping_add(((v183 as u64)));
					v188 = add64(splat64(v185 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v190 = { let a = at(0u64.wrapping_add((v185 as u64)), v96, 4); let xs = words1(a2); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v193 = v190;
					v194 = ceq_r(v193, splat((0i64 as i32) as u32));
					v197 = and_r(v194, cne_r(a2, splat((0i64 as i32) as u32)));
					v198 = bic_r(v18, v197);
					v199 = bsl_r(v198, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v200 = cne_r(v193, splat((0i64 as i32) as u32));
					v204 = and_r(v200, ceq_r(add_r(v193, a2), splat((0i64 as i32) as u32)));
					v205 = bic_r(v18, v204);
					v209 = sub_r(v199, bsl_r(v205, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v211 = cne_r(v209, splat((0i64 as i32) as u32));
					v212 = and_r(v18, v211);
					v213 = any(&v212);
					if v213 {
						v298 = a0.wrapping_add(644u64);
						{ let a = [(v298 as u64); 16]; let xs = words1(v209); let ys = [0; 16]; let b = bits(&v212); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v304 = mul64(v38, sx64(a2));
				v305 = a0.wrapping_add(636u64);
				v306 = lo::<1, 2>(v304);
				v307 = { let a = [(v305 as u64); 16]; let xs = words1(v306); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v310 = clt_r(add_r(v307, v306), v307);
				v311 = bic_r(v18, v310);
				v312 = bsl_r(v311, splat(0u32 as u32), splat(1u32 as u32));
				v313 = a0.wrapping_add(640u64);
				{ let a = [(v313 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v304, (32u64 as u32) % 64))), v312)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a7c3b3ed87884ee(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v116: u32;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	v2 = k;
	v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v19, v20, v21, v22, v23, v24, v25) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v19);
			if v26 {
				v54 = add_r(a1, splat(8u32 as u32));
				v57 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v19, v54), 1);
				v58 = clt_r(splat(v20 as u32), v57);
				v61 = and_r(v58, clt_r(v21, splat(2u32 as u32)));
				v62 = and_r(v19, v61);
				v63 = any(&v62);
				if v63 {
					'b9: {
						v66 = ifb731627a3736941(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v62, v17, a2, v20);
						v67 = ceq_r(v66, splat(4294967295u32 as u32));
						v68 = v67;
						v69 = bic_r(v62, v68);
						v70 = any(&v69);
						if v70 {
							v73 = i08c2c958d329bcf6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v69, a0, a1, v20);
							v75 = bsl_r(v69, ceq_r(v73, R([vdupq_n_u32(0); 1])), v67);
							v78 = v75;
							break 'b9;
						} else {
							v78 = v67;
							break 'b9;
						}
					}
					'b14: {
						v79 = v78;
						v80 = and_r(v62, v79);
						v81 = bic_r(v62, v80);
						v82 = any(&v81);
						if v82 {
							'b15: {
								v85 = ceq_r(v21, splat(0u32 as u32));
								v86 = and_r(v81, v85);
								v87 = bic_r(v81, v85);
								v88 = any(&v86);
								if v88 {
									v97 = bsl_r(v86, v66, v22);
									v98 = i3d7e6b906100fd50(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v86, a0, a1, v20);
									v99 = bsl_w(v86, v98, v23);
									(v102, v103) = (v97, v99);
									break 'b15;
								} else {
									(v102, v103) = (v22, v23);
									break 'b15;
								}
							}
							'b20: {
								v104 = any(&v87);
								if v104 {
									v106 = bsl_r(v87, v66, v24);
									v107 = i3d7e6b906100fd50(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v87, a0, a1, v20);
									v108 = bsl_w(v87, v107, v25);
									(v111, v112) = (v106, v108);
									break 'b20;
								} else {
									(v111, v112) = (v24, v25);
									break 'b20;
								}
							}
							v114 = bsl_r(v81, add_r(v21, splat(1u32 as u32)), v21);
							(v91, v92, v93, v94, v95) = (v114, v102, v103, v111, v112);
							break 'b14;
						} else {
							(v91, v92, v93, v94, v95) = (v21, v22, v23, v24, v25);
							break 'b14;
						}
					}
					if v63 {
						v116 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22, v23, v24, v25) = (v62, v116, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v28, v29, v30, v31, v32) = (v91, v92, v94, v93, v95);
						break 'b6;
					}
				} else {
					(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
					break 'b6;
				}
			} else {
				(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
				break 'b6;
			}
		}
		v33 = fla((cx.fp as u64).wrapping_add(11264), 368);
		v34 = fla((cx.fp as u64).wrapping_add(23040), 368);
		ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
		v36 = fla((cx.fp as u64).wrapping_add(64512), 368);
		cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
		cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(23040), &v2, 368);
		v39 = fla((cx.fp as u64).wrapping_add(11568), 368);
		{ let i = words1(iota(0)); stj_u32(v2, v28, |j| (((cx.fp as u64).wrapping_add(11568)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(11544), 368);
		v42 = cat_w(v29, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v42, shl64(cat_w(v30, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11544)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(11528), 368);
		{ let i = words1(iota(0)); stj_u64(v2, v31, |j| (((cx.fp as u64).wrapping_add(11528)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(11536), 368);
		{ let i = words1(iota(0)); stj_u64(v2, v32, |j| (((cx.fp as u64).wrapping_add(11536)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v51 = fla((cx.fp as u64).wrapping_add(34816), 368);
		cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `cache_index_room`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ad8c7c19faa572f(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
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
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b15ab8e026125f2(cx: Cx) {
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
	if9877605d3667145(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b1694e7e0834006(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = fla((cx.fp as u64).wrapping_add(1304), 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla((cx.fp as u64).wrapping_add(1305), 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(1308), 32);
		{ let i = words1(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(1280), 32);
			v35 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
			v36 = fla((cx.fp as u64).wrapping_add(2304), 24);
			v37 = (l64(v35)[first(&v30) & 15] as u64);
			iaf02a7dbb201c995(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v37, a4);
			v39 = fla((cx.fp as u64).wrapping_add(11264), 24);
			cpyb((cx.fp as u64).wrapping_add(2304), (cx.fp as u64).wrapping_add(11264), &v30, 24);
			cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v30, 24);
			v42 = fla((cx.fp as u64).wrapping_add(7680), 32);
			cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v30, 32);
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
			v50 = sub_r(a4, a3);
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla((cx.fp as u64).wrapping_add(1280), 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla((cx.fp as u64).wrapping_add(9472), 24);
				zrob((cx.fp as u64).wrapping_add(9472), &v57, 24);
				{ let i = words1(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla((cx.fp as u64).wrapping_add(9480), 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla((cx.fp as u64).wrapping_add(9484), 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla((cx.fp as u64).wrapping_add(9488), 24);
				{ let i = words1(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla((cx.fp as u64).wrapping_add(10240), 24);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v57, 24);
				v74 = fla((cx.fp as u64).wrapping_add(2816), 24);
				cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v57, 24);
				cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla((cx.fp as u64).wrapping_add(7680), 32);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v57, 32);
				v80 = orr_r(v46, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v46;
				break 'b8;
			}
		}
		v84 = bic_r(v47, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla((cx.fp as u64).wrapping_add(1280), 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla((cx.fp as u64).wrapping_add(9472), 24);
					zrob((cx.fp as u64).wrapping_add(9472), &v89, 24);
					{ let i = words1(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla((cx.fp as u64).wrapping_add(9480), 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla((cx.fp as u64).wrapping_add(9484), 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla((cx.fp as u64).wrapping_add(9488), 24);
					{ let i = words1(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla((cx.fp as u64).wrapping_add(10240), 24);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v89, 24);
					v107 = fla((cx.fp as u64).wrapping_add(2816), 24);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v89, 24);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words1(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words1(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 1]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla((cx.fp as u64).wrapping_add(1280), 32);
						v152 = fla((cx.fp as u64).wrapping_add(9472), 24);
						zrob((cx.fp as u64).wrapping_add(9472), &v147, 24);
						{ let i = words1(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla((cx.fp as u64).wrapping_add(9480), 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla((cx.fp as u64).wrapping_add(9484), 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla((cx.fp as u64).wrapping_add(9488), 24);
						{ let i = words1(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla((cx.fp as u64).wrapping_add(10240), 24);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v147, 24);
						v163 = fla((cx.fp as u64).wrapping_add(3840), 24);
						cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(10240), &v147, 24);
						cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(3840), iota(0), 24), &v147, 24);
						v166 = fla((cx.fp as u64).wrapping_add(7680), 32);
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					'b23: {
						v175 = fla((cx.fp as u64).wrapping_add(3840), 56);
						v176 = fla((cx.fp as u64).wrapping_add(5632), 56);
						v177 = (l64(a0)[first(&v172) & 15] as u64);
						v179 = eq64(a0, splat64(v177 as u64));
						v180 = bic_r(v172, v179);
						v181 = any(&v180);
						if v181 {
							ia1e4b4e64c1d9c4c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
							v185 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						} else {
							i12ff43aca17f6b35(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, v177, v121);
							v189 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(5632), &v172, 56);
					v193 = and_r(v172, v131);
					v194 = bic_r(v172, v131);
					v195 = fla((cx.fp as u64).wrapping_add(3890), 56);
					v196 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v197 = and_r(v196, splat(1));
					v198 = fla((cx.fp as u64).wrapping_add(3888), 56);
					v199 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v194, and_r(v199, splat(1)), v197), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v206 = fla((cx.fp as u64).wrapping_add(1280), 32);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v194, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v210 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v172, 32);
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

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b1e67ab937eac44(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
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
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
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

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b4a788330ddc2d4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i64088d93e3ef2c5f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b4cf81172b27559(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v20: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v50: u32;
	let mut v47: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v87: bool;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v119: u32;
	let mut v130: u32;
	let mut v144: u32;
	let mut v142: u32;
	let mut v156: u32;
	let mut v147: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v26 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v33, a4);
		v36 = a0.wrapping_add(((v34 as u64)));
		v37 = (((v36 as u64)) as *const u32).read_unaligned();
		v38 = (v37 == 6u32);
		if v38 {
			v43 = v38;
			break 'b3;
		} else {
			v41 = (v37 == 8u32);
			v43 = v41;
			break 'b3;
		}
	}
	'b6: {
		if ((!v43)) {
			v50 = 4294967295u32;
			break 'b6;
		} else {
			v47 = (((v36 as u64)) as *const u32).read_unaligned();
			if ((v47 == 8u32)) {
				v50 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v53 = a0.wrapping_add(488u64);
					v54 = (((v53 as u64)) as *const u32).read_unaligned();
					v55 = 4u32.wrapping_mul(v33);
					v59 = (((a0.wrapping_add(((v54.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
					v63 = (((a0.wrapping_add(((v59.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v63 == 0u32)) {
						v66 = (((v53 as u64)) as *const u32).read_unaligned();
						v70 = (((a0.wrapping_add(((v66.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
						v74 = (((a0.wrapping_add(((v70.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v83, v84, v85, v86) = (v2, v74, v20, 4294967295u32);
						break 'b11;
					} else {
						v79 = (((a0.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v80 = i0c8e23a0641fea0e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v79);
						if ((v80 == 4294967295u32)) {
							(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
							break 'b11;
						} else {
							v95 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(4u32))) as u64)));
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							if ((v96 == 4294967295u32)) {
								(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
								break 'b11;
							} else {
								v100 = (((v95 as u64)) as *const u32).read_unaligned();
								(v83, v84, v85, v86) = (v2, v100, v20, v80);
								break 'b11;
							}
						}
					}
				}
				v87 = any(&v83);
				if v87 {
					'b20: {
						if ((v84 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v84.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v87 {
									'b29: {
										if ((v86 != 4294967295u32)) {
											v119 = (((a0.wrapping_add(((v34.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v119 & 16777216u32)) != 0u32)) {
												'b34: {
													v130 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 == 4294967295u32)) {
														v144 = 4294967295u32;
														break 'b34;
													} else {
														v142 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v130).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v144 = v142;
														break 'b34;
													}
												}
												'b37: {
													if ((v144 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v144.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v147 = if any(&v83) { 4294967292u32 } else { v85 };
												v50 = v147;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v87 {
										v156 = if any(&v83) { v84.checked_rem(8u32).unwrap_or(0) } else { v85 };
										v50 = v156;
										break 'b6;
									} else {
										v50 = v85;
										break 'b6;
									}
								} else {
									v50 = v85;
									break 'b6;
								}
							}
						}
					}
					v105 = if any(&v83) { 4294967295u32 } else { v85 };
					v50 = v105;
					break 'b6;
				} else {
					v50 = v85;
					break 'b6;
				}
			}
		}
	}
	return v50;
}

/// `po_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b98699224d5cc1c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v11 = lda_u64(a1, v1);
		v12 = add64(a1, splat64(24u64 as u64));
		v13 = lda_u64(v12, v1);
		v14 = add64(a1, splat64(32u64 as u64));
		v15 = lda_u64(v14, v1);
		v16 = lda_u64(v12, v1);
		v17 = lda_u64(v14, v1);
		v18 = ie903f84e583ece62(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v16, v17, a2);
		v19 = ic1959ce99c4a3132(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v11, v13, v15, v18, splat(a3 as u32));
		sta_u64(a4, v1, splat64((0i64 as i64) as u64));
		v22 = ceq_r(v19, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(v12, v24);
			v29 = ib84797e0c2db2757(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v24, a0, v27, cat_w(v19, R([vdupq_n_u32(0); 1])), a4);
			v30 = bsl_r(v24, v29, splat(0u32 as u32));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v33;
}

/// `k0_args`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bb29538f8ae32e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(40u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = i1f21bb2867fe9b3a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i827310fbe80fa3b2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							iaffe94de16f64438(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, splat64(v51 as u64), v52, v53, splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = i9c8b89261d7c3506(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = (((v17 as u64)) as *const u64).read_unaligned();
						v75 = (((v17 as u64)) as *const u64).read_unaligned();
						v76 = i99f7b70b4285785b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v74, v19, v75, v24);
						v77 = (((v17 as u64)) as *const u64).read_unaligned();
						v78 = (((v17 as u64)) as *const u64).read_unaligned();
						v79 = i99f7b70b4285785b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v77, v19, v78, a4);
						v81 = clt_r(v76, v79);
						v82 = bic_r(v71, v81);
						v83 = bsl_r(v82, splat(4294967295u32 as u32), v76);
						(v23, v24, v25, v26, v27) = (v71, v83, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c13d6f9a9b9462b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v5: R<1>;
	let mut v16: R<1>;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<2>;
	let mut v120: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v218: i64;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<2>;
	let mut v174: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v215: R<1>;
	v5 = k;
	v16 = R([vdupq_n_u32(0); 1]);
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v32 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), a2));
	v34 = add64(splat64(a1 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v32); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v36 = add_r(v32, splat(4u32 as u32));
	v38 = add64(splat64(a1 as u64), cat_w(v36, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v36); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v40 = add_r(v32, splat(8u32 as u32));
	v42 = add64(splat64(a1 as u64), cat_w(v40, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v40); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v44 = add_r(v32, splat(12u32 as u32));
	v46 = add64(splat64(a1 as u64), cat_w(v44, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v44); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v48 = icc686ff4992713dc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v5, a0, a2);
	v50 = ceq_r(v48, splat(4294967295u32 as u32));
	v51 = and_r(v5, v50);
	v52 = bic_r(v5, v51);
	v53 = any(&v52);
	if v53 {
		v55 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v52, a0, v28, a2);
		v56 = fla((cx.fp as u64).wrapping_add(18688), 80);
		i087d32066042467e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v52, a0, v55);
		v58 = fla((cx.fp as u64).wrapping_add(30720), 80);
		cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v52, 80);
		v60 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v52, v56, a2, splat(0u32 as u32));
		v61 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v52, a0, v28, a2);
		i087d32066042467e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v52, a0, v61);
		cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v52, 80);
		v64 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v52, v56, a2, splat(1u32 as u32));
		v65 = ia79efb313459a575(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v52, a0, a1, v60, v64);
		v66 = if5ad38e283c43269(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v52, a0, v60, v64, true, (0i64 as i64), (0i64 as i64));
		(v69, v70, v71, v72, v73, v74, v75, v76, v77, v78) = (v52, v66, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v79 = any(&v69);
				if v79 {
					v88 = cne_r(v70, splat(4294967295u32 as u32));
					v89 = and_r(v69, v88);
					v90 = any(&v89);
					if v90 {
						'b15: {
							v93 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v89, a0, v30, v70);
							v94 = fla((cx.fp as u64).wrapping_add(26368), 80);
							i087d32066042467e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v89, a0, v93);
							v96 = fla((cx.fp as u64).wrapping_add(38400), 80);
							cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v89, 80);
							v98 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v89, v94, v70, splat(2u32 as u32));
							v99 = bsl_w(v89, v98, v71);
							v100 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v89, a0, v30, v70);
							i087d32066042467e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v89, a0, v100);
							cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v89, 80);
							v103 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v89, v94, v70, splat(3u32 as u32));
							v104 = bsl_w(v89, v103, v72);
							v105 = bsl_r(v89, splat(if false { u32::MAX } else { 0 }), v73);
							v106 = i388549fd05b7cf7e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v89, a0, v60, v64, v99, v104);
							v108 = bsl_r(v89, add_r(v74, splat(1u32 as u32)), v74);
							v109 = cgt_r(v106, splat(16u32 as u32));
							v112 = and_r(v109, ceq_r(v75, splat(0u32 as u32)));
							v113 = and_r(v89, v112);
							v114 = bsl_r(v113, splat(2u32 as u32), v75);
							v115 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v89, a0, v30, v70);
							i087d32066042467e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v89, a0, v115);
							cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v89, 80);
							v118 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v89, v56, v70, splat(4u32 as u32));
							v120 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
							v123 = eq64(v118, splat64(((v120 as i64)) as u64));
							v124 = and_r(v89, v123);
							v125 = any(&v124);
							if v125 {
								'b18: {
									v128 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v124, a0, v30, v70);
									i087d32066042467e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v124, a0, v128);
									cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v124, 80);
									v131 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v124, v56, v70, splat(5u32 as u32));
									v133 = ceq_r(v106, splat(0u32 as u32));
									v134 = bic_r(v124, v133);
									v137 = ia6ed5150b631c350(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v124, a1, v131, bsl_r(v134, sub_r(v106, splat(1u32 as u32)), splat(0u32 as u32)));
									v139 = cne_r(v137, splat(4294967295u32 as u32));
									v140 = and_r(v124, v139);
									v141 = bic_r(v124, v139);
									v142 = any(&v140);
									if v142 {
										v152 = idee84a3f4df8c7dc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v140, a1, v137);
										v154 = cgt_r(v152, v106);
										v155 = bic_r(v140, v154);
										v158 = bsl_r(v140, add_r(v76, bsl_r(v155, v106, v152)), v76);
										v161 = v158;
										break 'b18;
									} else {
										v161 = v76;
										break 'b18;
									}
								}
								v163 = ceq_r(v114, splat(0u32 as u32));
								v164 = and_r(v141, v163);
								v165 = bsl_r(v164, splat(10u32 as u32), v114);
								(v145, v146, v147) = (v124, v161, v165);
								break 'b15;
							} else {
								(v145, v146, v147) = (v16, v76, v114);
								break 'b15;
							}
						}
						'b24: {
							v148 = bic_r(v89, v145);
							v149 = bic_r(v148, v51);
							v150 = any(&v149);
							if v150 {
								v168 = bsl_r(v149, add_r(v146, v106), v146);
								v169 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v149, a0, v30, v70);
								i087d32066042467e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v149, a0, v169);
								cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v149, 80);
								v172 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v149, v56, v70, splat(4u32 as u32));
								v174 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
								v177 = eq64(v172, splat64(((v174 as i64)) as u64));
								v178 = and_r(v149, v177);
								v179 = orr_r(v145, v178);
								v180 = bic_r(v149, v179);
								v181 = bic_r(v180, v51);
								v182 = any(&v181);
								if v182 {
									v193 = bsl_r(v181, add_r(v77, splat(1u32 as u32)), v77);
									v194 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v181, a0, v30, v70);
									i087d32066042467e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v181, a0, v194);
									cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(30720), &v181, 80);
									v197 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v181, v56, v70, splat(5u32 as u32));
									v198 = i3b5ca8318c6832a5(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v181, a1, v197, v106);
									v200 = ceq_r(v198, splat(4294967295u32 as u32));
									v201 = and_r(v181, v200);
									v202 = bic_r(v181, v200);
									v204 = bsl_r(v201, add_r(v78, splat(1u32 as u32)), v78);
									v205 = ceq_r(v65, R([vdupq_n_u32(0); 1]));
									v207 = and_r(v205, cne_r(v198, splat(6u32 as u32)));
									v210 = and_r(v207, ceq_r(v147, splat(0u32 as u32)));
									v211 = and_r(v202, v210);
									v212 = bsl_r(v211, splat(3u32 as u32), v147);
									(v185, v186, v187, v188) = (v212, v168, v193, v204);
									break 'b24;
								} else {
									(v185, v186, v187, v188) = (v147, v168, v77, v78);
									break 'b24;
								}
							} else {
								(v185, v186, v187, v188) = (v147, v146, v77, v78);
								break 'b24;
							}
						}
						v189 = bic_r(v89, v51);
						v190 = any(&v189);
						if v190 {
							v215 = i4961748fda265aec(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v189, a0, v60, v64, v105, v99, v104);
							(v69, v70, v71, v72, v73, v74, v75, v76, v77, v78) = (v189, v215, v99, v104, v105, v108, v185, v186, v187, v188);
							continue 'l3;
						} else {
							(v81, v82, v83, v84, v85) = (v108, v185, v186, v187, v188);
							break 'b8;
						}
					} else {
						(v81, v82, v83, v84, v85) = (v74, v75, v76, v77, v78);
						break 'b8;
					}
				} else {
					(v81, v82, v83, v84, v85) = (v74, v75, v76, v77, v78);
					break 'b8;
				}
			}
			if v53 {
				'b21: {
					v218 = ((-1i64 as i32) as i64);
					v219 = ib6bcf0af0bd864b6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v52, a0, v60, v64, v218, v218);
					v221 = cgt_r(v81, splat(64u32 as u32));
					v222 = and_r(v52, v221);
					v223 = bic_r(v52, v221);
					v224 = bsl_r(v222, splat(1u32 as u32), v82);
					v225 = cgt_r(v219, splat(16u32 as u32));
					v228 = and_r(v225, ceq_r(v224, splat(0u32 as u32)));
					v229 = and_r(v223, v228);
					v230 = bsl_r(v229, splat(2u32 as u32), v224);
					v232 = cne_r(v230, splat(0u32 as u32));
					v233 = and_r(v52, v232);
					v234 = any(&v233);
					if v234 {
						{ let i = words1(v44); stj_u32(v233, v230, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v238 = orr_r(v51, v233);
						v241 = v238;
						break 'b21;
					} else {
						v241 = v51;
						break 'b21;
					}
				}
				v242 = bic_r(v52, v241);
				v243 = any(&v242);
				if v243 {
					v245 = v65;
					v246 = bic_r(v242, v245);
					v248 = add_r(v81, bsl_r(v246, splat(1u32 as u32), splat(0u32 as u32)));
					v251 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v248, splat(1u32 as u32))));
					{ let i = words1(v32); stj_u32(v242, add_r(v251, mul_r(splat(4u32 as u32), add_r(v83, v219))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v36); stj_u32(v242, bsl_r(v246, add_r(splat(2u32 as u32), v84), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v40); stj_u32(v242, orr_r(v248, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v85.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c484d54ecb882cd(cx: Cx) {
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
	i8d7abea6587f7a5d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ic_data`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c4eb43e1fde4bbd(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c90c81bccb104bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i2e1a8f37d4a523b0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cb9e34412f77df3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cd7acb996fe9116(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v21));
		v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v25), 1);
		v29 = add_r(v28, splat(20u32 as u32));
		v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v29), 1);
		v34 = ceq_r(v32, splat(0u32 as u32));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v21, a4);
			v39 = add_r(v38, splat(4u32 as u32));
			v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
			v43 = i3b9f42a83c9e7232(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a1, v42);
			v44 = bsl_r(v35, v43, splat(4294967295u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v47;
}


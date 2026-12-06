//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic462495f2a0e419a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i7564acc03215fb1c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_admitted`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic465dc9f202b3ba0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v20: i32;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v134: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v215: R<2>;
	let mut v176: R<4>;
	let mut v180: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	'b3: {
		v5 = k;
		v20 = 0i32;
		v21 = add64(a0, splat64(208u64 as u64));
		v22 = lda_u32(v21, v5);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i1163702a40fbd860(cx, fp.wrapping_add(35840), v25, a0, a1, a2);
			v30 = bsl_r(v25, ceq_r(v28, R([vdupq_n_u32(0); 2])), v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	'b8: {
		v34 = v33;
		v35 = and_r(v5, v34);
		v36 = bic_r(v5, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = lda_u32(add64(a0, splat64(180u64 as u64)), v36);
				v41 = add64(a1, splat64(24u64 as u64));
				v42 = lda_u64(v41, v36);
				v44 = lda_u64(add64(a1, splat64(32u64 as u64)), v36);
				v45 = icbb79ff6a9781c9b(cx, fp.wrapping_add(45568), v36, a0, v42, v44, a2);
				v46 = ice5c53a057b9ff1e(cx, fp.wrapping_add(55296), v36, a0, v40, v45);
				v47 = fla((fp as u64).wrapping_add(51968), 80);
				v48 = (l64(a0)[first(&v36) & 7] as u64);
				v50 = eq64(a0, splat64(v48 as u64));
				v51 = bic_r(v36, v50);
				v52 = any(&v51);
				if v52 {
					ie17eb43b034c4e90(cx, fp.wrapping_add(55296), v36, a0, v46);
					v58 = fla((fp as u64).wrapping_add(64000), 80);
					cpyb((fp as u64).wrapping_add(51968), (fp as u64).wrapping_add(64000), &v36, 80);
					break 'b9;
				} else {
					i80cee7536588d98e(cx, fp.wrapping_add(55296), v36, v48, v46);
					v62 = fla((fp as u64).wrapping_add(64000), 80);
					cpyb((fp as u64).wrapping_add(51968), (fp as u64).wrapping_add(64000), &v36, 80);
					break 'b9;
				}
			}
			'b12: {
				v65 = i0fdde157ebb648bb(cx, fp.wrapping_add(55296), v36, v47, v45, splat(5u32 as u32));
				v66 = lda_u64(a1, v36);
				v68 = lda_u32_o(add64(v66, splat64(408u64 as u64)), v36);
				v69 = cat_w(v68, R([vdupq_n_u32(0); 2]));
				v70 = lda_u64(a1, v36);
				v72 = lda_u32_o(add64(v70, splat64(412u64 as u64)), v36);
				v73 = cat_w(v72, R([vdupq_n_u32(0); 2]));
				v74 = fla((fp as u64).wrapping_add(10240), 368);
				v75 = lda_u32(v21, v36);
				v76 = lda_u64(v41, v36);
				v78 = lda_u64(add64(a1, splat64(40u64 as u64)), v36);
				v79 = fla((fp as u64).wrapping_add(42752), 368);
				v80 = fla((fp as u64).wrapping_add(54528), 368);
				if v52 {
					i79349e94a97c2771(cx, fp.wrapping_add(78336), v36, a0, v75);
					v83 = fla((fp as u64).wrapping_add(96256), 368);
					cpyb((fp as u64).wrapping_add(54528), (fp as u64).wrapping_add(96256), &v36, 368);
					break 'b12;
				} else {
					ic7fee0b885b36bd7(cx, fp.wrapping_add(78336), v36, v48, v75);
					v87 = fla((fp as u64).wrapping_add(96256), 368);
					cpyb((fp as u64).wrapping_add(54528), (fp as u64).wrapping_add(96256), &v36, 368);
					break 'b12;
				}
			}
			cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(54528), &v36, 368);
			v91 = fla((fp as u64).wrapping_add(43056), 368);
			stj_u32(v36, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(43056)).wrapping_add(j as u64 * 368)) as *mut u8);
			v93 = fla((fp as u64).wrapping_add(43032), 368);
			stj_u64(v36, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(43032)).wrapping_add(j as u64 * 368)) as *mut u8);
			v95 = fla((fp as u64).wrapping_add(43016), 368);
			stj_u64(v36, v76, |j| (((fp as u64).wrapping_add(43016)).wrapping_add(j as u64 * 368)) as *mut u8);
			v97 = fla((fp as u64).wrapping_add(43024), 368);
			stj_u64(v36, v78, |j| (((fp as u64).wrapping_add(43024)).wrapping_add(j as u64 * 368)) as *mut u8);
			v99 = fla((fp as u64).wrapping_add(66560), 368);
			cpyb((fp as u64).wrapping_add(66560), (fp as u64).wrapping_add(42752), &v36, 368);
			v101 = fla((fp as u64).wrapping_add(22016), 368);
			cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(66560), &v36, 368);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22016), &v36, 368);
			v104 = icd590fcac71db1bc(cx, fp.wrapping_add(35840), v36, v74);
			(v106, v107, v108, v109) = (v36, v104, v35, splat(if true { u32::MAX } else { 0 }));
			'l13: loop {
				'b18: {
					v110 = any(&v106);
					if v110 {
						v118 = cne_r(v107, splat(4294967295u32 as u32));
						v119 = and_r(v106, v118);
						v120 = any(&v119);
						if v120 {
							'b21: {
								v123 = lda_u32(v21, v119);
								v124 = ice5c53a057b9ff1e(cx, fp.wrapping_add(45568), v119, a0, v123, v107);
								v125 = fla((fp as u64).wrapping_add(42240), 80);
								v126 = (l64(a0)[first(&v119) & 7] as u64);
								v128 = eq64(a0, splat64(v126 as u64));
								v129 = bic_r(v119, v128);
								v130 = any(&v129);
								if v130 {
									ie17eb43b034c4e90(cx, fp.wrapping_add(45568), v119, a0, v124);
									v134 = fla((fp as u64).wrapping_add(54272), 80);
									cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v119, 80);
									break 'b21;
								} else {
									i80cee7536588d98e(cx, fp.wrapping_add(45568), v119, v126, v124);
									v138 = fla((fp as u64).wrapping_add(54272), 80);
									cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v119, 80);
									break 'b21;
								}
							}
							'b26: {
								v141 = i0fdde157ebb648bb(cx, fp.wrapping_add(45568), v119, v125, v107, splat(2u32 as u32));
								v143 = ne64(v141, v65);
								v144 = and_r(v119, v143);
								v145 = bic_r(v119, v144);
								v146 = bic_r(v145, v108);
								v147 = any(&v146);
								if v147 {
									'b27: {
										v149 = lda_u32(v21, v146);
										v150 = ice5c53a057b9ff1e(cx, fp.wrapping_add(45568), v146, a0, v149, v107);
										v151 = (l64(a0)[first(&v146) & 7] as u64);
										v153 = eq64(a0, splat64(v151 as u64));
										v154 = bic_r(v146, v153);
										v155 = any(&v154);
										if v155 {
											ie17eb43b034c4e90(cx, fp.wrapping_add(45568), v146, a0, v150);
											v164 = fla((fp as u64).wrapping_add(54272), 80);
											cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v146, 80);
											break 'b27;
										} else {
											i80cee7536588d98e(cx, fp.wrapping_add(45568), v146, v151, v150);
											v168 = fla((fp as u64).wrapping_add(54272), 80);
											cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v146, 80);
											break 'b27;
										}
									}
									'b32: {
										v171 = i0fdde157ebb648bb(cx, fp.wrapping_add(45568), v146, v125, v107, splat(3u32 as u32));
										v172 = lda_u32(v21, v146);
										v173 = ice5c53a057b9ff1e(cx, fp.wrapping_add(45568), v146, a0, v172, v107);
										if v155 {
											ie17eb43b034c4e90(cx, fp.wrapping_add(45568), v146, a0, v173);
											v176 = fla((fp as u64).wrapping_add(54272), 80);
											cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v146, 80);
											break 'b32;
										} else {
											i80cee7536588d98e(cx, fp.wrapping_add(45568), v146, v151, v173);
											v180 = fla((fp as u64).wrapping_add(54272), 80);
											cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v146, 80);
											break 'b32;
										}
									}
									'b35: {
										v183 = i0fdde157ebb648bb(cx, fp.wrapping_add(45568), v146, v125, v107, splat(4u32 as u32));
										v184 = eq64(v171, v69);
										v185 = eq64(v171, v73);
										v186 = v185;
										v187 = and_r(v146, v186);
										v188 = bic_r(v146, v186);
										v189 = any(&v187);
										if v189 {
											v191 = i14ca089e89bb7b46(cx, fp.wrapping_add(35840), v187, a0, a1, v183, a3);
											v192 = and_r(v191, splat(1));
											v195 = v192;
											break 'b35;
										} else {
											v195 = splat(v20 as u32);
											break 'b35;
										}
									}
									'b38: {
										v196 = any(&v188);
										if v196 {
											v198 = ic82a12e49488ba04(cx, fp.wrapping_add(35840), v188, a0, a1, a2, a3, true, v184, v183);
											v200 = bsl_r(v188, and_r(v198, splat(1)), v195);
											v203 = v200;
											break 'b38;
										} else {
											v203 = v195;
											break 'b38;
										}
									}
									v204 = cne_r(v203, R([vdupq_n_u32(0); 2]));
									v205 = ic82a12e49488ba04(cx, fp.wrapping_add(35840), v146, a0, a1, a2, a3, false, v184, v183);
									v207 = orr_r(v205, and_r(v185, v204));
									v210 = and_r(ceq_r(v204, R([vdupq_n_u32(0); 2])), v207);
									v211 = and_r(v146, v210);
									v212 = bsl_r(v211, splat(if false { u32::MAX } else { 0 }), v109);
									v213 = orr_r(v108, v211);
									(v158, v159) = (v213, v212);
									break 'b26;
								} else {
									(v158, v159) = (v108, v109);
									break 'b26;
								}
							}
							v160 = bic_r(v119, v158);
							v161 = any(&v160);
							if v161 {
								v215 = icd590fcac71db1bc(cx, fp.wrapping_add(35840), v160, v74);
								(v106, v107, v108, v109) = (v160, v215, v158, v159);
								continue 'l13;
							} else {
								(v112, v113) = (v158, v159);
								break 'b18;
							}
						} else {
							(v112, v113) = (v108, v109);
							break 'b18;
						}
					} else {
						(v112, v113) = (v108, v109);
						break 'b18;
					}
				}
				v114 = bic_r(v36, v112);
				v115 = bsl_r(v114, splat(if true { u32::MAX } else { 0 }), v113);
				v55 = v115;
				break 'b8;
			}
		} else {
			v55 = splat(if true { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v55;
}

/// `text_utf8`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic48d423e94d77b55(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v12: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words2(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v44, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v71, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v97, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic4dc2ae3d1b61158(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v13: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v194: u32;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: u64;
	let mut v217: bool;
	let mut v226: u64;
	let mut v227: bool;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: R<2>;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v270: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v325: u64;
	let mut v326: R<4>;
	let mut v327: u64;
	let mut v288: u32;
	let mut v294: u64;
	let mut v299: R<2>;
	let mut v301: u32;
	let mut v307: u64;
	let mut v312: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v314: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(25088), v13);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ic2c17aa8155b9af3(cx, fp.wrapping_add(25088), v13, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = ib9bd12cf59c960a7(cx, fp.wrapping_add(25088), v13, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v13, v109);
			v111 = bic_r(v13, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = i658f86c8e68d155d(cx, fp.wrapping_add(25088), v118, v62, v123);
					v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = i658f86c8e68d155d(cx, fp.wrapping_add(25088), v118, v62, v126);
					v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v132 = 4u32.wrapping_add(v131);
					v133 = (((v79 as u64)) as *const u32).read_unaligned();
					(v136, v137, v138, v139, v140) = (v118, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v141 = any(&v136);
							if v141 {
								v148 = splat(if ((v137 < v129)) { u32::MAX } else { 0 });
								v149 = and_r(v136, v148);
								v150 = any(&v149);
								if v150 {
									'b24: {
										v154 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v161 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v137).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v164 = splat(if ((v161.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
										v165 = and_r(v149, v164);
										v166 = bic_r(v149, v165);
										v167 = bic_r(v166, v117);
										v168 = any(&v167);
										if v168 {
											v171 = i0c2b0ca9b5068e7c(cx, fp.wrapping_add(25088), v167, v124, v127, v137, v133);
											if v171 {
												v182 = bsl_r(v167, add_r(v138, splat(((v161 & 268435455u32)) as u32)), v138);
												(v174, v175, v176) = (v182, v139, v140);
												break 'b24;
											} else {
												v186 = bsl_r(v167, add_r(v139, splat(((v161 & 268435455u32)) as u32)), v139);
												v188 = bsl_r(v167, add_r(v140, splat(1u32 as u32)), v140);
												(v174, v175, v176) = (v138, v186, v188);
												break 'b24;
											}
										} else {
											(v174, v175, v176) = (v138, v139, v140);
											break 'b24;
										}
									}
									v177 = bic_r(v149, v117);
									v178 = any(&v177);
									if v178 {
										v190 = v137.wrapping_add(1u32);
										(v136, v137, v138, v139, v140) = (v177, v190, v174, v175, v176);
										continue 'l12;
									} else {
										(v143, v144, v145) = (v175, v174, v176);
										break 'b17;
									}
								} else {
									(v143, v144, v145) = (v139, v138, v140);
									break 'b17;
								}
							} else {
								(v143, v144, v145) = (v139, v138, v140);
								break 'b17;
							}
						}
						if v119 {
							'b29: {
								v194 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v194 != 0u32)) {
									v205 = 0u32;
									break 'b29;
								} else {
									v200 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v201 = i658f86c8e68d155d(cx, fp.wrapping_add(25088), v118, v62, v200);
									v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v205 = v203;
									break 'b29;
								}
							}
							v206 = v76.wrapping_add(28u64);
							v207 = (((v206 as u64)) as *const u32).read_unaligned();
							v208 = i658f86c8e68d155d(cx, fp.wrapping_add(25088), v118, v62, v207);
							v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v211 = 4u32.wrapping_mul(v132);
							v216 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v143))), R([vdupq_n_u32(0); 2])))[first(&v118) & 7] as u64);
							v217 = i65f176a58fd6c97a(cx, fp.wrapping_add(25088), v118, v87, 4u32, v216);
							if ((!v217)) {
								return ;
							} else {
								if v119 {
									v226 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v118) & 7] as u64);
									v227 = i65f176a58fd6c97a(cx, fp.wrapping_add(25088), v118, v87, 7u32, v226);
									if ((!v227)) {
										return ;
									} else {
										if v119 {
											v234 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v235 = i658f86c8e68d155d(cx, fp.wrapping_add(25088), v118, v62, v234);
											ib8141bf3c17ad556(cx, fp.wrapping_add(25088), v118, v124, v127, v235, v129, v133, 1u32);
											v238 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v239 = i658f86c8e68d155d(cx, fp.wrapping_add(25088), v118, v62, v238);
											v240 = (((v206 as u64)) as *const u32).read_unaligned();
											v241 = i658f86c8e68d155d(cx, fp.wrapping_add(25088), v118, v62, v240);
											v243 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v244 = i658f86c8e68d155d(cx, fp.wrapping_add(25088), v118, v62, v243);
											(v247, v248, v249, v250) = (v118, 0u32, splat(v210 as u32), splat(v205 as u32));
											'l38: loop {
												'b43: {
													v251 = any(&v247);
													if v251 {
														v257 = splat(if ((v248 < v129)) { u32::MAX } else { 0 });
														v258 = and_r(v247, v257);
														v259 = any(&v258);
														if v259 {
															'b50: {
																v262 = v127.wrapping_add(324u64);
																v263 = (((v262 as u64)) as *const u32).read_unaligned();
																v270 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v263.wrapping_mul(v248).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v273 = splat(if ((v270.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
																v274 = and_r(v258, v273);
																v275 = bic_r(v258, v274);
																v276 = bic_r(v275, v117);
																v277 = any(&v276);
																if v277 {
																	v280 = i0c2b0ca9b5068e7c(cx, fp.wrapping_add(25088), v276, v124, v127, v248, v133);
																	if v280 {
																		v288 = (((v262 as u64)) as *const u32).read_unaligned();
																		v294 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v288.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v294 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v249))[last(&v276)] as u32));
																		v299 = bsl_r(v276, add_r(v249, splat(((v270 & 268435455u32)) as u32)), v249);
																		(v283, v284) = (v299, v250);
																		break 'b50;
																	} else {
																		v301 = (((v262 as u64)) as *const u32).read_unaligned();
																		v307 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v301.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v307 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v250))[last(&v276)] as u32));
																		v312 = bsl_r(v276, add_r(v250, splat(((v270 & 268435455u32)) as u32)), v250);
																		(v283, v284) = (v249, v312);
																		break 'b50;
																	}
																} else {
																	(v283, v284) = (v249, v250);
																	break 'b50;
																}
															}
															v285 = bic_r(v258, v117);
															v286 = any(&v285);
															if v286 {
																v314 = v248.wrapping_add(1u32);
																(v247, v248, v249, v250) = (v285, v314, v283, v284);
																continue 'l38;
															} else {
																(v253, v254) = (v284, v283);
																break 'b43;
															}
														} else {
															(v253, v254) = (v250, v249);
															break 'b43;
														}
													} else {
														(v253, v254) = (v250, v249);
														break 'b43;
													}
												}
												if v119 {
													(((v239.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v253)[last(&v118)] as u32));
													(((v239.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v254)[last(&v118)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													v325 = v244.wrapping_add(336u64);
													v326 = cat_w(v145, R([vdupq_n_u32(0); 2]));
													v327 = (((v325 as u64)) as *const u64).read_unaligned();
													(((v325 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v327 as u64), v326))[last(&v118)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
}

/// `ch_key_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic4f4e0ac30d91874(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v23: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i0816d681e2cee26c(cx, fp.wrapping_add(8704), v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(splat(v19 as u32), a3);
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i524a7ec76b00e513(cx, fp.wrapping_add(26112), v29, a0, splat(v15 as u32), v20);
					v34 = fla((fp as u64).wrapping_add(22784), 80);
					i80cee7536588d98e(cx, fp.wrapping_add(26112), v29, a0, v33);
					v36 = fla((fp as u64).wrapping_add(34816), 80);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v29, 80);
					v38 = i0fdde157ebb648bb(cx, fp.wrapping_add(26112), v29, v34, v20, splat(2u32 as u32));
					v39 = i524a7ec76b00e513(cx, fp.wrapping_add(26112), v29, a0, splat(v15 as u32), v20);
					i80cee7536588d98e(cx, fp.wrapping_add(26112), v29, a0, v39);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v29, 80);
					v42 = i0fdde157ebb648bb(cx, fp.wrapping_add(26112), v29, v34, v20, splat(3u32 as u32));
					v43 = i7401c77602cbe38c(cx, fp.wrapping_add(8704), v29, a0, a1, a2, false, v38, v42);
					v44 = bsl_r(v29, v43, v20);
					if v30 {
						v47 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v29, v47, v44);
						continue 'l1;
					} else {
						v23 = v44;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `cand_id`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic50e5a2d024ec828(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v12: bool;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v30: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v12 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1 as u64)) as *const u32).read_unaligned();
		if v12 {
			v30 = a2;
			break 'b3;
		} else {
			v22 = v14.wrapping_sub(v16);
			v24 = clt_r(a2, splat(v22 as u32));
			v25 = and_r(v0, v24);
			v26 = add_r(splat(v16 as u32), a2);
			v27 = bic_r(v0, v25);
			v28 = any(&v27);
			if v28 {
				v32 = sub_r(a2, splat(v22 as u32));
				(v35, v36, v37, v38, v39, v40) = (v27, splat(v18 as u32), splat(v7 as u32), v32, v26, v25);
				'l6: loop {
					'b11: {
						v41 = any(&v35);
						if v41 {
							v46 = cne_r(v36, splat(v19 as u32));
							v49 = and_r(v46, cne_r(v36, splat(4294967295u32 as u32)));
							v50 = and_r(v35, v49);
							v51 = any(&v50);
							if v51 {
								'b14: {
									v54 = fla((fp as u64).wrapping_add(6912), 80);
									v55 = fla((fp as u64).wrapping_add(9472), 80);
									v56 = (l64(a0)[first(&v50) & 7] as u64);
									v58 = eq64(a0, splat64(v56 as u64));
									v59 = bic_r(v50, v58);
									v60 = any(&v59);
									if v60 {
										ie17eb43b034c4e90(cx, fp.wrapping_add(13312), v50, a0, v36);
										v64 = fla((fp as u64).wrapping_add(22016), 80);
										cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v50, 80);
										break 'b14;
									} else {
										i80cee7536588d98e(cx, fp.wrapping_add(13312), v50, v56, v36);
										v68 = fla((fp as u64).wrapping_add(22016), 80);
										cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v50, 80);
										break 'b14;
									}
								}
								'b17: {
									cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v50, 80);
									v73 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v74 = bsl_r(v50, v73, v37);
									v75 = i19b045b2055f7c62(cx, fp.wrapping_add(13312), v50, v54);
									v77 = clt_r(v38, v75);
									v78 = and_r(v50, v77);
									v79 = any(&v78);
									if v79 {
										v81 = i8767b6912e4f7e6d(cx, fp.wrapping_add(13312), v78, a0, v54, v38);
										v83 = clt_r(v81, splat(v16 as u32));
										v84 = bic_r(v78, v83);
										v86 = bsl_r(v78, bsl_r(v84, splat(4294967295u32 as u32), v81), v39);
										v87 = orr_r(v40, v78);
										(v90, v91) = (v87, v86);
										break 'b17;
									} else {
										(v90, v91) = (v40, v39);
										break 'b17;
									}
								}
								v92 = bic_r(v50, v90);
								v94 = bsl_r(v92, sub_r(v38, v75), v38);
								v95 = bsl_r(v92, v74, v36);
								(v35, v36, v37, v38, v39, v40) = (v92, v95, v74, v94, v91, v90);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v43 = bic_r(v27, v40);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v39);
					v30 = v44;
					break 'b3;
				}
			} else {
				v30 = v26;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic50eec16535e82d4(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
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
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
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
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(8u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v102, v51, v113);
					v116 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v118 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v102, v51, ((v116 as u32)));
					i98a7ebda611b083b(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v102, v121, v125);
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

/// `clif_f17_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic53b498f3c5e88bf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u32;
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
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	'b5: {
		v1 = k;
		v10 = 0u32;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v33 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v34 = ib8073c7da1c39060(cx, fp.wrapping_add(2048), v1, a0, v33, a3, 1u32);
			v35 = lo::<2, 4>(v34);
			v40 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v42 = clt_r(v35, v40);
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v35, v40);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v44);
				v58 = add_r(v40, mul_r(v51, v56));
				(v61, v62, v63) = (v44, v44, splat(v10 as u32));
				'l6: loop {
					v64 = any(&v61);
					if v64 {
						v66 = iota(cx.lid0 % 32);
						v67 = (words2(v66)[first(&v61) & 7] as u32);
						v69 = ceq_r(v66, splat(v67 as u32));
						v70 = and_r(v61, v69);
						v71 = (l64(a0)[first(&v70) & 7] as u64);
						v72 = (l64(a1)[first(&v70) & 7] as u64);
						v73 = (l64(a2)[first(&v70) & 7] as u64);
						v74 = (words2(a3)[first(&v70) & 7] as u32);
						v75 = i26812921695202d3(cx, fp.wrapping_add(2048), v70, v71, v72, v73, 0u32, v74);
						v76 = bsl_r(v70, splat(v75 as u32), v63);
						v77 = bic_r(v61, v70);
						(v61, v62, v63) = (v77, v70, v76);
						continue 'l6;
					} else {
						v80 = bsl_r(v44, add_r(v58, v63), v35);
						v49 = v80;
						break 'b5;
					}
				}
			} else {
				v49 = v35;
				break 'b5;
			}
		} else {
			v47 = i8f8ea042328bbd17(cx, fp.wrapping_add(0), v1, v13, v17, v22, a3);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic55570c30566f863(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v25: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: bool;
	let mut v122: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v127: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v192: R<2>;
	let mut v208: u32;
	let mut v209: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v212: bool;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v231: u64;
	let mut v232: bool;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v224: u32;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: bool;
	let mut v252: u32;
	let mut v253: bool;
	let mut v256: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v268: u32;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v272: u32;
	let mut v274: u32;
	let mut v280: u32;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v296: R<2>;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v329: R<2>;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v778: u32;
	let mut v779: R<4>;
	let mut v781: R<4>;
	let mut v314: u32;
	let mut v316: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v332: bool;
	let mut v785: R<2>;
	let mut v786: u32;
	let mut v787: R<2>;
	let mut v319: u32;
	let mut v340: u32;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v334: R<2>;
	let mut v788: bool;
	let mut v939: R<2>;
	let mut v940: u32;
	let mut v941: R<2>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: bool;
	let mut v790: R<2>;
	let mut v942: bool;
	let mut v359: R<2>;
	let mut v362: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v804: u32;
	let mut v805: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: bool;
	let mut v944: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v422: bool;
	let mut v808: u32;
	let mut v815: u32;
	let mut v818: R<2>;
	let mut v821: R<2>;
	let mut v842: u32;
	let mut v843: u64;
	let mut v844: u32;
	let mut v845: u32;
	let mut v849: R<4>;
	let mut v952: u32;
	let mut v953: bool;
	let mut v368: u32;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v853: R<2>;
	let mut v854: u32;
	let mut v855: R<2>;
	let mut v856: R<4>;
	let mut v961: R<2>;
	let mut v957: bool;
	let mut v959: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: u32;
	let mut v432: u32;
	let mut v433: u32;
	let mut v447: R<2>;
	let mut v448: u32;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v826: u32;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v857: bool;
	let mut v929: u32;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: bool;
	let mut v993: u32;
	let mut v994: R<4>;
	let mut v996: R<4>;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v398: R<2>;
	let mut v451: bool;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v969: u32;
	let mut v975: u64;
	let mut v979: R<2>;
	let mut v982: R<2>;
	let mut v1000: R<2>;
	let mut v1001: u32;
	let mut v1002: R<2>;
	let mut v402: u64;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v835: u32;
	let mut v865: u32;
	let mut v866: bool;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v1003: bool;
	let mut v1116: u64;
	let mut v1117: u64;
	let mut v413: R<2>;
	let mut v415: u32;
	let mut v463: u32;
	let mut v465: u32;
	let mut v470: u32;
	let mut v474: u32;
	let mut v477: R<2>;
	let mut v478: u32;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v455: bool;
	let mut v882: R<2>;
	let mut v870: u32;
	let mut v877: u32;
	let mut v880: R<2>;
	let mut v986: u32;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v1005: R<2>;
	let mut v481: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v1019: u32;
	let mut v1020: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v887: u32;
	let mut v889: R<2>;
	let mut v892: R<2>;
	let mut v1023: bool;
	let mut v1025: R<2>;
	let mut v1028: R<2>;
	let mut v1043: u32;
	let mut v1044: u64;
	let mut v1045: u32;
	let mut v1046: u32;
	let mut v1050: R<4>;
	let mut v494: u32;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: bool;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: bool;
	let mut v1054: R<2>;
	let mut v1055: u32;
	let mut v1056: R<2>;
	let mut v1057: R<4>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v499: bool;
	let mut v555: u32;
	let mut v576: u64;
	let mut v577: bool;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: bool;
	let mut v912: R<2>;
	let mut v913: R<4>;
	let mut v1036: u32;
	let mut v1058: bool;
	let mut v1108: u32;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v581: R<2>;
	let mut v917: u32;
	let mut v919: R<2>;
	let mut v920: u32;
	let mut v923: R<4>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: bool;
	let mut v552: u32;
	let mut v515: u32;
	let mut v516: u64;
	let mut v518: u32;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: R<2>;
	let mut v589: u32;
	let mut v926: u32;
	let mut v1066: u32;
	let mut v1067: bool;
	let mut v523: u32;
	let mut v526: u32;
	let mut v590: bool;
	let mut v1074: R<2>;
	let mut v1071: bool;
	let mut v1072: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: R<2>;
	let mut v1079: bool;
	let mut v530: bool;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v616: R<2>;
	let mut v617: u32;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v1082: u32;
	let mut v1088: u64;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v1095: R<2>;
	let mut v1097: R<4>;
	let mut v1100: R<2>;
	let mut v1101: R<4>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v613: u32;
	let mut v620: bool;
	let mut v1102: R<2>;
	let mut v1103: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v538: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: bool;
	let mut v1105: u32;
	let mut v629: u32;
	let mut v631: u32;
	let mut v636: u32;
	let mut v640: u32;
	let mut v643: R<2>;
	let mut v644: u32;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v660: u32;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v665: bool;
	let mut v769: u32;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v766: u32;
	let mut v675: u32;
	let mut v676: u32;
	let mut v678: R<2>;
	let mut v683: u32;
	let mut v684: u64;
	let mut v686: u32;
	let mut v691: u32;
	let mut v694: u32;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v705: R<2>;
	let mut v707: R<4>;
	let mut v710: R<2>;
	let mut v714: R<2>;
	let mut v718: R<2>;
	let mut v720: R<4>;
	let mut v737: R<2>;
	let mut v738: u32;
	let mut v739: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v754: u32;
	let mut v755: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v744: R<2>;
	let mut v746: R<2>;
	let mut v763: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(32256), v25);
	v90 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = ic2c17aa8155b9af3(cx, fp.wrapping_add(32256), v25, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v97 = ib9bd12cf59c960a7(cx, fp.wrapping_add(32256), v25, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v113 = v112.wrapping_add(360u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = (v114 != 0u32);
			if v115 {
				v122 = v115;
				break 'b5;
			} else {
				v119 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v120 = (v119 != 0u32);
				v122 = v120;
				break 'b5;
			}
		}
		if v122 {
			return ;
		} else {
			v127 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v132 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v134 = cge_r(v127, splat(v132 as u32));
			v135 = and_r(v25, v134);
			v136 = bic_r(v25, v135);
			v137 = any(&v136);
			if v137 {
				v140 = cne_r(v127, splat(0u32 as u32));
				v141 = and_r(v136, v140);
				v142 = orr_r(v135, v141);
				v143 = bic_r(v136, v142);
				v144 = any(&v143);
				if v144 {
					v148 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v149 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v148);
					v151 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v152 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v151);
					v154 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v155 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v154);
					v157 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v158 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v157);
					v160 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v161 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v160);
					v163 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v164 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v163);
					v165 = (((v104 as u64)) as *const u32).read_unaligned();
					v167 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = (((v161.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = (fp as u64).wrapping_add(22528);
					v171 = v101.wrapping_add(56u64);
					v172 = (((v171 as u64)) as *const u32).read_unaligned();
					v173 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v172);
					v174 = v101.wrapping_add(60u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v175);
					v178 = (((v101.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v179 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v178);
					v180 = (fp as u64).wrapping_add(24320);
					ib4e65cb38e3db20f(cx, fp.wrapping_add(32256), v143, v101, v173, v176, 5u32, v167, 2u32, v179);
					v182 = (fp as u64).wrapping_add(35840);
					core::ptr::copy((v182 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
					core::ptr::copy((v180 as u64) as *const u8, (v170 as u64) as *mut u8, 56);
					(v187, v188, v189) = (v143, 0u32, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v190 = any(&v187);
							if v190 {
								v203 = splat(if ((v188 < v169)) { u32::MAX } else { 0 });
								v204 = and_r(v187, v203);
								v205 = any(&v204);
								if v205 {
									'b22: {
										v208 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v204, v149, v158, v161, v188, v165, v167);
										v209 = (v208 != 4294967295u32);
										if v209 {
											v212 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v204, v149, v158, v161, v188, v165);
											v213 = bsl_r(v204, splat(if v212 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
											v216 = v213;
											break 'b22;
										} else {
											v216 = splat(if v209 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									v217 = v216;
									v218 = and_r(v204, v217);
									v220 = bsl_r(v218, add_r(v189, splat(1u32 as u32)), v189);
									v221 = bic_r(v204, v142);
									v222 = any(&v221);
									if v222 {
										v224 = v188.wrapping_add(1u32);
										(v187, v188, v189) = (v221, v224, v220);
										continue 'l12;
									} else {
										v192 = v220;
										break 'b17;
									}
								} else {
									v192 = v189;
									break 'b17;
								}
							} else {
								v192 = v189;
								break 'b17;
							}
						}
						'b23: {
							v193 = (((v171 as u64)) as *const u32).read_unaligned();
							v194 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v143, v87, v193);
							v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v197 = cgt_r(v192, splat(0u32 as u32));
							v198 = v197;
							v199 = and_r(v143, v198);
							v200 = any(&v199);
							if v200 {
								v231 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v196 as u32), v192))), R([vdupq_n_u32(0); 2])))[first(&v199) & 7] as u64);
								v232 = i65f176a58fd6c97a(cx, fp.wrapping_add(32256), v199, v112, 14u32, v231);
								v234 = bsl_r(v199, splat(if ((!v232)) { u32::MAX } else { 0 }), v197);
								v237 = v234;
								break 'b23;
							} else {
								v237 = v197;
								break 'b23;
							}
						}
						v238 = v237;
						v239 = and_r(v143, v238);
						v240 = orr_r(v142, v239);
						v241 = bic_r(v143, v240);
						v242 = any(&v241);
						if v242 {
							'b30: {
								v244 = (((v171 as u64)) as *const u32).read_unaligned();
								v245 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v241, v87, v244);
								v247 = (((v245.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v248 = (v247 != 0u32);
								if v248 {
									v252 = (((v245.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v253 = (v252 == 0u32);
									v256 = v253;
									break 'b30;
								} else {
									v256 = v248;
									break 'b30;
								}
							}
							'b35: {
								v257 = splat(if v256 { u32::MAX } else { 0 });
								v258 = and_r(v241, v257);
								v259 = any(&v258);
								if v259 {
									'b37: {
										if v259 {
											(v267, v268, v269, v270) = (v258, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l36: loop {
												'b48: {
													v272 = v167.wrapping_mul(8u32).wrapping_add(v268);
													v274 = (((base_on(&v267, (v158.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v280 = (((base_on(&v267, (v158.wrapping_add(((v274.wrapping_add(128u32.wrapping_mul(v272)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v283 = splat(if ((!((v280 != 0u32)))) { u32::MAX } else { 0 });
													v284 = and_r(v267, v283);
													v285 = bic_r(v267, v284);
													v286 = bic_r(v285, v240);
													v287 = any(&v286);
													if v287 {
														v296 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v269);
														v301 = (((v101.wrapping_add((((5u32.wrapping_add(v268) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v302 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v286, v87, v301);
														v304 = (((v302.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														if ((v304 == 810440018u32)) {
															v314 = (((v302.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v316 = bsl_r(v286, add_r(v270, splat(v314 as u32)), v270);
															(v308, v309) = (v296, v316);
															break 'b48;
														} else {
															(v308, v309) = (v296, v270);
															break 'b48;
														}
													} else {
														(v308, v309) = (v269, v270);
														break 'b48;
													}
												}
												v310 = bic_r(v267, v240);
												v311 = any(&v310);
												if v311 {
													v319 = v268.wrapping_add(1u32);
													if v311 {
														if ((v319 < 8u32)) {
															(v267, v268, v269, v270) = (v310, v319, v308, v309);
															continue 'l36;
														} else {
															(v289, v290) = (v309, v308);
															break 'b37;
														}
													} else {
														(v289, v290) = (v309, v308);
														break 'b37;
													}
												} else {
													(v289, v290) = (v309, v308);
													break 'b37;
												}
											}
										} else {
											(v289, v290) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b37;
										}
									}
									v291 = bic_r(v258, v240);
									v292 = any(&v291);
									if v292 {
										(v329, v330, v331) = (v291, 0u32, v289);
										'l49: loop {
											'b63: {
												v332 = any(&v329);
												if v332 {
													v340 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v342 = splat(if ((v330 < v340)) { u32::MAX } else { 0 });
													v343 = and_r(v329, v342);
													v344 = any(&v343);
													if v344 {
														'b78: {
															v347 = 8u32.wrapping_mul(v330);
															v353 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v347.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v354 = (v353 != 4294967295u32);
															if v354 {
																v359 = bsl_r(v343, splat(if ((v353.checked_div(8u32).unwrap_or(0) == v167)) { u32::MAX } else { 0 }), splat(if v354 { u32::MAX } else { 0 }));
																v362 = v359;
																break 'b78;
															} else {
																v362 = splat(if v354 { u32::MAX } else { 0 });
																break 'b78;
															}
														}
														'b99: {
															v363 = v362;
															v364 = and_r(v343, v363);
															v365 = any(&v364);
															if v365 {
																v368 = (((v158.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v374 = (((v158.wrapping_add(((v368.wrapping_add(128u32.wrapping_mul(v353)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v376 = bsl_r(v364, splat(if ((v374 != 0u32)) { u32::MAX } else { 0 }), v362);
																v379 = v376;
																break 'b99;
															} else {
																v379 = v362;
																break 'b99;
															}
														}
														'b125: {
															v380 = v379;
															v381 = and_r(v343, v380);
															v382 = any(&v381);
															if v382 {
																'b138: {
																	v389 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v347.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v390 = (fp as u64).wrapping_add(32256);
																	core::ptr::copy((v87 as u64) as *const u8, (v390 as u64) as *mut u8, 176);
																	v393 = splat(if ((v389 == 4294967295u32)) { u32::MAX } else { 0 });
																	v394 = bic_r(v381, v393);
																	v395 = any(&v394);
																	if v395 {
																		v402 = (fp as u64).wrapping_add(38144);
																		i5b162e18c64da9ee(cx, fp.wrapping_add(41472), v394, v390, v389);
																		v404 = (fp as u64).wrapping_add(50176);
																		core::ptr::copy((v404 as u64) as *const u8, (v402 as u64) as *mut u8, 80);
																		v407 = (((v402.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v408 = bsl_r(v394, splat(v407 as u32), splat(0u32 as u32));
																		v411 = v408;
																		break 'b138;
																	} else {
																		v411 = splat(0u32 as u32);
																		break 'b138;
																	}
																}
																v413 = bsl_r(v381, add_r(v331, v411), v331);
																v398 = v413;
																break 'b125;
															} else {
																v398 = v331;
																break 'b125;
															}
														}
														v399 = bic_r(v343, v240);
														v400 = any(&v399);
														if v400 {
															v415 = v330.wrapping_add(1u32);
															(v329, v330, v331) = (v399, v415, v398);
															continue 'l49;
														} else {
															v334 = v398;
															break 'b63;
														}
													} else {
														v334 = v331;
														break 'b63;
													}
												} else {
													v334 = v331;
													break 'b63;
												}
											}
											v335 = v290;
											v336 = and_r(v291, v335);
											v337 = any(&v336);
											if v337 {
												(v420, v421) = (v336, splat(16u32 as u32));
												'l79: loop {
													'b102: {
														v422 = any(&v420);
														if v422 {
															v437 = clt_r(v421, mul_r(splat(2u32 as u32), v334));
															v438 = and_r(v420, v437);
															v439 = any(&v438);
															if v439 {
																v443 = bsl_r(v438, mul_r(v421, splat(2u32 as u32)), v421);
																v444 = bic_r(v438, v240);
																(v420, v421) = (v444, v443);
																continue 'l79;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v424 = bic_r(v336, v240);
													v426 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v421));
													v427 = add_r(v426, splat(4u32 as u32));
													v428 = add_r(v427, splat(160u32 as u32));
													v430 = (((base_on(&v424, (v149.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v432 = (((base_on(&v424, (v149.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
													v433 = v430.wrapping_add(v432);
													(v447, v448, v449, v450) = (v424, 0u32, splat(0u32 as u32), v428);
													'l113: loop {
														'b143: {
															v451 = any(&v447);
															if v451 {
																v458 = splat(if ((v448 < v433)) { u32::MAX } else { 0 });
																v459 = and_r(v447, v458);
																v460 = any(&v459);
																if v460 {
																	v463 = ibc459ec72006b28a(cx, fp.wrapping_add(32256), v459, v149, v448);
																	v465 = (((v149.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v470 = (((v149.wrapping_add(((v465.wrapping_add(4u32.wrapping_mul(v463)) as u64))) as u64)) as *const u32).read_unaligned();
																	v474 = (((v149.wrapping_add(((v470.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v477, v478, v479, v480) = (v459, 1u32, v449, v450);
																	'l150: loop {
																		'b169: {
																			v481 = any(&v477);
																			if v481 {
																				v489 = splat(if ((v478 < v474)) { u32::MAX } else { 0 });
																				v490 = and_r(v477, v489);
																				v491 = any(&v490);
																				if v491 {
																					'b189: {
																						v494 = i24ba5c77d6424ea6(cx, fp.wrapping_add(32256), v490, v149, v158, v167, v448, v478);
																						if ((v494 == 0u32)) {
																							(v504, v505) = (v479, v480);
																							break 'b189;
																						} else {
																							v499 = i8fe09affda309c4b(cx, fp.wrapping_add(32256), v490, v149, v158, v167, v448, v478, v494);
																							if ((!v499)) {
																								(v504, v505) = (v479, v480);
																								break 'b189;
																							} else {
																								if v491 {
																									'b218: {
																										v515 = (((v101.wrapping_add((((5u32.wrapping_add(((v494.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v516 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v490, v87, v515);
																										v518 = (((v516.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v518 == 810440018u32)) {
																											v523 = (((v516.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v526 = v523;
																											break 'b218;
																										} else {
																											v526 = 0u32;
																											break 'b218;
																										}
																									}
																									(v528, v529) = (v490, splat(16u32 as u32));
																									'l222: loop {
																										'b236: {
																											v530 = any(&v528);
																											if v530 {
																												v542 = clt_r(v529, splat(2u32.wrapping_mul(v526) as u32));
																												v543 = and_r(v528, v542);
																												v544 = any(&v543);
																												if v544 {
																													v548 = bsl_r(v543, mul_r(v529, splat(2u32 as u32)), v529);
																													v549 = bic_r(v543, v240);
																													(v528, v529) = (v549, v548);
																													continue 'l222;
																												} else {
																													break 'b236;
																												}
																											} else {
																												break 'b236;
																											}
																										}
																										v532 = bic_r(v490, v240);
																										v534 = bsl_r(v532, add_r(v479, splat(1u32 as u32)), v479);
																										v538 = bsl_r(v532, add_r(v480, mul_r(splat(4u32 as u32), add_r(v529, splat(v526 as u32)))), v480);
																										(v504, v505) = (v534, v538);
																										break 'b189;
																									}
																								} else {
																									(v504, v505) = (v479, v480);
																									break 'b189;
																								}
																							}
																						}
																					}
																					v506 = bic_r(v490, v240);
																					v507 = any(&v506);
																					if v507 {
																						v552 = v478.wrapping_add(1u32);
																						(v477, v478, v479, v480) = (v506, v552, v504, v505);
																						continue 'l150;
																					} else {
																						(v483, v484) = (v504, v505);
																						break 'b169;
																					}
																				} else {
																					(v483, v484) = (v479, v480);
																					break 'b169;
																				}
																			} else {
																				(v483, v484) = (v479, v480);
																				break 'b169;
																			}
																		}
																		v485 = bic_r(v459, v240);
																		v486 = any(&v485);
																		if v486 {
																			v555 = v448.wrapping_add(1u32);
																			(v447, v448, v449, v450) = (v485, v555, v483, v484);
																			continue 'l113;
																		} else {
																			(v453, v454) = (v483, v484);
																			break 'b143;
																		}
																	}
																} else {
																	(v453, v454) = (v449, v450);
																	break 'b143;
																}
															} else {
																(v453, v454) = (v449, v450);
																break 'b143;
															}
														}
														v455 = any(&v424);
														if v455 {
															'b170: {
																v559 = cgt_r(v453, splat(8u32 as u32));
																v560 = and_r(v424, v559);
																v561 = any(&v560);
																if v561 {
																	{ let a = [(v245.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v560); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	(((v113 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v568 = orr_r(v240, v560);
																	v571 = v568;
																	break 'b170;
																} else {
																	v571 = v240;
																	break 'b170;
																}
															}
															v572 = bic_r(v424, v571);
															v573 = any(&v572);
															if v573 {
																v576 = (l64(cat_w(v454, R([vdupq_n_u32(0); 2])))[first(&v572) & 7] as u64);
																v577 = i65f176a58fd6c97a(cx, fp.wrapping_add(32256), v572, v112, 15u32, v576);
																if ((!v577)) {
																	v581 = orr_r(v571, v572);
																	v263 = v581;
																	break 'b35;
																} else {
																	if v573 {
																		v584 = (((v174 as u64)) as *const u32).read_unaligned();
																		v585 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v572, v87, v584);
																		(v588, v589) = (v572, 0u32);
																		'l215: loop {
																			'b225: {
																				v590 = any(&v588);
																				if v590 {
																					v599 = clt_r(splat(v589 as u32), v421);
																					v600 = and_r(v588, v599);
																					v601 = any(&v600);
																					if v601 {
																						(((v585.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v589)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						v609 = bic_r(v600, v571);
																						v610 = any(&v609);
																						if v610 {
																							v613 = v589.wrapping_add(1u32);
																							(v588, v589) = (v609, v613);
																							continue 'l215;
																						} else {
																							break 'b225;
																						}
																					} else {
																						break 'b225;
																					}
																				} else {
																					break 'b225;
																				}
																			}
																			(((v585.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v572)] as u32));
																			stg_u32_o((0u64.wrapping_add((v585 as u64))) as *mut u8, v426, 1, v572, v453);
																			(v616, v617, v618, v619) = (v572, 0u32, splat(0u32 as u32), v428);
																			'l232: loop {
																				'b243: {
																					v620 = any(&v616);
																					if v620 {
																						v624 = splat(if ((v617 < v433)) { u32::MAX } else { 0 });
																						v625 = and_r(v616, v624);
																						v626 = any(&v625);
																						if v626 {
																							v629 = ibc459ec72006b28a(cx, fp.wrapping_add(32256), v625, v149, v617);
																							v631 = (((v149.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v636 = (((v149.wrapping_add(((v631.wrapping_add(4u32.wrapping_mul(v629)) as u64))) as u64)) as *const u32).read_unaligned();
																							v640 = (((v149.wrapping_add(((v636.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v643, v644, v645, v646) = (v625, 1u32, v618, v619);
																							'l244: loop {
																								'b251: {
																									v647 = any(&v643);
																									if v647 {
																										v655 = splat(if ((v644 < v640)) { u32::MAX } else { 0 });
																										v656 = and_r(v643, v655);
																										v657 = any(&v656);
																										if v657 {
																											'b256: {
																												v660 = i24ba5c77d6424ea6(cx, fp.wrapping_add(32256), v656, v149, v158, v167, v617, v644);
																												if ((v660 == 0u32)) {
																													(v670, v671) = (v645, v646);
																													break 'b256;
																												} else {
																													v665 = i8fe09affda309c4b(cx, fp.wrapping_add(32256), v656, v149, v158, v167, v617, v644, v660);
																													if ((!v665)) {
																														(v670, v671) = (v645, v646);
																														break 'b256;
																													} else {
																														if v657 {
																															'b265: {
																																v675 = v660.wrapping_sub(1u32);
																																v676 = (v675 & 255u32);
																																v678 = add_r(v427, mul_r(splat(20u32 as u32), v645));
																																v683 = (((v101.wrapping_add((((5u32.wrapping_add(v676) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v684 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v656, v87, v683);
																																v686 = (((v684.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v686 == 810440018u32)) {
																																	v691 = (((v684.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v694 = v691;
																																	break 'b265;
																																} else {
																																	v694 = 0u32;
																																	break 'b265;
																																}
																															}
																															(v696, v697) = (v656, splat(16u32 as u32));
																															'l266: loop {
																																'b271: {
																																	v698 = any(&v696);
																																	if v698 {
																																		v727 = clt_r(v697, splat(2u32.wrapping_mul(v694) as u32));
																																		v728 = and_r(v696, v727);
																																		v729 = any(&v728);
																																		if v729 {
																																			v733 = bsl_r(v728, mul_r(v697, splat(2u32 as u32)), v697);
																																			v734 = bic_r(v728, v571);
																																			(v696, v697) = (v734, v733);
																																			continue 'l266;
																																		} else {
																																			break 'b271;
																																		}
																																	} else {
																																		break 'b271;
																																	}
																																}
																																v700 = bic_r(v656, v571);
																																v701 = add_r(v678, splat(0u32 as u32));
																																{ let i = words2(v701); stj_u32(v700, splat(v676 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v705 = add_r(v678, splat(4u32 as u32));
																																v707 = add64(splat64(v585 as u64), cat_w(v705, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v705); stj_u32(v700, splat(v675.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v710 = add_r(v678, splat(8u32 as u32));
																																{ let i = words2(v710); stj_u32(v700, v697, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v714 = add_r(v678, splat(12u32 as u32));
																																{ let i = words2(v714); stj_u32(v700, v646, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v718 = add_r(v678, splat(16u32 as u32));
																																v720 = add64(splat64(v585 as u64), cat_w(v718, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v718); stj_u32(v700, add_r(v646, mul_r(splat(4u32 as u32), v697)), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v737, v738) = (v700, 0u32);
																																'l272: loop {
																																	'b277: {
																																		v739 = any(&v737);
																																		if v739 {
																																			v749 = clt_r(splat(v738 as u32), v697);
																																			v750 = and_r(v737, v749);
																																			v751 = any(&v750);
																																			if v751 {
																																				v754 = 4u32.wrapping_mul(v738);
																																				v755 = add_r(v646, splat(v754 as u32));
																																				{ let i = words2(v755); stj_u32(v750, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v759 = bic_r(v750, v571);
																																				v760 = any(&v759);
																																				if v760 {
																																					v763 = v738.wrapping_add(1u32);
																																					(v737, v738) = (v759, v763);
																																					continue 'l272;
																																				} else {
																																					break 'b277;
																																				}
																																			} else {
																																				break 'b277;
																																			}
																																		} else {
																																			break 'b277;
																																		}
																																	}
																																	v744 = bsl_r(v700, add_r(v646, mul_r(splat(4u32 as u32), add_r(v697, splat(v694 as u32)))), v646);
																																	v746 = bsl_r(v700, add_r(v645, splat(1u32 as u32)), v645);
																																	(v670, v671) = (v746, v744);
																																	break 'b256;
																																}
																															}
																														} else {
																															(v670, v671) = (v645, v646);
																															break 'b256;
																														}
																													}
																												}
																											}
																											v672 = bic_r(v656, v571);
																											v673 = any(&v672);
																											if v673 {
																												v766 = v644.wrapping_add(1u32);
																												(v643, v644, v645, v646) = (v672, v766, v670, v671);
																												continue 'l244;
																											} else {
																												(v649, v650) = (v670, v671);
																												break 'b251;
																											}
																										} else {
																											(v649, v650) = (v645, v646);
																											break 'b251;
																										}
																									} else {
																										(v649, v650) = (v645, v646);
																										break 'b251;
																									}
																								}
																								v651 = bic_r(v625, v571);
																								v652 = any(&v651);
																								if v652 {
																									v769 = v617.wrapping_add(1u32);
																									(v616, v617, v618, v619) = (v651, v769, v649, v650);
																									continue 'l232;
																								} else {
																									break 'b243;
																								}
																							}
																						} else {
																							break 'b243;
																						}
																					} else {
																						break 'b243;
																					}
																				}
																				if v573 {
																					(((v245.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v572)] as u32));
																					v263 = v571;
																					break 'b35;
																				} else {
																					v263 = v571;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v263 = v571;
																		break 'b35;
																	}
																}
															} else {
																v263 = v571;
																break 'b35;
															}
														} else {
															v263 = v240;
															break 'b35;
														}
													}
												}
											} else {
												v263 = v240;
												break 'b35;
											}
										}
									} else {
										v263 = v240;
										break 'b35;
									}
								} else {
									v263 = v240;
									break 'b35;
								}
							}
							v264 = bic_r(v241, v263);
							v265 = any(&v264);
							if v265 {
								'b51: {
									if v265 {
										(v778, v779) = (0u32, splat64(0u64 as u64));
										'l50: loop {
											(v785, v786, v787) = (v264, 0u32, splat(0u32 as u32));
											'l56: loop {
												'b75: {
													v788 = any(&v785);
													if v788 {
														v799 = splat(if ((v786 < v169)) { u32::MAX } else { 0 });
														v800 = and_r(v785, v799);
														v801 = any(&v800);
														if v801 {
															'b91: {
																v804 = iaf37733e4cf108f2(cx, fp.wrapping_add(32256), v800, v87, v149, v152, v155, v158, v170, v161, v164, v786, v165, v167);
																v805 = (v804 != 4294967295u32);
																if v805 {
																	v808 = i4baba3bf9fe63f83(cx, fp.wrapping_add(34304), v800, v149, v158, v161, v786, v165);
																	v815 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v808).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v818 = bsl_r(v800, splat(if ((v815.checked_rem(8u32).unwrap_or(0) == v778)) { u32::MAX } else { 0 }), splat(if v805 { u32::MAX } else { 0 }));
																	v821 = v818;
																	break 'b91;
																} else {
																	v821 = splat(if v805 { u32::MAX } else { 0 });
																	break 'b91;
																}
															}
															'b114: {
																v822 = v821;
																v823 = and_r(v800, v822);
																v824 = any(&v823);
																if v824 {
																	v826 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v823, v164, v804);
																	v828 = bsl_r(v823, add_r(v787, splat(v826 as u32)), v787);
																	v831 = v828;
																	break 'b114;
																} else {
																	v831 = v787;
																	break 'b114;
																}
															}
															v832 = bic_r(v800, v263);
															v833 = any(&v832);
															if v833 {
																v835 = v786.wrapping_add(1u32);
																(v785, v786, v787) = (v832, v835, v831);
																continue 'l56;
															} else {
																v790 = v831;
																break 'b75;
															}
														} else {
															v790 = v787;
															break 'b75;
														}
													} else {
														v790 = v787;
														break 'b75;
													}
												}
												'b94: {
													v792 = ceq_r(v790, splat(0u32 as u32));
													v793 = and_r(v264, v792);
													v794 = bic_r(v264, v793);
													v795 = bic_r(v794, v263);
													v796 = any(&v795);
													if v796 {
														'b105: {
															v842 = (((v101.wrapping_add((((5u32.wrapping_add(v778) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v843 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v795, v87, v842);
															v844 = (words2(v790)[first(&v795) & 7] as u32);
															v845 = i03f1f8cd0ca41f1c(cx, fp.wrapping_add(32256), v795, v843, v844);
															if ((v845 == 4294967295u32)) {
																(v853, v854, v855, v856) = (v795, 0u32, splat(268435455u32 as u32), v779);
																break 'b105;
															} else {
																(v853, v854, v855, v856) = (v795, 0u32, splat(v845 as u32), v779);
																break 'b105;
															}
														}
														'l105: loop {
															v857 = any(&v853);
															if v857 {
																v860 = splat(if ((v854 < v169)) { u32::MAX } else { 0 });
																v861 = and_r(v853, v860);
																v862 = any(&v861);
																if v862 {
																	'b153: {
																		v865 = iaf37733e4cf108f2(cx, fp.wrapping_add(32256), v861, v87, v149, v152, v155, v158, v170, v161, v164, v854, v165, v167);
																		v866 = (v865 == 4294967295u32);
																		if v866 {
																			v882 = splat(if v866 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v870 = i4baba3bf9fe63f83(cx, fp.wrapping_add(34304), v861, v149, v158, v161, v854, v165);
																			v877 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v870).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v880 = bsl_r(v861, splat(if ((v877.checked_rem(8u32).unwrap_or(0) != v778)) { u32::MAX } else { 0 }), splat(if v866 { u32::MAX } else { 0 }));
																			v882 = v880;
																			break 'b153;
																		}
																	}
																	'b171: {
																		v883 = v882;
																		v884 = bic_r(v861, v883);
																		v885 = any(&v884);
																		if v885 {
																			v887 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v884, v164, v865);
																			v889 = bsl_r(v884, splat(if ((v887 == 0u32)) { u32::MAX } else { 0 }), v882);
																			v892 = v889;
																			break 'b171;
																		} else {
																			v892 = v882;
																			break 'b171;
																		}
																	}
																	'b196: {
																		v893 = v892;
																		v894 = and_r(v861, v893);
																		v895 = bic_r(v861, v894);
																		v896 = bic_r(v895, v263);
																		v897 = any(&v896);
																		if v897 {
																			(((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v865).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v855)[last(&v896)] as u32));
																			v907 = cne_r(v855, splat(268435455u32 as u32));
																			v908 = and_r(v896, v907);
																			v909 = any(&v908);
																			if v909 {
																				v917 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v908, v164, v865);
																				v919 = bsl_r(v908, add_r(v855, splat(v917 as u32)), v855);
																				v920 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v908, v164, v865);
																				v923 = bsl_w(v908, add64(v856, splat64(((v920 as u64)) as u64)), v856);
																				(v912, v913) = (v919, v923);
																				break 'b196;
																			} else {
																				(v912, v913) = (v855, v856);
																				break 'b196;
																			}
																		} else {
																			(v912, v913) = (v855, v856);
																			break 'b196;
																		}
																	}
																	v914 = bic_r(v861, v263);
																	v915 = any(&v914);
																	if v915 {
																		v926 = v854.wrapping_add(1u32);
																		(v853, v854, v855, v856) = (v914, v926, v912, v913);
																		continue 'l105;
																	} else {
																		v849 = v913;
																		break 'b94;
																	}
																} else {
																	v849 = v856;
																	break 'b94;
																}
															} else {
																v849 = v856;
																break 'b94;
															}
														}
													} else {
														v849 = v779;
														break 'b94;
													}
												}
												if v265 {
													v929 = v778.wrapping_add(1u32);
													if v265 {
														if ((v929 < 8u32)) {
															(v778, v779) = (v929, v849);
															continue 'l50;
														} else {
															v781 = v849;
															break 'b51;
														}
													} else {
														v781 = v849;
														break 'b51;
													}
												} else {
													v781 = v849;
													break 'b51;
												}
											}
										}
									} else {
										v781 = splat64(0u64 as u64);
										break 'b51;
									}
								}
								if v265 {
									(v939, v940, v941) = (v264, 0u32, splat(v196 as u32));
									'l66: loop {
										'b86: {
											v942 = any(&v939);
											if v942 {
												v947 = splat(if ((v940 < v169)) { u32::MAX } else { 0 });
												v948 = and_r(v939, v947);
												v949 = any(&v948);
												if v949 {
													'b108: {
														v952 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v948, v149, v158, v161, v940, v165, v167);
														v953 = (v952 == 4294967295u32);
														if v953 {
															v961 = splat(if v953 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v957 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v948, v149, v158, v161, v940, v165);
															v959 = bsl_r(v948, splat(if ((!v957)) { u32::MAX } else { 0 }), splat(if v953 { u32::MAX } else { 0 }));
															v961 = v959;
															break 'b108;
														}
													}
													'b134: {
														v962 = v961;
														v963 = and_r(v948, v962);
														v964 = bic_r(v948, v963);
														v965 = bic_r(v964, v263);
														v966 = any(&v965);
														if v966 {
															v969 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v975 = v161.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v969.wrapping_mul(v940).wrapping_add(3u32))) as u64)));
															(((v975 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v941))[last(&v965)] as u32));
															v979 = bsl_r(v965, add_r(v941, splat(1u32 as u32)), v941);
															v982 = v979;
															break 'b134;
														} else {
															v982 = v941;
															break 'b134;
														}
													}
													v983 = bic_r(v948, v263);
													v984 = any(&v983);
													if v984 {
														v986 = v940.wrapping_add(1u32);
														(v939, v940, v941) = (v983, v986, v982);
														continue 'l66;
													} else {
														v944 = v982;
														break 'b86;
													}
												} else {
													v944 = v941;
													break 'b86;
												}
											} else {
												v944 = v941;
												break 'b86;
											}
										}
										if v265 {
											'b122: {
												(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v944)[last(&v264)] as u32));
												if v265 {
													(v993, v994) = (0u32, v781);
													'l121: loop {
														(v1000, v1001, v1002) = (v264, 0u32, splat(0u32 as u32));
														'l135: loop {
															'b156: {
																v1003 = any(&v1000);
																if v1003 {
																	v1014 = splat(if ((v1001 < v169)) { u32::MAX } else { 0 });
																	v1015 = and_r(v1000, v1014);
																	v1016 = any(&v1015);
																	if v1016 {
																		'b172: {
																			v1019 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v1015, v149, v158, v161, v1001, v165, v167);
																			v1020 = (v1019 == v993);
																			if v1020 {
																				v1023 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v1015, v149, v158, v161, v1001, v165);
																				v1025 = bsl_r(v1015, splat(if ((!v1023)) { u32::MAX } else { 0 }), splat(if v1020 { u32::MAX } else { 0 }));
																				v1028 = v1025;
																				break 'b172;
																			} else {
																				v1028 = splat(if v1020 { u32::MAX } else { 0 });
																				break 'b172;
																			}
																		}
																		v1029 = v1028;
																		v1030 = and_r(v1015, v1029);
																		v1032 = bsl_r(v1030, add_r(v1002, splat(1u32 as u32)), v1002);
																		v1033 = bic_r(v1015, v263);
																		v1034 = any(&v1033);
																		if v1034 {
																			v1036 = v1001.wrapping_add(1u32);
																			(v1000, v1001, v1002) = (v1033, v1036, v1032);
																			continue 'l135;
																		} else {
																			v1005 = v1032;
																			break 'b156;
																		}
																	} else {
																		v1005 = v1002;
																		break 'b156;
																	}
																} else {
																	v1005 = v1002;
																	break 'b156;
																}
															}
															'b175: {
																v1007 = ceq_r(v1005, splat(0u32 as u32));
																v1008 = and_r(v264, v1007);
																v1009 = bic_r(v264, v1008);
																v1010 = bic_r(v1009, v263);
																v1011 = any(&v1010);
																if v1011 {
																	'b186: {
																		v1043 = (((v101.wrapping_add((((5u32.wrapping_add(v993) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v1044 = i658f86c8e68d155d(cx, fp.wrapping_add(32256), v1010, v87, v1043);
																		v1045 = (words2(v1005)[first(&v1010) & 7] as u32);
																		v1046 = i03f1f8cd0ca41f1c(cx, fp.wrapping_add(32256), v1010, v1044, v1045);
																		if ((v1046 == 4294967295u32)) {
																			(v1054, v1055, v1056, v1057) = (v1010, 0u32, splat(268435455u32 as u32), v994);
																			break 'b186;
																		} else {
																			(v1054, v1055, v1056, v1057) = (v1010, 0u32, splat(v1046 as u32), v994);
																			break 'b186;
																		}
																	}
																	'l186: loop {
																		v1058 = any(&v1054);
																		if v1058 {
																			v1061 = splat(if ((v1055 < v169)) { u32::MAX } else { 0 });
																			v1062 = and_r(v1054, v1061);
																			v1063 = any(&v1062);
																			if v1063 {
																				'b221: {
																					v1066 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v1062, v149, v158, v161, v1055, v165, v167);
																					v1067 = (v1066 != v993);
																					if v1067 {
																						v1074 = splat(if v1067 { u32::MAX } else { 0 });
																						break 'b221;
																					} else {
																						v1071 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v1062, v149, v158, v161, v1055, v165);
																						v1072 = bsl_r(v1062, splat(if v1071 { u32::MAX } else { 0 }), splat(if v1067 { u32::MAX } else { 0 }));
																						v1074 = v1072;
																						break 'b221;
																					}
																				}
																				'b233: {
																					v1075 = v1074;
																					v1076 = and_r(v1062, v1075);
																					v1077 = bic_r(v1062, v1076);
																					v1078 = bic_r(v1077, v263);
																					v1079 = any(&v1078);
																					if v1079 {
																						v1082 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1088 = v161.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1082.wrapping_mul(v1055).wrapping_add(3u32))) as u64)));
																						(((v1088 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1056))[last(&v1078)] as u32));
																						v1092 = cne_r(v1056, splat(268435455u32 as u32));
																						v1093 = and_r(v1078, v1092);
																						v1095 = bsl_r(v1093, add_r(v1056, splat(1u32 as u32)), v1056);
																						v1097 = bsl_w(v1093, add64(v1057, splat64(1u64 as u64)), v1057);
																						(v1100, v1101) = (v1095, v1097);
																						break 'b233;
																					} else {
																						(v1100, v1101) = (v1056, v1057);
																						break 'b233;
																					}
																				}
																				v1102 = bic_r(v1062, v263);
																				v1103 = any(&v1102);
																				if v1103 {
																					v1105 = v1055.wrapping_add(1u32);
																					(v1054, v1055, v1056, v1057) = (v1102, v1105, v1100, v1101);
																					continue 'l186;
																				} else {
																					v1050 = v1101;
																					break 'b175;
																				}
																			} else {
																				v1050 = v1057;
																				break 'b175;
																			}
																		} else {
																			v1050 = v1057;
																			break 'b175;
																		}
																	}
																} else {
																	v1050 = v994;
																	break 'b175;
																}
															}
															if v265 {
																v1108 = v993.wrapping_add(1u32);
																if v265 {
																	if ((v1108 < 8u32)) {
																		(v993, v994) = (v1108, v1050);
																		continue 'l121;
																	} else {
																		v996 = v1050;
																		break 'b122;
																	}
																} else {
																	v996 = v1050;
																	break 'b122;
																}
															} else {
																v996 = v1050;
																break 'b122;
															}
														}
													}
												} else {
													v996 = v781;
													break 'b122;
												}
											}
											if v265 {
												v1116 = v245.wrapping_add(344u64);
												v1117 = (((v1116 as u64)) as *const u64).read_unaligned();
												(((v1116 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1117 as u64), v996))[last(&v264)] as u64));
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


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `enc_sample`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84b6d2a421dac0d4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: i64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: bool;
	let mut v79: u64;
	let mut v115: u32;
	let mut v84: u32;
	let mut v85: i64;
	let mut v86: i64;
	let mut v87: i64;
	let mut v88: u32;
	let mut v89: u64;
	let mut v106: i64;
	let mut v107: i64;
	let mut v108: i64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v111: bool;
	let mut v122: u32;
	let mut v214: u32;
	let mut v125: i64;
	let mut v129: i64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v140: i64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: i64;
	let mut v158: i64;
	let mut v164: i64;
	let mut v170: i64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v197: u64;
	let mut v199: bool;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	'b4: {
		v2 = k;
		v29 = a0.wrapping_add(248u64);
		v30 = (((v29 as u64)) as *const u64).read_unaligned();
		v31 = (fp as u64).wrapping_add(12800);
		v32 = (fp as u64).wrapping_add(15616);
		i738380096a4887aa(cx, fp.wrapping_add(26112), v2, v30, a4);
		v34 = (fp as u64).wrapping_add(29696);
		core::ptr::copy((v34 as u64) as *const u8, (v32 as u64) as *mut u8, 88);
		core::ptr::copy((v32 as u64) as *const u8, (v31 as u64) as *mut u8, 88);
		(((v31 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v38 = (fp as u64).wrapping_add(12808);
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v38 as u64)) as *mut i64).write_unaligned(v39);
		v41 = (fp as u64).wrapping_add(12816);
		(((v41 as u64)) as *mut i64).write_unaligned(v39);
		v43 = v31.wrapping_add(40u64);
		v44 = (!0u64);
		v45 = (fp as u64).wrapping_add(26624);
		v46 = v45.wrapping_add(0u64);
		(((v46 as u64)) as *mut u64).write_unaligned(v44);
		v48 = v45.wrapping_add(8u64);
		(((v48 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v50 = (fp as u64).wrapping_add(18432);
		core::ptr::copy((v45 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
		core::ptr::copy((v50 as u64) as *const u8, (v43 as u64) as *mut u8, 16);
		v53 = v31.wrapping_add(56u64);
		(((v46 as u64)) as *mut u64).write_unaligned(0u64);
		(((v48 as u64)) as *mut i64).write_unaligned(v39);
		v56 = (fp as u64).wrapping_add(18944);
		core::ptr::copy((v45 as u64) as *const u8, (v56 as u64) as *mut u8, 16);
		core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
		v59 = (fp as u64).wrapping_add(12872);
		(((v59 as u64)) as *mut u64).write_unaligned(0u64);
		v61 = (fp as u64).wrapping_add(12880);
		(((v61 as u64)) as *mut u32).write_unaligned(0u32);
		v63 = (fp as u64).wrapping_add(12884);
		v64 = iadf286a6a38b92ab(cx, fp.wrapping_add(26112), v2, a3);
		(((v63 as u64)) as *mut u32).write_unaligned(v64);
		if ((0u32 < a3)) {
			(v68, v69, v70, v71, v72, v73) = (0u32, (9223372036854775807i64 as i64), v39, v39, 0u32, 0u64);
			'l3: loop {
				'b7: {
					v74 = v68.checked_div(128u32).unwrap_or(0);
					v75 = v74.wrapping_mul(128u32);
					v76 = v68.wrapping_add(256u32);
					v77 = (v76 < a3);
					if v77 {
						v115 = v76;
						break 'b7;
					} else {
						v115 = a3;
						break 'b7;
					}
				}
				'b11: {
					if ((v75 < v115)) {
						(v84, v85, v86, v87, v88, v89) = (v74, v69, v70, v71, v72, v73);
						'l10: loop {
							'b16: {
								v90 = (fp as u64).wrapping_add(26112);
								core::ptr::copy((v29 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
								v92 = (fp as u64).wrapping_add(26148);
								v93 = (((v92 as u64)) as *const u32).read_unaligned();
								v94 = (fp as u64).wrapping_add(26200);
								v95 = (((v94 as u64)) as *const u32).read_unaligned();
								v101 = v93.wrapping_add(a1.wrapping_mul(v95).wrapping_add(v84).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
								v103 = a3.wrapping_sub(v84.wrapping_mul(128u32));
								if ((128u32 < v103)) {
									v122 = 128u32;
									break 'b16;
								} else {
									v122 = v103;
									break 'b16;
								}
							}
							'b23: {
								v125 = (((v30.wrapping_add(((v101 as u64))) as u64)) as *const i64).read_unaligned();
								v129 = (((v30.wrapping_add(((v101.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v130 = (fp as u64).wrapping_add(20992);
								v134 = (((v30.wrapping_add(((v101.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v130 as u64)) as *mut u64).write_unaligned(v134);
								v136 = (fp as u64).wrapping_add(21000);
								v140 = (((v30.wrapping_add(((v101.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v136 as u64)) as *mut i64).write_unaligned(v140);
								v142 = (fp as u64).wrapping_add(21504);
								v146 = (((v30.wrapping_add(((v101.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v146);
								v148 = (fp as u64).wrapping_add(21512);
								v152 = (((v30.wrapping_add(((v101.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v148 as u64)) as *mut i64).write_unaligned(v152);
								if ((v125 < v85)) {
									v158 = v125;
									break 'b23;
								} else {
									v158 = v85;
									break 'b23;
								}
							}
							'b26: {
								(((v31 as u64)) as *mut i64).write_unaligned(v158);
								if ((v129 > v86)) {
									v164 = v129;
									break 'b26;
								} else {
									v164 = v86;
									break 'b26;
								}
							}
							'b29: {
								(((v38 as u64)) as *mut i64).write_unaligned(v164);
								if ((v125 > v87)) {
									v170 = v125;
									break 'b29;
								} else {
									v170 = v87;
									break 'b29;
								}
							}
							(((v41 as u64)) as *mut i64).write_unaligned(v170);
							v172 = (fp as u64).wrapping_add(22016);
							ie2c29be29166d510(cx, fp.wrapping_add(26112), v2, v43, v130);
							v174 = (fp as u64).wrapping_add(27648);
							core::ptr::copy((v174 as u64) as *const u8, (v172 as u64) as *mut u8, 16);
							core::ptr::copy((v172 as u64) as *const u8, (v43 as u64) as *mut u8, 16);
							v177 = (fp as u64).wrapping_add(22528);
							i3d5d6176d0686b52(cx, fp.wrapping_add(26112), v2, v53, v142);
							core::ptr::copy((v174 as u64) as *const u8, (v177 as u64) as *mut u8, 16);
							core::ptr::copy((v177 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
							v184 = (((v30.wrapping_add(((v101.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
							v186 = v88.wrapping_add(((v184 & 65535u32)));
							(((v61 as u64)) as *mut u32).write_unaligned(v186);
							v188 = (v122 as u64);
							v189 = (v129 as u64);
							v192 = (v189.wrapping_sub(((v125 as u64))).leading_zeros() as u64);
							v197 = v89.wrapping_add(v188.wrapping_mul(((64u32.wrapping_sub(((v192 as u32))) as u64))));
							(((v59 as u64)) as *mut u64).write_unaligned(v197);
							v199 = any(&v2);
							if v199 {
								v201 = v84.wrapping_add(1u32);
								if v199 {
									'b36: {
										v204 = v201.wrapping_mul(128u32);
										if v77 {
											v209 = v76;
											break 'b36;
										} else {
											v209 = a3;
											break 'b36;
										}
									}
									if ((v204 < v209)) {
										(v84, v85, v86, v87, v88, v89) = (v201, v158, v164, v170, v186, v197);
										continue 'l10;
									} else {
										(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
										break 'b11;
									}
								} else {
									(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
									break 'b11;
								}
							} else {
								(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
								break 'b11;
							}
						}
					} else {
						(v106, v107, v108, v109, v110) = (v69, v70, v71, v72, v73);
						break 'b11;
					}
				}
				v111 = any(&v2);
				if v111 {
					v214 = v68.wrapping_add(2048u32);
					if v111 {
						if ((v214 < a3)) {
							(v68, v69, v70, v71, v72, v73) = (v214, v106, v107, v108, v109, v110);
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
	v79 = (fp as u64).wrapping_add(23040);
	core::ptr::copy((v31 as u64) as *const u8, (v79 as u64) as *mut u8, 88);
	return ;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84c0f9f47288a317(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v9 as u64))) as *const u32, v12.0[r], v0.0[r]) }]);
	v17 = i6c2029adf23c09f0(cx, fp.wrapping_add(16896), v0, a0, v16);
	v19 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(8704), v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84c6da0832910b1d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v14: R<1>;
	let mut v48: R<1>;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<1>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v132: R<1>;
	let mut v157: bool;
	let mut v163: bool;
	let mut v159: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v175: u32;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: u32;
	let mut v212: R<2>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v238: R<1>;
	let mut v239: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v247: i64;
	let mut v251: R<1>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v198: u32;
	let mut v258: R<2>;
	let mut v260: u64;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v266: R<1>;
	let mut v278: u32;
	let mut v270: u32;
	let mut v279: bool;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v291: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v366: R<1>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v377: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v303: u32;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v359: u32;
	let mut v369: R<2>;
	let mut v371: u64;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v374: u32;
	let mut v378: R<1>;
	let mut v379: u64;
	let mut v431: bool;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v396: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v392: R<1>;
	let mut v393: u32;
	let mut v394: u32;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v324: u32;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v402: u64;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: u32;
	let mut v410: u32;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v341: R<2>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v421: u32;
	let mut v441: R<1>;
	let mut v442: u32;
	let mut v351: u32;
	let mut v445: u32;
	let mut v449: R<1>;
	let mut v451: R<2>;
	let mut v454: u64;
	let mut v455: u32;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v468: R<1>;
	let mut v464: u32;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v481: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v473: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(38400), v14);
	v69 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(38400), v14, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(38400), v14, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = and_r(v14, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words1(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = i3da52405010071fc(cx, fp.wrapping_add(38400), v14, v66, v136);
			v138 = (fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = i3da52405010071fc(cx, fp.wrapping_add(45056), v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = i3da52405010071fc(cx, fp.wrapping_add(38400), v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v157 = any(&v14);
					if v157 {
						v163 = ((v155 < v153));
						if v163 {
							'b24: {
								v166 = add_r(splat(v155 as u32), a30);
								v167 = clt_r(v166, splat(v153 as u32));
								v168 = v167;
								v169 = and_r(v14, v168);
								v170 = any(&v169);
								if v170 {
									v175 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
									v179 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v166), splat(0u32 as u32))));
									v182 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v169, v179), 1);
									v184 = bsl_r(v169, ceq_r(v182, splat(4294967295u32 as u32)), v167);
									v187 = v184;
									break 'b24;
								} else {
									v187 = v167;
									break 'b24;
								}
							}
							'b32: {
								v188 = v187;
								v189 = bic_r(v14, v188);
								v191 = i943a3875a0a760bb(cx, fp.wrapping_add(38400), v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
								if ((v191 < v156)) {
									v196 = v191;
									break 'b32;
								} else {
									v196 = v156;
									break 'b32;
								}
							}
							if v157 {
								v198 = v155.wrapping_add(a31);
								(v155, v156) = (v198, v196);
								continue 'l14;
							} else {
								v159 = v196;
								break 'b19;
							}
						} else {
							v159 = v156;
							break 'b19;
						}
					} else {
						v159 = v156;
						break 'b19;
					}
				}
				'b27: {
					if ((v159 != 4294967295u32)) {
						v202 = cne_r(a30, splat(0u32 as u32));
						v203 = and_r(v14, v202);
						v204 = bic_r(v14, v203);
						v205 = any(&v204);
						if v205 {
							v212 = fla((fp as u64).wrapping_add(32256), 4);
							{ let p = ((fp as u64).wrapping_add(32256)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v204.0[r], v.0[r], o)); } }
							v214 = (fp as u64).wrapping_add(22528);
							v215 = (fp as u64).wrapping_add(32000);
							v216 = i3c59885b98953fc9(cx, fp.wrapping_add(38400), v204, v66, v80, v83, v159, v214, v215);
							v217 = fla((fp as u64).wrapping_add(32768), 152);
							zrob((fp as u64).wrapping_add(32768), &v204, 152);
							zro(at((fp as u64).wrapping_add(32768), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(j as u64 * 152)) as *mut u8);
							v221 = fla((fp as u64).wrapping_add(32804), 152);
							zro(at((fp as u64).wrapping_add(32804), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32804)).wrapping_add(j as u64 * 152)) as *mut u8);
							v224 = fla((fp as u64).wrapping_add(32840), 152);
							zro(at((fp as u64).wrapping_add(32840), iota(0), 152), &v204, 72);
							stj_u64(v204, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(32840)).wrapping_add(j as u64 * 152)) as *mut u8);
							v227 = fla((fp as u64).wrapping_add(32912), 152);
							stj_u8(v204, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(32912)).wrapping_add(j as u64 * 152)) as *mut u8);
							v229 = fla((fp as u64).wrapping_add(32916), 152);
							stj_u32(v204, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(32916)).wrapping_add(j as u64 * 152)) as *mut u8);
							v231 = v137.wrapping_add(328u64);
							v232 = (l64(v217)[first(&v204) & 7] as u64);
							v233 = (l64(v212)[first(&v204) & 7] as u64);
							v234 = i9883fcf562fb583c(cx, fp.wrapping_add(38400), v204, v214, v232, v216, v233);
							v235 = (words1(v234)[first(&v204) & 7] as u32);
							(((v231 as u64)) as *mut u32).write_unaligned(v235);
							v237 = v137.wrapping_add(320u64);
							v238 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)) as *const u32).add(8 * r)) }]);
							v239 = (((fp as u64).wrapping_add(32256).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v237 as u64)) as *mut u64).write_unaligned(((v239 as u64)));
							v242 = v137.wrapping_add(332u64);
							v243 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v242 as u64)) as *mut u32).write_unaligned(v243);
							v245 = v137.wrapping_add(344u64);
							v246 = (fp as u64).wrapping_add(22712);
							v247 = (((v246 as u64)) as *const i64).read_unaligned();
							(((v245 as u64)) as *mut i64).write_unaligned(v247);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v251 = orr_r(v203, v204);
							(v208, v209) = (v48, v251);
							break 'b27;
						} else {
							(v208, v209) = (v204, v203);
							break 'b27;
						}
					} else {
						(v208, v209) = (v14, v48);
						break 'b27;
					}
				}
				v210 = any(&v208);
				if v210 {
					'b38: {
						if v210 {
							(v256, v257) = (v208, 0u32);
							'l37: loop {
								v258 = fla((fp as u64).wrapping_add(22528), 36);
								v260 = ((v257 as u64)).wrapping_mul(4u64);
								stj_u32(v256, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v260 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
								v263 = bic_r(v256, v209);
								v264 = any(&v263);
								if v264 {
									v270 = v257.wrapping_add(1u32);
									if v264 {
										if ((v270 < 9u32)) {
											(v256, v257) = (v263, v270);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v266 = bic_r(v208, v209);
					v278 = 0u32;
					'l41: loop {
						'b50: {
							v279 = any(&v266);
							if v279 {
								v285 = ((v278 < v153));
								if v285 {
									'b56: {
										v288 = add_r(splat(v278 as u32), a30);
										if v279 {
											v291 = 0u32;
											'l55: loop {
												'b67: {
													v293 = clt_r(v288, splat(v153 as u32));
													v294 = and_r(v266, v293);
													v295 = bic_r(v266, v293);
													v296 = any(&v294);
													if v296 {
														v303 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v307 = add_r(splat(v303 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v310 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v294, v307), 1);
														v313 = v310;
														break 'b67;
													} else {
														v313 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v314 = bsl_r(v295, splat(0u32 as u32), v313);
													v315 = fla((fp as u64).wrapping_add(24832), 8);
													v316 = fla((fp as u64).wrapping_add(25088), 8);
													i75b5a0e5c2315c4b(cx, fp.wrapping_add(38400), v266, v314, a30, a31, a27);
													v318 = fla((fp as u64).wrapping_add(41472), 8);
													cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(41472), &v266, 8);
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(25088), &v266, 8);
													if v296 {
														v324 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v328 = add_r(splat(v324 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v330 = add64(splat64(v137 as u64), cat_w(v328, R([vdupq_n_u32(0); 1])));
														v331 = fla((fp as u64).wrapping_add(22528), 36);
														v333 = ((v291 as u64)).wrapping_mul(4u64);
														v335 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v333 as u64))) as *const u8, iota(0), 36);
														v336 = ld_u32(((fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words1(v328); stj_u32(v294, add_r(v335, v336), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v341 = fla((fp as u64).wrapping_add(22528), 36);
												v343 = ((v291 as u64)).wrapping_mul(4u64);
												v344 = add64(v341, splat64(v343 as u64));
												v345 = fla((fp as u64).wrapping_add(24836), 8);
												v346 = ld_u32(((fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v347 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))) as *const u8, iota(0), 36);
												stj_u32(v266, add_r(v347, v346), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
												if v279 {
													v351 = v291.wrapping_add(1u32);
													if v279 {
														if ((v351 < 9u32)) {
															v291 = v351;
															continue 'l55;
														} else {
															break 'b56;
														}
													} else {
														break 'b56;
													}
												} else {
													break 'b56;
												}
											}
										} else {
											break 'b56;
										}
									}
									if v279 {
										v359 = v278.wrapping_add(a31);
										v278 = v359;
										continue 'l41;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						'b59: {
							v281 = and_r(v266, v94);
							v282 = any(&v281);
							if v282 {
								'b65: {
									if v282 {
										(v366, v367, v368) = (v281, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v369 = fla((fp as u64).wrapping_add(22528), 36);
												v371 = ((v367 as u64)).wrapping_mul(4u64);
												v372 = add64(v369, splat64(v371 as u64));
												v373 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
												v374 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
												if ((v374 == 0u32)) {
													v396 = 0u32;
													break 'b74;
												} else {
													v390 = (((base_on(&v366, (v80.wrapping_add((((4u32.wrapping_add(v367) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v391 = i3da52405010071fc(cx, fp.wrapping_add(38400), v366, v66, v390);
													v392 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
													v393 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
													v394 = i09417a667a5ff2c7(cx, fp.wrapping_add(38400), v366, v391, v393);
													v396 = v394;
													break 'b74;
												}
											}
											if any(&v366) { (((a28.wrapping_add(v371) as u64)) as *mut u32).write_unaligned(v396); }
											v402 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v367)) as u64)));
											v404 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
											v405 = bic_r(v366, v404);
											v406 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v407 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v410 = (words1(bsl_r(v405, splat(v396.wrapping_add(v407) as u32), splat(4294967295u32 as u32)))[first(&v366) & 7] as u32);
											if any(&v366) { (((v402 as u64)) as *mut u32).write_unaligned(v410); }
											v412 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v413 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v415 = (words1(bsl_r(v405, splat(v413 as u32), splat(0u32 as u32)))[first(&v366) & 7] as u32);
											v417 = bsl_r(v366, add_r(v368, splat(v415 as u32)), v368);
											v418 = bic_r(v366, v209);
											v419 = any(&v418);
											if v419 {
												v421 = v367.wrapping_add(1u32);
												if v419 {
													if ((v421 < 9u32)) {
														(v366, v367, v368) = (v418, v421, v417);
														continue 'l64;
													} else {
														v377 = v417;
														break 'b65;
													}
												} else {
													v377 = v417;
													break 'b65;
												}
											} else {
												v377 = v417;
												break 'b65;
											}
										}
									} else {
										v377 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v378 = bic_r(v281, v209);
								v379 = v137.wrapping_add(336u64);
								if any(&v378) { (((v379 as u64)) as *mut u64).write_unaligned((l64(cat_w(v377, R([vdupq_n_u32(0); 1])))[last(&v378)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v429, v430) = (v266, a30);
						'l66: loop {
							v431 = any(&v429);
							if v431 {
								v434 = clt_r(v430, splat(v153 as u32));
								v435 = and_r(v429, v434);
								v436 = any(&v435);
								if v436 {
									'b87: {
										if v436 {
											(v441, v442) = (v435, 0u32);
											'l86: loop {
												'b98: {
													v445 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v449 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v430), splat(v442 as u32))));
													v451 = add64(splat64(v137 as u64), cat_w(v449, R([vdupq_n_u32(0); 1])));
													v454 = a28.wrapping_add((((v442 as u64)).wrapping_mul(4u64)));
													v455 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v455 == 4294967295u32)) {
														v468 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v464 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
														v465 = ld_u32(base_on(&v441, 0u64.wrapping_add((v137 as u64))), ix_on(v441, v449), 1);
														v466 = add_r(splat(v464 as u32), v465);
														v468 = v466;
														break 'b98;
													}
												}
												{ let i = words1(v449); stj_u32(v441, v468, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v470 = bic_r(v441, v209);
												v471 = any(&v470);
												if v471 {
													v473 = v442.wrapping_add(1u32);
													if v471 {
														if ((v473 < 9u32)) {
															(v441, v442) = (v470, v473);
															continue 'l86;
														} else {
															break 'b87;
														}
													} else {
														break 'b87;
													}
												} else {
													break 'b87;
												}
											}
										} else {
											break 'b87;
										}
									}
									v458 = bic_r(v435, v209);
									v459 = any(&v458);
									if v459 {
										v481 = add_r(v430, splat(a31 as u32));
										(v429, v430) = (v458, v481);
										continue 'l66;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `k0_lit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84fe0dcbbe7cae56(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: u64, a7: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v468: R<2>;
	let mut v469: u64;
	let mut v470: u64;
	let mut v471: R<2>;
	let mut v9: R<1>;
	let mut v14: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v267: bool;
	let mut v427: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: i64;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v443: R<2>;
	let mut v444: i64;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v460: u32;
	let mut v346: u32;
	let mut v347: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v363: R<2>;
	let mut v364: i64;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v380: u32;
	'b3: {
		v0 = k;
		v468 = fla((fp as u64).wrapping_add(0), 4);
		v469 = (fp as u64).wrapping_add(0);
		v470 = a6.wrapping_sub(v469);
		v471 = add64(v468, splat64(v470 as u64));
		v9 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v43 = i67b927e6df86a410(cx, fp.wrapping_add(6656), v0, a0, a5);
		v44 = and_r(v43, splat(65535u32 as u32));
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v470 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v470 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v47 = ceq_r(v44, splat(25u32 as u32));
		v48 = and_r(v0, v47);
		v49 = any(&v48);
		if v49 {
			v52 = lda_u64(add64(a0, splat64(192u64 as u64)), v48);
			v53 = i7b7194c49b551ca8(cx, fp.wrapping_add(5632), v48, a0, a1, a2, a3, a4, v52, a5, a7);
			(v56, v57) = (v48, v53);
			break 'b3;
		} else {
			(v56, v57) = (v9, splat(v14 as u32));
			break 'b3;
		}
	}
	'b8: {
		v58 = bic_r(v0, v56);
		v59 = any(&v58);
		if v59 {
			'b11: {
				v62 = ceq_r(v44, splat(26u32 as u32));
				v63 = and_r(v58, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v69 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(5632), v63, a0, a5, 33u32);
						v71 = ceq_r(v69, splat(4294967295u32 as u32));
						v72 = and_r(v63, v71);
						v73 = any(&v72);
						if v73 {
							sta_u32(a7, v72, a5);
							v82 = bsl_r(v72, splat(9u32 as u32), v57);
							v83 = orr_r(v56, v72);
							(v86, v87) = (v83, v82);
							break 'b12;
						} else {
							(v86, v87) = (v56, v57);
							break 'b12;
						}
					}
					v88 = bic_r(v63, v86);
					v89 = any(&v88);
					if v89 {
						'b22: {
							v91 = i67b927e6df86a410(cx, fp.wrapping_add(6656), v88, a0, v69);
							v94 = cne_r(and_r(v91, splat(65535u32 as u32)), splat(25u32 as u32));
							v95 = and_r(v88, v94);
							v96 = any(&v95);
							if v96 {
								sta_u32(a7, v95, v69);
								v100 = bsl_r(v95, splat(10u32 as u32), v87);
								v101 = orr_r(v86, v95);
								(v104, v105) = (v101, v100);
								break 'b22;
							} else {
								(v104, v105) = (v86, v87);
								break 'b22;
							}
						}
						v106 = bic_r(v88, v104);
						v107 = any(&v106);
						if v107 {
							v110 = lda_u64(add64(a0, splat64(200u64 as u64)), v106);
							v111 = i7b7194c49b551ca8(cx, fp.wrapping_add(5632), v106, a0, a1, a2, a3, a4, v110, v69, a7);
							v112 = bsl_r(v106, v111, v105);
							v113 = orr_r(v104, v106);
							(v76, v77) = (v113, v112);
							break 'b11;
						} else {
							(v76, v77) = (v104, v105);
							break 'b11;
						}
					} else {
						(v76, v77) = (v86, v87);
						break 'b11;
					}
				} else {
					(v76, v77) = (v56, v57);
					break 'b11;
				}
			}
			v78 = bic_r(v58, v76);
			v79 = any(&v78);
			if v79 {
				'b21: {
					v117 = cne_r(v44, splat(27u32 as u32));
					v118 = and_r(v78, v117);
					v119 = any(&v118);
					if v119 {
						sta_u32(a7, v118, a5);
						v123 = bsl_r(v118, splat(13u32 as u32), v77);
						v124 = orr_r(v76, v118);
						(v127, v128) = (v124, v123);
						break 'b21;
					} else {
						(v127, v128) = (v76, v77);
						break 'b21;
					}
				}
				v129 = bic_r(v78, v127);
				v130 = any(&v129);
				if v130 {
					'b29: {
						v132 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(5632), v129, a0, a5, 35u32);
						v134 = ceq_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v129, v134);
						v136 = any(&v135);
						if v136 {
							sta_u32(a7, v135, a5);
							v140 = bsl_r(v135, splat(11u32 as u32), v128);
							v141 = orr_r(v127, v135);
							(v144, v145) = (v141, v140);
							break 'b29;
						} else {
							(v144, v145) = (v127, v128);
							break 'b29;
						}
					}
					v146 = bic_r(v129, v144);
					v147 = any(&v146);
					if v147 {
						'b34: {
							v149 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(5632), v146, a0, a5, 34u32);
							v150 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(5632), v146, a0, a5, 36u32);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v146, v152);
							v154 = any(&v153);
							if v154 {
								v157 = i67b927e6df86a410(cx, fp.wrapping_add(6656), v153, a0, v150);
								v159 = bsl_r(v153, and_r(v157, splat(65535u32 as u32)), splat(0u32 as u32));
								v162 = v159;
								break 'b34;
							} else {
								v162 = splat(0u32 as u32);
								break 'b34;
							}
						}
						'b37: {
							v164 = ceq_r(v149, splat(4294967295u32 as u32));
							v165 = bic_r(v146, v164);
							v166 = any(&v165);
							if v166 {
								v168 = i67b927e6df86a410(cx, fp.wrapping_add(6656), v165, a0, v149);
								v170 = bsl_r(v165, and_r(v168, splat(65535u32 as u32)), splat(0u32 as u32));
								v173 = v170;
								break 'b37;
							} else {
								v173 = splat(0u32 as u32);
								break 'b37;
							}
						}
						'b42: {
							v174 = ceq_r(v162, splat(35u32 as u32));
							v177 = orr_r(v174, ceq_r(v173, splat(35u32 as u32)));
							v178 = and_r(v146, v177);
							v179 = any(&v178);
							if v179 {
								'b43: {
									v181 = id780bc585b24e8b0(cx, fp.wrapping_add(5632), v178, a0, v132);
									v183 = lda_u64(add64(a0, splat64(224u64 as u64)), v178);
									v185 = ne64(v181, v183);
									v186 = and_r(v178, v185);
									v187 = any(&v186);
									if v187 {
										v195 = v174;
										v196 = bic_r(v186, v195);
										sta_u32(a7, v186, bsl_r(v196, v149, v150));
										v199 = bsl_r(v186, splat(20u32 as u32), v145);
										v200 = orr_r(v144, v186);
										(v203, v204) = (v200, v199);
										break 'b43;
									} else {
										(v203, v204) = (v144, v145);
										break 'b43;
									}
								}
								v205 = bic_r(v178, v203);
								v206 = any(&v205);
								if v206 {
									{ let v = a5; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v470 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v205, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v470 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v209 = bsl_r(v205, splat(4294967295u32 as u32), v204);
									v210 = orr_r(v203, v205);
									(v190, v191) = (v210, v209);
									break 'b42;
								} else {
									(v190, v191) = (v203, v204);
									break 'b42;
								}
							} else {
								(v190, v191) = (v144, v145);
								break 'b42;
							}
						}
						v192 = bic_r(v146, v190);
						v193 = any(&v192);
						if v193 {
							'b50: {
								v213 = ceq_r(v162, splat(31u32 as u32));
								v215 = orr_r(v213, ceq_r(v162, splat(32u32 as u32)));
								v216 = v215;
								v217 = and_r(v192, v216);
								v218 = any(&v217);
								if v218 {
									v221 = id780bc585b24e8b0(cx, fp.wrapping_add(5632), v217, a0, v132);
									v223 = lda_u64(add64(a0, splat64(224u64 as u64)), v217);
									v225 = bsl_r(v217, eq64(v221, v223), v215);
									v228 = v225;
									break 'b50;
								} else {
									v228 = v215;
									break 'b50;
								}
							}
							'b55: {
								v229 = v228;
								v230 = and_r(v192, v229);
								v231 = any(&v230);
								if v231 {
									'b56: {
										v233 = and_r(v230, v164);
										v234 = any(&v233);
										if v234 {
											sta_u32(a7, v233, a5);
											v243 = bsl_r(v233, splat(12u32 as u32), v191);
											v244 = orr_r(v190, v233);
											(v247, v248) = (v244, v243);
											break 'b56;
										} else {
											(v247, v248) = (v190, v191);
											break 'b56;
										}
									}
									v249 = bic_r(v230, v247);
									v250 = any(&v249);
									if v250 {
										'b69: {
											v252 = v213;
											v253 = and_r(v249, v252);
											v254 = bic_r(v249, v252);
											v255 = any(&v253);
											if v255 {
												'b72: {
													v258 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(5632), v253, a0, v150, 39u32);
													v260 = ceq_r(v258, splat(4294967295u32 as u32));
													v261 = and_r(v253, v260);
													v262 = any(&v261);
													if v262 {
														sta_u32(a7, v261, v150);
														v270 = bsl_r(v261, splat(16u32 as u32), v248);
														v271 = orr_r(v247, v261);
														(v274, v275) = (v271, v270);
														break 'b72;
													} else {
														(v274, v275) = (v247, v248);
														break 'b72;
													}
												}
												v276 = bic_r(v253, v274);
												v277 = any(&v276);
												if v277 {
													v280 = lda_u64(add64(a0, splat64(184u64 as u64)), v276);
													v281 = cat_w(a2, R([vdupq_n_u32(0); 1]));
													v282 = sx64(a3);
													v283 = sx64(a4);
													v285 = lda_u64(add64(a0, splat64(216u64 as u64)), v276);
													v286 = id780bc585b24e8b0(cx, fp.wrapping_add(5632), v276, a0, v258);
													i3fbcf534a378aaee(cx, fp.wrapping_add(5632), v276, a1, 1u32, v280, v281, v282, v283, v285, v286);
													v288 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(5632), v276, a0, v150, 30u32);
													v290 = cne_r(v288, splat(4294967295u32 as u32));
													v291 = and_r(v276, v290);
													v292 = any(&v291);
													if v292 {
														v295 = if7f217382728dec6(cx, fp.wrapping_add(5632), v291, a0, a1, a2, a3, a4, v288, a7);
														v297 = cne_r(v295, splat(4294967295u32 as u32));
														v298 = and_r(v291, v297);
														v299 = bsl_r(v298, v295, v275);
														v300 = orr_r(v274, v298);
														(v265, v266) = (v299, v300);
														break 'b69;
													} else {
														(v265, v266) = (v275, v274);
														break 'b69;
													}
												} else {
													(v265, v266) = (v275, v274);
													break 'b69;
												}
											} else {
												(v265, v266) = (v248, v247);
												break 'b69;
											}
										}
										'b80: {
											v267 = any(&v254);
											if v267 {
												'b85: {
													v303 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(5632), v254, a0, v150, 35u32);
													v305 = ceq_r(v303, splat(4294967295u32 as u32));
													v306 = and_r(v254, v305);
													v307 = any(&v306);
													if v307 {
														sta_u32(a7, v306, v150);
														v316 = bsl_r(v306, splat(17u32 as u32), v265);
														v317 = orr_r(v266, v306);
														(v320, v321) = (v317, v316);
														break 'b85;
													} else {
														(v320, v321) = (v266, v265);
														break 'b85;
													}
												}
												v322 = bic_r(v254, v320);
												v323 = any(&v322);
												if v323 {
													v325 = add64(a0, splat64(184u64 as u64));
													v326 = lda_u64(v325, v322);
													v327 = cat_w(a2, R([vdupq_n_u32(0); 1]));
													v328 = sx64(a3);
													v329 = sx64(a4);
													v331 = lda_u64(add64(a0, splat64(216u64 as u64)), v322);
													v332 = id780bc585b24e8b0(cx, fp.wrapping_add(5632), v322, a0, v303);
													i3fbcf534a378aaee(cx, fp.wrapping_add(5632), v322, a1, 1u32, v326, v327, v328, v329, v331, v332);
													if v323 {
														(v336, v337, v338, v339) = (v322, 0u32, v321, v320);
														'l96: loop {
															'b103: {
																if ((v337 == 0u32)) {
																	v346 = 34u32;
																	break 'b103;
																} else {
																	v346 = 36u32;
																	break 'b103;
																}
															}
															'b108: {
																v347 = i6ab8cccfdc5c674b(cx, fp.wrapping_add(5632), v336, a0, v150, v346);
																v349 = ceq_r(v347, splat(4294967295u32 as u32));
																v350 = and_r(v336, v349);
																v351 = any(&v350);
																if v351 {
																	sta_u32(a7, v350, v150);
																	v354 = bsl_r(v350, splat(18u32 as u32), v338);
																	v355 = orr_r(v339, v350);
																	(v358, v359) = (v355, v354);
																	break 'b108;
																} else {
																	(v358, v359) = (v339, v338);
																	break 'b108;
																}
															}
															'b111: {
																v360 = bic_r(v336, v358);
																v361 = any(&v360);
																if v361 {
																	v363 = lda_u64(v325, v360);
																	v364 = (v337 as i64);
																	i3fbcf534a378aaee(cx, fp.wrapping_add(5632), v360, a1, 2u32, v363, v327, v328, v329, splat64(v364 as u64), cat_w(v347, R([vdupq_n_u32(0); 1])));
																	v367 = if314973b3ed22f23(cx, fp.wrapping_add(5632), v360, a0, a1, v347, a7);
																	v369 = cne_r(v367, splat(4294967295u32 as u32));
																	v370 = and_r(v360, v369);
																	v371 = bsl_r(v370, v367, v359);
																	v372 = orr_r(v358, v370);
																	(v375, v376) = (v372, v371);
																	break 'b111;
																} else {
																	(v375, v376) = (v358, v359);
																	break 'b111;
																}
															}
															v377 = bic_r(v336, v375);
															v378 = any(&v377);
															if v378 {
																v380 = v337.wrapping_add(1u32);
																if v378 {
																	if ((v380 < 2u32)) {
																		(v336, v337, v338, v339) = (v377, v380, v376, v375);
																		continue 'l96;
																	} else {
																		(v310, v311) = (v375, v376);
																		break 'b80;
																	}
																} else {
																	(v310, v311) = (v375, v376);
																	break 'b80;
																}
															} else {
																(v310, v311) = (v375, v376);
																break 'b80;
															}
														}
													} else {
														(v310, v311) = (v320, v321);
														break 'b80;
													}
												} else {
													(v310, v311) = (v320, v321);
													break 'b80;
												}
											} else {
												(v310, v311) = (v266, v265);
												break 'b80;
											}
										}
										v312 = bic_r(v249, v310);
										v313 = any(&v312);
										if v313 {
											v389 = lda_u64(add64(a0, splat64(184u64 as u64)), v312);
											v390 = cat_w(a2, R([vdupq_n_u32(0); 1]));
											v391 = sx64(a3);
											v392 = sx64(a4);
											v393 = ((-1i64 as i32) as i64);
											i3fbcf534a378aaee(cx, fp.wrapping_add(5632), v312, a1, 2u32, v389, v390, v391, v392, splat64(v393 as u64), cat_w(v149, R([vdupq_n_u32(0); 1])));
											v396 = if314973b3ed22f23(cx, fp.wrapping_add(5632), v312, a0, a1, v149, a7);
											v397 = bsl_r(v312, v396, v311);
											v398 = orr_r(v310, v312);
											(v237, v238) = (v398, v397);
											break 'b55;
										} else {
											(v237, v238) = (v310, v311);
											break 'b55;
										}
									} else {
										(v237, v238) = (v247, v248);
										break 'b55;
									}
								} else {
									(v237, v238) = (v190, v191);
									break 'b55;
								}
							}
							v239 = bic_r(v192, v237);
							v240 = any(&v239);
							if v240 {
								'b66: {
									v401 = add64(a0, splat64(184u64 as u64));
									v402 = lda_u64(v401, v239);
									v403 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v404 = sx64(a3);
									v405 = sx64(a4);
									v407 = lda_u64(add64(a0, splat64(208u64 as u64)), v239);
									v408 = id780bc585b24e8b0(cx, fp.wrapping_add(5632), v239, a0, v132);
									i3fbcf534a378aaee(cx, fp.wrapping_add(5632), v239, a1, 1u32, v402, v403, v404, v405, v407, v408);
									if v240 {
										(v412, v413, v414, v415) = (v239, 0u32, v238, v237);
										'l65: loop {
											'b75: {
												if ((v413 == 0u32)) {
													v427 = v149;
													break 'b75;
												} else {
													v427 = v150;
													break 'b75;
												}
											}
											'b88: {
												v429 = ceq_r(v427, splat(4294967295u32 as u32));
												v430 = and_r(v412, v429);
												v431 = any(&v430);
												if v431 {
													sta_u32(a7, v430, a5);
													v434 = bsl_r(v430, splat(12u32 as u32), v414);
													v435 = orr_r(v415, v430);
													(v438, v439) = (v435, v434);
													break 'b88;
												} else {
													(v438, v439) = (v415, v414);
													break 'b88;
												}
											}
											'b95: {
												v440 = bic_r(v412, v438);
												v441 = any(&v440);
												if v441 {
													v443 = lda_u64(v401, v440);
													v444 = (v413 as i64);
													i3fbcf534a378aaee(cx, fp.wrapping_add(5632), v440, a1, 2u32, v443, v403, v404, v405, splat64(v444 as u64), cat_w(v427, R([vdupq_n_u32(0); 1])));
													v447 = if314973b3ed22f23(cx, fp.wrapping_add(5632), v440, a0, a1, v427, a7);
													v449 = cne_r(v447, splat(4294967295u32 as u32));
													v450 = and_r(v440, v449);
													v451 = bsl_r(v450, v447, v439);
													v452 = orr_r(v438, v450);
													(v455, v456) = (v452, v451);
													break 'b95;
												} else {
													(v455, v456) = (v438, v439);
													break 'b95;
												}
											}
											v457 = bic_r(v412, v455);
											v458 = any(&v457);
											if v458 {
												v460 = v413.wrapping_add(1u32);
												if v458 {
													if ((v460 < 2u32)) {
														(v412, v413, v414, v415) = (v457, v460, v456, v455);
														continue 'l65;
													} else {
														(v418, v419) = (v455, v456);
														break 'b66;
													}
												} else {
													(v418, v419) = (v455, v456);
													break 'b66;
												}
											} else {
												(v418, v419) = (v455, v456);
												break 'b66;
											}
										}
									} else {
										(v418, v419) = (v237, v238);
										break 'b66;
									}
								}
								v420 = bic_r(v239, v418);
								v421 = bsl_r(v420, splat(4294967295u32 as u32), v419);
								v67 = v421;
								break 'b8;
							} else {
								v67 = v238;
								break 'b8;
							}
						} else {
							v67 = v191;
							break 'b8;
						}
					} else {
						v67 = v145;
						break 'b8;
					}
				} else {
					v67 = v128;
					break 'b8;
				}
			} else {
				v67 = v77;
				break 'b8;
			}
		} else {
			v67 = v57;
			break 'b8;
		}
	}
	return v67;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85118b03b86c3e8d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v46: u32;
	let mut v20: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v44: u32;
	'b3: {
		v1 = k;
		v15 = i8b09f14b5d9c5d0f(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
		if ((v15 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = id4db7cafcfdc378e(cx, fp.wrapping_add(2048), v1, a0, v27, a4);
			v32 = (((a0.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((!((((v32 & 16777216u32)) != 0u32)))) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v15).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = v44;
				break 'b3;
			}
		}
	}
	return v46;
}

/// `wv_pcol`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i851424c887348da7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v65: R<1>;
	let mut v73: u32;
	let mut v76: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35) = (0u32, v5, v15);
					'l6: loop {
						'b12: {
							v39 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v33))));
							v43 = (((v19.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v46 = (((v19.wrapping_add(((v39 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v46 == 2u32)) {
								if ((((v43 & 255u32)) == v21)) {
									if ((((v43.wrapping_shr(16u32 as u32) & 255u32)) == a1)) {
										v65 = orr_r(v34, v0);
										(v68, v69) = (v65, v33);
										break 'b12;
									} else {
										(v68, v69) = (v34, v35);
										break 'b12;
									}
								} else {
									(v68, v69) = (v34, v35);
									break 'b12;
								}
							} else {
								(v68, v69) = (v34, v35);
								break 'b12;
							}
						}
						v70 = bic_r(v0, v68);
						v71 = any(&v70);
						if v71 {
							v73 = v33.wrapping_add(1u32);
							if v71 {
								v76 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v73 < v76)) {
									(v33, v34, v35) = (v73, v68, v69);
									continue 'l6;
								} else {
									(v49, v50) = (v68, v69);
									break 'b7;
								}
							} else {
								(v49, v50) = (v68, v69);
								break 'b7;
							}
						} else {
							(v49, v50) = (v68, v69);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v5, v15);
					break 'b7;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = if any(&v51) { 4294967295u32 } else { v50 };
			v31 = v52;
			break 'b3;
		}
	}
	return v31;
}

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i852177f66d222ca2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v25 = (fp as u64).wrapping_add(9984);
	core::ptr::copy((a0 as u64) as *const u8, (v25 as u64) as *mut u8, 176);
	v27 = v25.wrapping_add(208u64);
	core::ptr::copy((a5 as u64) as *const u8, (v27 as u64) as *mut u8, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), [(v25.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), [(v27 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a11 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `intern_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8523161935b7b3b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i64;
	let mut v35: i32;
	let mut v39: u32;
	let mut v44: u64;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u64;
	let mut v54: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v68: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i64);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v39 = (v32.wrapping_add((((v35 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					v44 = (((v18.wrapping_add(((v39.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i6aaa66137a7613fe(cx, fp.wrapping_add(3072), v2, a0, v28, v44);
					v46 = any(&v2);
					if v46 {
						v68 = v27.wrapping_add(1u32);
						if v46 {
							if ((v68 < v24)) {
								v27 = v68;
								continue 'l5;
							} else {
								break 'b6;
							}
						} else {
							break 'b6;
						}
					} else {
						break 'b6;
					}
				}
			} else {
				break 'b6;
			}
		}
		v48 = a4.wrapping_add(a3);
		v51 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v51 as u64)) as *mut u64).write_unaligned(((v48 as u64)));
		v54 = a5.wrapping_add(a6);
		v57 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v57 as u64)) as *mut u64).write_unaligned(((v54 as u64)));
		v62 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v62 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `ch_pv_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i853be43a5c4abfc3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u64, a5: u64) {
	let mut v0: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: R<2>;
	let mut v8: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	'b3: {
		v0 = k;
		v46 = fla((fp as u64).wrapping_add(0), 4);
		v47 = (fp as u64).wrapping_add(0);
		v48 = a4.wrapping_sub(v47);
		v49 = add64(v46, splat64(v48 as u64));
		v50 = fla((fp as u64).wrapping_add(0), 4);
		v51 = (fp as u64).wrapping_add(0);
		v52 = a5.wrapping_sub(v51);
		v53 = add64(v50, splat64(v52 as u64));
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = ceq_r(a3, splat(4294967294u32 as u32));
		v17 = and_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32_o(add64(a2, splat64(32u64 as u64)), v17);
			v25 = lda_u32_o(add64(a1, cat_w(add_r(v21, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v17);
			{ let v: R<2> = sx64(v25); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v17, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v17, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			{ let v: R<2> = splat64((((-2i64 as i32) as i64)) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v17, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v17, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v33 = v17;
			break 'b3;
		} else {
			v33 = v8;
			break 'b3;
		}
	}
	v34 = bic_r(v0, v33);
	v35 = any(&v34);
	if v35 {
		v37 = add64(a0, splat64(180u64 as u64));
		v38 = lda_u32(v37, v34);
		v39 = i5e26d8fc3071de6e(cx, fp.wrapping_add(17920), v34, a0, v38, a3, splat(2u32 as u32));
		{ let v: R<2> = v39; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v34, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v34, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v41 = lda_u32(v37, v34);
		v42 = i5e26d8fc3071de6e(cx, fp.wrapping_add(17920), v34, a0, v41, a3, splat(3u32 as u32));
		{ let v: R<2> = v42; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v34, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v34, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v52 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		return ;
	} else {
		return ;
	}
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8599395ee58fc21b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v7: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v137: u32;
	let mut v195: u32;
	let mut v185: u32;
	let mut v151: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v182: u32;
	let mut v187: u32;
	let mut v192: bool;
	let mut v183: u32;
	let mut v173: u32;
	let mut v209: u32;
	let mut v210: u64;
	let mut v176: u32;
	let mut v224: u32;
	let mut v217: u32;
	let mut v230: u32;
	v7 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(22528), v7);
	v60 = (fp as u64).wrapping_add(39424);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(22528), v7, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(22528), v7, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v7, v104);
			v106 = bic_r(v7, v105);
			v107 = any(&v106);
			if v107 {
				v110 = cne_r(v97, splat(0u32 as u32));
				v111 = and_r(v106, v110);
				v112 = orr_r(v105, v111);
				v113 = bic_r(v106, v112);
				v114 = any(&v113);
				if v114 {
					'b16: {
						v118 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = i3da52405010071fc(cx, fp.wrapping_add(22528), v113, v57, v118);
						v121 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v122 = i3da52405010071fc(cx, fp.wrapping_add(22528), v113, v57, v121);
						v123 = (((v74 as u64)) as *const u32).read_unaligned();
						if v114 {
							v144 = v119.wrapping_add(320u64);
							v145 = (((v144 as u64)) as *const u32).read_unaligned();
							if ((0u32 < v145)) {
								(v126, v127, v128) = (0u32, 0u32, 0u32);
								'l17: loop {
									'b27: {
										v129 = v119.wrapping_add(324u64);
										v130 = (((v129 as u64)) as *const u32).read_unaligned();
										v137 = (((v119.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v130.wrapping_mul(v126).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v137.wrapping_shr(28u32 as u32) == 6u32)) {
											v151 = (((v129 as u64)) as *const u32).read_unaligned();
											v158 = (((v119.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v151.wrapping_mul(v126).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v159 = id4db7cafcfdc378e(cx, fp.wrapping_add(22528), v113, v122, v158, v123);
											v163 = (((v122.wrapping_add(((v159.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v164 = v127.wrapping_add(1u32);
											if ((v163 > v128)) {
												(v168, v169) = (v164, v163);
												break 'b27;
											} else {
												(v168, v169) = (v164, v128);
												break 'b27;
											}
										} else {
											(v168, v169) = (v127, v128);
											break 'b27;
										}
									}
									if v114 {
										v173 = v126.wrapping_add(1u32);
										if v114 {
											v176 = (((v144 as u64)) as *const u32).read_unaligned();
											if ((v173 < v176)) {
												(v126, v127, v128) = (v173, v168, v169);
												continue 'l17;
											} else {
												(v141, v142) = (v168, v169);
												break 'b16;
											}
										} else {
											(v141, v142) = (v168, v169);
											break 'b16;
										}
									} else {
										(v141, v142) = (v168, v169);
										break 'b16;
									}
								}
							} else {
								(v141, v142) = (0u32, 0u32);
								break 'b16;
							}
						} else {
							(v141, v142) = (0u32, 0u32);
							break 'b16;
						}
					}
					'b24: {
						if v114 {
							v195 = 2u32.wrapping_mul(v141);
							if ((16u32 < v195)) {
								v182 = 16u32;
								'l28: loop {
									v183 = v182.wrapping_mul(2u32);
									if v114 {
										if ((v183 < v195)) {
											v182 = v183;
											continue 'l28;
										} else {
											v185 = v183;
											break 'b24;
										}
									} else {
										v185 = v183;
										break 'b24;
									}
								}
							} else {
								v185 = 16u32;
								break 'b24;
							}
						} else {
							v185 = 16u32;
							break 'b24;
						}
					}
					v187 = 384u32.wrapping_add(16u32.wrapping_mul(v185));
					v192 = i420471b791297785(cx, fp.wrapping_add(22528), v113, v82, 4u32, ((v187.wrapping_add(8u32.wrapping_mul(v142).wrapping_mul(v185)) as u64)));
					if ((!v192)) {
						return ;
					} else {
						if v114 {
							v209 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v210 = i3da52405010071fc(cx, fp.wrapping_add(22528), v113, v57, v209);
							(((v210.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v185);
							(((v210.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v142);
							if v114 {
								v224 = 4u32.wrapping_mul(v185);
								if ((0u32 < v224)) {
									v217 = 0u32;
									'l47: loop {
										(((v210.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v217)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v114 {
											v230 = v217.wrapping_add(1u32);
											if v114 {
												if ((v230 < v224)) {
													v217 = v230;
													continue 'l47;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85a55303f8996ecd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a2: u32) {
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85cb16278d9aabdc(cx: Cx) {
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
	i457154ac82fb4375(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85df6a295651c561(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v9: R<1>;
	let mut v18: u64;
	let mut v42: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: i64;
	let mut v51: u32;
	let mut v53: i64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: bool;
	let mut v63: bool;
	let mut v61: bool;
	let mut v64: u64;
	let mut v68: i64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v83: u32;
	let mut v94: i64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: i64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: i64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v133: u32;
	let mut v136: i64;
	let mut v137: u64;
	let mut v142: u64;
	let mut v145: u64;
	let mut v147: i64;
	let mut v148: i64;
	let mut v150: bool;
	let mut v151: u64;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: i64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v164: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: bool;
	let mut v187: u64;
	let mut v195: u64;
	let mut v193: u64;
	let mut v197: u64;
	let mut v206: u64;
	let mut v199: u64;
	let mut v204: u64;
	let mut v209: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v220: u64;
	let mut v221: u64;
	let mut v226: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v238: u64;
	let mut v243: u64;
	let mut v244: u64;
	let mut v249: u64;
	let mut v250: u64;
	let mut v251: u64;
	let mut v252: u64;
	let mut v254: u64;
	'b3: {
		v9 = k;
		v18 = 0u64;
		v42 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a0 as u64)) as *const i64).read_unaligned();
		v45 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v46 = a0.wrapping_add(40u64);
		v47 = (((v46 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v51 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v55 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v56 = (fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v56 as u64) as *mut u8, 88);
		v58 = (v42 == 0u32);
		if v58 {
			v63 = v58;
			break 'b3;
		} else {
			v61 = (v43 == v45);
			v63 = v61;
			break 'b3;
		}
	}
	'b6: {
		v64 = v56.wrapping_add(96u64);
		if v58 {
			v68 = (0i64 as i64);
			break 'b6;
		} else {
			v68 = v43;
			break 'b6;
		}
	}
	v69 = (fp as u64).wrapping_add(11008);
	i5d1adebf2919b2fd(cx, fp.wrapping_add(23552), v9, v42, v68);
	v71 = (fp as u64).wrapping_add(26112);
	core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 64);
	if v63 {
		v75 = (fp as u64).wrapping_add(15360);
		v76 = v75.wrapping_add(0u64);
		v77 = v56.wrapping_add(0u64);
		core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 88);
		v79 = v75.wrapping_add(96u64);
		core::ptr::copy((v64 as u64) as *const u8, (v79 as u64) as *mut u8, 64);
		(((v75.wrapping_add(88u64) as u64)) as *mut u8).write_unaligned((v63 as u8));
		v83 = (v18 as u32);
		(((v75.wrapping_add(160u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(164u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(168u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(172u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v83);
		v94 = (v18 as i64);
		(((v75.wrapping_add(184u64) as u64)) as *mut i64).write_unaligned(v94);
		(((v75.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(200u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(208u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(216u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(232u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(240u64) as u64)) as *mut u64).write_unaligned(v18);
		return ;
	} else {
		'b11: {
			v112 = a0.wrapping_add(56u64);
			v113 = (fp as u64).wrapping_add(23552);
			core::ptr::copy((v112 as u64) as *const u8, (v113 as u64) as *mut u8, 16);
			v115 = (fp as u64).wrapping_add(24064);
			core::ptr::copy((v46 as u64) as *const u8, (v115 as u64) as *mut u8, 16);
			v117 = (((v113 as u64)) as *const u64).read_unaligned();
			v118 = (((v115 as u64)) as *const u64).read_unaligned();
			v119 = v117.wrapping_sub(v118);
			v120 = (fp as u64).wrapping_add(23560);
			v121 = (((v120 as u64)) as *const i64).read_unaligned();
			v122 = (v121 as u64);
			v123 = (fp as u64).wrapping_add(24072);
			v124 = (((v123 as u64)) as *const i64).read_unaligned();
			v126 = v122.wrapping_sub(((v124 as u64)));
			v127 = (((v113 as u64)) as *const u64).read_unaligned();
			v128 = (((v115 as u64)) as *const u64).read_unaligned();
			if ((v127 < v128)) {
				v133 = 1u32;
				break 'b11;
			} else {
				v133 = 0u32;
				break 'b11;
			}
		}
		'b16: {
			v136 = (v126.wrapping_sub(((v133 as u64))) as i64);
			v137 = (fp as u64).wrapping_add(25088);
			(((v137.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v119);
			(((v137.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v136);
			v142 = (fp as u64).wrapping_add(13824);
			core::ptr::copy((v137 as u64) as *const u8, (v142 as u64) as *mut u8, 16);
			v145 = (((v142.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v147 = (((v142.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v148 = (v47 as i64);
			v150 = (v148.wrapping_shr((63i64 as i64) as u32) == v49);
			v151 = (!0u64);
			if ((v147 == (0i64 as i64))) {
				if v150 {
					v156 = (v145.leading_zeros() as u64);
					v158 = 64u32.wrapping_sub(((v156 as u32)));
					v159 = (v42 as u64);
					v164 = v159.wrapping_mul(((v158 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
					(v167, v168, v169) = (v164, v158, v148);
					break 'b16;
				} else {
					(v167, v168, v169) = (v151, 64u32, (0i64 as i64));
					break 'b16;
				}
			} else {
				(v167, v168, v169) = (v151, 64u32, (0i64 as i64));
				break 'b16;
			}
		}
		'b19: {
			v170 = (v45 as u64);
			v171 = (v43 as u64);
			v173 = (v170.wrapping_sub(v171).leading_zeros() as u64);
			v175 = 64u32.wrapping_sub(((v173 as u32)));
			v176 = (v42 as u64);
			v177 = (v175 as u64);
			v181 = v176.wrapping_mul(v177).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v182 = (v176.leading_zeros() as u64);
			v184 = 64u32.wrapping_sub(((v182 as u32)));
			v185 = (v51 > a1);
			if v185 {
				v187 = v151.checked_div(4u64).unwrap_or(0);
				v195 = v187;
				break 'b19;
			} else {
				v193 = (((((v51 as u64)).wrapping_mul(v177)).wrapping_add(63u64)).checked_div(64u64).unwrap_or(0)).wrapping_add(1u64);
				v195 = v193;
				break 'b19;
			}
		}
		'b22: {
			if v185 {
				v197 = v151.checked_div(4u64).unwrap_or(0);
				v206 = v197;
				break 'b22;
			} else {
				v199 = (v51 as u64);
				v204 = v199.wrapping_mul(((v184 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v206 = v204;
				break 'b22;
			}
		}
		'b25: {
			v209 = v42.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v212 = ((((v53 as u64)).wrapping_sub(v171)).leading_zeros() as u64);
			v214 = 64u32.wrapping_sub(((v212 as u32)));
			v215 = (v55.leading_zeros() as u64);
			v218 = 7u32.wrapping_add(64u32.wrapping_sub(((v215 as u32))));
			v220 = v55.checked_div(64u64).unwrap_or(0).wrapping_add(2u64);
			v221 = (v209 as u64);
			v226 = v221.wrapping_mul(((v214 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v232 = v226.wrapping_add(v221.wrapping_mul(((v218 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v233 = v195.wrapping_add(v206);
			if ((v233 < v181)) {
				v238 = v233;
				break 'b25;
			} else {
				v238 = v181;
				break 'b25;
			}
		}
		'b28: {
			if ((v167 < v238)) {
				v243 = v167;
				break 'b28;
			} else {
				v243 = v238;
				break 'b28;
			}
		}
		'b31: {
			v244 = v220.wrapping_add(v232);
			if ((v244 < v243)) {
				v249 = v244;
				break 'b31;
			} else {
				v249 = v243;
				break 'b31;
			}
		}
		v250 = (fp as u64).wrapping_add(15360);
		v251 = v250.wrapping_add(0u64);
		v252 = v56.wrapping_add(0u64);
		core::ptr::copy((v252 as u64) as *const u8, (v251 as u64) as *mut u8, 88);
		v254 = v250.wrapping_add(96u64);
		core::ptr::copy((v64 as u64) as *const u8, (v254 as u64) as *mut u8, 64);
		(((v250.wrapping_add(88u64) as u64)) as *mut u8).write_unaligned((v63 as u8));
		(((v250.wrapping_add(160u64) as u64)) as *mut u32).write_unaligned(v175);
		(((v250.wrapping_add(164u64) as u64)) as *mut u32).write_unaligned(v184);
		(((v250.wrapping_add(168u64) as u64)) as *mut u32).write_unaligned(v214);
		(((v250.wrapping_add(172u64) as u64)) as *mut u32).write_unaligned(v218);
		(((v250.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v168);
		(((v250.wrapping_add(184u64) as u64)) as *mut i64).write_unaligned(v169);
		(((v250.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v181);
		(((v250.wrapping_add(200u64) as u64)) as *mut u64).write_unaligned(v195);
		(((v250.wrapping_add(208u64) as u64)) as *mut u64).write_unaligned(v206);
		(((v250.wrapping_add(216u64) as u64)) as *mut u64).write_unaligned(v220);
		(((v250.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v232);
		(((v250.wrapping_add(232u64) as u64)) as *mut u64).write_unaligned(v167);
		(((v250.wrapping_add(240u64) as u64)) as *mut u64).write_unaligned(v249);
		return ;
	}
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85e7c0ee89559051(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = ic0fcc6114c1d22d2(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	i2323ea177c2f3b7b(cx, fp.wrapping_add(9728), v0, a0, v5);
	v8 = fla((fp as u64).wrapping_add(18432), 80);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
	v10 = iaeac84f1e04a0895(cx, fp.wrapping_add(9728), v0, v6, splat(a2 as u32), splat(a3 as u32));
	return v10;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8603eb3cfccbfbf5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: u32;
	let mut v36: R<1>;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v73: R<1>;
	let mut v91: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: u32;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	'b5: {
		v2 = k;
		v8 = 0u32;
		v18 = i4cb2937b1827ecc5(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v20 = lo::<1, 2>(shr64(v18, (32u64 as u32) % 64));
		v21 = lo::<1, 2>(v18);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v2, v23);
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v32 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v32 > 15u32)) {
					v40 = 15u32;
					break 'b6;
				} else {
					v40 = v32;
					break 'b6;
				}
			}
			v43 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v40)) as u32), v21);
			v44 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5632), v25, a0, v20, v43, 1u32);
			v45 = lo::<1, 2>(v44);
			v46 = cge_r(v45, splat(240u32 as u32));
			v49 = and_r(v46, cne_r(v45, splat(255u32 as u32)));
			v50 = bic_r(v25, v49);
			v52 = bsl_r(v50, splat(0u32 as u32), sub_r(v45, splat(239u32 as u32)));
			v54 = cgt_r(v52, v21);
			v55 = and_r(v25, v54);
			v56 = orr_r(v24, v55);
			v57 = bic_r(v25, v56);
			v58 = any(&v57);
			if v58 {
				'b12: {
					v60 = sub_r(a3, v52);
					v62 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5632), v57, a0, v20, sub_r(v43, v52), 1u32);
					v63 = lo::<1, 2>(v62);
					v65 = ceq_r(v63, splat(255u32 as u32));
					v66 = and_r(v57, v65);
					v67 = bic_r(v57, v65);
					v68 = any(&v66);
					if v68 {
						(v88, v89, v90) = (v66, v66, splat(v8 as u32));
						'l11: loop {
							v91 = any(&v88);
							if v91 {
								v93 = iota(cx.lid0 % 32);
								v94 = (words1(v93)[first(&v88) & 7] as u32);
								v96 = ceq_r(v93, splat(v94 as u32));
								v97 = and_r(v88, v96);
								v98 = (words1(v60)[first(&v97) & 7] as u32);
								v99 = i29128facd1e65433(cx, fp.wrapping_add(3584), v97, a0, a1, a2, 4u32, v98);
								v100 = bsl_r(v97, splat(v99 as u32), v90);
								v101 = bic_r(v88, v97);
								(v88, v89, v90) = (v101, v97, v100);
								continue 'l11;
							} else {
								v103 = bsl_r(v66, v90, v63);
								v73 = v103;
								break 'b12;
							}
						}
					} else {
						v73 = v63;
						break 'b12;
					}
				}
				v75 = cge_r(v73, splat(240u32 as u32));
				v76 = and_r(v67, v75);
				v77 = orr_r(v56, v76);
				v78 = bic_r(v57, v77);
				v79 = ceq_r(v73, splat(0u32 as u32));
				v82 = orr_r(v79, cgt_r(v73, v60));
				v83 = bic_r(v78, v82);
				v86 = bsl_r(v78, bsl_r(v83, sub_r(v60, v73), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
				v36 = v86;
				break 'b5;
			} else {
				v36 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v36 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86097075667e1903(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R([{ let r = 0usize; vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
	v14 = orr_r(v12, R([{ let r = 0usize; vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v15 = R([{ let r = 0usize; vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
	v17 = orr_r(v15, R([{ let r = 0usize; vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	v27 = eor_r(v23, R([{ let r = 0usize; vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))) }]));
	v29 = eor_r(v25, R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v31 = eor_r(v27, R([{ let r = 0usize; vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86954a79f5145d41(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i530315a4070bbda5(cx, fp.wrapping_add(4096), v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `sk_estimate`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86d43ca8da715821(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v8: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = ia070d71a2f4f9226(cx, fp.wrapping_add(2048), v36, cat_w(a1, R([vdupq_n_u32(0); 1])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86fb8ed3e2c73c95(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = if864d1a367907f58(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ia810888d36fce914(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87495d6e60dcce62(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20992), v8);
	v53 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(20992), v8, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(20992), v8, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v8, v97);
			v99 = bic_r(v8, v98);
			v100 = any(&v99);
			if v100 {
				v103 = cne_r(v90, splat(0u32 as u32));
				v104 = and_r(v99, v103);
				v105 = orr_r(v98, v104);
				v106 = bic_r(v99, v105);
				v107 = any(&v106);
				if v107 {
					v111 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v112 = i3da52405010071fc(cx, fp.wrapping_add(20992), v106, v50, v111);
					v113 = v112.wrapping_add(328u64);
					v114 = (((v67 as u64)) as *const u64).read_unaligned();
					(((v113 as u64)) as *mut u64).write_unaligned(v114);
					(((v112.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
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


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic07582859f682a39(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v60: u64;
	let mut v69: u64;
	let mut v79: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v88: u32;
	let mut v95: u64;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v133: i32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v120: u32;
	let mut v140: u32;
	let mut v121: bool;
	let mut v154: u32;
	let mut v157: u64;
	let mut v144: u32;
	let mut v145: bool;
	'b3: {
		v4 = k;
		v21 = (a3 as u64);
		v23 = (((a2 & 63u32)) as u64);
		v26 = (v21.wrapping_shr(v23 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v28 = 63u32.wrapping_sub(((v26 as u32)));
		v34 = v21.wrapping_sub(1u64.wrapping_shl(((((v28 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v23 as u32));
		v35 = a2.wrapping_add(v28);
		v36 = (18446744073709551614u64 as u32);
		v37 = v35.wrapping_add(v36);
		v38 = (v37 & 63u32);
		v41 = (v34.wrapping_shr(((v38 as u64)) as u32) as u32);
		v43 = v28.wrapping_shl(2u32 as u32).wrapping_add(v41);
		if ((v38 < 32u32)) {
			v47 = 1u32.wrapping_shl(((v37 & 31u32)) as u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v52 = v50.wrapping_add(((18446744073709551615u64 as u32)));
		v54 = (((v34 as u32)) & v52);
		v60 = (((a0.wrapping_add(((a1.wrapping_add(v43.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v60 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v69 = i308631ac078b794e(cx, fp.wrapping_add(17408), v4, a0, a1.wrapping_add(((((v60 as u32)) & v36))), v54);
			v79 = v69;
			break 'b6;
		} else {
			v73 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v74 = ib63457bd003d313e(cx, fp.wrapping_add(17408), v4, a0, a1, a2, a3);
			if ((((((v73 == 4u32)) as i32)) != (0i64 as i32))) {
				v83 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = (v83 as u64);
				v88 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((((v88 == 0u32)) as i32)) != (0i64 as i32))) {
					v79 = v84;
					break 'b6;
				} else {
					if ((((((v88 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
						v104 = (((v83 as i32)) as u64);
						v79 = v104;
						break 'b6;
					} else {
						v109 = a1.wrapping_add((((((v88 as i32)) as u32)).wrapping_shl(3u32 as u32)));
						v112 = (((a0.wrapping_add(((v109 as u64))) as u64)) as *const u32).read_unaligned();
						(v114, v115) = (0u32, v112);
						'l13: loop {
							'b18: {
								if ((((((v114 < v115)) as i32)) != (0i64 as i32))) {
									'b19: {
										v125 = v114.wrapping_add(v115.wrapping_sub(v114).wrapping_shr(1u32 as u32));
										v131 = (((a0.wrapping_add(((v109.wrapping_add(v125.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v133 = (((v131 <= a3)) as i32);
										v134 = v125.wrapping_add(1u32);
										v135 = (v133 != (0i64 as i32));
										if v135 {
											v140 = v134;
											break 'b19;
										} else {
											v140 = v114;
											break 'b19;
										}
									}
									'b24: {
										if v135 {
											v144 = v115;
											break 'b24;
										} else {
											v144 = v125;
											break 'b24;
										}
									}
									v145 = any(&v4);
									if v145 {
										(v114, v115) = (v140, v144);
										continue 'l13;
									} else {
										v120 = 0u32;
										break 'b18;
									}
								} else {
									v120 = v114;
									break 'b18;
								}
							}
							v121 = any(&v4);
							if v121 {
								v154 = (((a0.wrapping_add(((v109.wrapping_add(v120.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v157 = ((((v154 as u64)).wrapping_shl(32u64 as u32)) | v84);
								v79 = v157;
								break 'b6;
							} else {
								v79 = 0u64;
								break 'b6;
							}
						}
					}
				}
			} else {
				v95 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u64).read_unaligned();
				v79 = v95;
				break 'b6;
			}
		}
	}
	return v79;
}

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic07b3f8e7a1509a8(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v14: R<2>;
	let mut v48: R<2>;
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
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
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
	let mut v132: R<2>;
	let mut v157: bool;
	let mut v163: bool;
	let mut v159: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v212: R<4>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v238: R<2>;
	let mut v239: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v247: i64;
	let mut v251: R<2>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v256: R<2>;
	let mut v257: u32;
	let mut v198: u32;
	let mut v258: R<4>;
	let mut v260: u64;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v278: u32;
	let mut v270: u32;
	let mut v279: bool;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v291: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v366: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v377: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v303: u32;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v359: u32;
	let mut v369: R<4>;
	let mut v371: u64;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v431: bool;
	let mut v314: R<2>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v396: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v392: R<2>;
	let mut v393: u32;
	let mut v394: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v324: u32;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v333: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v402: u64;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: u32;
	let mut v410: u32;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v341: R<4>;
	let mut v343: u64;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v421: u32;
	let mut v441: R<2>;
	let mut v442: u32;
	let mut v351: u32;
	let mut v445: u32;
	let mut v449: R<2>;
	let mut v451: R<4>;
	let mut v454: u64;
	let mut v455: u32;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v468: R<2>;
	let mut v464: u32;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v481: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v473: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(38400), v14);
	v69 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ic2c17aa8155b9af3(cx, fp.wrapping_add(38400), v14, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = ib9bd12cf59c960a7(cx, fp.wrapping_add(38400), v14, v72);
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
				v122 = (words2(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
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
			v137 = i658f86c8e68d155d(cx, fp.wrapping_add(38400), v14, v66, v136);
			v138 = (fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = i658f86c8e68d155d(cx, fp.wrapping_add(45056), v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = i658f86c8e68d155d(cx, fp.wrapping_add(38400), v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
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
									v175 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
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
								v191 = i9ce181d9c9be96ce(cx, fp.wrapping_add(38400), v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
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
							{ let p = ((fp as u64).wrapping_add(32256)) as *mut u32; let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v204.0[r], v.0[r], o)); } }
							v214 = (fp as u64).wrapping_add(22528);
							v215 = (fp as u64).wrapping_add(32000);
							v216 = i80abd90c95759957(cx, fp.wrapping_add(38400), v204, v66, v80, v83, v159, v214, v215);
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
							v234 = i4427f83e66fa7101(cx, fp.wrapping_add(38400), v204, v214, v232, v216, v233);
							v235 = (words2(v234)[first(&v204) & 7] as u32);
							(((v231 as u64)) as *mut u32).write_unaligned(v235);
							v237 = v137.wrapping_add(320u64);
							v238 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v239 = (((fp as u64).wrapping_add(32256).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v237 as u64)) as *mut u64).write_unaligned(((v239 as u64)));
							v242 = v137.wrapping_add(332u64);
							v243 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v242 as u64)) as *mut u32).write_unaligned(v243);
							v245 = v137.wrapping_add(344u64);
							v246 = (fp as u64).wrapping_add(22704);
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
														v303 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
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
													ibacf1d2b5ce49682(cx, fp.wrapping_add(38400), v266, v314, a30, a31, a27);
													v318 = fla((fp as u64).wrapping_add(41472), 8);
													cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(41472), &v266, 8);
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(25088), &v266, 8);
													if v296 {
														v324 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v328 = add_r(splat(v324 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v330 = add64(splat64(v137 as u64), cat_w(v328, R([vdupq_n_u32(0); 2])));
														v331 = fla((fp as u64).wrapping_add(22528), 36);
														v333 = ((v291 as u64)).wrapping_mul(4u64);
														v335 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v333 as u64))) as *const u8, iota(0), 36);
														v336 = ld_u32(((fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words2(v328); stj_u32(v294, add_r(v335, v336), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													v391 = i658f86c8e68d155d(cx, fp.wrapping_add(38400), v366, v66, v390);
													v392 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
													v393 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
													v394 = i2e1f70c4a9369532(cx, fp.wrapping_add(38400), v366, v391, v393);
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
											v410 = (words2(bsl_r(v405, splat(v396.wrapping_add(v407) as u32), splat(4294967295u32 as u32)))[first(&v366) & 7] as u32);
											if any(&v366) { (((v402 as u64)) as *mut u32).write_unaligned(v410); }
											v412 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v413 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v415 = (words2(bsl_r(v405, splat(v413 as u32), splat(0u32 as u32)))[first(&v366) & 7] as u32);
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
								if any(&v378) { (((v379 as u64)) as *mut u64).write_unaligned((l64(cat_w(v377, R([vdupq_n_u32(0); 2])))[last(&v378)] as u64)); }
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
													v445 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v449 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v430), splat(v442 as u32))));
													v451 = add64(splat64(v137 as u64), cat_w(v449, R([vdupq_n_u32(0); 2])));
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
												{ let i = words2(v449); stj_u32(v441, v468, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `wv_ours`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic09fb0f7a8d29522(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<4>, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v46: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b5: {
		v1 = k;
		v13 = add64(a2, splat64(324u64 as u64));
		v14 = lda_u32(v13, v1);
		v21 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v14, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = lda_u32(v13, v25);
				v35 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v28, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v25);
				v36 = i6bc3f9aa411e0cec(cx, fp.wrapping_add(2560), v25, a0, v35, splat(a4 as u32));
				v37 = (a5 == 6u32);
				if v37 {
					v46 = splat(if v37 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v43 = i6961412b7116c64d(cx, fp.wrapping_add(2560), v25, a0, v36);
					v44 = cne_r(v43, splat(a5 as u32));
					v46 = v44;
					break 'b6;
				}
			}
			'b9: {
				v47 = v46;
				v48 = bic_r(v25, v47);
				v49 = any(&v48);
				if v49 {
					v51 = lda_u32(v13, v48);
					v58 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v51, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v59 = i80a1cf1d4b73715c(cx, fp.wrapping_add(2560), v48, a0, splat64(a1 as u64), v58);
					v61 = bsl_r(v48, ceq_r(v59, R([vdupq_n_u32(0); 2])), v46);
					v64 = v61;
					break 'b9;
				} else {
					v64 = v46;
					break 'b9;
				}
			}
			v65 = v64;
			v66 = and_r(v25, v65);
			v67 = orr_r(v24, v66);
			v68 = bic_r(v25, v67);
			v69 = bsl_r(v68, v36, splat(4294967295u32 as u32));
			v40 = v69;
			break 'b5;
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v40;
}

/// `k0_atom`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0ae5a8a069196b0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v59: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: i64;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v14 = fla((fp as u64).wrapping_add(1792), 4);
		v59 = (fp as u64).wrapping_add(1792);
		v15 = ia5278434cb3454dd(cx, fp.wrapping_add(3072), v0, a0, a5, v59, a6);
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lda_u64(add64(a0, splat64(176u64 as u64)), v19);
			v24 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			i7ed5e3d39b22d63d(cx, fp.wrapping_add(3072), v19, a1, 1u32, v23, v24, v25, splat64(v26 as u64), a4, v27);
			v29 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v31 = lda_u64(add64(a0, splat64(184u64 as u64)), v19);
			v33 = i0326a11e62445f2a(cx, fp.wrapping_add(3072), v19, a0, a1, a2, a3, a5, v29, eq64(a4, v31), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = iad73871db4ce9e71(cx, fp.wrapping_add(3072), v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = i0b1a90103d9f4ff3(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `plan_order_order_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0b0c29bab221a21(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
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
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(28672), v10);
	v60 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ic2c17aa8155b9af3(cx, fp.wrapping_add(28672), v10, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = ib9bd12cf59c960a7(cx, fp.wrapping_add(28672), v10, v63);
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
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v110 = (((v71.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v111 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v106, v57, v110);
					v113 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v114 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v106, v57, v113);
					v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
					v118 = (((v74.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
					if ((v118 != 0u64)) {
						v123 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
						v125 = add_r(splat(v123 as u32), mul_r(splat(4u32 as u32), v97));
						v128 = ldg_u32_o((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v106, v125), 1);
						v131 = v128;
						break 'b12;
					} else {
						v131 = v97;
						break 'b12;
					}
				}
				v132 = (fp as u64).wrapping_add(20992);
				i9eea0ddb4b45865b(cx, fp.wrapping_add(28672), v106, v57, v74);
				v134 = (fp as u64).wrapping_add(44032);
				core::ptr::copy((v134 as u64) as *const u8, (v132 as u64) as *mut u8, 216);
				v137 = (((v71.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v138 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v106, v57, v137);
				v140 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v141 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v106, v57, v140);
				v143 = (((v74.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				i304062127516072e(cx, fp.wrapping_add(28672), v106, v132, v111, v114, v138, v141, v131, v143);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1268635f129a826(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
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
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i947d53716eaf1e40(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i236ac81d62d9c573(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = ib8073c7da1c39060(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i6f609f6fa5cf13f8(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = i102c03d6db640a01(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1486f8b5a5f124b(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i5076bd86d9bb36af(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sk_decode_in`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1619f5b5696b67e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v11: R<2>;
	let mut v18: R<2>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u8;
	let mut v59: bool;
	let mut v53: u8;
	let mut v54: u32;
	let mut v56: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u8;
	let mut v67: bool;
	let mut v69: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: i64;
	let mut v96: u32;
	let mut v92: u64;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v113: bool;
	let mut v118: u32;
	let mut v171: u32;
	let mut v245: u64;
	let mut v247: bool;
	let mut v395: u32;
	let mut v397: bool;
	let mut v400: bool;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v172: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v251: R<2>;
	let mut v252: u64;
	let mut v253: bool;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v401: bool;
	let mut v178: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v254: u64;
	let mut v255: i64;
	let mut v256: u64;
	let mut v257: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v328: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v267: bool;
	let mut v270: bool;
	let mut v329: u64;
	let mut v295: bool;
	let mut v335: u32;
	let mut v343: u64;
	let mut v344: u64;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v292: bool;
	let mut v347: u64;
	let mut v348: u64;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v201: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v215: u64;
	let mut v218: u64;
	let mut v221: u64;
	let mut v222: u64;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v281: u64;
	let mut v231: u64;
	let mut v303: u64;
	let mut v358: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v368: u64;
	let mut v371: u64;
	let mut v372: u64;
	let mut v304: u64;
	let mut v305: i64;
	let mut v306: u64;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v313: u64;
	let mut v381: u64;
	'b3: {
		v11 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = false;
		v39 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v39 as u64) as *mut u8, 0, 24);
		(((v39 as u64)) as *mut u64).write_unaligned(a1);
		v42 = (fp as u64).wrapping_add(1288);
		(((v42 as u64)) as *mut u32).write_unaligned(a2);
		v44 = (fp as u64).wrapping_add(1292);
		(((v44 as u64)) as *mut u32).write_unaligned(a3);
		v46 = (fp as u64).wrapping_add(1296);
		(((v46 as u64)) as *mut u8).write_unaligned((true as u8));
		v48 = i8b1c97203ec17fcd(cx, fp.wrapping_add(4608), v11, v39);
		if ((((v48 as u32)) != 1u32)) {
			v59 = false;
			break 'b3;
		} else {
			v53 = i8b1c97203ec17fcd(cx, fp.wrapping_add(4608), v11, v39);
			v54 = (v53 as u32);
			ia044eaf466229b48(cx, fp.wrapping_add(4608), v11, a0);
			v56 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
			(((a0 as u64)) as *mut u64).write_unaligned(v56);
			v61 = 0u32;
			'l4: loop {
				'b9: {
					v62 = a0.wrapping_add(80u64);
					v64 = v62.wrapping_add(((v61 as u64)));
					v65 = i8b1c97203ec17fcd(cx, fp.wrapping_add(4608), v11, v39);
					(((v64 as u64)) as *mut u8).write_unaligned(v65);
					v67 = any(&v11);
					if v67 {
						v69 = v61.wrapping_add(1u32);
						if v67 {
							if ((v69 < 256u32)) {
								v61 = v69;
								continue 'l4;
							} else {
								v77 = 0u32;
								break 'b9;
							}
						} else {
							v77 = 0u32;
							break 'b9;
						}
					} else {
						v77 = 0u32;
						break 'b9;
					}
				}
				'l9: loop {
					'b16: {
						v78 = a0.wrapping_add(336u64);
						v81 = v78.wrapping_add((((v77 as u64)).wrapping_mul(4u64)));
						v82 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
						v84 = (v82.wrapping_shr(1u64 as u32) as i64);
						(((v81 as u64)) as *mut i32).write_unaligned(((((v84 ^ (((((v82 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v67 {
							v96 = v77.wrapping_add(1u32);
							if v67 {
								if ((v96 < 256u32)) {
									v77 = v96;
									continue 'l9;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v92 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
					v93 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v93)) {
						v59 = false;
						break 'b3;
					} else {
						'b27: {
							if ((v54 == 0u32)) {
								if ((v92 > 64u64)) {
									(v111, v112) = (v18, false);
									break 'b27;
								} else {
									if ((0u64 < v92)) {
										v118 = 0u32;
										'l36: loop {
											v119 = a0.wrapping_add(1360u64);
											v122 = v119.wrapping_add((((v118 as u64)).wrapping_mul(16u64)));
											v123 = v122.wrapping_add(0u64);
											v124 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
											v126 = (v124.wrapping_shr(1u64 as u32) as i64);
											(((v123 as u64)) as *mut i64).write_unaligned(((v126 ^ (((((v124 & 1u64)) as i64)).wrapping_neg()))));
											v132 = v122.wrapping_add(8u64);
											v133 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
											(((v132 as u64)) as *mut i64).write_unaligned(((v133 as i64)));
											v136 = a0.wrapping_add(16u64);
											v137 = v118.wrapping_add(1u32);
											v138 = (v137 as u64);
											(((v136 as u64)) as *mut u64).write_unaligned(v138);
											if v67 {
												if v67 {
													if ((v138 < v92)) {
														v118 = v137;
														continue 'l36;
													} else {
														(v111, v112) = (v11, v36);
														break 'b27;
													}
												} else {
													(v111, v112) = (v11, v36);
													break 'b27;
												}
											} else {
												(v111, v112) = (v11, v36);
												break 'b27;
											}
										}
									} else {
										(v111, v112) = (v11, v36);
										break 'b27;
									}
								}
							} else {
								if ((v54 == 1u32)) {
									'b38: {
										v150 = a0.wrapping_add(24u64);
										v151 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
										v153 = (v151.wrapping_shr(1u64 as u32) as i64);
										(((v150 as u64)) as *mut i64).write_unaligned(((v153 ^ (((((v151 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v171 = 0u32;
											'l37: loop {
												v172 = a0.wrapping_add(2384u64);
												(((v172.wrapping_add((((v171 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v67 {
													v178 = v171.wrapping_add(1u32);
													if v67 {
														if ((v178 < 4096u32)) {
															v171 = v178;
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
									'b59: {
										v165 = a0.wrapping_add(32u64);
										v166 = a0.wrapping_add(40u64);
										(((v166 as u64)) as *mut u64).write_unaligned(0u64);
										(((v165 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v92)) {
											(v186, v187, v188, v189) = (0u64, 0u64, v18, v36);
											'l58: loop {
												'b105: {
													'b93: {
														'b83: {
															v190 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
															v191 = v186.wrapping_add(v190);
															if ((v187 > 0u64)) {
																if ((v190 == 0u64)) {
																	break 'b93;
																} else {
																	break 'b83;
																}
															} else {
																break 'b83;
															}
														}
														if ((v191 >= 4096u64)) {
															break 'b93;
														} else {
															v211 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
															v212 = a0.wrapping_add(2384u64);
															v215 = v212.wrapping_add((((v191 as u64)).wrapping_mul(4u64)));
															(((v215 as u64)) as *mut u32).write_unaligned(((v211 as u32)));
															v218 = (((v165 as u64)) as *const u64).read_unaligned();
															(((v165 as u64)) as *mut u64).write_unaligned(v218.wrapping_add(1u64));
															v221 = v211.wrapping_mul(v211);
															v222 = (((v166 as u64)) as *const u64).read_unaligned();
															(((v166 as u64)) as *mut u64).write_unaligned(v222.wrapping_add(v221));
															(v226, v227) = (v188, v189);
															break 'b105;
														}
													}
													v201 = orr_r(v188, v11);
													(v226, v227) = (v201, false);
													break 'b105;
												}
												v228 = bic_r(v11, v226);
												v229 = any(&v228);
												if v229 {
													v231 = v187.wrapping_add(1u64);
													if v229 {
														if ((v231 < v92)) {
															(v186, v187, v188, v189) = (v191, v231, v226, v227);
															continue 'l58;
														} else {
															(v194, v195) = (v226, v227);
															break 'b59;
														}
													} else {
														(v194, v195) = (v226, v227);
														break 'b59;
													}
												} else {
													(v194, v195) = (v226, v227);
													break 'b59;
												}
											}
										} else {
											(v194, v195) = (v18, v36);
											break 'b59;
										}
									}
									v196 = bic_r(v11, v194);
									v197 = any(&v196);
									if v197 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v111, v112) = (v196, v195);
										break 'b27;
									} else {
										(v111, v112) = (v196, v195);
										break 'b27;
									}
								} else {
									if ((v54 == 2u32)) {
										'b51: {
											v245 = (fp as u64).wrapping_add(2560);
											core::ptr::copy((v39 as u64) as *const u8, (v245 as u64) as *mut u8, 24);
											v247 = (0u64 < v92);
											if v247 {
												(v251, v252, v253) = (v18, 0u64, v36);
												'l50: loop {
													'b74: {
														v254 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
														v255 = (v254 as i64);
														v256 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
														v257 = (v255 >= (0i64 as i64));
														if v257 {
															v267 = (((v255 as u64)) < 4294967296u64);
															v270 = v267;
															break 'b74;
														} else {
															v270 = v257;
															break 'b74;
														}
													}
													'b96: {
														if ((!v270)) {
															v273 = orr_r(v251, v11);
															(v276, v277) = (v273, false);
															break 'b96;
														} else {
															(v276, v277) = (v251, v253);
															break 'b96;
														}
													}
													v278 = bic_r(v11, v276);
													v279 = any(&v278);
													if v279 {
														v281 = v252.wrapping_add(1u64);
														if v279 {
															if ((v281 < v92)) {
																(v251, v252, v253) = (v276, v281, v277);
																continue 'l50;
															} else {
																(v259, v260) = (v276, v277);
																break 'b51;
															}
														} else {
															(v259, v260) = (v276, v277);
															break 'b51;
														}
													} else {
														(v259, v260) = (v276, v277);
														break 'b51;
													}
												}
											} else {
												(v259, v260) = (v18, v36);
												break 'b51;
											}
										}
										v261 = bic_r(v11, v259);
										v262 = any(&v261);
										if v262 {
											'b86: {
												if ((v92 > 1024u64)) {
													break 'b86;
												} else {
													v295 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v295)) {
														break 'b86;
													} else {
														if v262 {
															ie4f57b4c7c9eb137(cx, fp.wrapping_add(4608), v261, a0);
															if v262 {
																if v247 {
																	v303 = 0u64;
																	'l126: loop {
																		v304 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v261, v245);
																		v305 = (v304 as i64);
																		v306 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v261, v245);
																		i0ca0d278053a0189(cx, fp.wrapping_add(4608), v261, a0, v305, v306);
																		if v262 {
																			v313 = v303.wrapping_add(1u64);
																			if v262 {
																				if ((v313 < v92)) {
																					v303 = v313;
																					continue 'l126;
																				} else {
																					(v111, v112) = (v261, v260);
																					break 'b27;
																				}
																			} else {
																				(v111, v112) = (v261, v260);
																				break 'b27;
																			}
																		} else {
																			(v111, v112) = (v261, v260);
																			break 'b27;
																		}
																	}
																} else {
																	(v111, v112) = (v261, v260);
																	break 'b27;
																}
															} else {
																(v111, v112) = (v261, v260);
																break 'b27;
															}
														} else {
															(v111, v112) = (v261, v260);
															break 'b27;
														}
													}
												}
											}
											v292 = if any(&v261) { false } else { v260 };
											(v111, v112) = (v18, v292);
											break 'b27;
										} else {
											(v111, v112) = (v261, v260);
											break 'b27;
										}
									} else {
										if ((v54 == 3u32)) {
											'b65: {
												if ((!a4)) {
													v328 = 0u32;
													'l64: loop {
														v329 = a0.wrapping_add(51536u64);
														(((v329.wrapping_add((((v328 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v67 {
															v335 = v328.wrapping_add(1u32);
															if v67 {
																if ((v335 < 8192u32)) {
																	v328 = v335;
																	continue 'l64;
																} else {
																	break 'b65;
																}
															} else {
																break 'b65;
															}
														} else {
															break 'b65;
														}
													}
												} else {
													break 'b65;
												}
											}
											'b92: {
												if ((0u64 < v92)) {
													(v343, v344, v345, v346) = (0u64, 0u64, v18, v36);
													'l91: loop {
														'b127: {
															'b119: {
																'b112: {
																	v347 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
																	v348 = v343.wrapping_add(v347);
																	if ((v344 > 0u64)) {
																		if ((v347 == 0u64)) {
																			break 'b119;
																		} else {
																			break 'b112;
																		}
																	} else {
																		break 'b112;
																	}
																}
																if ((v348 >= 8192u64)) {
																	break 'b119;
																} else {
																	v368 = a0.wrapping_add(51536u64);
																	v371 = v368.wrapping_add((((v348 as u64)).wrapping_mul(4u64)));
																	v372 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
																	(((v371 as u64)) as *mut u32).write_unaligned(((v372 as u32)));
																	(v376, v377) = (v345, v346);
																	break 'b127;
																}
															}
															v358 = orr_r(v345, v11);
															(v376, v377) = (v358, false);
															break 'b127;
														}
														v378 = bic_r(v11, v376);
														v379 = any(&v378);
														if v379 {
															v381 = v344.wrapping_add(1u64);
															if v379 {
																if ((v381 < v92)) {
																	(v343, v344, v345, v346) = (v348, v381, v376, v377);
																	continue 'l91;
																} else {
																	(v351, v352) = (v376, v377);
																	break 'b92;
																}
															} else {
																(v351, v352) = (v376, v377);
																break 'b92;
															}
														} else {
															(v351, v352) = (v376, v377);
															break 'b92;
														}
													}
												} else {
													(v351, v352) = (v18, v36);
													break 'b92;
												}
											}
											v353 = bic_r(v11, v351);
											v354 = any(&v353);
											if v354 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v111, v112) = (v353, v352);
												break 'b27;
											} else {
												(v111, v112) = (v353, v352);
												break 'b27;
											}
										} else {
											v59 = false;
											break 'b3;
										}
									}
								}
							}
						}
						'b43: {
							v113 = ((((base_on(&v111, (v46 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v113 {
								v395 = (((base_on(&v111, (v42 as u64)) as u64)) as *const u32).read_unaligned();
								v397 = if any(&v111) { ((v395 == a3)) } else { v113 };
								v400 = v397;
								break 'b43;
							} else {
								v400 = v113;
								break 'b43;
							}
						}
						v401 = if any(&v111) { v400 } else { v112 };
						v59 = v401;
						break 'b3;
					}
				}
			}
		}
	}
	return v59;
}

/// `ch_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic17a712a4daf8197(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v22: R<2>;
	let mut v43: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v36 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v27);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v75 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v61)), R([vdupq_n_u32(0); 2]))), v67);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = lda_u32(add64(a0, cat_w(v89, R([vdupq_n_u32(0); 2]))), v78);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
													v97 = lda_u32(add64(a0, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v78);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1bbaaf13d5e7f4c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i81472c7df5287549(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}


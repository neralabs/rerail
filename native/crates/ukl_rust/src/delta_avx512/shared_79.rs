//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifea5d7b764b906e2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = if762121b01fc084b(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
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
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v127, v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v127, v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

/// `po_group_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeab5e721d551eee(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v248: u64;
	let mut v38: R<2>;
	let mut v249: u64;
	let mut v40: R<2>;
	let mut v250: u64;
	let mut v42: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v60: R<1>;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v246: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v113: R<1>;
	let mut v114: u32;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v221: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v118: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v196: R<2>;
	let mut v251: u64;
	let mut v198: R<2>;
	let mut v253: u64;
	let mut v200: R<2>;
	let mut v252: u64;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: u32;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = i6d46ebc76d390e21(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v19 = if218a024869eec42(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, splat64(1u64.wrapping_shl(((a2 as u64)) as u32) as u64));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla((fp as u64).wrapping_add(11264), 4);
								v248 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v22, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v38 = fla((fp as u64).wrapping_add(11520), 4);
								v249 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v22, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v40 = fla((fp as u64).wrapping_add(11776), 4);
								v250 = (fp as u64).wrapping_add(11776);
								{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v22, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v42 = (v32 == a2);
								if v42 {
									v60 = splat(if v42 { u32::MAX } else { 0 });
									break 'b16;
								} else {
									v54 = (v32 as u64);
									v58 = bsl_r(v22, ne64(and_r(shr64(a3, (v54 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if v42 { u32::MAX } else { 0 }));
									v60 = v58;
									break 'b16;
								}
							}
							'b20: {
								v61 = v60;
								v62 = bic_r(v22, v61);
								v63 = any(&v62);
								if v63 {
									v65 = ied96a94ccd49eff8(cx, fp.wrapping_add(14848), v62, a0, a1, v32);
									v67 = bsl_r(v62, ceq_r(v65, R([vdupq_n_u32(0); 1])), v60);
									v70 = v67;
									break 'b20;
								} else {
									v70 = v60;
									break 'b20;
								}
							}
							'b23: {
								v71 = v70;
								v72 = bic_r(v22, v71);
								v73 = any(&v72);
								if v73 {
									v75 = if218a024869eec42(cx, fp.wrapping_add(14848), v72, a0, a1, v32);
									v76 = bsl_r(v72, v75, v70);
									v79 = v76;
									break 'b23;
								} else {
									v79 = v70;
									break 'b23;
								}
							}
							'b26: {
								v80 = v79;
								v81 = bic_r(v22, v80);
								v82 = any(&v81);
								if v82 {
									v84 = i274e36bd7461e1ab(cx, fp.wrapping_add(14848), v81, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v248, v249);
									v86 = bsl_r(v81, ceq_r(v84, splat(4294967295u32 as u32)), v79);
									v89 = v86;
									break 'b26;
								} else {
									v89 = v79;
									break 'b26;
								}
							}
							'b31: {
								v90 = v89;
								v91 = and_r(v22, v90);
								v92 = bic_r(v22, v91);
								v93 = bic_r(v92, v21);
								v94 = any(&v93);
								if v94 {
									v96 = ieb3bd596781a3525(cx, fp.wrapping_add(14848), v93, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v250);
									v97 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r))));
									v99 = ceq_r(v97, splat(0u32 as u32));
									v100 = and_r(v93, v99);
									v101 = orr_r(v91, v100);
									v102 = bic_r(v93, v101);
									v103 = bic_r(v102, v21);
									v104 = any(&v103);
									if v104 {
										(v113, v114, v115) = (v103, 0u32, splat(0u32 as u32));
										'l32: loop {
											'b41: {
												v116 = any(&v113);
												if v116 {
													v128 = clt_r(splat(v114 as u32), v18);
													v129 = and_r(v113, v128);
													v130 = any(&v129);
													if v130 {
														'b48: {
															v133 = fla((fp as u64).wrapping_add(12544), 8);
															stj_u64(v129, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(12544)).wrapping_add(j as u64 * 8)) as *mut u8);
															v135 = iffe9b9479bf85b2c(cx, fp.wrapping_add(14848), v129, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v114, v133);
															v136 = ceq_r(v135, splat(1u32 as u32));
															v137 = v136;
															v138 = and_r(v129, v137);
															v139 = any(&v138);
															if v139 {
																v142 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v143 = i334a999781837d47(cx, fp.wrapping_add(14848), v138, a0, a1, v142, a3);
																v145 = bsl_r(v138, ceq_r(v143, R([vdupq_n_u32(0); 1])), v136);
																v148 = v145;
																break 'b48;
															} else {
																v148 = v136;
																break 'b48;
															}
														}
														'b55: {
															v149 = v148;
															v150 = and_r(v129, v149);
															v151 = any(&v150);
															if v151 {
																v153 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v154 = i9b90bfef1f5e992d(cx, fp.wrapping_add(14848), v150, a0, a1, v32, v153);
																v156 = bsl_r(v150, ceq_r(v154, R([vdupq_n_u32(0); 1])), v148);
																v159 = v156;
																break 'b55;
															} else {
																v159 = v148;
																break 'b55;
															}
														}
														v160 = v159;
														v161 = and_r(v129, v160);
														v162 = bsl_r(v161, splat(1u32 as u32), v115);
														v163 = bic_r(v129, v21);
														v164 = any(&v163);
														if v164 {
															v166 = v114.wrapping_add(1u32);
															(v113, v114, v115) = (v163, v166, v162);
															continue 'l32;
														} else {
															v118 = v162;
															break 'b41;
														}
													} else {
														v118 = v115;
														break 'b41;
													}
												} else {
													v118 = v115;
													break 'b41;
												}
											}
											v120 = cne_r(v118, splat(0u32 as u32));
											v121 = and_r(v103, v120);
											v122 = orr_r(v101, v121);
											v123 = bic_r(v103, v122);
											v124 = bic_r(v123, v21);
											v125 = any(&v124);
											if v125 {
												v169 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r))));
												v171 = cne_r(v169, splat(4294967295u32 as u32));
												v172 = and_r(v124, v171);
												v173 = bic_r(v124, v171);
												v174 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r))));
												v175 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(16 * r))));
												v176 = bsl_r(v173, v175, v174);
												v178 = ceq_r(v176, splat(4294967295u32 as u32));
												v179 = and_r(v124, v178);
												v180 = orr_r(v122, v179);
												v181 = bic_r(v124, v180);
												v182 = bic_r(v181, v21);
												v183 = any(&v182);
												if v183 {
													v186 = ieb3bd596781a3525(cx, fp.wrapping_add(14848), v182, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v250);
													v188 = ceq_r(v186, splat(0u32 as u32));
													v189 = and_r(v182, v188);
													v190 = orr_r(v180, v189);
													v191 = bic_r(v182, v190);
													v192 = bic_r(v191, v21);
													v193 = any(&v192);
													if v193 {
														v196 = fla((fp as u64).wrapping_add(12800), 4);
														v251 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v192, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v198 = fla((fp as u64).wrapping_add(13056), 4);
														v253 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v192, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v200 = fla((fp as u64).wrapping_add(13312), 4);
														v252 = (fp as u64).wrapping_add(13312);
														{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v192, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v192, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
														v202 = i6d46ebc76d390e21(cx, fp.wrapping_add(14848), v192, a0, a1, v32);
														v203 = i34f3c3372270dac3(cx, fp.wrapping_add(14848), v192, v202, v186, v251);
														v204 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r))));
														v205 = i080f16c0d2407c53(cx, fp.wrapping_add(14848), v192, splat64(a0 as u64), v176, v203, v204, v252);
														v206 = ic67187101639c88a(cx, fp.wrapping_add(14848), v192, a0, v176, 0u64, 0u32);
														v207 = if3b4ba3f3c380cd5(cx, fp.wrapping_add(14848), v192, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v176, v186, v206, v253);
														v209 = lt64(v207, v33);
														v210 = and_r(v192, v209);
														v211 = bsl_w(v210, v207, v33);
														v212 = add64(v34, v205);
														v214 = lt64(v212, v34);
														v215 = bic_r(v192, v214);
														v217 = bsl_w(v192, bsl_w(v215, v212, splat64(18446744073709551615u64 as u64)), v34);
														v218 = bsl_r(v192, splat(1u32 as u32), v35);
														(v107, v108, v109) = (v211, v217, v218);
														break 'b31;
													} else {
														(v107, v108, v109) = (v33, v34, v35);
														break 'b31;
													}
												} else {
													(v107, v108, v109) = (v33, v34, v35);
													break 'b31;
												}
											} else {
												(v107, v108, v109) = (v33, v34, v35);
												break 'b31;
											}
										}
									} else {
										(v107, v108, v109) = (v33, v34, v35);
										break 'b31;
									}
								} else {
									(v107, v108, v109) = (v33, v34, v35);
									break 'b31;
								}
							}
							if v23 {
								v221 = v32.wrapping_add(1u32);
								if v23 {
									if ((v221 < v17)) {
										(v32, v33, v34, v35) = (v221, v107, v108, v109);
										continue 'l9;
									} else {
										(v44, v45, v46) = (v109, v107, v108);
										break 'b8;
									}
								} else {
									(v44, v45, v46) = (v109, v107, v108);
									break 'b8;
								}
							} else {
								(v44, v45, v46) = (v109, v107, v108);
								break 'b8;
							}
						}
					} else {
						(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v230 = cne_r(v44, splat(0u32 as u32));
					v231 = and_r(v22, v230);
					v232 = bic_r(v22, v230);
					v233 = any(&v231);
					if v233 {
						v236 = i50800e5a39d5359d(cx, fp.wrapping_add(14848), v231, v46, 65536u64);
						v237 = add64(v45, v236);
						v239 = lt64(v237, v45);
						v240 = bic_r(v231, v239);
						v241 = bsl_w(v240, v237, splat64(18446744073709551615u64 as u64));
						v244 = v241;
						break 'b17;
					} else {
						v244 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v246 = bsl_w(v22, bsl_w(v232, splat64(18446744073709551615u64 as u64), v244), splat64(18446744073709551615u64 as u64));
				v30 = v246;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeb2060a6f9b1ea1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v70: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v76: R<1>;
	let mut v83: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v16 = (l64(a0)[first(&v1) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30) = (v1, 0u32, splat(v11 as u32), v5);
			'l3: loop {
				'b7: {
					v34 = add64(a0, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v28)) as u64)) as u64));
					v35 = lda_u32(v34, v27);
					v37 = ne64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v38 = v37;
					v39 = and_r(v27, v38);
					v40 = any(&v39);
					if v40 {
						v45 = lda_u32(v34, v39);
						v48 = bsl_r(v39, eq64(cat_w(v45, R([vdupq_n_u32(0); 1])), a1), v37);
						v51 = v48;
						break 'b7;
					} else {
						v51 = v37;
						break 'b7;
					}
				}
				'b12: {
					v52 = v51;
					v53 = and_r(v27, v52);
					v54 = any(&v53);
					if v54 {
						'b13: {
							if ((v28 == 0u32)) {
								v70 = splat(5u32 as u32);
								break 'b13;
							} else {
								'b18: {
									v68 = (v28 == 2u32);
									if v68 {
										v78 = splat(if v68 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v76 = bsl_r(v53, splat(if ((v28 == 3u32)) { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }));
										v78 = v76;
										break 'b18;
									}
								}
								v79 = v78;
								v80 = bic_r(v53, v79);
								v81 = bsl_r(v80, splat(3u32 as u32), splat(4u32 as u32));
								v70 = v81;
								break 'b13;
							}
						}
						v72 = bsl_r(v53, ceq_r(v70, a2), v51);
						v59 = v72;
						break 'b12;
					} else {
						v59 = v51;
						break 'b12;
					}
				}
				'b21: {
					v60 = v59;
					v61 = and_r(v27, v60);
					v62 = bsl_r(v61, splat(v28 as u32), v29);
					v63 = orr_r(v30, v61);
					v64 = bic_r(v27, v63);
					v65 = any(&v64);
					if v65 {
						v83 = v28.wrapping_add(1u32);
						if v65 {
							if ((v83 < 7u32)) {
								(v27, v28, v29, v30) = (v64, v83, v62, v63);
								continue 'l3;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v42 = bic_r(v1, v63);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v62);
				v25 = v43;
				break 'b4;
			}
		} else {
			v23 = i739bcc51bf7f2e50(cx, fp.wrapping_add(0), v1, v16, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifedc8d7aa72205a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: u32;
	let mut v53: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v43 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = ie108a7a9ec0b4d51(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `k0_relation`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifee9fc8218862c96(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = if6344c1977c57ffb(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = ice61153c146f1bc8(cx, fp.wrapping_add(2048), v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff1ff519c9024502(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: i64;
	let mut v20: i64;
	let mut v25: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: bool;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v9 = a0.wrapping_add(8u64);
		v10 = (((v9 as u64)) as *const u64).read_unaligned();
		v11 = a0.wrapping_add(40u64);
		v12 = (((v9 as u64)) as *const u64).read_unaligned();
		v13 = i989bf73845c85f96(cx, fp.wrapping_add(3072), v1, v10, v11, v12, a1);
		if ((v13 != 4294967295u32)) {
			(v16, v17) = (v13, (0i64 as i64));
			'l3: loop {
				if ((v16 == a2)) {
					v20 = v17;
					break 'b4;
				} else {
					'b9: {
						v25 = i538a71ea51ba4057(cx, fp.wrapping_add(2048), v1, a0, v16);
						if v25 {
							v27 = v17.wrapping_add((1i64 as i64));
							v30 = v27;
							break 'b9;
						} else {
							v30 = v17;
							break 'b9;
						}
					}
					v31 = any(&v1);
					if v31 {
						v33 = ibec1ce9331714e6b(cx, fp.wrapping_add(2048), v1, a0, a1, v16);
						if v31 {
							if ((v33 != 4294967295u32)) {
								(v16, v17) = (v33, v30);
								continue 'l3;
							} else {
								v20 = v30;
								break 'b4;
							}
						} else {
							v20 = v30;
							break 'b4;
						}
					} else {
						v20 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v20 = (0i64 as i64);
			break 'b4;
		}
	}
	return v20;
}

/// `wave_map_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff3da20c950d1a73(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v12: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v221: u32;
	let mut v194: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v198: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v232: u32;
	let mut v227: u32;
	let mut v228: u64;
	let mut v230: u32;
	let mut v202: bool;
	let mut v217: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v238: u32;
	let mut v243: u64;
	let mut v244: bool;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v213: u32;
	let mut v211: u32;
	let mut v253: u64;
	let mut v254: bool;
	let mut v215: R<1>;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v269: u32;
	let mut v274: u64;
	let mut v275: bool;
	let mut v284: u64;
	let mut v285: bool;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v306: R<1>;
	let mut v307: u32;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v321: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v392: bool;
	let mut v379: u32;
	let mut v343: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v348: u32;
	let mut v403: u64;
	let mut v404: u32;
	let mut v411: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v354: u32;
	let mut v352: u32;
	let mut v421: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v429: u32;
	let mut v435: u64;
	let mut v441: R<1>;
	let mut v443: u32;
	let mut v449: u64;
	let mut v455: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v375: u32;
	let mut v373: u32;
	let mut v457: u32;
	let mut v377: R<1>;
	v12 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(27136), v12);
	v70 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = if762121b01fc084b(cx, fp.wrapping_add(27136), v12, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = id2ad57e00e046617(cx, fp.wrapping_add(27136), v12, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v12, v114);
			v116 = bic_r(v12, v115);
			v117 = any(&v116);
			if v117 {
				v120 = cne_r(v107, splat(0u32 as u32));
				v121 = and_r(v116, v120);
				v122 = orr_r(v115, v121);
				v123 = bic_r(v116, v122);
				v124 = any(&v123);
				if v124 {
					v128 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v129 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v128);
					v131 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v136 = (((v129.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v137 = 4u32.wrapping_add(v136);
					v138 = (((v84 as u64)) as *const u32).read_unaligned();
					v139 = (fp as u64).wrapping_add(22272);
					(((v139 as u64)) as *mut u32).write_unaligned(0u32);
					v141 = (fp as u64).wrapping_add(22528);
					(((v141 as u64)) as *mut u32).write_unaligned(0u32);
					(v145, v146, v147, v148, v149, v150) = (v123, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v151 = any(&v145);
							if v151 {
								v159 = splat(if ((v146 < v134)) { u32::MAX } else { 0 });
								v160 = and_r(v145, v159);
								v161 = any(&v160);
								if v161 {
									'b24: {
										v165 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v172 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v146).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v175 = splat(if ((v172.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
										v176 = and_r(v160, v175);
										v177 = bic_r(v160, v176);
										v178 = bic_r(v177, v122);
										v179 = any(&v178);
										if v179 {
											'b27: {
												v182 = i4cb16c497be59a5a(cx, fp.wrapping_add(27136), v178, v129, v132, v146, v138);
												if v182 {
													v194 = bsl_r(v178, add_r(v147, splat(((v172 & 268435455u32)) as u32)), v147);
													(v200, v201) = (v194, v148);
													break 'b27;
												} else {
													v198 = bsl_r(v178, add_r(v148, splat(((v172 & 268435455u32)) as u32)), v148);
													(v200, v201) = (v147, v198);
													break 'b27;
												}
											}
											v202 = i5af25874126be52f(cx, fp.wrapping_add(27136), v178, v129, v132, v146, v138, v139, v141);
											if v202 {
												'b39: {
													v205 = bsl_r(v178, add_r(v149, splat(1u32 as u32)), v149);
													v206 = (((v141 as u64)) as *const u32).read_unaligned();
													if ((v206 == 4294967295u32)) {
														v213 = 0u32;
														break 'b39;
													} else {
														v211 = (((v141 as u64)) as *const u32).read_unaligned();
														v213 = v211;
														break 'b39;
													}
												}
												v215 = bsl_r(v178, add_r(v150, splat(v213 as u32)), v150);
												(v185, v186, v187, v188) = (v200, v201, v205, v215);
												break 'b24;
											} else {
												(v185, v186, v187, v188) = (v200, v201, v149, v150);
												break 'b24;
											}
										} else {
											(v185, v186, v187, v188) = (v147, v148, v149, v150);
											break 'b24;
										}
									}
									v189 = bic_r(v160, v122);
									v190 = any(&v189);
									if v190 {
										v217 = v146.wrapping_add(1u32);
										(v145, v146, v147, v148, v149, v150) = (v189, v217, v185, v186, v187, v188);
										continue 'l12;
									} else {
										(v153, v154, v155, v156) = (v186, v185, v187, v188);
										break 'b17;
									}
								} else {
									(v153, v154, v155, v156) = (v148, v147, v149, v150);
									break 'b17;
								}
							} else {
								(v153, v154, v155, v156) = (v148, v147, v149, v150);
								break 'b17;
							}
						}
						if v124 {
							'b30: {
								v221 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v221 != 0u32)) {
									v232 = 0u32;
									break 'b30;
								} else {
									v227 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v228 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v227);
									v230 = (((v228.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v232 = v230;
									break 'b30;
								}
							}
							v233 = v81.wrapping_add(28u64);
							v234 = (((v233 as u64)) as *const u32).read_unaligned();
							v235 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v234);
							v237 = (((v235.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v238 = 4u32.wrapping_mul(v137);
							v243 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v238 as u32), add_r(splat(v232 as u32), v153))), R([vdupq_n_u32(0); 1])))[first(&v123) & 15] as u64);
							v244 = i26bf367cc1e72c2e(cx, fp.wrapping_add(27136), v123, v92, 4u32, v243);
							if ((!v244)) {
								return ;
							} else {
								if v124 {
									v253 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v238 as u32), add_r(splat(v237 as u32), v154))), R([vdupq_n_u32(0); 1])))[first(&v123) & 15] as u64);
									v254 = i26bf367cc1e72c2e(cx, fp.wrapping_add(27136), v123, v92, 7u32, v253);
									if ((!v254)) {
										return ;
									} else {
										if v124 {
											v260 = v81.wrapping_add(72u64);
											v261 = (((v260 as u64)) as *const u32).read_unaligned();
											v262 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v261);
											v264 = (((v262.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v265 = v81.wrapping_add(76u64);
											v266 = (((v265 as u64)) as *const u32).read_unaligned();
											v267 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v266);
											v269 = (((v267.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v274 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v264 as u32), v155))), R([vdupq_n_u32(0); 1])))[first(&v123) & 15] as u64);
											v275 = i26bf367cc1e72c2e(cx, fp.wrapping_add(27136), v123, v92, 18u32, v274);
											if ((!v275)) {
												return ;
											} else {
												if v124 {
													v284 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v269) as u32), v156), R([vdupq_n_u32(0); 1])))[first(&v123) & 15] as u64);
													v285 = i26bf367cc1e72c2e(cx, fp.wrapping_add(27136), v123, v92, 19u32, v284);
													if ((!v285)) {
														return ;
													} else {
														if v124 {
															v292 = (((v81.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
															v293 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v292);
															i4f1a9dd10109769c(cx, fp.wrapping_add(27136), v123, v129, v132, v293, v134, v138, 9u32);
															v295 = (((v260 as u64)) as *const u32).read_unaligned();
															v296 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v295);
															v297 = (((v265 as u64)) as *const u32).read_unaligned();
															v298 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v297);
															v300 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
															v301 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v300);
															v302 = (((v233 as u64)) as *const u32).read_unaligned();
															v303 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v123, v67, v302);
															(v306, v307, v308, v309) = (v123, 0u32, splat(v264 as u32), splat(v269 as u32));
															'l52: loop {
																'b57: {
																	v310 = any(&v306);
																	if v310 {
																		v316 = splat(if ((v307 < v134)) { u32::MAX } else { 0 });
																		v317 = and_r(v306, v316);
																		v318 = any(&v317);
																		if v318 {
																			'b62: {
																				v321 = i5af25874126be52f(cx, fp.wrapping_add(27136), v317, v129, v132, v307, v138, v139, v141);
																				if ((!v321)) {
																					(v327, v328) = (v308, v309);
																					break 'b62;
																				} else {
																					if v318 {
																						'b72: {
																							v333 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v308));
																							v334 = add_r(v333, splat(8u32 as u32));
																							v336 = add64(splat64(v296 as u64), cat_w(v334, R([vdupq_n_u32(0); 1])));
																							v337 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v337 == 4294967295u32)) {
																								v343 = splat(4294967295u32 as u32);
																								break 'b72;
																							} else {
																								v343 = v309;
																								break 'b72;
																							}
																						}
																						'b82: {
																							{ let i = words1(v334); stj_u32(v317, v343, |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v345 = add_r(v333, splat(12u32 as u32));
																							v347 = add64(splat64(v296 as u64), cat_w(v345, R([vdupq_n_u32(0); 1])));
																							v348 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v348 == 4294967295u32)) {
																								v354 = 0u32;
																								break 'b82;
																							} else {
																								v352 = (((v141 as u64)) as *const u32).read_unaligned();
																								v354 = v352;
																								break 'b82;
																							}
																						}
																						'b90: {
																							{ let i = words1(v345); stj_u32(v317, splat(v354 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v356 = (((v139 as u64)) as *const u32).read_unaligned();
																							v357 = 4u32.wrapping_add(v356);
																							v359 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							(((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v359.wrapping_mul(v307).wrapping_add(v357))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v308)[last(&v317)] as u32));
																							v368 = bsl_r(v317, add_r(v308, splat(1u32 as u32)), v308);
																							v369 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v369 == 4294967295u32)) {
																								v375 = 0u32;
																								break 'b90;
																							} else {
																								v373 = (((v141 as u64)) as *const u32).read_unaligned();
																								v375 = v373;
																								break 'b90;
																							}
																						}
																						v377 = bsl_r(v317, add_r(v309, splat(v375 as u32)), v309);
																						(v327, v328) = (v368, v377);
																						break 'b62;
																					} else {
																						(v327, v328) = (v308, v309);
																						break 'b62;
																					}
																				}
																			}
																			v329 = bic_r(v317, v122);
																			v330 = any(&v329);
																			if v330 {
																				v379 = v307.wrapping_add(1u32);
																				(v306, v307, v308, v309) = (v329, v379, v327, v328);
																				continue 'l52;
																			} else {
																				(v312, v313) = (v327, v328);
																				break 'b57;
																			}
																		} else {
																			(v312, v313) = (v308, v309);
																			break 'b57;
																		}
																	} else {
																		(v312, v313) = (v308, v309);
																		break 'b57;
																	}
																}
																if v124 {
																	(((v296.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v312)[last(&v123)] as u32));
																	(((v298.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v313)[last(&v123)] as u32));
																	(v388, v389, v390, v391) = (v123, 0u32, splat(v237 as u32), splat(v232 as u32));
																	'l65: loop {
																		'b75: {
																			v392 = any(&v388);
																			if v392 {
																				v398 = splat(if ((v389 < v134)) { u32::MAX } else { 0 });
																				v399 = and_r(v388, v398);
																				v400 = any(&v399);
																				if v400 {
																					'b85: {
																						v403 = v132.wrapping_add(324u64);
																						v404 = (((v403 as u64)) as *const u32).read_unaligned();
																						v411 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v404.wrapping_mul(v389).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v414 = splat(if ((v411.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
																						v415 = and_r(v399, v414);
																						v416 = bic_r(v399, v415);
																						v417 = bic_r(v416, v122);
																						v418 = any(&v417);
																						if v418 {
																							v421 = i4cb16c497be59a5a(cx, fp.wrapping_add(27136), v417, v129, v132, v389, v138);
																							if v421 {
																								v429 = (((v403 as u64)) as *const u32).read_unaligned();
																								v435 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v429.wrapping_mul(v389).wrapping_add(3u32))) as u64)));
																								(((v435 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v390))[last(&v417)] as u32));
																								v441 = bsl_r(v417, add_r(v390, splat(((v411 & 268435455u32)) as u32)), v390);
																								(v424, v425) = (v441, v391);
																								break 'b85;
																							} else {
																								v443 = (((v403 as u64)) as *const u32).read_unaligned();
																								v449 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v443.wrapping_mul(v389).wrapping_add(3u32))) as u64)));
																								(((v449 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v391))[last(&v417)] as u32));
																								v455 = bsl_r(v417, add_r(v391, splat(((v411 & 268435455u32)) as u32)), v391);
																								(v424, v425) = (v390, v455);
																								break 'b85;
																							}
																						} else {
																							(v424, v425) = (v390, v391);
																							break 'b85;
																						}
																					}
																					v426 = bic_r(v399, v122);
																					v427 = any(&v426);
																					if v427 {
																						v457 = v389.wrapping_add(1u32);
																						(v388, v389, v390, v391) = (v426, v457, v424, v425);
																						continue 'l65;
																					} else {
																						(v394, v395) = (v425, v424);
																						break 'b75;
																					}
																				} else {
																					(v394, v395) = (v391, v390);
																					break 'b75;
																				}
																			} else {
																				(v394, v395) = (v391, v390);
																				break 'b75;
																			}
																		}
																		if v124 {
																			(((v301.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v394)[last(&v123)] as u32));
																			(((v301.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
																			(((v303.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v395)[last(&v123)] as u32));
																			(((v303.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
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

/// `merge_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff482ee8ce557dbe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		i26cf2f84b2f47a66(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(26112), v2, v18, v15);
		v21 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `cand_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff7aefcfa641a4c7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v10: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b3: {
		v2 = k;
		v52 = fla((fp as u64).wrapping_add(0), 4);
		v53 = (fp as u64).wrapping_add(0);
		v55 = add64(v52, splat64(a5.wrapping_sub(v53) as u64));
		v10 = 0u32;
		v16 = lda_u32_o(add64(a1, splat64(16u64 as u64)), v2);
		v18 = clt_r(a4, v16);
		v19 = and_r(v2, v18);
		v20 = bic_r(v2, v18);
		v21 = any(&v19);
		if v21 {
			v23 = i52c1db63e6c72bcf(cx, fp.wrapping_add(8192), v19, a0, a1, a4);
			v26 = v23;
			break 'b3;
		} else {
			v26 = splat(v10 as u32);
			break 'b3;
		}
	}
	'b8: {
		v27 = bsl_r(v20, splat(4294967295u32 as u32), v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = ia8437a09105ff109(cx, fp.wrapping_add(15360), v30, a0, a2, a3, true, v27, a5);
				v34 = v33;
				v35 = and_r(v30, v34);
				v36 = bic_r(v30, v35);
				v37 = any(&v36);
				if v37 {
					v42 = ia8437a09105ff109(cx, fp.wrapping_add(15360), v36, a0, a2, a3, false, v27, a5);
					v43 = v42;
					v44 = bic_r(v36, v43);
					v46 = bsl_r(v36, bsl_r(v44, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
					v49 = v46;
					break 'b9;
				} else {
					v49 = splat((1i64 as i32) as u32);
					break 'b9;
				}
			}
			v50 = bsl_r(v30, v49, splat((0i64 as i32) as u32));
			v40 = v50;
			break 'b8;
		} else {
			v40 = splat((0i64 as i32) as u32);
			break 'b8;
		}
	}
	return v40;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff8aaf5e1644254b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 1]));
			v18 = i3672ea096e0ad785(cx, fp.wrapping_add(2048), v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i207757caffb87281(cx, fp.wrapping_add(0), v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `po_group_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffa1fae3d79d92a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v244: u64;
	let mut v38: R<2>;
	let mut v245: u64;
	let mut v40: R<2>;
	let mut v246: u64;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v242: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v217: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v114: R<1>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v192: R<2>;
	let mut v247: u64;
	let mut v194: R<2>;
	let mut v249: u64;
	let mut v196: R<2>;
	let mut v248: u64;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: u32;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = i1f2453c5742eecc9(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v19 = iecacc79b28ffdb6a(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla((fp as u64).wrapping_add(11264), 4);
								v244 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v22, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v38 = fla((fp as u64).wrapping_add(11520), 4);
								v245 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v22, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v40 = fla((fp as u64).wrapping_add(11776), 4);
								v246 = (fp as u64).wrapping_add(11776);
								{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v22, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v42 = ceq_r(splat(v32 as u32), a2);
								v43 = (v32 as u64);
								v47 = orr_r(v42, ne64(and_r(shr64(a3, (v43 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v48 = v47;
								v49 = bic_r(v22, v48);
								v50 = any(&v49);
								if v50 {
									v61 = ied96a94ccd49eff8(cx, fp.wrapping_add(14848), v49, a0, a1, v32);
									v63 = bsl_r(v49, ceq_r(v61, R([vdupq_n_u32(0); 1])), v47);
									v66 = v63;
									break 'b16;
								} else {
									v66 = v47;
									break 'b16;
								}
							}
							'b20: {
								v67 = v66;
								v68 = bic_r(v22, v67);
								v69 = any(&v68);
								if v69 {
									v71 = if218a024869eec42(cx, fp.wrapping_add(14848), v68, a0, a1, v32);
									v72 = bsl_r(v68, v71, v66);
									v75 = v72;
									break 'b20;
								} else {
									v75 = v66;
									break 'b20;
								}
							}
							'b23: {
								v76 = v75;
								v77 = bic_r(v22, v76);
								v78 = any(&v77);
								if v78 {
									v80 = i274e36bd7461e1ab(cx, fp.wrapping_add(14848), v77, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v244, v245);
									v82 = bsl_r(v77, ceq_r(v80, splat(4294967295u32 as u32)), v75);
									v85 = v82;
									break 'b23;
								} else {
									v85 = v75;
									break 'b23;
								}
							}
							'b28: {
								v86 = v85;
								v87 = and_r(v22, v86);
								v88 = bic_r(v22, v87);
								v89 = bic_r(v88, v21);
								v90 = any(&v89);
								if v90 {
									v92 = ieb3bd596781a3525(cx, fp.wrapping_add(14848), v89, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v246);
									v93 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r))));
									v95 = ceq_r(v93, splat(0u32 as u32));
									v96 = and_r(v89, v95);
									v97 = orr_r(v87, v96);
									v98 = bic_r(v89, v97);
									v99 = bic_r(v98, v21);
									v100 = any(&v99);
									if v100 {
										(v109, v110, v111) = (v99, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b38: {
												v112 = any(&v109);
												if v112 {
													v124 = clt_r(splat(v110 as u32), v18);
													v125 = and_r(v109, v124);
													v126 = any(&v125);
													if v126 {
														'b45: {
															v129 = fla((fp as u64).wrapping_add(12544), 8);
															stj_u64(v125, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(12544)).wrapping_add(j as u64 * 8)) as *mut u8);
															v131 = iffe9b9479bf85b2c(cx, fp.wrapping_add(14848), v125, splat64(a0 as u64), splat64(a1 as u64), a2, v110, v129);
															v132 = ceq_r(v131, splat(1u32 as u32));
															v133 = v132;
															v134 = and_r(v125, v133);
															v135 = any(&v134);
															if v135 {
																v138 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v139 = i334a999781837d47(cx, fp.wrapping_add(14848), v134, a0, a1, v138, a3);
																v141 = bsl_r(v134, ceq_r(v139, R([vdupq_n_u32(0); 1])), v132);
																v144 = v141;
																break 'b45;
															} else {
																v144 = v132;
																break 'b45;
															}
														}
														'b52: {
															v145 = v144;
															v146 = and_r(v125, v145);
															v147 = any(&v146);
															if v147 {
																v149 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v150 = i9b90bfef1f5e992d(cx, fp.wrapping_add(14848), v146, a0, a1, v32, v149);
																v152 = bsl_r(v146, ceq_r(v150, R([vdupq_n_u32(0); 1])), v144);
																v155 = v152;
																break 'b52;
															} else {
																v155 = v144;
																break 'b52;
															}
														}
														v156 = v155;
														v157 = and_r(v125, v156);
														v158 = bsl_r(v157, splat(1u32 as u32), v111);
														v159 = bic_r(v125, v21);
														v160 = any(&v159);
														if v160 {
															v162 = v110.wrapping_add(1u32);
															(v109, v110, v111) = (v159, v162, v158);
															continue 'l29;
														} else {
															v114 = v158;
															break 'b38;
														}
													} else {
														v114 = v111;
														break 'b38;
													}
												} else {
													v114 = v111;
													break 'b38;
												}
											}
											v116 = cne_r(v114, splat(0u32 as u32));
											v117 = and_r(v99, v116);
											v118 = orr_r(v97, v117);
											v119 = bic_r(v99, v118);
											v120 = bic_r(v119, v21);
											v121 = any(&v120);
											if v121 {
												v165 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r))));
												v167 = cne_r(v165, splat(4294967295u32 as u32));
												v168 = and_r(v120, v167);
												v169 = bic_r(v120, v167);
												v170 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r))));
												v171 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(16 * r))));
												v172 = bsl_r(v169, v171, v170);
												v174 = ceq_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v120, v174);
												v176 = orr_r(v118, v175);
												v177 = bic_r(v120, v176);
												v178 = bic_r(v177, v21);
												v179 = any(&v178);
												if v179 {
													v182 = ieb3bd596781a3525(cx, fp.wrapping_add(14848), v178, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v246);
													v184 = ceq_r(v182, splat(0u32 as u32));
													v185 = and_r(v178, v184);
													v186 = orr_r(v176, v185);
													v187 = bic_r(v178, v186);
													v188 = bic_r(v187, v21);
													v189 = any(&v188);
													if v189 {
														v192 = fla((fp as u64).wrapping_add(12800), 4);
														v247 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v188, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v194 = fla((fp as u64).wrapping_add(13056), 4);
														v249 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v188, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v196 = fla((fp as u64).wrapping_add(13312), 4);
														v248 = (fp as u64).wrapping_add(13312);
														{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v188, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v188, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
														v198 = i6d46ebc76d390e21(cx, fp.wrapping_add(14848), v188, a0, a1, v32);
														v199 = i34f3c3372270dac3(cx, fp.wrapping_add(14848), v188, v198, v182, v247);
														v200 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r))));
														v201 = i080f16c0d2407c53(cx, fp.wrapping_add(14848), v188, splat64(a0 as u64), v172, v199, v200, v248);
														v202 = ic67187101639c88a(cx, fp.wrapping_add(14848), v188, a0, v172, 0u64, 0u32);
														v203 = if3b4ba3f3c380cd5(cx, fp.wrapping_add(14848), v188, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v172, v182, v202, v249);
														v205 = lt64(v203, v33);
														v206 = and_r(v188, v205);
														v207 = bsl_w(v206, v203, v33);
														v208 = add64(v34, v201);
														v210 = lt64(v208, v34);
														v211 = bic_r(v188, v210);
														v213 = bsl_w(v188, bsl_w(v211, v208, splat64(18446744073709551615u64 as u64)), v34);
														v214 = bsl_r(v188, splat(1u32 as u32), v35);
														(v103, v104, v105) = (v207, v213, v214);
														break 'b28;
													} else {
														(v103, v104, v105) = (v33, v34, v35);
														break 'b28;
													}
												} else {
													(v103, v104, v105) = (v33, v34, v35);
													break 'b28;
												}
											} else {
												(v103, v104, v105) = (v33, v34, v35);
												break 'b28;
											}
										}
									} else {
										(v103, v104, v105) = (v33, v34, v35);
										break 'b28;
									}
								} else {
									(v103, v104, v105) = (v33, v34, v35);
									break 'b28;
								}
							}
							if v23 {
								v217 = v32.wrapping_add(1u32);
								if v23 {
									if ((v217 < v17)) {
										(v32, v33, v34, v35) = (v217, v103, v104, v105);
										continue 'l9;
									} else {
										(v52, v53, v54) = (v105, v103, v104);
										break 'b8;
									}
								} else {
									(v52, v53, v54) = (v105, v103, v104);
									break 'b8;
								}
							} else {
								(v52, v53, v54) = (v105, v103, v104);
								break 'b8;
							}
						}
					} else {
						(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v226 = cne_r(v52, splat(0u32 as u32));
					v227 = and_r(v22, v226);
					v228 = bic_r(v22, v226);
					v229 = any(&v227);
					if v229 {
						v232 = i50800e5a39d5359d(cx, fp.wrapping_add(14848), v227, v54, 65536u64);
						v233 = add64(v53, v232);
						v235 = lt64(v233, v53);
						v236 = bic_r(v227, v235);
						v237 = bsl_w(v236, v233, splat64(18446744073709551615u64 as u64));
						v240 = v237;
						break 'b17;
					} else {
						v240 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v242 = bsl_w(v22, bsl_w(v228, splat64(18446744073709551615u64 as u64), v240), splat64(18446744073709551615u64 as u64));
				v30 = v242;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb7e150b4bec03a(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i708923b131cd4074(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffbe63c97d0bb566(cx: Cx) {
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
	i8c4f99ed6013d4a4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffe9b9479bf85b2c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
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
		v18 = i7fa13310cd2ab6c1(cx, fp.wrapping_add(10752), v1, a0, v16, v17, a2);
		v19 = i1866a0c68e50eaf6(cx, fp.wrapping_add(10752), v1, a0, v11, v13, v15, v18, splat(a3 as u32));
		sta_u64_o(a4, v1, splat64((0i64 as i64) as u64));
		v22 = ceq_r(v19, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(v12, v24);
			v29 = if66cce7052d3098d(cx, fp.wrapping_add(10752), v24, a0, v27, cat_w(v19, R([vdupq_n_u32(0); 1])), a4);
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


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie128e96efe5c28c3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v54: u32;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v103: u64;
	let mut v104: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v120: R<2>;
	let mut v121: u64;
	let mut v125: R<1>;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u64;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v226: u32;
	let mut v227: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	v11 = k;
	v54 = 0u32;
	v57 = 0u64;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(44032);
	i9698089b3dd3cd53(cx, fp.wrapping_add(27136), v11, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v11) & 15] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = iaa5f307f01ec3341(cx, fp.wrapping_add(27136), v11, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = id1ba8af78dbc54b1(cx, fp.wrapping_add(27136), v11, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v62) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v103 = v79.wrapping_add(24u64);
			v104 = (((v103 as u64)) as *const u32).read_unaligned();
			v105 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v11, v64, v104);
			v107 = (((v79.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v108 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v11, v64, v107);
			v110 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v111 = v82.wrapping_add(8u64);
			v112 = (((v111 as u64)) as *const u32).read_unaligned();
			v114 = (((v79.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v115 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v11, v64, v114);
			v116 = (fp as u64).wrapping_add(19712);
			v117 = (fp as u64).wrapping_add(30720);
			id0567631421cdd28(cx, fp.wrapping_add(27136), v11, v79, v105, v108, 8u32, v110, v112, v115, v116.wrapping_sub(v117));
			v120 = fla((fp as u64).wrapping_add(19712), 56);
			v121 = (l64(v120)[first(&v11) & 15] as u64);
			core::ptr::copy((v121 as u64) as *const u8, (v116 as u64) as *mut u8, 56);
			v125 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v130 = (((v89.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v132 = cge_r(v125, splat(v130 as u32));
			v133 = and_r(v11, v132);
			v134 = bic_r(v11, v133);
			v135 = any(&v134);
			if v135 {
				v138 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v139 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v134, v64, v138);
				v141 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v134, v64, v141);
				v144 = (((v142.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v148 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v144 as u32), v125), splat(3u32 as u32))));
				v151 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v134, v148), 1);
				v152 = (((v82 as u64)) as *const u32).read_unaligned();
				v155 = cne_r(R([{ let r = 0usize; vshlq_u32(v151.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(5u32 as u32));
				v156 = and_r(v134, v155);
				v157 = orr_r(v133, v156);
				v158 = bic_r(v134, v157);
				v159 = any(&v158);
				if v159 {
					v162 = v79.wrapping_add(20u64);
					v163 = (((v162 as u64)) as *const u32).read_unaligned();
					v164 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v158, v64, v163);
					v165 = (((v111 as u64)) as *const u32).read_unaligned();
					v166 = i241e3818653ecaa4(cx, fp.wrapping_add(27136), v158, v139, v164, v142, v125, v152, 5u32, v165);
					v168 = ceq_r(v166, splat(4294967295u32 as u32));
					v169 = and_r(v158, v168);
					v170 = orr_r(v157, v169);
					v171 = bic_r(v158, v170);
					v172 = any(&v171);
					if v172 {
						'b16: {
							v175 = i53547815f2e5898b(cx, fp.wrapping_add(27136), v171, v139, v142, v125, v152);
							v176 = v175;
							v177 = and_r(v171, v176);
							v178 = bic_r(v171, v176);
							v179 = any(&v177);
							if v179 {
								v183 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v184 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v64, v183);
								v187 = v184;
								break 'b16;
							} else {
								v187 = v57;
								break 'b16;
							}
						}
						'b19: {
							v188 = any(&v178);
							if v188 {
								v191 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v192 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v178, v64, v191);
								v193 = bsl_w(v178, splat64(v192 as u64), splat64(v187 as u64));
								v196 = v193;
								break 'b19;
							} else {
								v196 = splat64(v187 as u64);
								break 'b19;
							}
						}
						'b22: {
							v197 = and_r(v151, splat(268435455u32 as u32));
							v198 = v79.wrapping_add(8u64);
							v199 = (((v198 as u64)) as *const u32).read_unaligned();
							v200 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v171, v64, v199);
							v201 = v79.wrapping_add(12u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v171, v64, v202);
							v204 = (((v162 as u64)) as *const u32).read_unaligned();
							v205 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v171, v64, v204);
							v206 = (((v103 as u64)) as *const u32).read_unaligned();
							v207 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v171, v64, v206);
							v208 = ia31666d63ecae656(cx, fp.wrapping_add(27136), v171, v64, v139, v200, v203, v205, v207, v116, v142, v125, v166, 5u32);
							if v179 {
								v210 = (((v198 as u64)) as *const u32).read_unaligned();
								v211 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v64, v210);
								v212 = (((v201 as u64)) as *const u32).read_unaligned();
								v213 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v64, v212);
								v214 = (((v162 as u64)) as *const u32).read_unaligned();
								v215 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v64, v214);
								v216 = (((v103 as u64)) as *const u32).read_unaligned();
								v217 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v64, v216);
								v219 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v220 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v177, v64, v219);
								v221 = i175e964662dca20d(cx, fp.wrapping_add(27136), v177, v64, v139, v211, v213, v215, v217, v116, v142, v125, v166, 5u32, v220, v197);
								v224 = v221;
								break 'b22;
							} else {
								v224 = splat(v54 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v188 {
								v226 = (((v198 as u64)) as *const u32).read_unaligned();
								v227 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v178, v64, v226);
								v228 = (((v201 as u64)) as *const u32).read_unaligned();
								v229 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v178, v64, v228);
								v230 = (((v162 as u64)) as *const u32).read_unaligned();
								v231 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v178, v64, v230);
								v232 = (((v103 as u64)) as *const u32).read_unaligned();
								v233 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v178, v64, v232);
								v235 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v236 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v178, v64, v235);
								v237 = i175e964662dca20d(cx, fp.wrapping_add(27136), v178, v64, v139, v227, v229, v231, v233, v116, v142, v125, v166, 5u32, v236, v197);
								v238 = bsl_r(v178, v237, v224);
								v241 = v238;
								break 'b25;
							} else {
								v241 = v224;
								break 'b25;
							}
						}
						v242 = add_r(v197, v241);
						(v244, v245) = (v171, v242);
						'l26: loop {
							v246 = any(&v244);
							if v246 {
								v250 = clt_r(v245, add_r(v197, v208));
								v251 = and_r(v244, v250);
								v252 = any(&v251);
								if v252 {
									i8a36ace90b55a563(cx, fp.wrapping_add(27136), v251, v196, v245);
									v256 = bic_r(v251, v170);
									v257 = any(&v256);
									if v257 {
										v260 = add_r(v245, splat(1u32 as u32));
										(v244, v245) = (v256, v260);
										continue 'l26;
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
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie12928ce0b3cb6fe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: bool;
	let mut v39: bool;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v34: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: u32;
	let mut v48: u32;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v49: R<1>;
	let mut v57: u32;
	let mut v60: bool;
	let mut v64: bool;
	let mut v67: bool;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = (a1 != 4294967295u32);
		if v14 {
			v39 = true;
			break 'b3;
		} else {
			v39 = v14;
			break 'b3;
		}
	}
	'b7: {
		if v39 {
			(v16, v17, v18, v19) = (a1, v6, 0u32, v13);
			'l6: loop {
				'b12: {
					v20 = (fp as u64).wrapping_add(9216);
					v21 = (fp as u64).wrapping_add(20992);
					icdb6baaa31da4b6c(cx, fp.wrapping_add(12288), v1, a0, v16, v20.wrapping_sub(v21));
					v25 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v29 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v25)) {
						'b13: {
							if ((a2 < v27)) {
								v48 = v16;
								break 'b13;
							} else {
								v48 = 4294967295u32;
								break 'b13;
							}
						}
						v49 = orr_r(v17, v1);
						(v51, v52, v53) = (v49, v16, v48);
						break 'b12;
					} else {
						(v51, v52, v53) = (v17, v29, v19);
						break 'b12;
					}
				}
				v54 = bic_r(v1, v51);
				v55 = any(&v54);
				if v55 {
					v57 = v18.wrapping_add(1u32);
					if v55 {
						'b20: {
							v60 = (v52 != 4294967295u32);
							if v60 {
								v64 = if any(&v54) { ((v57 < 65u32)) } else { v60 };
								v67 = v64;
								break 'b20;
							} else {
								v67 = v60;
								break 'b20;
							}
						}
						if v67 {
							(v16, v17, v18, v19) = (v52, v51, v57, v53);
							continue 'l6;
						} else {
							(v32, v33) = (v51, v53);
							break 'b7;
						}
					} else {
						(v32, v33) = (v51, v53);
						break 'b7;
					}
				} else {
					(v32, v33) = (v51, v53);
					break 'b7;
				}
			}
		} else {
			(v32, v33) = (v6, v13);
			break 'b7;
		}
	}
	v34 = bic_r(v1, v32);
	return (if any(&v34) { 4294967295u32 } else { v33 });
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie19d065ab5e682f2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v1 = k;
		v10 = i85d9ada08697f19e(cx, fp.wrapping_add(1536), v1, a0, a1, a2, a3);
		v11 = i2429847dcbf64067(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3);
		v12 = lo::<1, 2>(v11);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v21 = i174b04faa933def9(cx, fp.wrapping_add(3584), v16, a0, a1, a2, (lo::<1, 2>(shr64(v11, (32u64 as u32) % 64))), v12, 2u32, 3u32, a3);
			v22 = bsl_r(v16, v21, splat(0u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return add_r(v10, v25);
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1e8aa926d27c04d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(52736);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(35840);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(32768), v3, v21, v18, v22.wrapping_sub(v23));
		v26 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v3, a0, v26);
		v29 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v30 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v3, a0, v29);
		v31 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (fp as u64).wrapping_add(28928);
		v37 = (fp as u64).wrapping_add(46592);
		i20dd00b5b46c757e(cx, fp.wrapping_add(32768), v3, v30, v13, v35, v36.wrapping_sub(v37));
		v41 = (((v36.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v43 = (((v36.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v45 = (((v31 as u64)) as *const u64).read_unaligned();
		v47 = (((v45.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v43 > 1u32)) {
					v57 = v43;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = v41.wrapping_mul(v57);
			v53 = v58;
			break 'b3;
		}
	}
	return v53;
}

/// `change_rows_change_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1ebfd0d08355d3c(cx: Cx) {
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
	i01c52f4e79edaba7(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1ecc10edb533975(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64) {
	let mut v0: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v41: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	'b3: {
		v0 = k;
		v26 = (((a0 as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		if ((a2 == 0u32)) {
			v41 = 3u32;
			break 'b3;
		} else {
			v41 = 4u32;
			break 'b3;
		}
	}
	v52 = (((v26.wrapping_add(((v30.wrapping_add(v28.wrapping_add(a1).wrapping_mul(v32).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v53 = v52.wrapping_add(a2);
	v59 = v34.wrapping_add(2u32.wrapping_mul(a1).wrapping_add(a2).wrapping_mul(v36).wrapping_add(0u32).wrapping_mul(64u32));
	v60 = (fp as u64).wrapping_add(5120);
	v61 = a3.wrapping_add(v60);
	(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v41);
	(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v61.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v61.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v61.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v53);
	(((v61.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v59);
	(((v61.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(64u32);
	return ;
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie20109af4a20ddf2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v24: i32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v127: bool;
	let mut v136: R<1>;
	let mut v139: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	'b3: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v24 = 0i32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v34 = add_r(a2, splat(12u32 as u32));
		v36 = add64(splat64(v29 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
		v37 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v3, v34), 1);
		v40 = ceq_r(and_r(v37, splat(536870912u32 as u32)), splat(0u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			v44 = i7d343e2404df841b(cx, fp.wrapping_add(12288), v41, a0, a1, a2, a3, a4, a5, false);
			(v47, v48) = (v41, v44);
			break 'b3;
		} else {
			(v47, v48) = (v14, splat(v15 as u32));
			break 'b3;
		}
	}
	'b8: {
		v49 = bic_r(v3, v47);
		v50 = any(&v49);
		if v50 {
			v52 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v34), 1);
			v54 = and_r(R([{ let r = 0usize; vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
			v55 = add_r(a2, splat(4u32 as u32));
			v58 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v55), 1);
			v59 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(12288), v49, v31, v58);
			v61 = ceq_r(v59, splat(4294967295u32 as u32));
			v62 = and_r(v49, v61);
			v63 = bsl_r(v62, splat(0u32 as u32), v48);
			v64 = orr_r(v47, v62);
			v65 = bic_r(v49, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v72 = ceq_r(v54, splat(2u32 as u32));
					v73 = and_r(v65, v72);
					v74 = any(&v73);
					if v74 {
						v77 = i7d343e2404df841b(cx, fp.wrapping_add(12288), v73, a0, a1, a2, a3, a4, a5, true);
						v78 = bsl_r(v73, v77, v63);
						v79 = orr_r(v64, v73);
						(v82, v83) = (v79, v78);
						break 'b11;
					} else {
						(v82, v83) = (v64, v63);
						break 'b11;
					}
				}
				v84 = bic_r(v65, v82);
				v85 = any(&v84);
				if v85 {
					'b16: {
						v87 = i7d343e2404df841b(cx, fp.wrapping_add(12288), v84, a0, a1, a2, a3, a4, a5, false);
						if a3 {
							v90 = cgt_r(v87, splat(0u32 as u32));
							v93 = v90;
							break 'b16;
						} else {
							v93 = splat(if a3 { u32::MAX } else { 0 });
							break 'b16;
						}
					}
					'b19: {
						v94 = v93;
						v95 = bic_r(v84, v94);
						v96 = any(&v95);
						if v96 {
							v98 = i3a3319076a2c15db(cx, fp.wrapping_add(12288), v95, a0, a1, a2);
							v100 = bsl_r(v95, ceq_r(v98, R([vdupq_n_u32(0); 1])), v93);
							v103 = v100;
							break 'b19;
						} else {
							v103 = v93;
							break 'b19;
						}
					}
					v104 = v103;
					v105 = and_r(v84, v104);
					v106 = bsl_r(v105, v87, v83);
					v107 = orr_r(v82, v105);
					v108 = bic_r(v84, v107);
					v109 = any(&v108);
					if v109 {
						'b26: {
							v112 = ceq_r(v54, splat(4u32 as u32));
							v113 = and_r(v108, v112);
							v114 = bic_r(v108, v112);
							v115 = any(&v113);
							if v115 {
								'b27: {
									v118 = i5e5f1ab7c943f812(cx, fp.wrapping_add(12288), v113, a0, a1, v59, 1u32, (1i64 as i32));
									v119 = ide2ee5f741c13cc5(cx, fp.wrapping_add(12288), v113, a0, a1, a2, v59, v118, 4294967295u32, 4294967295u32);
									v120 = ceq_r(v119, R([vdupq_n_u32(0); 1]));
									v121 = v120;
									v122 = and_r(v113, v121);
									v123 = any(&v122);
									if v123 {
										v129 = i5e5f1ab7c943f812(cx, fp.wrapping_add(12288), v122, a0, a1, v59, 0u32, (1i64 as i32));
										v130 = ide2ee5f741c13cc5(cx, fp.wrapping_add(12288), v122, a0, a1, a2, v59, v129, 4294967295u32, 4294967295u32);
										v132 = bsl_r(v122, ceq_r(v130, R([vdupq_n_u32(0); 1])), v120);
										v135 = v132;
										break 'b27;
									} else {
										v135 = v120;
										break 'b27;
									}
								}
								v136 = and_r(v135, splat(1));
								v126 = v136;
								break 'b26;
							} else {
								v126 = splat(v24 as u32);
								break 'b26;
							}
						}
						'b30: {
							v127 = any(&v114);
							if v127 {
								v139 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), a1), splat(2u32 as u32))));
								v146 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v114, v143), 1);
								v148 = i6ecc327aca2e85f6(cx, fp.wrapping_add(12288), v114, a0, a1, v59, v54, v146);
								v149 = ide2ee5f741c13cc5(cx, fp.wrapping_add(12288), v114, a0, a1, a2, v59, v148, 4294967295u32, 4294967295u32);
								v152 = bsl_r(v114, and_r(ceq_r(v149, R([vdupq_n_u32(0); 1])), splat(1)), v126);
								v155 = v152;
								break 'b30;
							} else {
								v155 = v126;
								break 'b30;
							}
						}
						'b33: {
							v157 = cne_r(v155, R([vdupq_n_u32(0); 1]));
							v158 = and_r(v108, v157);
							v159 = bic_r(v108, v157);
							v160 = any(&v158);
							if v160 {
								v162 = ie76ec5c71715b1e7(cx, fp.wrapping_add(12288), v158, a0, a1, a2, splat(2147483647u32 as u32), splat((1i64 as i32) as u32), a4, a5, v87);
								v165 = v162;
								break 'b33;
							} else {
								v165 = splat(v15 as u32);
								break 'b33;
							}
						}
						v167 = bsl_r(v108, bsl_r(v159, v87, v165), v106);
						v69 = v167;
						break 'b8;
					} else {
						v69 = v106;
						break 'b8;
					}
				} else {
					v69 = v83;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = v48;
			break 'b8;
		}
	}
	return v69;
}

/// `ch_reads_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie20bd39827575ddb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	'b5: {
		v2 = k;
		v5 = (l64(a0)[first(&v2) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v2, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u32(add64(a0, splat64(424u64 as u64)), v2);
			v14 = eq64(a1, cat_w(v12, R([vdupq_n_u32(0); 1])));
			v15 = v14;
			v16 = bic_r(v2, v15);
			v17 = any(&v16);
			if v17 {
				v24 = lda_u32(add64(a0, splat64(428u64 as u64)), v16);
				v27 = bsl_r(v16, eq64(a1, cat_w(v24, R([vdupq_n_u32(0); 1]))), v14);
				v21 = v27;
				break 'b5;
			} else {
				v21 = v14;
				break 'b5;
			}
		} else {
			v19 = i4503aac9f6d6299e(cx, fp.wrapping_add(0), v2, v5, a1);
			v21 = v19;
			break 'b5;
		}
	}
	return v21;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2244b17aca2272c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v16: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v29: u8;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		if ((a1 >= a2)) {
			v16 = a1;
			break 'b3;
		} else {
			'b6: {
				v13 = a2.wrapping_sub(a1);
				if ((a3 < v13)) {
					v20 = a3;
					break 'b6;
				} else {
					v20 = v13;
					break 'b6;
				}
			}
			'b10: {
				v21 = a1.wrapping_add(v20);
				if ((a1 < v21)) {
					(v24, v25, v26) = (a1, v5, v9);
					'l9: loop {
						'b13: {
							v29 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v29 as u32)) >= 128u32)) {
								v40 = orr_r(v25, v0);
								(v43, v44) = (v40, 4294967295u32);
								break 'b13;
							} else {
								(v43, v44) = (v25, v26);
								break 'b13;
							}
						}
						v45 = bic_r(v0, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v24.wrapping_add(1u32);
							if v46 {
								if ((v48 < v21)) {
									(v24, v25, v26) = (v48, v43, v44);
									continue 'l9;
								} else {
									(v33, v34) = (v43, v44);
									break 'b10;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b10;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b10;
						}
					}
				} else {
					(v33, v34) = (v5, v9);
					break 'b10;
				}
			}
			v35 = bic_r(v0, v33);
			v36 = if any(&v35) { v21 } else { v34 };
			v16 = v36;
			break 'b3;
		}
	}
	return v16;
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie24e8b246041f3de(cx: Cx) {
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
	i6e39562f8b2c067f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie25aa3983a5711fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i69bb0c54529c180e(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i69bb0c54529c180e(cx, fp.wrapping_add(26112), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = v24;
			break 'b3;
		}
	}
	return v36;
}

/// `ch_shared`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie26cb18b3f8d8aa6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v30: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v30 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(7936), 384);
			v22 = fla((fp as u64).wrapping_add(20224), 384);
			v23 = (fp as u64).wrapping_add(20224);
			v24 = (fp as u64).wrapping_add(65536);
			i494d6f761e93c99b(cx, fp.wrapping_add(33792), v2, a0, v17, 0u32, a1, 1u32, a2, v23.wrapping_sub(v24));
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(20224), &v2, 384);
			v28 = id8de6f534f9a2dfd(cx, fp.wrapping_add(33792), v2, v21);
			(v32, v33, v34, v35) = (v2, v28, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = i5784cd38968006d9(cx, fp.wrapping_add(33792), v45, a0, splat(v17 as u32), v33, splat(2u32 as u32));
								v50 = ne64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = i5784cd38968006d9(cx, fp.wrapping_add(33792), v52, a0, splat(v17 as u32), v33, splat(5u32 as u32));
									v57 = fla((fp as u64).wrapping_add(32768), 8);
									v58 = ibb7634d6a62eb981(cx, fp.wrapping_add(33792), v52, splat64(a0 as u64), a1, v56, v57);
									v60 = bsl_r(v52, ceq_r(v58, splat(1u32 as u32)), v50);
									v63 = v60;
									break 'b12;
								} else {
									v63 = v50;
									break 'b12;
								}
							}
							v64 = v63;
							v65 = and_r(v45, v64);
							v66 = fla((fp as u64).wrapping_add(32768), 8);
							v67 = ld64n((fp as u64).wrapping_add(32768) as u64);
							v70 = and_r(v63, eq64(v67, a4));
							v71 = and_r(v45, v70);
							v72 = bsl_r(v71, splat(if true { u32::MAX } else { 0 }), v34);
							v73 = orr_r(v35, v71);
							v74 = bic_r(v45, v73);
							v75 = any(&v74);
							if v75 {
								v77 = id8de6f534f9a2dfd(cx, fp.wrapping_add(33792), v74, v21);
								(v32, v33, v34, v35) = (v74, v77, v72, v73);
								continue 'l4;
							} else {
								(v38, v39) = (v73, v72);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v2, v38);
				v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `wv_cemit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2797f7f427ed83c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: bool, a5: R<1>, a6: R<1>, a7: R<1>, a8: R<2>, a9: R<1>, a10: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	'b5: {
		v0 = k;
		v18 = (l64(a0)[first(&v0) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = (l64(a8)[first(&v0) & 15] as u64);
		v24 = eq64(a8, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			if ((!a4)) {
				v35 = id4ee874fa72e3c6b(cx, fp.wrapping_add(12800), v0, a0, a1, a2, a5, a6, a8, a9, a10);
				v33 = v35;
				break 'b5;
			} else {
				'b8: {
					v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
					v42 = lda_u32_o(add64(v38, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
					v43 = sub_r(v42, splat(1u32 as u32));
					v44 = i664fef8daf8de6d5(cx, fp.wrapping_add(12800), v0, a0, a1, a2, v43);
					v45 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
					v46 = v45;
					v47 = bic_r(v0, v46);
					v48 = any(&v47);
					if v48 {
						v51 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v52 = ic698424aa157fd1d(cx, fp.wrapping_add(12800), v47, a0, v51, a3, a7, a5, v43);
						v53 = ifd872ef8d990a5a2(cx, fp.wrapping_add(12800), v47, a0, a1, a2, v43);
						v55 = bsl_r(v47, eq64(v52, v53), v45);
						v58 = v55;
						break 'b8;
					} else {
						v58 = v45;
						break 'b8;
					}
				}
				'b11: {
					v59 = v58;
					v60 = and_r(v0, v59);
					v61 = any(&v60);
					if v61 {
						v63 = id4ee874fa72e3c6b(cx, fp.wrapping_add(12800), v60, a0, a1, a2, a5, a6, a8, a9, a10);
						v64 = bsl_r(v60, v63, a10);
						v67 = v64;
						break 'b11;
					} else {
						v67 = a10;
						break 'b11;
					}
				}
				'b14: {
					v68 = i3a54c2f6446ae0c1(cx, fp.wrapping_add(12800), v0, a0, a1, a2);
					v69 = v68;
					v70 = and_r(v0, v69);
					v71 = any(&v70);
					if v71 {
						v74 = i80816d4a2262e308(cx, fp.wrapping_add(12800), v70, a0, a1, a3, splat(2u32 as u32), sub_r(R([vdupq_n_u32(0); 1]), a6));
						v75 = i3b85816fdf1f531e(cx, fp.wrapping_add(12800), v70, a0, a1, a2, a3, v74, a7, a5);
						v77 = bsl_r(v70, ceq_r(v75, R([vdupq_n_u32(0); 1])), v68);
						v80 = v77;
						break 'b14;
					} else {
						v80 = v68;
						break 'b14;
					}
				}
				v81 = v80;
				v82 = and_r(v0, v81);
				v83 = any(&v82);
				if v83 {
					v85 = orr_r(a5, splat(1073741824u32 as u32));
					v87 = id4ee874fa72e3c6b(cx, fp.wrapping_add(12800), v82, a0, a1, a2, v85, sub_r(R([vdupq_n_u32(0); 1]), a6), a8, a9, v67);
					v88 = bsl_r(v82, v87, v67);
					v33 = v88;
					break 'b5;
				} else {
					v33 = v67;
					break 'b5;
				}
			}
		} else {
			v31 = i641b1b5df66c7489(cx, fp.wrapping_add(0), v0, v18, a1, a2, a3, a4, a5, a6, a7, v22, a9, a10);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `ch_derived`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2bacb35416745af(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v12: bool;
	let mut v14: u32;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v32: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v30: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v14 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v15 = (v14 == 4294967295u32);
		if v15 {
			v19 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b6: {
				if v15 {
					v32 = 0u32;
					break 'b6;
				} else {
					v22 = (fp as u64).wrapping_add(14080);
					v23 = (fp as u64).wrapping_add(26112);
					ia4a1aba8766a849a(cx, fp.wrapping_add(17408), v2, a0, v14, v22.wrapping_sub(v23));
					v26 = fla((fp as u64).wrapping_add(14080), 80);
					v27 = (l64(v26)[first(&v2) & 15] as u64);
					core::ptr::copy((v27 as u64) as *const u8, (v22 as u64) as *mut u8, 80);
					v30 = (((v22.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v32 = v30;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v32)) {
					(v35, v36, v37, v38) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v7);
					'l9: loop {
						'b13: {
							v39 = i802c26e3360b0289(cx, fp.wrapping_add(8192), v35, a0, v14, v36);
							v40 = v39;
							v41 = and_r(v35, v40);
							v42 = any(&v41);
							if v42 {
								v51 = i50f9b62a55cfc998(cx, fp.wrapping_add(8192), v41, a0, v14, v36, 2u32);
								v53 = bsl_r(v41, eq64(v51, a1), v39);
								v56 = v53;
								break 'b13;
							} else {
								v56 = v39;
								break 'b13;
							}
						}
						v57 = v56;
						v58 = and_r(v35, v57);
						v59 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v37);
						v60 = orr_r(v38, v58);
						v61 = bic_r(v35, v60);
						v62 = any(&v61);
						if v62 {
							v64 = v36.wrapping_add(1u32);
							if v62 {
								if ((v64 < v32)) {
									(v35, v36, v37, v38) = (v61, v64, v59, v60);
									continue 'l9;
								} else {
									(v44, v45) = (v60, v59);
									break 'b10;
								}
							} else {
								(v44, v45) = (v60, v59);
								break 'b10;
							}
						} else {
							(v44, v45) = (v60, v59);
							break 'b10;
						}
					}
				} else {
					(v44, v45) = (v7, splat(if v12 { u32::MAX } else { 0 }));
					break 'b10;
				}
			}
			v46 = bic_r(v2, v44);
			v47 = bsl_r(v46, splat(if false { u32::MAX } else { 0 }), v45);
			v19 = v47;
			break 'b3;
		}
	}
	return v19;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2d17cc0816dfafa(cx: Cx) {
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
	i173cf6a9fd3ec3db(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_window_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2e8c7ad94f95c8b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i87057725da760e23(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2f4059be6f3085e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v79: R<2>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v70: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v129: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v19 = 0u32;
	v20 = lda_u64(a0, v3);
	v21 = add64(a0, splat64(8u64 as u64));
	v22 = lda_u32(v21, v3);
	v26 = lda_u32_o(add64(v20, cat_w(add_r(v22, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v27 = lda_u64(a0, v3);
	v28 = lda_u32(v21, v3);
	v32 = lda_u32_o(add64(v27, cat_w(add_r(v28, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v33 = add_r(v26, v32);
	v34 = lda_u64(a0, v3);
	v35 = lda_u32(v21, v3);
	v39 = lda_u32_o(add64(v34, cat_w(add_r(v35, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v40 = lda_u32(v21, v3);
	v41 = add_r(v40, splat(80u32 as u32));
	v44 = cat_w(and_r(v41, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v45 = lda_u64(a0, v3);
	v48 = lda_u32_o(add64(v45, cat_w(v41, R([vdupq_n_u32(0); 1]))), v3);
	v52 = lo::<1, 2>(add64(v44, mul64(sx64(v48), splat64((8i64 as i64) as u64))));
	v54 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v55 = cat_w(v39, R([vdupq_n_u32(0); 1]));
	v56 = add64(v55, splat64(1u64 as u64));
	v59 = cat_w(and_r((lo::<1, 2>(a2)), v39), R([vdupq_n_u32(0); 1]));
	(v61, v62, v63, v64, v65) = (v3, 0u64, v59, splat(v19 as u32), v8);
	'l1: loop {
		'b6: {
			v66 = any(&v61);
			if v66 {
				v74 = lt64(splat64(v62 as u64), v56);
				v75 = and_r(v61, v74);
				v76 = any(&v75);
				if v76 {
					'b11: {
						v79 = lda_u64(a0, v75);
						v82 = add_r(v52, mul_r(splat(8u32 as u32), (lo::<1, 2>(v63))));
						v85 = lda_u32(add64(v79, cat_w(v82, R([vdupq_n_u32(0); 1]))), v75);
						v87 = ceq_r(v85, splat(0u32 as u32));
						v88 = and_r(v75, v87);
						v89 = bsl_r(v88, splat(4294967295u32 as u32), v64);
						v90 = orr_r(v65, v88);
						v91 = bic_r(v75, v90);
						v92 = any(&v91);
						if v92 {
							'b12: {
								v95 = sub_r(v85, splat(1u32 as u32));
								v96 = lda_u64(a0, v91);
								v100 = lda_u32(add64(v96, cat_w(add_r(v82, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v91);
								v101 = ceq_r(v100, v54);
								v103 = and_r(v101, cge_r(v95, v26));
								v105 = and_r(v103, clt_r(v95, v33));
								v106 = v105;
								v107 = and_r(v91, v106);
								v108 = any(&v107);
								if v108 {
									v117 = ic473fdb892770076(cx, fp.wrapping_add(4608), v107, a0, sub_r(v95, v26), a1);
									v118 = bsl_r(v107, v117, v105);
									v121 = v118;
									break 'b12;
								} else {
									v121 = v105;
									break 'b12;
								}
							}
							v122 = v121;
							v123 = and_r(v91, v122);
							v124 = bsl_r(v123, v95, v89);
							v125 = orr_r(v90, v123);
							(v111, v112) = (v125, v124);
							break 'b11;
						} else {
							(v111, v112) = (v90, v89);
							break 'b11;
						}
					}
					v113 = bic_r(v75, v111);
					v114 = any(&v113);
					if v114 {
						v127 = v62.wrapping_add(1u64);
						v129 = and_r(add64(v63, splat64(1u64 as u64)), v55);
						(v61, v62, v63, v64, v65) = (v113, v127, v129, v112, v111);
						continue 'l1;
					} else {
						(v68, v69) = (v111, v112);
						break 'b6;
					}
				} else {
					(v68, v69) = (v65, v64);
					break 'b6;
				}
			} else {
				(v68, v69) = (v65, v64);
				break 'b6;
			}
		}
		v70 = bic_r(v3, v68);
		return bsl_r(v70, splat(4294967295u32 as u32), v69);
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie346c07215ded2ae(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> u32 {
	let mut v0: R<1>;
	let mut v19: u32;
	let mut v24: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v0 = k;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v19 > 15u32)) {
			v24 = 15u32;
			break 'b3;
		} else {
			v24 = v19;
			break 'b3;
		}
	}
	'b6: {
		v28 = i75facd77699aae80(cx, fp.wrapping_add(5120), v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v24)).wrapping_add(a4), 1u32);
		v29 = (v28 as u32);
		if ((v29 != 255u32)) {
			v35 = v29;
			break 'b6;
		} else {
			v33 = ic2c7954034a1444b(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a6, a7);
			v35 = v33;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_tuple`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie37bba28a353b905(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64) {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u64;
	v0 = k;
	v11 = (fp as u64).wrapping_add(45568);
	v12 = (fp as u64).wrapping_add(84480);
	i7d94e0df66a93b9e(cx, fp.wrapping_add(65024), v0, a0, a1, a4, a6, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v11.wrapping_sub(v12));
	v15 = (fp as u64).wrapping_add(8704);
	core::ptr::copy((v11 as u64) as *const u8, (v15 as u64) as *mut u8, 296);
	v17 = (fp as u64).wrapping_add(8984);
	(((v17 as u64)) as *mut u64).write_unaligned(a2);
	v19 = (fp as u64).wrapping_add(8992);
	(((v19 as u64)) as *mut u64).write_unaligned(a3);
	v21 = (fp as u64).wrapping_add(27648);
	v22 = a7.wrapping_add(v21);
	core::ptr::copy((v15 as u64) as *const u8, (v22 as u64) as *mut u8, 296);
	return ;
}

/// `sk_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie39677092589595f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v84: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v116: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v158: R<1>;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v154: bool;
	let mut v162: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v210: R<2>;
	let mut v219: R<1>;
	let mut v220: u64;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v225: bool;
	let mut v217: bool;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v193: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v443: R<2>;
	let mut v448: R<1>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v292: R<1>;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v298: bool;
	let mut v290: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v361: R<1>;
	let mut v362: u64;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v342: u64;
	let mut v366: bool;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v274: u64;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v424: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v409: u64;
	'b5: {
		v8 = k;
		v24 = (l64(a0)[first(&v8) & 15] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = (l64(a3)[first(&v8) & 15] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v8, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((fp as u64).wrapping_add(1024), 24);
			stj_u64(v8, a0, |j| (((fp as u64).wrapping_add(1024)).wrapping_add(j as u64 * 24)) as *mut u8);
			v37 = fla((fp as u64).wrapping_add(1032), 24);
			stj_u32(v8, a1, |j| (((fp as u64).wrapping_add(1032)).wrapping_add(j as u64 * 24)) as *mut u8);
			v39 = fla((fp as u64).wrapping_add(1036), 24);
			stj_u32(v8, a2, |j| (((fp as u64).wrapping_add(1036)).wrapping_add(j as u64 * 24)) as *mut u8);
			v41 = fla((fp as u64).wrapping_add(1040), 24);
			stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1040)).wrapping_add(j as u64 * 24)) as *mut u8);
			v43 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(5632), v8, v35);
			v46 = cne_r(v43, splat(1u32 as u32));
			v47 = and_r(v8, v46);
			v48 = bic_r(v8, v47);
			v49 = any(&v48);
			if v49 {
				'b9: {
					v55 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(5632), v48, v35);
					v56 = v55;
					v57 = i954aa980acc44301(cx, fp.wrapping_add(5632), v48, v35);
					if v49 {
						(v60, v61, v62) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
						'l8: loop {
							v63 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(5632), v48, v35);
							v64 = v63;
							v66 = cgt_r(v64, splat(40u32 as u32));
							v67 = bic_r(v48, v66);
							v72 = add64(v60, bsl_w(v67, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v64), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
							v74 = ceq_r(v64, splat(0u32 as u32));
							v75 = bic_r(v48, v74);
							v77 = add_r(v61, bsl_r(v75, splat(0u32 as u32), splat(1u32 as u32)));
							if v49 {
								v84 = v62.wrapping_add(1u32);
								if v49 {
									if ((v84 < 256u32)) {
										(v60, v61, v62) = (v72, v77, v84);
										continue 'l8;
									} else {
										(v79, v80) = (v72, v77);
										break 'b9;
									}
								} else {
									(v79, v80) = (v72, v77);
									break 'b9;
								}
							} else {
								(v79, v80) = (v72, v77);
								break 'b9;
							}
						}
					} else {
						(v79, v80) = (splat64(0u64 as u64), splat(0u32 as u32));
						break 'b9;
					}
				}
				'b17: {
					if v49 {
						(v92, v93) = (splat64(0u64 as u64), 0u32);
						'l16: loop {
							v94 = i954aa980acc44301(cx, fp.wrapping_add(5632), v48, v35);
							v96 = shr64(v94, (1u64 as u32) % 64);
							v102 = sx64((lo::<1, 2>(eor_r(v96, sub64(R([vdupq_n_u32(0); 2]), and_r(v94, splat64(1u64 as u64)))))));
							v104 = lt64s(v102, splat64((0i64 as i64) as u64));
							v105 = bic_r(v48, v104);
							v108 = bsl_w(v105, v102, sub64(R([vdupq_n_u32(0); 2]), v102));
							v110 = add64(v92, mul64(v108, v108));
							v112 = lt64(v110, v92);
							v113 = bic_r(v48, v112);
							v114 = bsl_w(v113, v110, splat64(18446744073709551615u64 as u64));
							if v49 {
								v128 = v93.wrapping_add(1u32);
								if v49 {
									if ((v128 < 256u32)) {
										(v92, v93) = (v114, v128);
										continue 'l16;
									} else {
										v116 = v114;
										break 'b17;
									}
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = splat64(0u64 as u64);
						break 'b17;
					}
				}
				v117 = i954aa980acc44301(cx, fp.wrapping_add(5632), v48, v35);
				v118 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 1]));
				v121 = and_r(v48, v120);
				v122 = orr_r(v47, v121);
				v123 = bic_r(v48, v122);
				v124 = any(&v123);
				if v124 {
					'b32: {
						v137 = ceq_r(v56, splat(0u32 as u32));
						v138 = and_r(v123, v137);
						v139 = bic_r(v123, v137);
						v140 = any(&v138);
						if v140 {
							v144 = lt64(splat64(64u64 as u64), v117);
							v145 = and_r(v138, v144);
							v146 = orr_r(v122, v145);
							v147 = bic_r(v138, v146);
							v148 = any(&v147);
							if v148 {
								(v158, v159, v160, v161) = (v147, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
								'l33: loop {
									v162 = any(&v158);
									if v162 {
										v164 = lt64(splat64(v159 as u64), v117);
										v165 = v164;
										v166 = and_r(v158, v165);
										v167 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v169 = and_r(v164, v167);
										v170 = and_r(v158, v169);
										v171 = any(&v170);
										if v171 {
											v174 = i954aa980acc44301(cx, fp.wrapping_add(5632), v170, v35);
											v175 = i954aa980acc44301(cx, fp.wrapping_add(5632), v170, v35);
											v178 = lt64s(splat64((0i64 as i64) as u64), v175);
											v179 = bic_r(v170, v178);
											v181 = cat_w(bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
											v185 = bsl_w(v170, add64(v160, v181), v160);
											v188 = bsl_w(v170, add64(v161, mul64(v175, v175)), v161);
											v189 = bic_r(v170, v146);
											v190 = any(&v189);
											if v190 {
												v193 = v159.wrapping_add(1u64);
												(v158, v159, v160, v161) = (v189, v193, v185, v188);
												continue 'l33;
											} else {
												(v151, v152, v153) = (v146, v188, v185);
												break 'b32;
											}
										} else {
											(v151, v152, v153) = (v146, v161, v160);
											break 'b32;
										}
									} else {
										(v151, v152, v153) = (v146, v161, v160);
										break 'b32;
									}
								}
							} else {
								(v151, v152, v153) = (v146, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
								break 'b32;
							}
						} else {
							(v151, v152, v153) = (v122, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b32;
						}
					}
					'b40: {
						v154 = any(&v139);
						if v154 {
							'b44: {
								v197 = ceq_r(v56, splat(1u32 as u32));
								v198 = and_r(v139, v197);
								v199 = bic_r(v139, v197);
								v200 = any(&v198);
								if v200 {
									v210 = i954aa980acc44301(cx, fp.wrapping_add(5632), v198, v35);
									(v219, v220, v221, v222, v223, v224) = (v198, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v151, v152);
									'l43: loop {
										'b57: {
											v225 = any(&v219);
											if v225 {
												v234 = lt64(splat64(v220 as u64), v117);
												v235 = v234;
												v236 = and_r(v219, v235);
												v237 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v239 = and_r(v234, v237);
												v240 = and_r(v219, v239);
												v241 = any(&v240);
												if v241 {
													'b64: {
														v244 = i954aa980acc44301(cx, fp.wrapping_add(5632), v240, v35);
														v245 = (v220 > 0u64);
														if v245 {
															v249 = bsl_r(v240, eq64(v244, splat64(0u64 as u64)), splat(if v245 { u32::MAX } else { 0 }));
															v252 = v249;
															break 'b64;
														} else {
															v252 = splat(if v245 { u32::MAX } else { 0 });
															break 'b64;
														}
													}
													'b76: {
														v256 = orr_r(v252, ge64(v244, sub64(splat64(4096u64 as u64), v221)));
														v257 = and_r(v240, v256);
														v258 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v222);
														v259 = orr_r(v223, v257);
														v260 = bic_r(v240, v259);
														v261 = any(&v260);
														if v261 {
															v264 = bsl_w(v260, add64(v221, v244), v221);
															v265 = i954aa980acc44301(cx, fp.wrapping_add(5632), v260, v35);
															v268 = bsl_w(v260, add64(v224, mul64(v265, v265)), v224);
															(v271, v272) = (v264, v268);
															break 'b76;
														} else {
															(v271, v272) = (v221, v224);
															break 'b76;
														}
													}
													if v261 {
														v274 = v220.wrapping_add(1u64);
														(v219, v220, v221, v222, v223, v224) = (v260, v274, v271, v258, v259, v272);
														continue 'l43;
													} else {
														(v227, v228, v229) = (v259, v258, v272);
														break 'b57;
													}
												} else {
													(v227, v228, v229) = (v223, v222, v224);
													break 'b57;
												}
											} else {
												(v227, v228, v229) = (v223, v222, v224);
												break 'b57;
											}
										}
										v230 = bic_r(v198, v227);
										v232 = bsl_w(v230, v117, v153);
										(v213, v214, v215, v216) = (v228, v227, v232, v229);
										break 'b44;
									}
								} else {
									(v213, v214, v215, v216) = (splat(if false { u32::MAX } else { 0 }), v151, v153, v152);
									break 'b44;
								}
							}
							v217 = any(&v199);
							if v217 {
								'b63: {
									v278 = ceq_r(v56, splat(2u32 as u32));
									v279 = and_r(v199, v278);
									v280 = bic_r(v199, v278);
									v281 = any(&v279);
									if v281 {
										(v292, v293, v294, v295, v296, v297) = (v279, 0u64, v213, v214, v215, v216);
										'l62: loop {
											'b73: {
												v298 = any(&v292);
												if v298 {
													v311 = lt64(splat64(v293 as u64), v117);
													v312 = v311;
													v313 = and_r(v292, v312);
													v314 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v316 = and_r(v311, v314);
													v317 = and_r(v292, v316);
													v318 = any(&v317);
													if v318 {
														v321 = i954aa980acc44301(cx, fp.wrapping_add(5632), v317, v35);
														v322 = i954aa980acc44301(cx, fp.wrapping_add(5632), v317, v35);
														v324 = ge64(v321, splat64(4294967296u64 as u64));
														v325 = and_r(v317, v324);
														v326 = bsl_r(v325, splat(if false { u32::MAX } else { 0 }), v294);
														v327 = orr_r(v295, v325);
														v328 = bic_r(v317, v327);
														v330 = lt64(splat64(0u64 as u64), v322);
														v331 = and_r(v328, v330);
														v335 = bsl_w(v331, add64(v296, splat64(1u64 as u64)), v296);
														v338 = bsl_w(v331, add64(v297, mul64(v322, v322)), v297);
														v339 = any(&v328);
														if v339 {
															v342 = v293.wrapping_add(1u64);
															(v292, v293, v294, v295, v296, v297) = (v328, v342, v326, v327, v335, v338);
															continue 'l62;
														} else {
															(v300, v301, v302, v303) = (v327, v326, v335, v338);
															break 'b73;
														}
													} else {
														(v300, v301, v302, v303) = (v295, v294, v296, v297);
														break 'b73;
													}
												} else {
													(v300, v301, v302, v303) = (v295, v294, v296, v297);
													break 'b73;
												}
											}
											v304 = bic_r(v279, v300);
											v306 = lt64(splat64(1024u64 as u64), v117);
											v307 = and_r(v304, v306);
											v308 = bsl_r(v307, splat(if false { u32::MAX } else { 0 }), v301);
											v309 = orr_r(v300, v307);
											(v286, v287, v288, v289) = (v308, v309, v302, v303);
											break 'b63;
										}
									} else {
										(v286, v287, v288, v289) = (v213, v214, v215, v216);
										break 'b63;
									}
								}
								v290 = any(&v280);
								if v290 {
									'b80: {
										v346 = ceq_r(v56, splat(3u32 as u32));
										v347 = and_r(v280, v346);
										v348 = bic_r(v280, v346);
										v349 = any(&v347);
										if v349 {
											(v361, v362, v363, v364, v365) = (v347, 0u64, splat64(0u64 as u64), v286, v287);
											'l79: loop {
												'b87: {
													v366 = any(&v361);
													if v366 {
														v373 = lt64(splat64(v362 as u64), v117);
														v374 = v373;
														v375 = and_r(v361, v374);
														v376 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
														v378 = and_r(v373, v376);
														v379 = and_r(v361, v378);
														v380 = any(&v379);
														if v380 {
															'b92: {
																v383 = i954aa980acc44301(cx, fp.wrapping_add(5632), v379, v35);
																v384 = (v362 > 0u64);
																if v384 {
																	v388 = bsl_r(v379, eq64(v383, splat64(0u64 as u64)), splat(if v384 { u32::MAX } else { 0 }));
																	v391 = v388;
																	break 'b92;
																} else {
																	v391 = splat(if v384 { u32::MAX } else { 0 });
																	break 'b92;
																}
															}
															'b95: {
																v395 = orr_r(v391, ge64(v383, sub64(splat64(8192u64 as u64), v363)));
																v396 = and_r(v379, v395);
																v397 = bsl_r(v396, splat(if false { u32::MAX } else { 0 }), v364);
																v398 = orr_r(v365, v396);
																v399 = bic_r(v379, v398);
																v400 = any(&v399);
																if v400 {
																	v403 = bsl_w(v399, add64(v363, v383), v363);
																	v404 = i954aa980acc44301(cx, fp.wrapping_add(5632), v399, v35);
																	v407 = v403;
																	break 'b95;
																} else {
																	v407 = v363;
																	break 'b95;
																}
															}
															if v400 {
																v409 = v362.wrapping_add(1u64);
																(v361, v362, v363, v364, v365) = (v399, v409, v407, v397, v398);
																continue 'l79;
															} else {
																(v368, v369) = (v398, v397);
																break 'b87;
															}
														} else {
															(v368, v369) = (v365, v364);
															break 'b87;
														}
													} else {
														(v368, v369) = (v365, v364);
														break 'b87;
													}
												}
												v370 = bic_r(v347, v368);
												v371 = any(&v370);
												if v371 {
													v412 = i1f5a99f493794a90(cx, fp.wrapping_add(5632), v370, v79, v80, v57);
													v414 = bsl_w(v370, v412, v288);
													v415 = ibf4c80cc9448a805(cx, fp.wrapping_add(5632), v370, v57, v57);
													v417 = lt64(v116, v57);
													v418 = bic_r(v370, v417);
													v420 = lt64(v415, v116);
													v421 = bic_r(v418, v420);
													v424 = bsl_w(v370, bsl_w(v418, bsl_w(v421, v116, v415), v57), v289);
													(v354, v355, v356, v357) = (v369, v368, v414, v424);
													break 'b80;
												} else {
													(v354, v355, v356, v357) = (v369, v368, v288, v289);
													break 'b80;
												}
											}
										} else {
											(v354, v355, v356, v357) = (v286, v287, v288, v289);
											break 'b80;
										}
									}
									v358 = bsl_r(v348, splat(if false { u32::MAX } else { 0 }), v354);
									v359 = orr_r(v355, v348);
									(v203, v204, v205, v206) = (v359, v358, v356, v357);
									break 'b40;
								} else {
									(v203, v204, v205, v206) = (v287, v286, v288, v289);
									break 'b40;
								}
							} else {
								(v203, v204, v205, v206) = (v214, v213, v215, v216);
								break 'b40;
							}
						} else {
							(v203, v204, v205, v206) = (v151, splat(if false { u32::MAX } else { 0 }), v153, v152);
							break 'b40;
						}
					}
					v207 = bic_r(v123, v203);
					v208 = any(&v207);
					if v208 {
						v427 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v428 = ceq_r(v427, R([vdupq_n_u32(0); 1]));
						v429 = v428;
						v430 = bic_r(v207, v429);
						v431 = ld_u32(((fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
						v434 = orr_r(v428, cne_r(v431, a2));
						v435 = and_r(v207, v434);
						v436 = bsl_r(v435, splat(if false { u32::MAX } else { 0 }), v204);
						v437 = orr_r(v203, v435);
						v438 = bic_r(v207, v437);
						v439 = any(&v438);
						if v439 {
							sta_u64(a3, v438, v57);
							v443 = add64(a3, splat64(8u64 as u64));
							sta_u64(v443, v438, v205);
							sta_u64(add64(a3, splat64(16u64 as u64)), v438, v206);
							v448 = bsl_r(v438, splat(if true { u32::MAX } else { 0 }), v436);
							v53 = v448;
							break 'b5;
						} else {
							v53 = v436;
							break 'b5;
						}
					} else {
						v53 = v204;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = ia00020023650b601(cx, fp.wrapping_add(0), v8, v24, a1, a2, v28);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `wv_holds`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3c18c28c1ef26f1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	'b5: {
		v2 = k;
		v17 = lda_u64_o(add64(a0, splat64(176u64 as u64)), v2);
		v19 = id59a9f848c27ac2f(cx, fp.wrapping_add(12288), v2, a0, a1, a2, a3, add_r(a4, splat(32u32 as u32)));
		v21 = id59a9f848c27ac2f(cx, fp.wrapping_add(12288), v2, a0, a1, a2, a3, add_r(a4, splat(48u32 as u32)));
		v25 = lda_u32_o(add64(v17, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v26 = and_r(v25, splat(255u32 as u32));
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = eq64(v19, v21);
		v31 = bic_r(v2, v29);
		v32 = any(&v31);
		if v32 {
			v35 = ceq_r(v26, splat(1u32 as u32));
			v36 = and_r(v31, v35);
			v38 = bsl_r(v36, ne64(v19, v21), v30);
			v39 = orr_r(v29, v36);
			v40 = bic_r(v31, v39);
			v41 = any(&v40);
			if v41 {
				v47 = ceq_r(v26, splat(2u32 as u32));
				v48 = and_r(v40, v47);
				v50 = bsl_r(v48, lt64s(v19, v21), v38);
				v51 = orr_r(v39, v48);
				v52 = bic_r(v40, v51);
				v53 = any(&v52);
				if v53 {
					v57 = ceq_r(v26, splat(3u32 as u32));
					v58 = and_r(v52, v57);
					v60 = bsl_r(v58, ge64s(v21, v19), v50);
					v61 = orr_r(v51, v58);
					v62 = bic_r(v52, v61);
					v64 = ceq_r(v26, splat(4u32 as u32));
					v65 = and_r(v62, v64);
					v67 = bsl_r(v65, lt64s(v21, v19), v60);
					v68 = orr_r(v61, v65);
					v69 = bic_r(v62, v68);
					v71 = bsl_r(v69, ge64s(v19, v21), v67);
					v44 = v71;
					break 'b5;
				} else {
					v44 = v50;
					break 'b5;
				}
			} else {
				v44 = v38;
				break 'b5;
			}
		} else {
			v44 = v30;
			break 'b5;
		}
	}
	return v44;
}

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3c8b0e789859aa4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(52736);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(35840);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(32768), v2, v19, v16, v20.wrapping_sub(v21));
		v24 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v2, a0, v24);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v28 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v2, a0, v27);
		v29 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (fp as u64).wrapping_add(28928);
		v35 = (fp as u64).wrapping_add(46592);
		i20dd00b5b46c757e(cx, fp.wrapping_add(32768), v2, v28, v11, v33, v34.wrapping_sub(v35));
		v39 = (((v34.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v41 = (((v29 as u64)) as *const u64).read_unaligned();
		v43 = (((v41.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v43 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			if ((v39 != 0u32)) {
				v49 = 1u32;
				break 'b3;
			} else {
				v49 = 0u32;
				break 'b3;
			}
		}
	}
	return v49;
}

/// `merge_ixplaces_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3cc60e316a3b4be(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ic53f863639e32b9c(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie41821192160e1fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v30: u32;
	'b3: {
		v0 = k;
		v8 = ic0e826d052e7dd1c(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v12 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	'b6: {
		v19 = i46db7bad1e30204e(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		if ((v19 < v18)) {
			v24 = v18;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	'b9: {
		v25 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v24 < v25)) {
			v30 = v24;
			break 'b9;
		} else {
			v30 = v25;
			break 'b9;
		}
	}
	return v30;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4728be349c69a1c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v15: u32;
	let mut v16: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v15 = (((v8.wrapping_add(((v10.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v16 = i5bdd78d0de9940cf(cx, fp.wrapping_add(1536), v0, a0, v7, v15, a2);
	return v16;
}

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4ed2f1997a86d48(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `wave_semi_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5788cbda2ec1930(cx: Cx) {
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
	i2ea0669d9d57cad0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_negates_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie579eb6bc61ea3fa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v107: R<1>;
	let mut v109: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v24 = v18.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(a1)) as u64)));
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v30 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((v18.wrapping_add(((v30.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((v24 as u64)) as *const u32).read_unaligned();
		v40 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v35)) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = v40.wrapping_add(48u32);
		v45 = (((v18.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v45)) {
			(v48, v49, v50, v51, v52) = (v3, splat(v41 as u32), splat(if v17 { u32::MAX } else { 0 }), v7, 0u32);
			'l3: loop {
				'b9: {
					v53 = add_r(v49, splat(4u32 as u32));
					v56 = ld_u32(base_on(&v48, 0u64.wrapping_add((v18 as u64))), ix_on(v48, v53), 1);
					v57 = add_r(v49, splat(12u32 as u32));
					v60 = ld_u32(base_on(&v48, 0u64.wrapping_add((v18 as u64))), ix_on(v48, v57), 1);
					v63 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v60.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
					v66 = and_r(v63, ceq_r(and_r(v60, splat(255u32 as u32)), splat(255u32 as u32)));
					v67 = v66;
					v68 = and_r(v48, v67);
					v69 = any(&v68);
					if v69 {
						'b10: {
							v78 = ceq_r(v56, splat(v34 as u32));
							v79 = v78;
							v80 = bic_r(v68, v79);
							v81 = any(&v80);
							if v81 {
								v101 = (words1(v56)[first(&v80) & 15] as u32);
								v102 = iee4f1b04313f30f0(cx, fp.wrapping_add(3584), v80, a0, v101, v34, true);
								v103 = bsl_r(v80, v102, v78);
								v106 = v103;
								break 'b10;
							} else {
								v106 = v78;
								break 'b10;
							}
						}
						v107 = bsl_r(v68, v106, v66);
						v84 = v107;
						break 'b9;
					} else {
						v84 = v66;
						break 'b9;
					}
				}
				v85 = v84;
				v86 = and_r(v48, v85);
				v87 = bsl_r(v86, splat(if true { u32::MAX } else { 0 }), v50);
				v88 = orr_r(v51, v86);
				v89 = bic_r(v48, v88);
				v90 = add_r(v49, splat(8u32 as u32));
				v93 = ld_u32(base_on(&v89, 0u64.wrapping_add((v18 as u64))), ix_on(v89, v90), 1);
				v98 = bsl_r(v89, add_r(v49, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v93)))), v49);
				v99 = any(&v89);
				if v99 {
					v109 = v52.wrapping_add(1u32);
					if v99 {
						if ((v109 < v45)) {
							(v48, v49, v50, v51, v52) = (v89, v98, v87, v88, v109);
							continue 'l3;
						} else {
							(v71, v72) = (v88, v87);
							break 'b4;
						}
					} else {
						(v71, v72) = (v88, v87);
						break 'b4;
					}
				} else {
					(v71, v72) = (v88, v87);
					break 'b4;
				}
			}
		} else {
			(v71, v72) = (v7, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v73 = bic_r(v3, v71);
	return bsl_r(v73, splat(if false { u32::MAX } else { 0 }), v72);
}


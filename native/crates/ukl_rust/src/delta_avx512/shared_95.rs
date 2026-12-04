//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sk_clear`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibebb5cfbfea26198(cx: Cx, k: R<1>, a0: u64) {
	let mut v2: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `probe_past`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibeca95f0bc8a3209(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(352u64 as u64));
			v19 = lda_u32(v18, v0);
			v20 = cne_r(v19, splat(4294967295u32 as u32));
			v21 = v20;
			v22 = and_r(v0, v21);
			v23 = any(&v22);
			if v23 {
				v29 = lda_u32(v18, v22);
				v30 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v22, a1, a2, v29);
				v32 = lda_u64(add64(a0, splat64(360u64 as u64)), v22);
				v34 = bsl_r(v22, ge64s(v30, v32), v20);
				v27 = v34;
				break 'b5;
			} else {
				v27 = v20;
				break 'b5;
			}
		} else {
			v25 = i01a5e998021017de(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibeda627eeeb7aa4b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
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
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<1>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<1>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<1>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 37376);
	{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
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
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			v403 = clt_r(v92, splat(v401 as u32));
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words1(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf1e5c8b01e139a5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v11 = (l64(a0)[first(&v3)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
							v42 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a2, v25);
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v53 = bsl_r(v48, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26, v27) = (v48, v53, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = i60002ca486f7fd09(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `k0_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf20ab25b7321fa3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v7 = (cx.fp as u64 + 2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64 + 2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64 + 2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64 + 2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = i79e90bfb2fc83bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf24d3e233c77af5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	v15 = k;
	v53 = (l64(a3)[first(&v15)] as u64);
	v55 = eq64(a3, splat64(v53 as u64));
	v56 = bic_r(v15, v55);
	v57 = any(&v56);
	if v57 {
		v59 = (cx.fp as u64 + 7936);
		v60 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v62 = (cx.fp as u64 + 38400);
		{ let f = [(v62 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v60 as u64) as *mut u8, 176); }
		{ let f = [(v60 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v59 as u64) as *mut u8, 176); }
		v65 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v15, v67);
		v69 = bic_r(v15, v68);
		v70 = any(&v69);
		if v70 {
			'b7: {
				v74 = (words1(v65)[first(&v69)] as u32);
				v75 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a5, a3, v74);
				v77 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
				v82 = bsl_w(v69, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v65, v77), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v84 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
				v88 = bsl_w(v69, add64(splat64(a2 as u64), cat_w(mul_r(v65, v84), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v94 = mul64(cat_w(mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v96 = bsl_w(v69, add64(splat64(a4 as u64), v94), splat64(a4 as u64));
				v98 = bsl_w(v69, add64(splat64(a5 as u64), v94), splat64(a5 as u64));
				v101 = add_r(mul_r(sub_r(splat(a27 as u32), v75), splat(16u32 as u32)), a28);
				v102 = lda_u32(a3, v69);
				v107 = lda_u32(add64(v96, mul64(cat_w(add_r(splat(0u32 as u32), v102), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v69);
				v108 = cge_r(v101, v107);
				v109 = v108;
				v110 = bic_r(v69, v109);
				v111 = any(&v110);
				if v111 {
					v115 = lda_u32(add64(v98, splat64(360u64 as u64)), v110);
					v116 = cne_r(v115, splat(0u32 as u32));
					v117 = v116;
					v118 = bic_r(v110, v117);
					v120 = lda_u32(add64(v98, splat64(364u64 as u64)), v118);
					v123 = bsl_r(v110, orr_r(v116, cne_r(v120, splat(0u32 as u32))), v108);
					v126 = v123;
					break 'b7;
				} else {
					v126 = v108;
					break 'b7;
				}
			}
			v127 = v126;
			v128 = and_r(v69, v127);
			v129 = orr_r(v68, v128);
			v130 = bic_r(v69, v129);
			v131 = any(&v130);
			if v131 {
				'b12: {
					v134 = lda_u32(add64(v82, splat64(0u64 as u64)), v130);
					v135 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v130, v59, v134);
					v136 = lda_u64(v88, v130);
					v137 = add64(v135, splat64(336u64 as u64));
					v138 = lda_u64(v137, v130);
					v139 = eq64(v138, splat64(0u64 as u64));
					v140 = v139;
					v141 = and_r(v130, v140);
					v142 = add64(v135, splat64(328u64 as u64));
					v143 = lda_u64(v142, v141);
					v145 = and_r(v139, eq64(v143, v136));
					sta_u64(add64(v135, splat64(320u64 as u64)), v130, splat64(64u64 as u64));
					v148 = add64(v135, splat64(344u64 as u64));
					v149 = v145;
					v150 = bic_r(v130, v149);
					sta_u64(v148, v130, cat_w(bsl_r(v150, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])));
					v155 = ceq_r(v145, R([vdupq_n_u32(0); 1]));
					v156 = and_r(v130, v155);
					v157 = any(&v156);
					if v157 {
						sta_u64(add64(v135, splat64(352u64 as u64)), v156, splat64(0u64 as u64));
						sta_u64(add64(v135, splat64(360u64 as u64)), v156, splat64(0u64 as u64));
						sta_u64(add64(v135, splat64(368u64 as u64)), v156, splat64(0u64 as u64));
						sta_u64(add64(v135, splat64(376u64 as u64)), v156, splat64(0u64 as u64));
						sta_u64(v142, v156, splat64(0u64 as u64));
						break 'b12;
					} else {
						break 'b12;
					}
				}
				sta_u64(v137, v130, splat64(1u64 as u64));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3566971267e03a9f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v15, a0, a1, a2, v53, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf2e670778a808b9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 55808);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 216);
				v108 = fla(cx.fp as u64 + 26880, 216);
				i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v95, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v95, 216);
				v113 = fla(cx.fp as u64 + 33792, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20180, 216);
				v118 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v119 = fla(cx.fp as u64 + 35840, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v95, 64);
			v135 = (((v114 as u64)) as *const u32).read_unaligned();
			v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v135);
			v137 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
			v138 = fla(cx.fp as u64 + 33808, 64);
			v139 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
			v140 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
			v141 = ibd030e34f198760f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v140, v76);
			sta_u32(add64(v137, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v141)), R([vdupq_n_u32(0); 1]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf53c59e5948bc5a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v11: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v70: R<1>;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u64;
		v14 = (l64(a0)[first(&v5)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, splat(0u32 as u32), splat64(v11 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(v39, v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, cat_w(mul_r(v39, splat(200u32 as u32)), R([vdupq_n_u32(0); 1])));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v70 = bsl_r(v65, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v65, v70, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = ia18eb487efc110d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `pl_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf6231ef3ef9fbc9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v2: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v60: u32;
	let mut v64: R<2>;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v88: R<1>;
	let mut v99: bool;
	let mut v101: u32;
	v2 = k;
	v23 = (l64(a0)[first(&v2)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v2, v25);
	v27 = any(&v26);
	if v27 {
		sta_u64(add64(a0, cat_w(add_r(a1, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
		sta_u64(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
		sta_u64(add64(a0, cat_w(add_r(a1, splat(408u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
		sta_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		sta_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		sta_u32(add64(a0, cat_w(add_r(a1, splat(416u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		sta_u32(add64(a0, cat_w(add_r(a1, splat(420u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		v60 = 0u32;
		'l3: loop {
			v64 = add64(a0, cat_w(add_r(add_r(a1, splat(24u32 as u32)), splat(v60 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u8(v64, v2, splat(((v60 as u8)) as u32));
			sta_u8(add64(a0, cat_w(add_r(add_r(a1, splat(88u32 as u32)), splat(v60 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u8 as u32));
			v72 = add_r(a1, splat(152u32 as u32));
			v73 = 4u32.wrapping_mul(v60);
			sta_u32(add64(a0, cat_w(add_r(v72, splat(v73 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
			sta_u32(add64(a0, cat_w(add_r(add_r(a1, splat(424u32 as u32)), splat(v73 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
			sta_u32(add64(a0, cat_w(add_r(add_r(a1, splat(680u32 as u32)), splat(v73 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
			v88 = add_r(a1, splat(936u32 as u32));
			sta_u64(add64(a0, cat_w(add_r(v88, splat(8u32.wrapping_mul(v60) as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
			sta_u32(add64(a0, cat_w(add_r(add_r(a1, splat(1448u32 as u32)), splat(v73 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(4294967295u32 as u32));
			v99 = any(&v2);
			if v99 {
				v101 = v60.wrapping_add(1u32);
				if v99 {
					if ((v101 < 64u32)) {
						v60 = v101;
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
		i2cdb5af35c9e1034(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, a1);
		return ;
	}
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf88baaa43e5e965(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v212: u64;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73728);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(16u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 216);
					v124 = fla(cx.fp as u64 + 26880, 216);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v120, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v120, 216);
					v131 = fla(cx.fp as u64 + 33792, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20180, 216);
					v136 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v137 = fla(cx.fp as u64 + 35840, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 38144, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56832, 64);
					cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 41472, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					} else {
						i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v120, 104);
					v186 = fla(cx.fp as u64 + 44800, 360);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						i5b8355b32244959c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					} else {
						ia1804b4e80325550(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v170, v187, v192, v197);
						v209 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					}
				}
				v212 = (l64(v88)[first(&v120)] as u64);
				i36d0b4514e20eb8a(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v186, v192, v212);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i668aff164f4dcba3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf90f8a2e5e3086a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 216);
		v9 = fla(cx.fp as u64 + 14336, 216);
		i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v14 = fla(cx.fp as u64 + 21248, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7636, 216);
		v19 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v20 = fla(cx.fp as u64 + 23296, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v35 = (((v15 as u64)) as *const u32).read_unaligned();
		v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v35);
		v37 = fla(cx.fp as u64 + 25600, 104);
		v39 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v40 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v39);
		v41 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v43 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(4u64 as u64)), v2);
		v46 = fla(cx.fp as u64 + 28928, 104);
		v48 = splat(if ((v40 == v40)) { u32::MAX } else { 0 });
		v49 = bic_r(v2, v48);
		v50 = (l64(v8)[first(&v2)] as u64);
		v52 = eq64(v8, splat64(v50 as u64));
		v53 = bic_r(v2, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v40 as u64), v8, v45);
			v58 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v40, v50, v45);
			v62 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v67 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
	v71 = cne_r(v69, splat(0u32 as u32));
	v72 = bic_r(v2, v71);
	v73 = fla(cx.fp as u64 + 25700, 104);
	v74 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v75 = fla(cx.fp as u64 + 25688, 104);
	v76 = ld_u32(((cx.fp as u64 + 25688)) as *const u8, iota(0), 104);
	return bsl_r(v72, mul_r(v74, v76), splat(0u32 as u32));
}

/// `probe_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfac607fe5bf866d(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v136: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v161: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v179: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v191: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v193: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v194: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v289: bool;
	let mut v227: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v291: R<1>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v336: R<1>;
	let mut v351: bool;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v353: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v421: bool;
	let mut v376: bool;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v435: u32;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v454: bool;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<2>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v538: R<1>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v473: R<2>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v481: R<2>;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: u64;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v493: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v573: R<2>;
	let mut v577: R<2>;
	let mut v592: bool;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v606: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v506: R<1>;
	let mut v614: u32;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v633: bool;
	let mut v644: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v652: R<2>;
	let mut v656: R<1>;
	let mut v658: R<1>;
	let mut v660: R<2>;
	let mut v666: R<1>;
	let mut v668: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v672: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<2>;
	let mut v677: R<1>;
	let mut v682: bool;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v684: R<2>;
	let mut v711: R<1>;
	let mut v698: R<2>;
	let mut v699: u32;
	let mut v700: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v685: R<2>;
	let mut v686: u32;
	let mut v687: R<2>;
	let mut v689: R<1>;
	let mut v707: R<1>;
	'b4: {
		v12 = k;
		v15 = 0u32;
		v31 = 0u64;
		v32 = (l64(a0)[first(&v12)] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v12, v34);
		v36 = any(&v35);
		if v36 {
			v39 = lda_u32(add64(a0, splat64(308u64 as u64)), v12);
			(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v12, v39, splat(v15 as u32), splat64(v31 as u64), splat(0u32 as u32), splat64(v31 as u64), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32));
			'l3: loop {
				v63 = any(&v45);
				if v63 {
					v66 = cne_r(v46, splat(4294967295u32 as u32));
					v67 = and_r(v45, v66);
					v68 = any(&v67);
					if v68 {
						'b11: {
							v71 = fla(cx.fp as u64 + 768, 80);
							v72 = fla(cx.fp as u64 + 3328, 80);
							v73 = (l64(a0)[first(&v67)] as u64);
							v75 = eq64(a0, splat64(v73 as u64));
							v76 = bic_r(v67, v75);
							v77 = any(&v76);
							if v77 {
								i410364107f662e32(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v67, a0, v46);
								v81 = fla(cx.fp as u64 + 17920, 80);
								cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v67, 80);
								break 'b11;
							} else {
								i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v67, v73, v46);
								v85 = fla(cx.fp as u64 + 17920, 80);
								cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v67, 80);
								break 'b11;
							}
						}
						cpy(at((cx.fp as u64 + 768), iota(0), 80), at((cx.fp as u64 + 3328), iota(0), 80), &v67, 80);
						v89 = fla(cx.fp as u64 + 816, 80);
						v90 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
						v91 = fla(cx.fp as u64 + 812, 80);
						v92 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
						v93 = sub_r(v90, v92);
						v94 = fla(cx.fp as u64 + 820, 80);
						v95 = ld_u32(((cx.fp as u64 + 820)) as *const u8, iota(0), 80);
						v96 = bsl_r(v67, v95, v46);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64 + 768), iota(0), 80), &v67, 80);
						v100 = ceq_r(v93, splat(0u32 as u32));
						v101 = and_r(v67, v100);
						v102 = bic_r(v67, v101);
						v103 = any(&v102);
						if v103 {
							'b18: {
								v105 = fla(cx.fp as u64 + 832, 80);
								v106 = cne_r(ld_u8(((cx.fp as u64 + 832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v107 = v106;
								v108 = and_r(v102, v107);
								v109 = any(&v108);
								if v109 {
									'b19: {
										v112 = add64(a0, splat64(304u64 as u64));
										v113 = lda_u32(v112, v108);
										v115 = cne_r(v113, splat(0u32 as u32));
										v116 = and_r(v108, v115);
										v117 = bic_r(v108, v115);
										v118 = any(&v116);
										if v118 {
											v130 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
											v132 = lda_u64(add64(a0, splat64(280u64 as u64)), v116);
											v136 = bsl_r(v116, and_r((lo::<1, 2>(shr64(v132, (0u64 as u32) % 64))), splat(15u32 as u32)), v47);
											v141 = lda_u64(add64(v130, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v136)), R([vdupq_n_u32(0); 1]))), v116);
											v142 = bsl_w(v116, v141, v48);
											(v145, v146) = (v142, v136);
											break 'b19;
										} else {
											(v145, v146) = (v48, v47);
											break 'b19;
										}
									}
									v147 = bsl_w(v117, splat64(0u64 as u64), v145);
									v149 = eq64(v147, splat64(0u64 as u64));
									v150 = and_r(v108, v149);
									v152 = bsl_r(v150, add_r(v49, v93), v49);
									v153 = orr_r(v101, v150);
									v154 = bic_r(v108, v153);
									v155 = any(&v154);
									if v155 {
										v157 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
										v159 = lda_u32(add64(v157, splat64(632u64 as u64)), v154);
										v161 = v147;
										v169 = bsl_w(v154, mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v50);
										v170 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
										v171 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v154, a0, 0u32);
										v179 = bsl_r(v154, and_r((lo::<1, 2>(shr64(mul64(v171, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v159), v51);
										v185 = lda_u32(add64(v170, add64(v147, cat_w(mul_r(splat(4u32 as u32), v179), R([vdupq_n_u32(0); 1])))), v154);
										(v188, v189, v190) = (v154, v185, v152);
										'l26: loop {
											'b34: {
												v191 = any(&v188);
												if v191 {
													v197 = cne_r(v189, splat(0u32 as u32));
													v198 = and_r(v188, v197);
													v199 = any(&v198);
													if v199 {
														'b41: {
															v202 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
															v204 = sub_r(add_r(v202, v189), splat(1u32 as u32));
															v205 = lda_u32(v112, v198);
															v206 = i39d403de1c2e2313(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v198, a0, v71, v204, v205);
															v207 = ceq_r(v206, splat((0i64 as i32) as u32));
															v208 = v207;
															v209 = and_r(v198, v208);
															v210 = any(&v209);
															if v210 {
																v213 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
																v216 = ibeca95f0bc8a3209(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v209, a0, v71, sub_r(add_r(v213, v189), splat(1u32 as u32)));
																v218 = bsl_r(v209, ceq_r(v216, R([vdupq_n_u32(0); 1])), v207);
																v221 = v218;
																break 'b41;
															} else {
																v221 = v207;
																break 'b41;
															}
														}
														v222 = v221;
														v223 = and_r(v198, v222);
														v225 = bsl_r(v223, add_r(v190, splat(1u32 as u32)), v190);
														if v199 {
															v227 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
															v234 = lda_u32(add64(v227, add64(v169, cat_w(mul_r(splat(4u32 as u32), sub_r(v189, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v198);
															v235 = bsl_r(v198, v234, v189);
															(v188, v189, v190) = (v198, v235, v225);
															continue 'l26;
														} else {
															v193 = v225;
															break 'b34;
														}
													} else {
														v193 = v190;
														break 'b34;
													}
												} else {
													v193 = v190;
													break 'b34;
												}
											}
											v194 = orr_r(v153, v154);
											(v121, v122, v123, v124, v125, v126) = (v194, v193, v146, v147, v169, v179);
											break 'b18;
										}
									} else {
										(v121, v122, v123, v124, v125, v126) = (v153, v152, v146, v147, v50, v51);
										break 'b18;
									}
								} else {
									(v121, v122, v123, v124, v125, v126) = (v101, v49, v47, v48, v50, v51);
									break 'b18;
								}
							}
							v127 = bic_r(v102, v121);
							v128 = any(&v127);
							if v128 {
								'b27: {
									v238 = add64(a0, splat64(304u64 as u64));
									v239 = lda_u32(v238, v127);
									v240 = cne_r(v239, splat(0u32 as u32));
									v241 = v240;
									v242 = and_r(v127, v241);
									v243 = any(&v242);
									if v243 {
										v246 = iffc5f837c8c8384d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v242, a0, v46);
										v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 1])), v240);
										v251 = v248;
										break 'b27;
									} else {
										v251 = v240;
										break 'b27;
									}
								}
								v252 = v251;
								v253 = and_r(v127, v252);
								v254 = orr_r(v121, v253);
								v255 = bic_r(v127, v254);
								v256 = any(&v255);
								if v256 {
									v258 = i84fc28de2e34f9ad(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v255, a0, v71);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = add64(a0, splat64(332u64 as u64));
									v262 = lda_u32(v261, v260);
									v263 = add64(a0, splat64(328u64 as u64));
									v264 = lda_u32(v263, v260);
									v267 = bsl_r(v260, add_r(v122, sub_r(v262, v264)), v122);
									v268 = orr_r(v254, v260);
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										v273 = lda_u32(v238, v269);
										v275 = ceq_r(v273, splat(0u32 as u32));
										v276 = and_r(v269, v275);
										v278 = bsl_r(v276, add_r(v267, v93), v267);
										v279 = orr_r(v268, v276);
										v280 = bic_r(v269, v279);
										v281 = any(&v280);
										if v281 {
											(v286, v287, v288) = (v280, splat(0u32 as u32), v52);
											'l42: loop {
												'b49: {
													v289 = any(&v286);
													if v289 {
														'b50: {
															v298 = lda_u32(v238, v286);
															v299 = clt_r(v287, v298);
															v300 = v299;
															v301 = and_r(v286, v300);
															v302 = fla(cx.fp as u64 + 824, 80);
															v303 = ld_u32(((cx.fp as u64 + 824)) as *const u8, iota(0), 80);
															v305 = and_r(v299, clt_r(v287, v303));
															v306 = v305;
															v307 = and_r(v286, v306);
															v308 = any(&v307);
															if v308 {
																v311 = fla(cx.fp as u64 + 792, 80);
																v312 = ld_u64(((cx.fp as u64 + 792)) as *const u8, iota(0), 80);
																v315 = lda_u8(add64(v312, cat_w(v287, R([vdupq_n_u32(0); 1]))), v307);
																v316 = v315;
																v318 = lda_u64(add64(a0, splat64(280u64 as u64)), v307);
																v324 = bsl_r(v307, and_r((lo::<1, 2>(shrv64(v318, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v288);
																v326 = bsl_r(v307, ceq_r(v316, v324), v305);
																(v329, v330) = (v326, v324);
																break 'b50;
															} else {
																(v329, v330) = (v305, v288);
																break 'b50;
															}
														}
														v331 = v329;
														v332 = and_r(v286, v331);
														v333 = any(&v332);
														if v333 {
															v336 = bsl_r(v332, add_r(v287, splat(1u32 as u32)), v287);
															(v286, v287, v288) = (v332, v336, v330);
															continue 'l42;
														} else {
															v291 = v330;
															break 'b49;
														}
													} else {
														v291 = v288;
														break 'b49;
													}
												}
												'b56: {
													v292 = lda_u32(v238, v280);
													v294 = ceq_r(v287, v292);
													v295 = and_r(v280, v294);
													v296 = any(&v295);
													if v296 {
														v339 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
														v340 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
														(v348, v349, v350) = (v295, v339, v340);
														'l55: loop {
															'b63: {
																v351 = any(&v348);
																if v351 {
																	v356 = clt_r(v349, v350);
																	v357 = and_r(v348, v356);
																	v358 = any(&v357);
																	if v358 {
																		v362 = R(core::array::from_fn(|r| vshlq_u32(add_r(v349, v350).0[r], vdupq_n_s32(-1))));
																		v363 = i39d403de1c2e2313(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v357, a0, v71, v362, v287);
																		v365 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v363.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v366 = and_r(v357, v365);
																		v367 = bic_r(v357, v365);
																		v369 = bsl_r(v366, add_r(v362, splat(1u32 as u32)), v349);
																		v370 = bsl_r(v367, v362, v350);
																		(v348, v349, v350) = (v357, v369, v370);
																		continue 'l55;
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															v353 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
															(v373, v374, v375) = (v295, v349, v353);
															'l65: loop {
																'b75: {
																	v376 = any(&v373);
																	if v376 {
																		v384 = clt_r(v374, v375);
																		v385 = and_r(v373, v384);
																		v386 = any(&v385);
																		if v386 {
																			v390 = R(core::array::from_fn(|r| vshlq_u32(add_r(v374, v375).0[r], vdupq_n_s32(-1))));
																			v391 = i39d403de1c2e2313(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v385, a0, v71, v390, v287);
																			v393 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v391.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v394 = and_r(v385, v393);
																			v395 = bic_r(v385, v393);
																			v397 = bsl_r(v394, add_r(v390, splat(1u32 as u32)), v374);
																			v398 = bsl_r(v395, v390, v375);
																			(v373, v374, v375) = (v385, v397, v398);
																			continue 'l65;
																		} else {
																			break 'b75;
																		}
																	} else {
																		break 'b75;
																	}
																}
																v380 = bsl_r(v295, add_r(v278, sub_r(v374, v349)), v278);
																v381 = orr_r(v279, v295);
																(v343, v344) = (v381, v380);
																break 'b56;
															}
														}
													} else {
														(v343, v344) = (v279, v278);
														break 'b56;
													}
												}
												v345 = bic_r(v280, v343);
												v346 = any(&v345);
												if v346 {
													v401 = fla(cx.fp as u64 + 9216, 80);
													cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v345, 80);
													v403 = fla(cx.fp as u64 + 9280, 80);
													v404 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v405 = v404;
													v406 = and_r(v345, v405);
													v407 = bic_r(v345, v405);
													v408 = bsl_r(v406, splat(0u32 as u32), v53);
													v409 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
													v411 = lda_u32(add64(v409, splat64(36u64 as u64)), v407);
													v412 = bsl_r(v407, v411, v408);
													v413 = bsl_r(v345, v412, v54);
													(v416, v417, v418, v419, v420) = (v345, splat(0u32 as u32), splat(4294967295u32 as u32), v55, v56);
													'l64: loop {
														'b72: {
															v421 = any(&v416);
															if v421 {
																v427 = clt_r(v417, v413);
																v430 = and_r(v427, ceq_r(v418, splat(4294967295u32 as u32)));
																v431 = and_r(v416, v430);
																v432 = any(&v431);
																if v432 {
																	v435 = (words1(v417)[first(&v431)] as u32);
																	v436 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v431, v71, v435);
																	v438 = lda_u32(add64(v436, splat64(4u64 as u64)), v431);
																	v439 = ceq_r(v438, splat(2u32 as u32));
																	v440 = v439;
																	v441 = and_r(v431, v440);
																	v443 = lda_u32(add64(v436, splat64(0u64 as u64)), v441);
																	v444 = lda_u32(v238, v441);
																	v446 = and_r(v439, cge_r(v443, v444));
																	(v449, v450, v451, v452, v453) = (v431, splat(0u32 as u32), v446, v419, v420);
																	'l76: loop {
																		'b85: {
																			v454 = any(&v449);
																			if v454 {
																				v465 = lda_u32(v238, v449);
																				v468 = and_r(clt_r(v450, v465), v451);
																				v469 = and_r(v449, v468);
																				v470 = any(&v469);
																				if v470 {
																					v473 = add64(v436, splat64(8u64 as u64));
																					v477 = lda_u16(add64(v473, cat_w(mul_r(splat(2u32 as u32), v450), R([vdupq_n_u32(0); 1]))), v469);
																					v479 = bsl_r(v469, v477, v452);
																					v481 = lda_u64(add64(a0, splat64(280u64 as u64)), v469);
																					v487 = bsl_r(v469, and_r((lo::<1, 2>(shrv64(v481, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v450), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v453);
																					v489 = bsl_r(v469, ceq_r(v479, v487), v451);
																					if v470 {
																						v493 = bsl_r(v469, add_r(v450, splat(1u32 as u32)), v450);
																						(v449, v450, v451, v452, v453) = (v469, v493, v489, v479, v487);
																						continue 'l76;
																					} else {
																						(v456, v457, v458) = (v489, v479, v487);
																						break 'b85;
																					}
																				} else {
																					(v456, v457, v458) = (v451, v452, v453);
																					break 'b85;
																				}
																			} else {
																				(v456, v457, v458) = (v451, v452, v453);
																				break 'b85;
																			}
																		}
																		'b96: {
																			v460 = ceq_r(v456, R([vdupq_n_u32(0); 1]));
																			v461 = and_r(v431, v460);
																			v462 = bic_r(v431, v461);
																			v463 = any(&v462);
																			if v463 {
																				i50976ba8df52d266(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v462, a0, v436);
																				v497 = lda_u32(v261, v462);
																				v498 = lda_u32(v263, v462);
																				v500 = bsl_r(v462, sub_r(v497, v498), v418);
																				v503 = v500;
																				break 'b96;
																			} else {
																				v503 = v418;
																				break 'b96;
																			}
																		}
																		if v432 {
																			v506 = bsl_r(v431, add_r(v417, splat(1u32 as u32)), v417);
																			(v416, v417, v418, v419, v420) = (v431, v506, v503, v457, v458);
																			continue 'l64;
																		} else {
																			(v423, v424, v425) = (v503, v457, v458);
																			break 'b72;
																		}
																	}
																} else {
																	(v423, v424, v425) = (v418, v419, v420);
																	break 'b72;
																}
															} else {
																(v423, v424, v425) = (v418, v419, v420);
																break 'b72;
															}
														}
														if v346 {
															'b88: {
																v509 = ceq_r(v423, splat(4294967295u32 as u32));
																v510 = v509;
																v511 = and_r(v345, v510);
																v512 = lda_u32(v238, v511);
																v514 = and_r(v509, ceq_r(v512, splat(1u32 as u32)));
																v515 = v514;
																v516 = and_r(v345, v515);
																v517 = fla(cx.fp as u64 + 800, 80);
																v518 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																v520 = and_r(v514, ne64(v518, splat64(0u64 as u64)));
																v521 = v520;
																v522 = and_r(v345, v521);
																v523 = fla(cx.fp as u64 + 808, 80);
																v524 = ld_u32(((cx.fp as u64 + 808)) as *const u8, iota(0), 80);
																v527 = and_r(v520, cne_r(v524, splat(2u32 as u32)));
																v528 = and_r(v345, v527);
																v529 = any(&v528);
																if v529 {
																	v532 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																	v534 = lda_u64(add64(a0, splat64(280u64 as u64)), v528);
																	v538 = bsl_r(v528, and_r((lo::<1, 2>(shr64(v534, (0u64 as u32) % 64))), splat(15u32 as u32)), v57);
																	v539 = ibf53c59e5948bc5a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v528, v532, v538);
																	v541 = v539;
																	v543 = ne64(v541, splat64(0u64 as u64));
																	v544 = and_r(v528, v543);
																	v545 = any(&v544);
																	if v545 {
																		'b97: {
																			v562 = fla(cx.fp as u64 + 7168, 8);
																			v563 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v544, a0, 0u32);
																			v564 = fla(cx.fp as u64 + 7424, 8);
																			v565 = (l64(v541)[first(&v544)] as u64);
																			v567 = eq64(v541, splat64(v565 as u64));
																			v568 = bic_r(v544, v567);
																			v569 = any(&v568);
																			if v569 {
																				i8f603172da7af17d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v544, v541, v563);
																				v573 = fla(cx.fp as u64 + 10752, 8);
																				cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v544, 8);
																				break 'b97;
																			} else {
																				i4bbe84cec9ce7a4b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v544, v565, v563);
																				v577 = fla(cx.fp as u64 + 10752, 8);
																				cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v544, 8);
																				break 'b97;
																			}
																		}
																		cpy(at((cx.fp as u64 + 7168), iota(0), 8), at((cx.fp as u64 + 7424), iota(0), 8), &v544, 8);
																		v581 = fla(cx.fp as u64 + 7172, 8);
																		v582 = ld_u32(((cx.fp as u64 + 7172)) as *const u8, iota(0), 8);
																		v583 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 8);
																		v585 = bsl_r(v544, sub_r(v582, v583), v423);
																		(v548, v549) = (v585, v538);
																		break 'b88;
																	} else {
																		(v548, v549) = (v423, v538);
																		break 'b88;
																	}
																} else {
																	(v548, v549) = (v423, v57);
																	break 'b88;
																}
															}
															cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v345, 80);
															v551 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
															v552 = v551;
															v553 = and_r(v345, v552);
															v554 = bic_r(v345, v552);
															v555 = bsl_r(v553, splat(0u32 as u32), v58);
															v556 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
															v558 = lda_u32(add64(v556, splat64(36u64 as u64)), v554);
															v559 = bsl_r(v554, v558, v555);
															v560 = bsl_r(v345, v559, v59);
															(v587, v588, v589, v590, v591) = (v345, splat(0u32 as u32), v548, v60, v61);
															'l95: loop {
																'b104: {
																	v592 = any(&v587);
																	if v592 {
																		v606 = clt_r(v588, v560);
																		v609 = and_r(v606, ceq_r(v589, splat(4294967295u32 as u32)));
																		v610 = and_r(v587, v609);
																		v611 = any(&v610);
																		if v611 {
																			v614 = (words1(v588)[first(&v610)] as u32);
																			v615 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v610, v71, v614);
																			v617 = lda_u32(add64(v615, splat64(4u64 as u64)), v610);
																			v618 = ceq_r(v617, splat(0u32 as u32));
																			v619 = v618;
																			v620 = and_r(v610, v619);
																			v622 = lda_u32(add64(v615, splat64(0u64 as u64)), v620);
																			v623 = lda_u32(v238, v620);
																			v625 = and_r(v618, ceq_r(v622, v623));
																			(v628, v629, v630, v631, v632) = (v610, splat(0u32 as u32), v625, v590, v591);
																			'l105: loop {
																				'b110: {
																					v633 = any(&v628);
																					if v633 {
																						v644 = lda_u32(v238, v628);
																						v647 = and_r(clt_r(v629, v644), v630);
																						v648 = and_r(v628, v647);
																						v649 = any(&v648);
																						if v649 {
																							v652 = add64(v615, splat64(8u64 as u64));
																							v656 = lda_u16(add64(v652, cat_w(mul_r(splat(2u32 as u32), v629), R([vdupq_n_u32(0); 1]))), v648);
																							v658 = bsl_r(v648, v656, v631);
																							v660 = lda_u64(add64(a0, splat64(280u64 as u64)), v648);
																							v666 = bsl_r(v648, and_r((lo::<1, 2>(shrv64(v660, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v629), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v632);
																							v668 = bsl_r(v648, ceq_r(v658, v666), v630);
																							if v649 {
																								v672 = bsl_r(v648, add_r(v629, splat(1u32 as u32)), v629);
																								(v628, v629, v630, v631, v632) = (v648, v672, v668, v658, v666);
																								continue 'l105;
																							} else {
																								(v635, v636, v637) = (v668, v658, v666);
																								break 'b110;
																							}
																						} else {
																							(v635, v636, v637) = (v630, v631, v632);
																							break 'b110;
																						}
																					} else {
																						(v635, v636, v637) = (v630, v631, v632);
																						break 'b110;
																					}
																				}
																				'b116: {
																					v639 = ceq_r(v635, R([vdupq_n_u32(0); 1]));
																					v640 = and_r(v610, v639);
																					v641 = bic_r(v610, v640);
																					v642 = any(&v641);
																					if v642 {
																						(v679, v680, v681) = (v641, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																						'l115: loop {
																							'b123: {
																								v682 = any(&v679);
																								if v682 {
																									v691 = lda_u32(v238, v679);
																									v693 = clt_r(v680, v691);
																									v694 = and_r(v679, v693);
																									v695 = any(&v694);
																									if v695 {
																										v698 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																										v699 = (words1(v680)[first(&v694)] as u32);
																										v700 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v694, a0, v699);
																										v702 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v694, v698, 0u32, v681, v700);
																										v703 = bsl_w(v694, v702, v681);
																										if v695 {
																											v707 = bsl_r(v694, add_r(v680, splat(1u32 as u32)), v680);
																											(v679, v680, v681) = (v694, v707, v703);
																											continue 'l115;
																										} else {
																											v684 = v703;
																											break 'b123;
																										}
																									} else {
																										v684 = v681;
																										break 'b123;
																									}
																								} else {
																									v684 = v681;
																									break 'b123;
																								}
																							}
																							v685 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																							v686 = (words1(v588)[first(&v641)] as u32);
																							v687 = i647d65eeae57c84d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v641, v685, 0u32, v686, v684);
																							v689 = bsl_r(v641, (lo::<1, 2>(v687)), v589);
																							v677 = v689;
																							break 'b116;
																						}
																					} else {
																						v677 = v589;
																						break 'b116;
																					}
																				}
																				if v611 {
																					v711 = bsl_r(v610, add_r(v588, splat(1u32 as u32)), v588);
																					(v587, v588, v589, v590, v591) = (v610, v711, v677, v636, v637);
																					continue 'l95;
																				} else {
																					(v594, v595, v596) = (v677, v636, v637);
																					break 'b104;
																				}
																			}
																		} else {
																			(v594, v595, v596) = (v589, v590, v591);
																			break 'b104;
																		}
																	} else {
																		(v594, v595, v596) = (v589, v590, v591);
																		break 'b104;
																	}
																}
																v598 = ceq_r(v594, splat(4294967295u32 as u32));
																v599 = and_r(v345, v598);
																v600 = bic_r(v345, v598);
																v602 = bsl_r(v600, v594, bsl_r(v599, v93, v62));
																v604 = bsl_r(v345, add_r(v344, v602), v344);
																(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v604, v125, v126, v291, v412, v413, v424, v425, v549, v559, v560, v595, v596, v602);
																continue 'l3;
															}
														} else {
															(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v344, v125, v126, v291, v412, v413, v424, v425, v57, v58, v59, v60, v61, v62);
															continue 'l3;
														}
													}
												} else {
													(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v344, v125, v126, v291, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
													continue 'l3;
												}
											}
										} else {
											(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v278, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
											continue 'l3;
										}
									} else {
										(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v267, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
										continue 'l3;
									}
								} else {
									(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v122, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
									continue 'l3;
								}
							} else {
								(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v122, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
								continue 'l3;
							}
						} else {
							(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
							continue 'l3;
						}
					} else {
						v43 = v49;
						break 'b4;
					}
				} else {
					v43 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = i436a87e84a9be1a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, v32);
			v43 = v41;
			break 'b4;
		}
	}
	return v43;
}

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfca8730536cb1d1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v37: R<1>;
	let mut v40: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v71: R<1>;
	let mut v78: u32;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v87: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v95: R<1>;
	let mut v99: R<1>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 2304, 4);
			{ let i = words1(iota(0)); stj_u32(v30, splat(0u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v39 = v30;
			'l3: loop {
				'b9: {
					v40 = any(&v39);
					if v40 {
						v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(16 * r))));
						v57 = clt_r(v55, splat(v25 as u32));
						v58 = and_r(v39, v57);
						v59 = any(&v58);
						if v59 {
							v62 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(16 * r))));
							v63 = add_r(v26, v62);
							{ let i = words1(v63); stj_u64(v58, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v67 = bic_r(v58, v29);
							v68 = any(&v67);
							if v68 {
								v71 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(16 * r))));
								{ let i = words1(iota(0)); stj_u32(v67, add_r(v71, splat(8u32 as u32)), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v39 = v67;
								continue 'l3;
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
				'b14: {
					v42 = add_r(v26, splat(0u32 as u32));
					{ let i = words1(v42); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v46 = add_r(v26, splat(208u32 as u32));
					{ let i = words1(v46); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v52 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
					v53 = (a5 == 4294967295u32);
					if v53 {
						v78 = 0u32;
						break 'b14;
					} else {
						v78 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words1(v26); stj_u16(v30, splat(((v78 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v81 = add_r(v26, splat(32u32 as u32));
					v83 = add64(splat64(a0 as u64), cat_w(v81, R([vdupq_n_u32(0); 1])));
					if v53 {
						v87 = 0u32;
						break 'b17;
					} else {
						v87 = 1u32;
						break 'b17;
					}
				}
				{ let i = words1(v81); stj_u32(v30, splat(v87 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v89 = add_r(v26, splat(40u32 as u32));
				v90 = add_r(v26, splat(256u32 as u32));
				v91 = i4b5a4faf4d8cc5f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v89, v90, a3, a4, v91);
				zro(at((cx.fp as u64 + 2304), iota(0), 4), &v30, 4);
				{ let i = words1(iota(0)); stj_u32(v30, splat(4u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v95 = add_r(v26, splat(72u32 as u32));
				i5175c62cfe49746e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v95, add_r(v90, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v99 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v99;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfe20c69678db7cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i61d5b55ea593ed08(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic00710aef47c5232(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 216);
				v25 = fla(cx.fp as u64 + 14336, 216);
				v26 = any(&v16);
				if v26 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v3, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v3, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
				v41 = fla(cx.fp as u64 + 21248, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7636, 216);
				v46 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v47 = fla(cx.fp as u64 + 23296, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, splat(v63 as u32));
			v65 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
			v66 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
			v67 = add64(v65, splat64(12u64 as u64));
			v68 = lda_u32(v67, v3);
			v70 = cge_r(v68, v66);
			v71 = and_r(v3, v70);
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				v75 = mul_r(splat(16u32 as u32), v68);
				sta_u32(v67, v72, v75);
				v77 = add64(v65, splat64(16u64 as u64));
				v78 = lda_u32(v77, v72);
				sta_u32(v77, v72, eor_r(v78, splat(1u32 as u32)));
				v82 = bsl_r(v72, clt_r(v75, v66), splat(if false { u32::MAX } else { 0 }));
				v30 = v82;
				break 'b5;
			} else {
				v30 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = i10bce7596ed24d2a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic04ee0ebe288f05d(cx: Cx) {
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
	i2b97d7ccc00e5484(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic08a4dbb5a60fc71(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v39: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: i64;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: R<1>;
	let mut v188: u32;
	v9 = k;
	v39 = 0u32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 52224);
	{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v9, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v9, v103);
		v105 = bic_r(v9, v104);
		v106 = any(&v105);
		if v106 {
			'b14: {
				v117 = fla(cx.fp as u64 + 28160, 4);
				{ let i = words1(iota(0)); stj_u32(v105, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 28160)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v119 = fla(cx.fp as u64 + 19968, 248);
				v120 = fla(cx.fp as u64 + 27904, 4);
				v121 = i8b6527ecc83c3366(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v105, splat64(v58 as u64), v72, v75, v86, v119, v120);
				v123 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v105, v58, v123);
				v125 = fla(cx.fp as u64 + 35328, 176);
				cpy(at((cx.fp as u64 + 35328), iota(0), 176), [(v58 as u64); 16], &v105, 176);
				v127 = (((v75 as u64)) as *const u64).read_unaligned();
				v129 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v105, v125, splat(((v127 as u32)) as u32));
				v131 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v105, v58, v131);
				v134 = lda_u64(add64(v129, splat64(328u64 as u64)), v105);
				v135 = lo::<1, 2>(v134);
				v136 = fla(cx.fp as u64 + 29696, 152);
				zro(at((cx.fp as u64 + 29696), iota(0), 152), &v105, 152);
				zro(at((cx.fp as u64 + 29696), iota(0), 152), &v105, 36);
				{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64 + 29696)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v140 = fla(cx.fp as u64 + 29732, 152);
				zro(at((cx.fp as u64 + 29732), iota(0), 152), &v105, 36);
				{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64 + 29732)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v143 = fla(cx.fp as u64 + 29768, 152);
				zro(at((cx.fp as u64 + 29768), iota(0), 152), &v105, 72);
				{ let i = words1(iota(0)); stj_u64(v105, splat64(0u64 as u64), |j| (((cx.fp as u64 + 29768)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v146 = fla(cx.fp as u64 + 29840, 152);
				{ let i = words1(iota(0)); stj_u8(v105, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 29840)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v148 = fla(cx.fp as u64 + 29844, 152);
				v150 = (((v75.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v105, splat(((v150 as i32)) as u32), |j| (((cx.fp as u64 + 29844)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				if v106 {
					(v155, v156) = (0u32, splat(v39 as u32));
					'l13: loop {
						v157 = add64(v136, splat64(36u64 as u64));
						v158 = (v155 as u64);
						v159 = v158.wrapping_mul(4u64);
						v160 = add64(v157, splat64(v159 as u64));
						v164 = bsl_r(v105, add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(1u32 as u32)))), v156);
						v168 = add_r(v164, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v86), splat(v155 as u32))));
						v171 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v105, v168), 1);
						{ let i = words1(iota(0)); stj_u32(v105, v171, |j| (((cx.fp as u64 + 29696).wrapping_add(36u64).wrapping_add((v159 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						v173 = add64(v136, splat64(72u64 as u64));
						v174 = v158.wrapping_mul(8u64);
						v175 = add64(v173, splat64(v174 as u64));
						v180 = (((v72.wrapping_add((((4u32.wrapping_add(v155) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v105, v58, v180);
						{ let i = words1(iota(0)); stj_u64(v105, splat64(v181 as u64), |j| (((cx.fp as u64 + 29696).wrapping_add(72u64).wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						if v106 {
							v188 = v155.wrapping_add(1u32);
							if v106 {
								if ((v188 < 9u32)) {
									(v155, v156) = (v188, v164);
									continue 'l13;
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
			}
			v184 = i18e4a69b8ffb368a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v105, v119, v136, v121, v117);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_held_before`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic092b5c0205cffd0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v14), 1);
	v18 = i94d8e6842afafded(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, a2, a3, a4, v17);
	return v18;
}

/// `gone_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0a1c1e5eb8e407b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: R<1>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = i4cdcdbddd986c326(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i4729da2a5dea7ff0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}


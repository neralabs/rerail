//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1180bea76cbd38fa(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				} else {
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, true);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = fla(cx.fp as u64 + 20748, 64);
			v62 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
			v26 = v62;
			break 'b5;
		} else {
			v24 = ieec0195529c2a9e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11ae910f045d1ea4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v216: R<2>;
	let mut v220: u64;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v236: u64;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v247: u64;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v263: R<2>;
	let mut v264: u64;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v278: R<2>;
	let mut v282: u64;
	let mut v275: R<2>;
	let mut v288: R<2>;
	let mut v292: u64;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v308: u64;
	let mut v312: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v320: R<2>;
	let mut v321: u64;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v331: R<2>;
	let mut v335: u64;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 143360);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 145920, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 145920), iota(0), 208), &v99, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 129536, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 129536), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 129536, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 129536), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 37632, 104);
				v143 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 126464, 64);
				cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 40960, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					ie41ace405800b064(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 152064, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 152064), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					ie9601eca27612266(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 152064, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 152064), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v171 = fla(cx.fp as u64 + 37656, 104);
				v172 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v173 = fla(cx.fp as u64 + 37660, 104);
				v174 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v176 = lda_u32(add64(v170, splat64(36u64 as u64)), v99);
				v178 = cne_r(v176, splat(0u32 as u32));
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, v172, v174);
				v181 = fla(cx.fp as u64 + 20152, 208);
				v182 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
				v183 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v182);
				cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v185 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v187 = lda_u32(add64(v185, splat64(4u64 as u64)), v99);
				v190 = clt_r(v80, mul_r(v183, v187));
				v191 = and_r(v99, v190);
				v192 = any(&v191);
				if v192 {
					'b22: {
						v194 = fla(cx.fp as u64 + 44544, 472);
						v195 = (l64(v111)[first(&v191)] as u64);
						v197 = eq64(v111, splat64(v195 as u64));
						v198 = bic_r(v191, v197);
						v200 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v201 = bic_r(v191, v200);
						v202 = orr_r(v198, v201);
						v203 = any(&v202);
						if v203 {
							i4ce3f84f7271cf49(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v191, v111, splat64(v140 as u64));
							v216 = fla(cx.fp as u64 + 163328, 472);
							cpy(at((cx.fp as u64 + 44544), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v191, 472);
							break 'b22;
						} else {
							ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v191, v195, v140);
							v220 = (cx.fp as u64 + 163328);
							cpy(at((cx.fp as u64 + 44544), iota(0), 472), [(v220 as u64); 16], &v191, 472);
							break 'b22;
						}
					}
					i1241c3d91b3f3cca(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v191, v111, splat64(v140 as u64), v194, v80);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v207 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v209 = lda_u32(add64(v207, splat64(0u64 as u64)), v99);
				v211 = clt_r(v80, v209);
				v212 = and_r(v99, v211);
				v213 = any(&v212);
				if v213 {
					ic2c4376f91e79d1b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v212, v111, v117, splat64(v140 as u64), v80);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v228 = fla(cx.fp as u64 + 59648, 216);
				v229 = any(&v157);
				if v229 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
					v232 = fla(cx.fp as u64 + 141824, 216);
					cpy(at((cx.fp as u64 + 59648), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v99, 216);
					break 'b28;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v154);
					v236 = (cx.fp as u64 + 141824);
					cpy(at((cx.fp as u64 + 59648), iota(0), 216), [(v236 as u64); 16], &v99, 216);
					break 'b28;
				}
			}
			'b31: {
				v239 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 216);
				v240 = fla(cx.fp as u64 + 66560, 216);
				if v229 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
					v243 = fla(cx.fp as u64 + 141824, 216);
					cpy(at((cx.fp as u64 + 66560), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v99, 216);
					break 'b31;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v154);
					v247 = (cx.fp as u64 + 141824);
					cpy(at((cx.fp as u64 + 66560), iota(0), 216), [(v247 as u64); 16], &v99, 216);
					break 'b31;
				}
			}
			'b36: {
				v251 = ld_u32(((cx.fp as u64 + 66560).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v252 = add_r(v239, v251);
				cpy(at((cx.fp as u64 + 126464), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v254 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v256 = lda_u32(add64(v254, splat64(4u64 as u64)), v99);
				v259 = clt_r(v80, mul_r(v252, v256));
				v260 = and_r(v99, v259);
				v261 = any(&v260);
				if v261 {
					'b37: {
						v263 = fla(cx.fp as u64 + 73472, 472);
						v264 = (l64(v111)[first(&v260)] as u64);
						v266 = eq64(v111, splat64(v264 as u64));
						v267 = bic_r(v260, v266);
						v269 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v270 = bic_r(v260, v269);
						v271 = orr_r(v267, v270);
						v272 = any(&v271);
						if v272 {
							i4ce3f84f7271cf49(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v260, v111, splat64(v140 as u64));
							v278 = fla(cx.fp as u64 + 163328, 472);
							cpy(at((cx.fp as u64 + 73472), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v260, 472);
							break 'b37;
						} else {
							ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v260, v264, v140);
							v282 = (cx.fp as u64 + 163328);
							cpy(at((cx.fp as u64 + 73472), iota(0), 472), [(v282 as u64); 16], &v260, 472);
							break 'b37;
						}
					}
					i7fc7de55b7bd6bcd(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v260, splat64(v140 as u64), v141, v263, v180, v80);
					break 'b36;
				} else {
					break 'b36;
				}
			}
			'b40: {
				v275 = fla(cx.fp as u64 + 88576, 216);
				if v229 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
					v288 = fla(cx.fp as u64 + 141824, 216);
					cpy(at((cx.fp as u64 + 88576), iota(0), 216), at((cx.fp as u64 + 141824), iota(0), 216), &v99, 216);
					break 'b40;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v154);
					v292 = (cx.fp as u64 + 141824);
					cpy(at((cx.fp as u64 + 88576), iota(0), 216), [(v292 as u64); 16], &v99, 216);
					break 'b40;
				}
			}
			'b43: {
				v295 = ld_u32(((cx.fp as u64 + 88576)) as *const u8, iota(0), 216);
				v296 = fla(cx.fp as u64 + 95488, 472);
				v298 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v299 = bic_r(v99, v298);
				v300 = orr_r(v157, v299);
				v301 = any(&v300);
				if v301 {
					i4ce3f84f7271cf49(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111, splat64(v140 as u64));
					v304 = fla(cx.fp as u64 + 163328, 472);
					cpy(at((cx.fp as u64 + 95488), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v99, 472);
					break 'b43;
				} else {
					ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v154, v140);
					v308 = (cx.fp as u64 + 163328);
					cpy(at((cx.fp as u64 + 95488), iota(0), 472), [(v308 as u64); 16], &v99, 472);
					break 'b43;
				}
			}
			v312 = ld_u32(((cx.fp as u64 + 95488).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v316 = clt_r(v80, mul_r(v295, add_r(v312, splat(1u32 as u32))));
			v317 = and_r(v99, v316);
			v318 = any(&v317);
			if v318 {
				'b48: {
					v320 = fla(cx.fp as u64 + 110592, 472);
					v321 = (l64(v111)[first(&v317)] as u64);
					v323 = eq64(v111, splat64(v321 as u64));
					v324 = bic_r(v317, v323);
					v325 = bic_r(v317, v298);
					v326 = orr_r(v324, v325);
					v327 = any(&v326);
					if v327 {
						i4ce3f84f7271cf49(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v317, v111, splat64(v140 as u64));
						v331 = fla(cx.fp as u64 + 163328, 472);
						cpy(at((cx.fp as u64 + 110592), iota(0), 472), at((cx.fp as u64 + 163328), iota(0), 472), &v317, 472);
						break 'b48;
					} else {
						ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v317, v321, v140);
						v335 = (cx.fp as u64 + 163328);
						cpy(at((cx.fp as u64 + 110592), iota(0), 472), [(v335 as u64); 16], &v317, 472);
						break 'b48;
					}
				}
				iccad10d07365d097(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v317, splat64(v140 as u64), v141, v320, v180, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11d1d6da440e70f3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v97: R<1>;
	let mut v98: u32;
	let mut v92: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v129: bool;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v156: R<2>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	'b5: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v26 = (l64(a0)[first(&v2)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v2, v28);
		v30 = (l64(a1)[first(&v2)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v2)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v2, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v42 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
				v43 = and_r(v42, splat(65535u32 as u32));
				v45 = ceq_r(v43, splat(42u32 as u32));
				v46 = and_r(v2, v45);
				v47 = bic_r(v2, v45);
				v48 = any(&v46);
				if v48 {
					v55 = lda_u64(add64(a0, splat64(168u64 as u64)), v46);
					v56 = cat_w(a2, R([vdupq_n_u32(0); 1]));
					v57 = ia1b2d80af8129ae4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v46, a0, a2);
					iaa303c286ffb584d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v46, a1, 3u32, v55, v56, v57, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b11: {
				v61 = any(&v47);
				if v61 {
					'b14: {
						v64 = ceq_r(v43, splat(46u32 as u32));
						v65 = and_r(v47, v64);
						v66 = bic_r(v47, v64);
						v67 = any(&v65);
						if v67 {
							'b15: {
								v75 = add64(a0, splat64(16u64 as u64));
								v76 = lda_u64(v75, v65);
								v81 = add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v83 = lda_u32(add64(v76, v81), v65);
								v85 = ceq_r(v83, splat(0u32 as u32));
								v86 = and_r(v65, v85);
								v87 = any(&v86);
								if v87 {
									sta_u32(a3, v86, a2);
									(v97, v98) = (v86, 0u32);
									break 'b15;
								} else {
									(v97, v98) = (v7, v9);
									break 'b15;
								}
							}
							v99 = bic_r(v65, v97);
							v100 = any(&v99);
							if v100 {
								v103 = lda_u64(add64(a0, splat64(168u64 as u64)), v99);
								v104 = cat_w(a2, R([vdupq_n_u32(0); 1]));
								v105 = lda_u64(v75, v99);
								v107 = lda_u32(add64(v105, v81), v99);
								iaa303c286ffb584d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v99, a1, 4u32, v103, v104, cat_w(v107, R([vdupq_n_u32(0); 1])), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
								(v90, v91) = (v98, v97);
								break 'b14;
							} else {
								(v90, v91) = (v98, v97);
								break 'b14;
							}
						} else {
							(v90, v91) = (v9, v7);
							break 'b14;
						}
					}
					v92 = any(&v66);
					if v92 {
						'b24: {
							v113 = ceq_r(v43, splat(44u32 as u32));
							v114 = and_r(v66, v113);
							v115 = bic_r(v66, v113);
							v116 = any(&v114);
							if v116 {
								'b25: {
									v119 = fla(cx.fp as u64 + 1280, 8);
									v120 = i839a545748a32fc4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v114, a0, a2, v119);
									v122 = ceq_r(v120, R([vdupq_n_u32(0); 1]));
									v123 = and_r(v114, v122);
									v124 = any(&v123);
									if v124 {
										sta_u32(a3, v123, a2);
										v132 = bsl_r(v123, splat(1u32 as u32), splat(v90 as u32));
										v133 = orr_r(v91, v123);
										(v136, v137) = (v133, v132);
										break 'b25;
									} else {
										(v136, v137) = (v91, splat(v90 as u32));
										break 'b25;
									}
								}
								v138 = bic_r(v114, v136);
								v139 = any(&v138);
								if v139 {
									v142 = lda_u64(add64(a0, splat64(168u64 as u64)), v138);
									v143 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v144 = ld64n((cx.fp as u64 + 1280) as u64);
									iaa303c286ffb584d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v138, a1, 5u32, v142, v143, v144, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									(v127, v128) = (v137, v136);
									break 'b24;
								} else {
									(v127, v128) = (v137, v136);
									break 'b24;
								}
							} else {
								(v127, v128) = (splat(v90 as u32), v91);
								break 'b24;
							}
						}
						v129 = any(&v115);
						if v129 {
							'b32: {
								v149 = ceq_r(v43, splat(43u32 as u32));
								v150 = and_r(v115, v149);
								v151 = bic_r(v115, v149);
								v152 = any(&v150);
								if v152 {
									v156 = lda_u64(add64(a0, splat64(168u64 as u64)), v150);
									iaa303c286ffb584d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v150, a1, 6u32, v156, cat_w(a2, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									break 'b32;
								} else {
									break 'b32;
								}
							}
							v161 = any(&v151);
							if v161 {
								sta_u32(a3, v151, a2);
								v164 = bsl_r(v151, splat(2u32 as u32), v127);
								v165 = orr_r(v128, v151);
								(v70, v71) = (v165, v164);
								break 'b11;
							} else {
								(v70, v71) = (v128, v127);
								break 'b11;
							}
						} else {
							(v70, v71) = (v128, v127);
							break 'b11;
						}
					} else {
						(v70, v71) = (v91, splat(v90 as u32));
						break 'b11;
					}
				} else {
					(v70, v71) = (v7, splat(v9 as u32));
					break 'b11;
				}
			}
			v72 = bic_r(v2, v70);
			v73 = bsl_r(v72, splat(4294967295u32 as u32), v71);
			v52 = v73;
			break 'b5;
		} else {
			v50 = ibfa56fca5a35ae6f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v26, v30, a2, v35);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11dcedce05c25123(cx: Cx) {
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
	i8d0dcd3ebdd142a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11f745187fe3206c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v71: bool;
	let mut v88: u64;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v123: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v182: u64;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v275: bool;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v284: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v338: bool;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v298: R<1>;
	let mut v303: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: u64;
	let mut v310: u32;
	let mut v311: u32;
	let mut v312: u32;
	let mut v313: bool;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v347: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v397: bool;
	let mut v323: R<1>;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: u32;
	let mut v370: u32;
	let mut v371: bool;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v406: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v440: bool;
	let mut v332: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v462: R<1>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v392: R<1>;
	let mut v428: R<1>;
	let mut v475: u64;
	let mut v476: u32;
	let mut v477: u32;
	let mut v478: u32;
	let mut v479: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v501: bool;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v651: bool;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v624: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v514: R<1>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v668: R<1>;
	let mut v671: R<1>;
	let mut v675: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v687: R<1>;
	let mut v688: R<2>;
	let mut v689: R<1>;
	let mut v690: R<2>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v722: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v1125: R<2>;
	let mut v1127: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: bool;
	let mut v590: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v601: R<1>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v750: bool;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v1135: R<2>;
	let mut v607: u64;
	let mut v608: u32;
	let mut v609: u32;
	let mut v610: u32;
	let mut v611: u32;
	let mut v612: bool;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v620: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v1083: R<1>;
	let mut v617: R<1>;
	let mut v758: R<1>;
	let mut v763: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v798: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v810: R<2>;
	let mut v811: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v828: bool;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v830: R<1>;
	let mut v1079: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v844: R<2>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v883: R<1>;
	let mut v887: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v919: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v920: bool;
	let mut v999: bool;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: bool;
	let mut v939: R<1>;
	let mut v1012: R<1>;
	let mut v1016: R<1>;
	let mut v1020: R<1>;
	let mut v1024: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1031: R<1>;
	let mut v1034: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v945: u64;
	let mut v946: u32;
	let mut v947: u32;
	let mut v948: u32;
	let mut v949: u32;
	let mut v950: bool;
	let mut v951: R<1>;
	let mut v954: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v1043: R<1>;
	let mut v1044: u64;
	let mut v1045: u32;
	let mut v1046: u32;
	let mut v1047: u32;
	let mut v1048: u32;
	let mut v1049: bool;
	let mut v1050: R<1>;
	let mut v1053: R<1>;
	let mut v1072: R<2>;
	let mut v1073: R<1>;
	let mut v955: R<1>;
	let mut v958: R<1>;
	let mut v966: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1057: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: bool;
	let mut v967: bool;
	let mut v1067: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v971: bool;
	let mut v975: R<1>;
	let mut v983: R<1>;
	let mut v984: bool;
	let mut v987: R<1>;
	v28 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v59 = 0u32;
	v71 = false;
	v88 = (l64(a3)[first(&v28)] as u64);
	v90 = eq64(a3, splat64(v88 as u64));
	v91 = bic_r(v28, v90);
	v92 = any(&v91);
	if v92 {
		v94 = (cx.fp as u64 + 7936);
		v95 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v97 = (cx.fp as u64 + 62464);
		{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v95 as u64) as *mut u8, 176); }
		{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
		v100 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
		v102 = ceq_r(v100, splat(4294967295u32 as u32));
		v103 = and_r(v28, v102);
		v104 = bic_r(v28, v103);
		v105 = any(&v104);
		if v105 {
			'b7: {
				v109 = (words1(v100)[first(&v104)] as u32);
				v110 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v104, a5, a3, v109);
				v112 = lda_u32(add64(a3, splat64(12u64 as u64)), v104);
				v117 = bsl_w(v104, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v100, v112), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v119 = lda_u32(add64(a3, splat64(16u64 as u64)), v104);
				v123 = bsl_w(v104, add64(splat64(a2 as u64), cat_w(mul_r(v100, v119), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v129 = mul64(cat_w(mul_r(v100, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v131 = bsl_w(v104, add64(splat64(a4 as u64), v129), splat64(a4 as u64));
				v133 = bsl_w(v104, add64(splat64(a5 as u64), v129), splat64(a5 as u64));
				v136 = add_r(mul_r(sub_r(splat(a27 as u32), v110), splat(16u32 as u32)), a28);
				v137 = lda_u32(a3, v104);
				v142 = lda_u32(add64(v131, mul64(cat_w(add_r(splat(0u32 as u32), v137), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v104);
				v143 = cge_r(v136, v142);
				v144 = v143;
				v145 = bic_r(v104, v144);
				v146 = any(&v145);
				if v146 {
					v150 = lda_u32(add64(v133, splat64(360u64 as u64)), v145);
					v151 = cne_r(v150, splat(0u32 as u32));
					v152 = v151;
					v153 = bic_r(v145, v152);
					v155 = lda_u32(add64(v133, splat64(364u64 as u64)), v153);
					v158 = bsl_r(v145, orr_r(v151, cne_r(v155, splat(0u32 as u32))), v143);
					v161 = v158;
					break 'b7;
				} else {
					v161 = v143;
					break 'b7;
				}
			}
			v162 = v161;
			v163 = and_r(v104, v162);
			v164 = orr_r(v103, v163);
			v165 = bic_r(v104, v164);
			v166 = any(&v165);
			if v166 {
				'b12: {
					v168 = fla(cx.fp as u64 + 19968, 208);
					v169 = fla(cx.fp as u64 + 26624, 208);
					v170 = (l64(v123)[first(&v165)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v165, v172);
					v174 = any(&v173);
					if v174 {
						ibe391e235b19dddc(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, splat64(v94 as u64), v123);
						v178 = fla(cx.fp as u64 + 59904, 208);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 59904), iota(0), 208), &v165, 208);
						break 'b12;
					} else {
						ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, v94, v170);
						v182 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v182 as u64); 16], &v165, 208);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v165, 208);
				v187 = lda_u32(add64(v117, splat64(40u64 as u64)), v165);
				v188 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, v94, v187);
				v189 = id8a9d594e17f7689(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, splat64(v94 as u64), v123);
				v191 = lda_u32(add64(v188, splat64(484u64 as u64)), v165);
				v193 = lda_u32(add64(v188, splat64(480u64 as u64)), v165);
				v195 = lda_u32(add64(v188, splat64(488u64 as u64)), v165);
				v196 = add64(v188, splat64(504u64 as u64));
				v197 = lda_u32(v196, v165);
				(v199, v200, v201) = (v165, splat(0u32 as u32), splat(v59 as u32));
				'l13: loop {
					'b18: {
						v202 = any(&v199);
						if v202 {
							v205 = clt_r(v200, v189);
							v206 = and_r(v199, v205);
							v207 = any(&v206);
							if v207 {
								'b25: {
									v211 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v200));
									v214 = lda_u32(add64(v188, cat_w(v211, R([vdupq_n_u32(0); 1]))), v206);
									v218 = lda_u32(add64(v188, cat_w(add_r(v211, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
									v222 = lda_u32(add64(v188, cat_w(add_r(v211, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
									v223 = ceq_r(v222, splat(0u32 as u32));
									v226 = and_r(v223, cgt_r(v218, splat(0u32 as u32)));
									v227 = and_r(v206, v226);
									v228 = any(&v227);
									if v228 {
										'b29: {
											v235 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v214)), R([vdupq_n_u32(0); 1]))), v227);
											v239 = lda_u32(add64(v188, cat_w(add_r(v235, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v227);
											v240 = cne_r(v239, splat(0u32 as u32));
											v241 = v240;
											v242 = and_r(v227, v241);
											v243 = any(&v242);
											if v243 {
												v259 = (l64(v188)[first(&v242)] as u64);
												v260 = (words1(v235)[first(&v242)] as u32);
												v261 = ie400200122a37830(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v242, v259, v260);
												v262 = bsl_r(v242, splat(if v261 { u32::MAX } else { 0 }), v240);
												v265 = v262;
												break 'b29;
											} else {
												v265 = v240;
												break 'b29;
											}
										}
										v266 = bsl_r(v227, v265, splat(if false { u32::MAX } else { 0 }));
										v246 = v266;
										break 'b25;
									} else {
										v246 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v249 = add64(v188, cat_w(add_r(v211, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v250 = v246;
								v251 = and_r(v206, v250);
								v252 = bic_r(v206, v250);
								v254 = bsl_r(v252, splat(0u32 as u32), bsl_r(v251, splat(1u32 as u32), v201));
								sta_u32(v249, v206, v254);
								v256 = bic_r(v206, v164);
								v257 = any(&v256);
								if v257 {
									v269 = bsl_r(v256, add_r(v200, splat(1u32 as u32)), v200);
									(v199, v200, v201) = (v256, v269, v254);
									continue 'l13;
								} else {
									(v272, v273, v274) = (v165, splat(0u32 as u32), splat(v59 as u32));
									break 'b18;
								}
							} else {
								(v272, v273, v274) = (v165, splat(0u32 as u32), splat(v59 as u32));
								break 'b18;
							}
						} else {
							(v272, v273, v274) = (v165, splat(0u32 as u32), splat(v59 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v275 = any(&v272);
							if v275 {
								v278 = clt_r(v273, v189);
								v279 = and_r(v272, v278);
								v280 = any(&v279);
								if v280 {
									'b36: {
										v284 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v273));
										v287 = add64(v188, cat_w(add_r(v284, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
										v288 = lda_u32(v287, v279);
										v290 = cne_r(and_r(v288, splat(1u32 as u32)), splat(0u32 as u32));
										v291 = v290;
										v292 = and_r(v279, v291);
										v293 = any(&v292);
										if v293 {
											v298 = lda_u32(add64(v188, cat_w(v284, R([vdupq_n_u32(0); 1]))), v292);
											v303 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v298)), R([vdupq_n_u32(0); 1]))), v292);
											v307 = lda_u32(add64(v188, cat_w(add_r(v303, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v292);
											v308 = bsl_r(v292, v307, v274);
											v309 = (l64(v188)[first(&v292)] as u64);
											v310 = (words1(v189)[first(&v292)] as u32);
											v311 = (words1(v195)[first(&v292)] as u32);
											v312 = (words1(v308)[first(&v292)] as u32);
											v313 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v292, v309, v310, v311, v312, v312);
											v314 = bsl_r(v292, splat(if v313 { u32::MAX } else { 0 }), v290);
											(v317, v318) = (v314, v308);
											break 'b36;
										} else {
											(v317, v318) = (v290, v274);
											break 'b36;
										}
									}
									'b46: {
										v319 = v317;
										v320 = and_r(v279, v319);
										v321 = any(&v320);
										if v321 {
											v323 = lda_u32(v287, v320);
											sta_u32(v287, v320, orr_r(v323, splat(2u32 as u32)));
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v328 = bic_r(v279, v164);
									v329 = any(&v328);
									if v329 {
										v332 = bsl_r(v328, add_r(v273, splat(1u32 as u32)), v273);
										(v272, v273, v274) = (v328, v332, v318);
										continue 'l18;
									} else {
										(v335, v336, v337) = (v165, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v335, v336, v337) = (v165, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v335, v336, v337) = (v165, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v338 = any(&v335);
								if v338 {
									v341 = clt_r(v336, v189);
									v342 = and_r(v335, v341);
									v343 = any(&v342);
									if v343 {
										'b47: {
											v347 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v336));
											v351 = lda_u32(add64(v188, cat_w(add_r(v347, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v342);
											v352 = ceq_r(v351, splat(0u32 as u32));
											v353 = v352;
											v354 = and_r(v342, v353);
											v358 = lda_u32(add64(v188, cat_w(add_r(v347, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v354);
											v361 = bsl_r(v342, and_r(v352, cgt_r(v358, splat(0u32 as u32))), v337);
											v362 = v361;
											v363 = and_r(v342, v362);
											v364 = any(&v363);
											if v364 {
												v367 = (l64(v188)[first(&v363)] as u64);
												v368 = (words1(v189)[first(&v363)] as u32);
												v369 = (words1(v195)[first(&v363)] as u32);
												v370 = (words1(v336)[first(&v363)] as u32);
												v371 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v363, v367, v368, v369, v370);
												v372 = bsl_r(v363, splat(if v371 { u32::MAX } else { 0 }), v361);
												v375 = v372;
												break 'b47;
											} else {
												v375 = v361;
												break 'b47;
											}
										}
										'b59: {
											v376 = v375;
											v377 = and_r(v342, v376);
											v378 = any(&v377);
											if v378 {
												v382 = add64(v188, cat_w(add_r(v347, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
												v383 = lda_u32(v382, v377);
												sta_u32(v382, v377, orr_r(v383, splat(8u32 as u32)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v388 = bic_r(v342, v164);
										v389 = any(&v388);
										if v389 {
											v392 = bsl_r(v388, add_r(v336, splat(1u32 as u32)), v336);
											(v335, v336, v337) = (v388, v392, v361);
											continue 'l28;
										} else {
											(v395, v396) = (v165, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v395, v396) = (v165, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v395, v396) = (v165, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v397 = any(&v395);
									if v397 {
										v400 = clt_r(v396, v189);
										v401 = and_r(v395, v400);
										v402 = any(&v401);
										if v402 {
											'b60: {
												v406 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v396));
												v410 = lda_u32(add64(v188, cat_w(add_r(v406, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v401);
												v413 = cne_r(and_r(v410, splat(8u32 as u32)), splat(0u32 as u32));
												v414 = and_r(v401, v413);
												v415 = any(&v414);
												if v415 {
													sta_u32(add64(v188, cat_w(add_r(v406, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v414, splat(9u32 as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v424 = bic_r(v401, v164);
											v425 = any(&v424);
											if v425 {
												v428 = bsl_r(v424, add_r(v396, splat(1u32 as u32)), v396);
												(v395, v396) = (v424, v428);
												continue 'l39;
											} else {
												(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v165, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v165, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v165, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v440 = any(&v431);
										if v440 {
											v449 = clt_r(v432, v189);
											v450 = and_r(v431, v449);
											v451 = any(&v450);
											if v451 {
												'b73: {
													v455 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v432));
													v458 = lda_u32(add64(v188, cat_w(v455, R([vdupq_n_u32(0); 1]))), v450);
													v462 = lda_u32(add64(v188, cat_w(add_r(v455, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v450);
													v466 = lda_u32(add64(v188, cat_w(add_r(v455, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v450);
													v468 = cne_r(v466, splat(0u32 as u32));
													v469 = and_r(v450, v468);
													v470 = bic_r(v450, v469);
													v471 = bic_r(v470, v164);
													v472 = any(&v471);
													if v472 {
														v475 = (l64(v188)[first(&v471)] as u64);
														v476 = (words1(v189)[first(&v471)] as u32);
														v477 = (words1(v195)[first(&v471)] as u32);
														v478 = (words1(v432)[first(&v471)] as u32);
														v479 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v471, v475, v476, v477, v478);
														(v492, v493, v494, v495, v496, v497, v498, v499, v500) = (v471, splat(0u32 as u32), v433, v434, v435, v436, v437, v438, v439);
														'l72: loop {
															v501 = any(&v492);
															if v501 {
																v504 = clt_r(v493, v462);
																v505 = and_r(v492, v504);
																v506 = any(&v505);
																if v506 {
																	'b92: {
																		v514 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), add_r(v458, v493))), R([vdupq_n_u32(0); 1]))), v505);
																		v518 = lda_u32(add64(v188, cat_w(add_r(v514, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v505);
																		v520 = ceq_r(v518, splat(0u32 as u32));
																		v521 = and_r(v505, v520);
																		v522 = bsl_r(v521, splat(0u32 as u32), v494);
																		v523 = bic_r(v505, v521);
																		v525 = ceq_r(v518, splat(2u32 as u32));
																		v526 = and_r(v523, v525);
																		v527 = bsl_r(v526, splat(3u32 as u32), v522);
																		v528 = orr_r(v521, v526);
																		v529 = bic_r(v523, v528);
																		v533 = lda_u32(add64(v188, cat_w(add_r(v514, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v529);
																		v535 = ceq_r(v533, splat(4294967295u32 as u32));
																		v536 = and_r(v529, v535);
																		v537 = bic_r(v529, v535);
																		v539 = bsl_r(v537, splat(2u32 as u32), bsl_r(v536, splat(1u32 as u32), v495));
																		v540 = bsl_r(v529, v539, v527);
																		if v479 {
																			v544 = bsl_r(v505, ceq_r(v540, splat(3u32 as u32)), splat(if v479 { u32::MAX } else { 0 }));
																			v547 = v544;
																			break 'b92;
																		} else {
																			v547 = splat(if v479 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v548 = v547;
																		v549 = and_r(v505, v548);
																		v550 = bic_r(v505, v549);
																		v551 = bic_r(v550, v164);
																		v552 = any(&v551);
																		if v552 {
																			'b110: {
																				v555 = ceq_r(v540, splat(0u32 as u32));
																				v556 = and_r(v551, v555);
																				v557 = bic_r(v551, v555);
																				v559 = bsl_r(v556, add_r(v496, splat(1u32 as u32)), v496);
																				v561 = ceq_r(v540, splat(1u32 as u32));
																				v562 = and_r(v557, v561);
																				v563 = bic_r(v557, v561);
																				v565 = bsl_r(v562, add_r(v497, splat(1u32 as u32)), v497);
																				v566 = ceq_r(v540, splat(2u32 as u32));
																				v567 = v566;
																				v568 = and_r(v563, v567);
																				v569 = bic_r(v563, v567);
																				v571 = bsl_r(v568, add_r(v498, splat(1u32 as u32)), v498);
																				v573 = bsl_r(v569, add_r(v499, splat(1u32 as u32)), v499);
																				v574 = and_r(v551, v567);
																				v575 = any(&v574);
																				if v575 {
																					'b117: {
																						v590 = lda_u32(add64(v188, cat_w(add_r(add_r(v514, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v574);
																						v594 = lda_u32(add64(v188, cat_w(add_r(v514, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v574);
																						v595 = ceq_r(v590, v594);
																						v596 = v595;
																						v597 = bic_r(v574, v596);
																						v598 = any(&v597);
																						if v598 {
																							v607 = (l64(v188)[first(&v597)] as u64);
																							v608 = (words1(v189)[first(&v597)] as u32);
																							v609 = (words1(v195)[first(&v597)] as u32);
																							v610 = (words1(v590)[first(&v597)] as u32);
																							v611 = (words1(v594)[first(&v597)] as u32);
																							v612 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v597, v607, v608, v609, v610, v611);
																							v613 = bsl_r(v597, splat(if v612 { u32::MAX } else { 0 }), v595);
																							v616 = v613;
																							break 'b117;
																						} else {
																							v616 = v595;
																							break 'b117;
																						}
																					}
																					v617 = bsl_r(v574, v616, v566);
																					v601 = v617;
																					break 'b110;
																				} else {
																					v601 = v566;
																					break 'b110;
																				}
																			}
																			v602 = v601;
																			v603 = and_r(v551, v602);
																			v605 = bsl_r(v603, add_r(v500, splat(1u32 as u32)), v500);
																			(v578, v579, v580, v581, v582) = (v559, v565, v571, v573, v605);
																			break 'b103;
																		} else {
																			(v578, v579, v580, v581, v582) = (v496, v497, v498, v499, v500);
																			break 'b103;
																		}
																	}
																	v583 = bic_r(v505, v164);
																	v584 = any(&v583);
																	if v584 {
																		v620 = bsl_r(v583, add_r(v493, splat(1u32 as u32)), v493);
																		(v492, v493, v494, v495, v496, v497, v498, v499, v500) = (v583, v620, v540, v539, v578, v579, v580, v581, v582);
																		continue 'l72;
																	} else {
																		(v482, v483, v484, v485, v486, v487, v488) = (v540, v539, v578, v579, v580, v581, v582);
																		break 'b73;
																	}
																} else {
																	(v482, v483, v484, v485, v486, v487, v488) = (v494, v495, v496, v497, v498, v499, v500);
																	break 'b73;
																}
															} else {
																(v482, v483, v484, v485, v486, v487, v488) = (v494, v495, v496, v497, v498, v499, v500);
																break 'b73;
															}
														}
													} else {
														(v482, v483, v484, v485, v486, v487, v488) = (v433, v434, v435, v436, v437, v438, v439);
														break 'b73;
													}
												}
												v489 = bic_r(v450, v164);
												v490 = any(&v489);
												if v490 {
													v624 = bsl_r(v489, add_r(v432, splat(1u32 as u32)), v432);
													(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v489, v624, v482, v483, v484, v485, v486, v487, v488);
													continue 'l50;
												} else {
													(v442, v443, v444, v445, v446) = (v484, v485, v486, v488, v487);
													break 'b63;
												}
											} else {
												(v442, v443, v444, v445, v446) = (v435, v436, v437, v439, v438);
												break 'b63;
											}
										} else {
											(v442, v443, v444, v445, v446) = (v435, v436, v437, v439, v438);
											break 'b63;
										}
									}
									if v166 {
										v628 = add_r(v197, mul_r(splat(4u32 as u32), v442));
										v630 = add_r(v628, mul_r(splat(4u32 as u32), v443));
										v632 = add_r(v630, mul_r(splat(4u32 as u32), v444));
										(v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650) = (v165, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v445, splat(0u32 as u32), splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v651 = any(&v635);
												if v651 {
													v662 = clt_r(v636, v189);
													v663 = and_r(v635, v662);
													v664 = any(&v663);
													if v664 {
														'b93: {
															v668 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v636));
															v671 = lda_u32(add64(v188, cat_w(v668, R([vdupq_n_u32(0); 1]))), v663);
															v675 = lda_u32(add64(v188, cat_w(add_r(v668, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v663);
															v679 = lda_u32(add64(v188, cat_w(add_r(v668, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v663);
															v681 = cne_r(v679, splat(0u32 as u32));
															v682 = and_r(v663, v681);
															v683 = any(&v682);
															if v683 {
																v687 = bsl_r(v682, add_r(v637, splat(1u32 as u32)), v637);
																v688 = fla(cx.fp as u64 + 20144, 208);
																v689 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v690 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v682, v94, v689, v636, 0u32);
																v691 = lo::<1, 2>(v690);
																v692 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v693 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v682, v94, v692, v636, 1u32);
																v694 = lo::<1, 2>(v693);
																v695 = ceq_r(v638, splat(0u32 as u32));
																v697 = orr_r(v695, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v691.0[r]), vreinterpretq_s32_u32(v639.0[r])))));
																v698 = ceq_r(v691, v639);
																v702 = orr_r(v697, and_r(v698, clt_r(v694, v640)));
																v703 = and_r(v682, v702);
																v704 = bsl_r(v703, v691, v639);
																v705 = bsl_r(v703, v694, v640);
																v706 = bsl_r(v703, v679, v638);
																(v709, v710, v711, v712, v713) = (v682, v687, v706, v704, v705);
																break 'b93;
															} else {
																(v709, v710, v711, v712, v713) = (v58, v637, v638, v639, v640);
																break 'b93;
															}
														}
														'b105: {
															v714 = bic_r(v663, v709);
															v715 = bic_r(v714, v164);
															v716 = any(&v715);
															if v716 {
																v718 = (l64(v188)[first(&v715)] as u64);
																v719 = (words1(v189)[first(&v715)] as u32);
																v720 = (words1(v195)[first(&v715)] as u32);
																v721 = (words1(v636)[first(&v715)] as u32);
																v722 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v715, v718, v719, v720, v721);
																(v738, v739, v740, v741, v742, v743, v744, v745, v746, v747, v748, v749) = (v715, splat(0u32 as u32), v641, v642, v643, v644, v645, v646, v647, v648, v649, v650);
																'l104: loop {
																	v750 = any(&v738);
																	if v750 {
																		v753 = clt_r(v739, v675);
																		v754 = and_r(v738, v753);
																		v755 = any(&v754);
																		if v755 {
																			'b122: {
																				v758 = add_r(v671, v739);
																				v763 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v758)), R([vdupq_n_u32(0); 1]))), v754);
																				v767 = lda_u32(add64(v188, cat_w(add_r(v763, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v754);
																				v768 = add_r(v763, splat(48u32 as u32));
																				v772 = lda_u32(add64(v188, cat_w(add_r(v763, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v754);
																				v774 = ceq_r(v772, splat(0u32 as u32));
																				v775 = and_r(v754, v774);
																				v776 = bsl_r(v775, splat(0u32 as u32), v740);
																				v777 = bic_r(v754, v775);
																				v779 = ceq_r(v772, splat(2u32 as u32));
																				v780 = and_r(v777, v779);
																				v781 = bsl_r(v780, splat(3u32 as u32), v776);
																				v782 = orr_r(v775, v780);
																				v783 = bic_r(v777, v782);
																				v787 = lda_u32(add64(v188, cat_w(add_r(v763, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v783);
																				v789 = ceq_r(v787, splat(4294967295u32 as u32));
																				v790 = and_r(v783, v789);
																				v791 = bic_r(v783, v789);
																				v793 = bsl_r(v791, splat(2u32 as u32), bsl_r(v790, splat(1u32 as u32), v741));
																				v794 = bsl_r(v783, v793, v781);
																				if v722 {
																					v798 = bsl_r(v754, ceq_r(v794, splat(3u32 as u32)), splat(if v722 { u32::MAX } else { 0 }));
																					v801 = v798;
																					break 'b122;
																				} else {
																					v801 = splat(if v722 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v802 = v801;
																				v803 = and_r(v754, v802);
																				v804 = bic_r(v754, v803);
																				v805 = bic_r(v804, v164);
																				v806 = any(&v805);
																				if v806 {
																					v810 = add64(v188, cat_w(add_r(v763, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																					v811 = lda_u32(v810, v805);
																					(v825, v826, v827) = (v805, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v828 = any(&v825);
																							if v828 {
																								v856 = clt_r(v826, splat(8u32 as u32));
																								v859 = and_r(v856, ceq_r(v827, splat(4294967295u32 as u32)));
																								v860 = and_r(v825, v859);
																								v861 = any(&v860);
																								if v861 {
																									v864 = cne_r(v811, splat(0u32 as u32));
																									v865 = v864;
																									v866 = and_r(v860, v865);
																									v872 = lda_u32(add64(v188, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v826))), R([vdupq_n_u32(0); 1]))), v866);
																									v875 = and_r(v864, ceq_r(v872, v811));
																									v876 = and_r(v860, v875);
																									v877 = bsl_r(v876, v826, v827);
																									v878 = bic_r(v860, v164);
																									v879 = any(&v878);
																									if v879 {
																										v883 = bsl_r(v878, add_r(v826, splat(1u32 as u32)), v826);
																										(v825, v826, v827) = (v878, v883, v877);
																										continue 'l125;
																									} else {
																										v830 = v877;
																										break 'b133;
																									}
																								} else {
																									v830 = v827;
																									break 'b133;
																								}
																							} else {
																								v830 = v827;
																								break 'b133;
																							}
																						}
																						'b138: {
																							sta_u32(add64(v188, cat_w(add_r(v763, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v805, v830);
																							v835 = ceq_r(v830, splat(4294967295u32 as u32));
																							v836 = ceq_r(v794, splat(0u32 as u32));
																							v838 = and_r(v835, v836);
																							v839 = and_r(v805, v838);
																							v841 = bsl_r(v839, add_r(v742, splat(1u32 as u32)), v742);
																							v844 = add64(v188, cat_w(add_r(v763, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
																							v845 = lda_u32(v844, v805);
																							v847 = cgt_r(v845, v743);
																							v848 = and_r(v805, v847);
																							v849 = lda_u32(v844, v848);
																							v850 = bsl_r(v848, v849, v743);
																							v851 = v836;
																							v852 = and_r(v805, v851);
																							v853 = bic_r(v805, v851);
																							v854 = any(&v852);
																							if v854 {
																								v887 = bsl_r(v852, add_r(v744, splat(1u32 as u32)), v744);
																								sta_u32(add64(v188, cat_w(add_r(v197, mul_r(splat(4u32 as u32), v744)), R([vdupq_n_u32(0); 1]))), v852, v758);
																								v895 = v887;
																								break 'b138;
																							} else {
																								v895 = v744;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v896 = any(&v853);
																							if v896 {
																								'b144: {
																									v899 = ceq_r(v794, splat(1u32 as u32));
																									v900 = and_r(v853, v899);
																									v901 = bic_r(v853, v899);
																									v902 = any(&v900);
																									if v902 {
																										v911 = bsl_r(v900, add_r(v745, splat(1u32 as u32)), v745);
																										sta_u32(add64(v188, cat_w(add_r(v628, mul_r(splat(4u32 as u32), v745)), R([vdupq_n_u32(0); 1]))), v900, v758);
																										v919 = v911;
																										break 'b144;
																									} else {
																										v919 = v745;
																										break 'b144;
																									}
																								}
																								v920 = any(&v901);
																								if v920 {
																									'b157: {
																										v922 = ceq_r(v794, splat(2u32 as u32));
																										v923 = v922;
																										v924 = and_r(v901, v923);
																										v925 = any(&v924);
																										if v925 {
																											'b162: {
																												v931 = lda_u32(add64(v188, cat_w(add_r(v768, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v924);
																												v932 = lda_u32(v810, v924);
																												v933 = ceq_r(v931, v932);
																												v934 = v933;
																												v935 = bic_r(v924, v934);
																												v936 = any(&v935);
																												if v936 {
																													v945 = (l64(v188)[first(&v935)] as u64);
																													v946 = (words1(v189)[first(&v935)] as u32);
																													v947 = (words1(v195)[first(&v935)] as u32);
																													v948 = (words1(v931)[first(&v935)] as u32);
																													v949 = (words1(v932)[first(&v935)] as u32);
																													v950 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v935, v945, v946, v947, v948, v949);
																													v951 = bsl_r(v935, splat(if v950 { u32::MAX } else { 0 }), v933);
																													v954 = v951;
																													break 'b162;
																												} else {
																													v954 = v933;
																													break 'b162;
																												}
																											}
																											v955 = bsl_r(v924, v954, v922);
																											v939 = v955;
																											break 'b157;
																										} else {
																											v939 = v922;
																											break 'b157;
																										}
																									}
																									'b166: {
																										v940 = v939;
																										v941 = and_r(v901, v940);
																										v942 = bic_r(v901, v940);
																										v943 = any(&v941);
																										if v943 {
																											v958 = bsl_r(v941, add_r(v746, splat(1u32 as u32)), v746);
																											sta_u32(add64(v188, cat_w(add_r(v630, mul_r(splat(4u32 as u32), v746)), R([vdupq_n_u32(0); 1]))), v941, v758);
																											v966 = v958;
																											break 'b166;
																										} else {
																											v966 = v746;
																											break 'b166;
																										}
																									}
																									v967 = any(&v942);
																									if v967 {
																										'b173: {
																											v969 = and_r(v942, v923);
																											v970 = bic_r(v942, v923);
																											v971 = any(&v969);
																											if v971 {
																												v975 = bsl_r(v969, add_r(v747, splat(1u32 as u32)), v747);
																												sta_u32(add64(v188, cat_w(add_r(v630, mul_r(splat(4u32 as u32), v747)), R([vdupq_n_u32(0); 1]))), v969, v758);
																												v983 = v975;
																												break 'b173;
																											} else {
																												v983 = v747;
																												break 'b173;
																											}
																										}
																										v984 = any(&v970);
																										if v984 {
																											v987 = bsl_r(v970, add_r(v748, splat(1u32 as u32)), v748);
																											sta_u32(add64(v188, cat_w(add_r(v632, mul_r(splat(4u32 as u32), v748)), R([vdupq_n_u32(0); 1]))), v970, v758);
																											(v905, v906, v907, v908) = (v919, v966, v983, v987);
																											break 'b143;
																										} else {
																											(v905, v906, v907, v908) = (v919, v966, v983, v748);
																											break 'b143;
																										}
																									} else {
																										(v905, v906, v907, v908) = (v919, v966, v747, v748);
																										break 'b143;
																									}
																								} else {
																									(v905, v906, v907, v908) = (v919, v746, v747, v748);
																									break 'b143;
																								}
																							} else {
																								(v905, v906, v907, v908) = (v745, v746, v747, v748);
																								break 'b143;
																							}
																						}
																						(v995, v996, v997, v998) = (v805, splat(0u32 as u32), v768, v749);
																						'l145: loop {
																							'b154: {
																								v999 = any(&v995);
																								if v999 {
																									v1005 = clt_r(v996, v767);
																									v1006 = and_r(v995, v1005);
																									v1007 = any(&v1006);
																									if v1007 {
																										'b165: {
																											v1012 = lda_u32(add64(v188, cat_w(v997, R([vdupq_n_u32(0); 1]))), v1006);
																											v1016 = lda_u32(add64(v188, cat_w(add_r(v997, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1006);
																											v1020 = lda_u32(add64(v188, cat_w(add_r(v997, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1006);
																											v1024 = lda_u32(add64(v188, cat_w(add_r(v997, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1006);
																											v1028 = lda_u32(add64(v188, cat_w(add_r(v997, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v1006);
																											v1029 = cne_r(v1012, splat(5u32 as u32));
																											v1031 = and_r(v1029, cne_r(v1012, splat(7u32 as u32)));
																											v1034 = and_r(v1031, ceq_r(and_r(v1024, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1036 = and_r(v1034, cne_r(v1028, splat(0u32 as u32)));
																											v1037 = v1036;
																											v1038 = and_r(v1006, v1037);
																											v1039 = any(&v1038);
																											if v1039 {
																												v1043 = orr_r(v1020, R(core::array::from_fn(|r| vshlq_u32(v1028.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1044 = (l64(v188)[first(&v1038)] as u64);
																												v1045 = (words1(v191)[first(&v1038)] as u32);
																												v1046 = (words1(v193)[first(&v1038)] as u32);
																												v1047 = (words1(v1016)[first(&v1038)] as u32);
																												v1048 = (words1(v1043)[first(&v1038)] as u32);
																												v1049 = ic54616cb27ebf801(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1038, v1044, v1045, v1046, v1047, v1048);
																												v1050 = bsl_r(v1038, splat(if v1049 { u32::MAX } else { 0 }), v1036);
																												v1053 = v1050;
																												break 'b165;
																											} else {
																												v1053 = v1036;
																												break 'b165;
																											}
																										}
																										v1054 = v1053;
																										v1055 = and_r(v1006, v1054);
																										v1057 = bsl_r(v1055, add_r(v998, splat(1u32 as u32)), v998);
																										v1062 = bsl_r(v1006, add_r(v997, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1020)))), v997);
																										v1063 = bic_r(v1006, v164);
																										v1064 = any(&v1063);
																										if v1064 {
																											v1067 = bsl_r(v1063, add_r(v996, splat(1u32 as u32)), v996);
																											(v995, v996, v997, v998) = (v1063, v1067, v1062, v1057);
																											continue 'l145;
																										} else {
																											(v1001, v1002) = (v1062, v1057);
																											break 'b154;
																										}
																									} else {
																										(v1001, v1002) = (v997, v998);
																										break 'b154;
																									}
																								} else {
																									(v1001, v1002) = (v997, v998);
																									break 'b154;
																								}
																							}
																							if v722 {
																								v1072 = add64(v188, cat_w(add_r(v1001, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
																								v1073 = lda_u32(v1072, v805);
																								sta_u32(v1072, v805, orr_r(v1073, splat(16777216u32 as u32)));
																								(v814, v815, v816, v817, v818, v819, v820, v821) = (v841, v850, v895, v905, v906, v907, v908, v1002);
																								break 'b126;
																							} else {
																								(v814, v815, v816, v817, v818, v819, v820, v821) = (v841, v850, v895, v905, v906, v907, v908, v1002);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v814, v815, v816, v817, v818, v819, v820, v821) = (v742, v743, v744, v745, v746, v747, v748, v749);
																					break 'b126;
																				}
																			}
																			v822 = bic_r(v754, v164);
																			v823 = any(&v822);
																			if v823 {
																				v1079 = bsl_r(v822, add_r(v739, splat(1u32 as u32)), v739);
																				(v738, v739, v740, v741, v742, v743, v744, v745, v746, v747, v748, v749) = (v822, v1079, v794, v793, v814, v815, v816, v817, v818, v819, v820, v821);
																				continue 'l104;
																			} else {
																				(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v794, v793, v814, v815, v816, v817, v818, v819, v820, v821);
																				break 'b105;
																			}
																		} else {
																			(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v740, v741, v742, v743, v744, v745, v746, v747, v748, v749);
																			break 'b105;
																		}
																	} else {
																		(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v740, v741, v742, v743, v744, v745, v746, v747, v748, v749);
																		break 'b105;
																	}
																}
															} else {
																(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650);
																break 'b105;
															}
														}
														v735 = bic_r(v663, v164);
														v736 = any(&v735);
														if v736 {
															v1083 = bsl_r(v735, add_r(v636, splat(1u32 as u32)), v636);
															(v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650) = (v735, v1083, v710, v711, v712, v713, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734);
															continue 'l74;
														} else {
															(v653, v654, v655, v656, v657, v658, v659) = (v734, v710, v728, v727, v711, v712, v713);
															break 'b85;
														}
													} else {
														(v653, v654, v655, v656, v657, v658, v659) = (v650, v637, v644, v643, v638, v639, v640);
														break 'b85;
													}
												} else {
													(v653, v654, v655, v656, v657, v658, v659) = (v650, v637, v644, v643, v638, v639, v640);
													break 'b85;
												}
											}
											if v166 {
												'b100: {
													sta_u32(add64(v188, splat64(476u64 as u64)), v165, v653);
													sta_u32(add64(v188, splat64(460u64 as u64)), v165, v654);
													sta_u32(add64(v188, splat64(496u64 as u64)), v165, v655);
													sta_u32(add64(v188, splat64(500u64 as u64)), v165, v442);
													sta_u32(v196, v165, v197);
													sta_u32(add64(v188, splat64(512u64 as u64)), v165, v443);
													sta_u32(add64(v188, splat64(516u64 as u64)), v165, v628);
													sta_u32(add64(v188, splat64(520u64 as u64)), v165, v444);
													sta_u32(add64(v188, splat64(524u64 as u64)), v165, v630);
													sta_u32(add64(v188, splat64(528u64 as u64)), v165, v446);
													sta_u32(add64(v188, splat64(532u64 as u64)), v165, v632);
													sta_u32(add64(v188, splat64(508u64 as u64)), v165, v656);
													sta_u32(add64(v188, splat64(536u64 as u64)), v165, v445);
													v1112 = cne_r(v657, splat(0u32 as u32));
													v1113 = and_r(v165, v1112);
													v1114 = any(&v1113);
													if v1114 {
														sta_u32(add64(v188, splat64(464u64 as u64)), v1113, v657);
														sta_u32(add64(v188, splat64(468u64 as u64)), v1113, v658);
														sta_u32(add64(v188, splat64(472u64 as u64)), v1113, v659);
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1125 = add64(v133, splat64(408u64 as u64));
												v1127 = lda_u32(add64(v188, splat64(492u64 as u64)), v165);
												sta_u32(v1125, v165, sub_r(v1127, splat(320u32 as u32)));
												v1131 = cne_r(v654, splat(0u32 as u32));
												v1132 = and_r(v165, v1131);
												v1133 = any(&v1132);
												if v1133 {
													v1135 = add64(v133, splat64(360u64 as u64));
													sta_u32(v1135, v1132, orr_r(splat(2147483648u32 as u32), v657));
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
							}
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ie24ba43fe7156cc6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v28, a0, a1, a2, v88, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1241c3d91b3f3cca(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v95: R<1>;
	v3 = k;
	v17 = (l64(a0)[first(&v3)] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v3, v19);
	v21 = (l64(a1)[first(&v3)] as u64);
	v23 = eq64(a1, splat64(v21 as u64));
	v24 = bic_r(v3, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a2)[first(&v3)] as u64);
	v28 = eq64(a2, splat64(v26 as u64));
	v29 = bic_r(v3, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		v33 = add64(a2, splat64(220u64 as u64));
		v34 = lda_u32(v33, v3);
		v35 = bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v36 = add64(a0, splat64(184u64 as u64));
		v37 = lda_u64(v36, v3);
		v38 = i5cfaa6a0aaaf62a2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v37, v35);
		v39 = lda_u32(v33, v3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v39, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
		(v46, v47) = (v3, splat(1u32 as u32));
		'l3: loop {
			'b8: {
				v48 = any(&v46);
				if v48 {
					v71 = clt_r(v47, v42);
					v72 = and_r(v46, v71);
					v73 = any(&v72);
					if v73 {
						v77 = bsl_r(v72, mul_r(v47, splat(2u32 as u32)), v47);
						(v46, v47) = (v72, v77);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v50 = add64(a2, splat64(232u64 as u64));
				v51 = lda_u64(v36, v3);
				v52 = lda_u32(v33, v3);
				v54 = i1b06492ccce85ff5(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v50, v51, v38, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v52); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
				v55 = i0e6d23614cb83cd9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, 0u64, 0u32, v54);
				v56 = lda_u64(v36, v3);
				v57 = mul_r(v35, v47);
				v59 = lo::<1, 2>(shr64(v54, (32u64 as u32) % 64));
				v63 = i31d0e2a4b4c52667(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v56, v47, add_r(v57, and_r(v59, sub_r(v47, splat(1u32 as u32)))));
				v64 = lo::<1, 2>(v55);
				v66 = cne_r(v64, splat(0u32 as u32));
				v67 = and_r(v3, v66);
				v68 = any(&v67);
				if v68 {
					{ let a = l64(add64(a1, cat_w(v63, R([vdupq_n_u32(0); 1])))); let xs = words1(v64); let ys = [0; 16]; let b = bits(&v67); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b11;
				} else {
					break 'b11;
				}
			}
			v86 = lo::<1, 2>(shr64(v55, (32u64 as u32) % 64));
			v88 = cne_r(v86, splat(0u32 as u32));
			v89 = and_r(v3, v88);
			v90 = any(&v89);
			if v90 {
				{ let a = l64(add64(add64(a1, cat_w(v63, R([vdupq_n_u32(0); 1]))), splat64(4u64 as u64))); let xs = words1(v86); let ys = [0; 16]; let b = bits(&v89); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	} else {
		id46827b19c192dac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, v21, v26, a3);
		return ;
	}
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i126ba4c5b27b8555(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v31: u64;
	let mut v37: u64;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	v3 = k;
	v12 = (l64(a0)[first(&v3)] as u64);
	v14 = eq64(a0, splat64(v12 as u64));
	v15 = bic_r(v3, v14);
	v16 = any(&v15);
	if v16 {
		'b5: {
			v19 = add64(a0, a1);
			v23 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
			v25 = sub64(v19, cat_w(v23, R([vdupq_n_u32(0); 1])));
			v26 = mul_r(v23, splat(8u32 as u32));
			if ((a3 >= 64u32)) {
				v31 = (!0u64);
				v37 = v31;
				break 'b5;
			} else {
				v35 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
				v37 = v35;
				break 'b5;
			}
		}
		v38 = and_r(a2, splat64(v37 as u64));
		v39 = lda_u64(v25, v3);
		v40 = cat_w(v26, R([vdupq_n_u32(0); 1]));
		v43 = and_r(v39, mvn_r(shlv64(splat64(v37 as u64), and_r(lo::<1, 2>(v40), splat(63)))));
		sta_u64(v25, v3, orr_r(v43, shlv64(v38, and_r(lo::<1, 2>(v40), splat(63)))));
		v47 = cne_r(v26, splat(0u32 as u32));
		v51 = and_r(v47, cgt_r(add_r(v26, splat(a3 as u32)), splat(64u32 as u32)));
		v52 = and_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v55 = sub_r(splat(64u32 as u32), v26);
			v56 = add64(v25, splat64(8u64 as u64));
			v57 = lda_u64(v56, v52);
			v58 = cat_w(v55, R([vdupq_n_u32(0); 1]));
			v61 = and_r(v57, mvn_r(shrv64(splat64(v37 as u64), and_r(lo::<1, 2>(v58), splat(63)))));
			sta_u64(v56, v52, orr_r(v61, shrv64(v38, and_r(lo::<1, 2>(v58), splat(63)))));
			return ;
		} else {
			return ;
		}
	} else {
		i00aaa0637410a674(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
		return ;
	}
}

/// `k0_pass_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i127aa4386fa54ce0(cx: Cx) {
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
	i7fc5f6973939a062(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1297afc5f2d16d61(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i145969500c2e57a5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = ie8b094cbb7b46a24(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = ide8a324545f29784(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1298acd8d93c6114(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v34: R<1>;
	'b4: {
		v3 = k;
		v8 = (l64(a0)[first(&v3)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = (l64(a1)[first(&v3)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v3)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i597e568a244e118e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
			(v30, v31) = (v3, v24);
			'l3: loop {
				'b9: {
					v32 = any(&v30);
					if v32 {
						v39 = ne64(and_r(v31, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v40 = and_r(v30, v39);
						v41 = any(&v40);
						if v41 {
							v45 = i597e568a244e118e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v40, a0, a1, a2, (lo::<1, 2>(v31)));
							v46 = bsl_w(v40, v45, v31);
							(v30, v31) = (v40, v46);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v34 = lo::<1, 2>(v31);
				v28 = v34;
				break 'b4;
			}
		} else {
			v26 = ie22d391636e9831d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, v12, v17, a3);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `phase_gone`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12a223c13597cbeb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v78: R<1>;
	'b3: {
		v2 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v15.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v19;
			break 'b3;
		} else {
			v30 = v17;
			break 'b3;
		}
	}
	v32 = add_r(splat(v30 as u32), mul_r(splat(4u32 as u32), a3));
	v35 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v32), 1);
	v36 = fla(cx.fp as u64 + 9472, 24);
	v37 = mul_r(splat(4u32 as u32), v35);
	v38 = add_r(splat(v21 as u32), v37);
	v41 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v38), 1);
	v42 = fla(cx.fp as u64 + 10240, 24);
	ia9d9429c8a750a62(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v41);
	v44 = fla(cx.fp as u64 + 14848, 24);
	cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 14848), iota(0), 24), &v2, 24);
	cpy(at((cx.fp as u64 + 9472), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v2, 24);
	v47 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
	v48 = sub_r(a3, v47);
	v49 = fla(cx.fp as u64 + 9488, 24);
	v50 = ld_u32(((cx.fp as u64 + 9488)) as *const u8, iota(0), 24);
	v52 = cge_r(v48, v50);
	v53 = and_r(v2, v52);
	v54 = bic_r(v2, v53);
	v55 = any(&v54);
	if v55 {
		v57 = a2.wrapping_add(352u64);
		v58 = (((v57 as u64)) as *const u64).read_unaligned();
		v59 = (v58 as u32);
		v60 = fla(cx.fp as u64 + 9492, 24);
		v61 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
		v62 = add_r(v61, v48);
		v63 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
		v64 = i7f5347f1bd8e4a28(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v54, a0, a1, v63);
		v65 = v59.wrapping_add(40u32);
		v67 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v54, a2, v65, v62, 0u32, v64);
		v68 = (((v57 as u64)) as *const u64).read_unaligned();
		v69 = (v68 as u32);
		v70 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
		v71 = add_r(v70, v48);
		v72 = add_r(splat(v23 as u32), v37);
		v75 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v54, v72), 1);
		v76 = v69.wrapping_add(40u32);
		v78 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v54, a2, v76, v71, 1u32, cat_w(v75, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12b35947fb95b7cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i8366e2a286b21f5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i28f1ac38a4d1c8bd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `kill_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12b8dff39e5770fb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v97: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i4cfd90d907d7be76(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}


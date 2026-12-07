//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_rbound`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i67ea9f573190aa78(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v67: bool;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v226: R<4>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v159: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v254: u64;
	let mut v255: u64;
	let mut v259: u64;
	let mut v260: u64;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: u64;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v292: u64;
	let mut v293: u64;
	let mut v297: u64;
	let mut v298: u64;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<2>;
	let mut v328: R<4>;
	let mut v329: u64;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v336: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v339: u64;
	let mut v340: u64;
	let mut v344: u64;
	let mut v345: u64;
	let mut v337: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v357: bool;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v376: R<4>;
	let mut v377: u64;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v384: u64;
	let mut v385: u64;
	let mut v389: u64;
	let mut v390: u64;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v404: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v416: u64;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v406: R<2>;
	let mut v423: u64;
	let mut v424: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	'b5: {
		v1 = k;
		v13 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32_o(add64(v28, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v33 = id283bf94ed8b0df3(cx, fp.wrapping_add(37376), v1[0], v1[1], v26[0], v26[1], v26[2], v26[3], v32[0], v32[1]);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
		v38 = lda_u32_o(add64(v34, v36), v1);
		v40 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v42 = ceq_r(v33, splat(4294967295u32 as u32));
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v48 = ceq_r(v40, splat(2u32 as u32));
				v49 = and_r(v44, v48);
				v50 = bic_r(v44, v48);
				v51 = any(&v49);
				if v51 {
					'b9: {
						v56 = lda_u64(v25, v49);
						v57 = add64(a0, splat64(200u64 as u64));
						v58 = iffb9066a4485eb9e(cx, fp.wrapping_add(37376), v49[0], v49[1], v56[0], v56[1], v56[2], v56[3], v57[0], v57[1], v57[2], v57[3], v33[0], v33[1]);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((fp as u64).wrapping_add(37376), 56);
							cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((fp as u64).wrapping_add(37384), 56);
							v72 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v77 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 2]))), v61);
							v78 = i3c64adfbc7b7519d(cx, fp.wrapping_add(37376), v61[0], v61[1], v57[0], v57[1], v57[2], v57[3], v58[0], v58[1]);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v43, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v43, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v49, v88);
					v91 = any(&v90);
					if v91 {
						v93 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v57), &v90, 56);
						v95 = fla((fp as u64).wrapping_add(37416), 56);
						v96 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
						v97 = cle_r(v96, splat(1u32 as u32));
						v98 = v97;
						v99 = bic_r(v90, v98);
						v100 = fla((fp as u64).wrapping_add(37420), 56);
						v101 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v106 = and_r(v90, v105);
						v107 = bsl_r(v106, splat(0u32 as u32), v89);
						v108 = orr_r(v88, v106);
						(v65, v66) = (v107, v108);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v43);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v50);
				if v67 {
					'b17: {
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v50);
						v113 = lda_u64(v111, v50);
						v115 = lda_u32_o(add64(v113, splat64(324u64 as u64)), v50);
						v122 = lda_u32_o(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v115, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
						v124 = ia95489696ae03493(cx, fp.wrapping_add(37376), v50[0], v50[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v33[0], v33[1], v40[0], v40[1], v122[0], v122[1]);
						v125 = lda_u64(v25, v50);
						v127 = { let c0: R<4> = add64(a0, splat64(200u64 as u64)); i1676ee59f066ab98(cx, fp.wrapping_add(37376), v50[0], v50[1], v125[0], v125[1], v125[2], v125[3], c0[0], c0[1], c0[2], c0[3], v33[0], v33[1]) };
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v50, v129);
						v131 = bic_r(v50, v129);
						v132 = any(&v130);
						if v132 {
							v140 = ic58fe5a5cc922c00(cx, fp.wrapping_add(37376), v130[0], v130[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v127[0], v127[1]);
							v143 = v140;
							break 'b17;
						} else {
							v143 = splat(v13 as u32);
							break 'b17;
						}
					}
					v144 = bsl_r(v131, splat(0u32 as u32), v143);
					v146 = ceq_r(v124, splat(4294967295u32 as u32));
					v147 = and_r(v50, v146);
					v148 = bsl_r(v147, v144, v65);
					v149 = orr_r(v66, v147);
					v150 = bic_r(v50, v149);
					v151 = any(&v150);
					if v151 {
						'b29: {
							v153 = ceq_r(v40, splat(4u32 as u32));
							v154 = v153;
							v155 = and_r(v150, v154);
							v156 = any(&v155);
							if v156 {
								v159 = lda_u64(v25, v155);
								v166 = lda_u32_o(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v155);
								v168 = bsl_r(v155, ceq_r(v166, splat(4294967295u32 as u32)), v153);
								v171 = v168;
								break 'b29;
							} else {
								v171 = v153;
								break 'b29;
							}
						}
						v172 = v171;
						v173 = and_r(v150, v172);
						v174 = bsl_r(v173, splat(0u32 as u32), v148);
						v175 = orr_r(v149, v173);
						v176 = bic_r(v150, v175);
						v177 = any(&v176);
						if v177 {
							'b44: {
								v179 = fla((fp as u64).wrapping_add(11264), 384);
								v180 = fla((fp as u64).wrapping_add(23552), 384);
								v181 = (l64(a0)[first(&v176) & 7] as u64);
								v183 = eq64(a0, splat64(v181 as u64));
								v184 = bic_r(v176, v183);
								v185 = any(&v184);
								if v185 {
									v188 = (fp as u64).wrapping_add(23552);
									v189 = (fp as u64).wrapping_add(73728);
									i859989464fc06d7b(cx, fp.wrapping_add(37376), v176[0], v176[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v33[0], v33[1], v124[0], v124[1], v188.wrapping_sub(v189));
									break 'b44;
								} else {
									v193 = (fp as u64).wrapping_add(23552);
									v194 = (fp as u64).wrapping_add(73728);
									i15969cefc38dd5dc(cx, fp.wrapping_add(37376), v176[0], v176[1], v181, a1[0], a1[1], a2[0], a2[1], v33[0], v33[1], v124[0], v124[1], v193.wrapping_sub(v194));
									break 'b44;
								}
							}
							cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23552), &v176, 384);
							i8e630ae540965135(cx, fp.wrapping_add(37376), v176[0], v176[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v179[0], v179[1], v179[2], v179[3], a2[0], a2[1], v33[0], v33[1], v127[0], v127[1]);
							v200 = if388b471eb8303d6(cx, fp.wrapping_add(37376), v176[0], v176[1], v179[0], v179[1], v179[2], v179[3]);
							v202 = bsl_r(v176, add_r(v200, v144), v174);
							v203 = orr_r(v175, v176);
							(v135, v136) = (v203, v202);
							break 'b16;
						} else {
							(v135, v136) = (v175, v174);
							break 'b16;
						}
					} else {
						(v135, v136) = (v149, v148);
						break 'b16;
					}
				} else {
					(v135, v136) = (v66, v65);
					break 'b16;
				}
			}
			v137 = bic_r(v44, v135);
			v138 = any(&v137);
			if v138 {
				'b28: {
					v205 = lda_u64(v25, v137);
					v206 = mul_r(splat(8u32 as u32), v33);
					v212 = lda_u32_o(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v137);
					v213 = lda_u64(v25, v137);
					v219 = lda_u32_o(add64(v213, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v137);
					v220 = ceq_r(v212, splat(4294967295u32 as u32));
					v221 = v220;
					v222 = bic_r(v137, v221);
					v223 = any(&v222);
					if v223 {
						'b30: {
							v226 = fla((fp as u64).wrapping_add(43264), 80);
							v227 = (l64(a0)[first(&v222) & 7] as u64);
							v229 = eq64(a0, splat64(v227 as u64));
							v230 = bic_r(v222, v229);
							v231 = any(&v230);
							if v231 {
								v254 = (fp as u64).wrapping_add(43264);
								v255 = (fp as u64).wrapping_add(55296);
								ie6602ad39e268666(cx, fp.wrapping_add(46592), v222[0], v222[1], a0[0], a0[1], a0[2], a0[3], v212[0], v212[1], v254.wrapping_sub(v255));
								break 'b30;
							} else {
								v259 = (fp as u64).wrapping_add(43264);
								v260 = (fp as u64).wrapping_add(55296);
								ifb83bfaadca1cf06(cx, fp.wrapping_add(46592), v222[0], v222[1], v227, v212[0], v212[1], v259.wrapping_sub(v260));
								break 'b30;
							}
						}
						v265 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v266 = bsl_r(v222, v265, splat(0u32 as u32));
						v234 = v266;
						break 'b28;
					} else {
						v234 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b37: {
					v235 = lda_u64(v27, v137);
					v237 = lda_u32_o(add64(v235, v36), v137);
					v241 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
					v242 = bic_r(v137, v241);
					v243 = bsl_r(v242, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v244 = i1826bb29de0b1e65(cx, fp.wrapping_add(37376), v137[0], v137[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
					v245 = add64(a0, splat64(200u64 as u64));
					v246 = ie25edb1e51098161(cx, fp.wrapping_add(37376), v137[0], v137[1], v245[0], v245[1], v245[2], v245[3], v243[0], v243[1], v244[0], v244[1]);
					v248 = { let c0: R<2> = sub_r(R([vdupq_n_u32(0); 2]), v243); ie25edb1e51098161(cx, fp.wrapping_add(37376), v137[0], v137[1], v245[0], v245[1], v245[2], v245[3], c0[0], c0[1], v244[0], v244[1]) };
					v250 = ceq_r(v219, splat(4294967295u32 as u32));
					v251 = and_r(v137, v250);
					v252 = any(&v251);
					if v252 {
						v270 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])));
						v271 = and_r(v251, v270);
						v272 = bsl_r(v271, splat(0u32 as u32), v136);
						v273 = orr_r(v135, v271);
						v274 = bic_r(v251, v273);
						v275 = any(&v274);
						if v275 {
							'b45: {
								v283 = fla((fp as u64).wrapping_add(12288), 384);
								v284 = fla((fp as u64).wrapping_add(24576), 384);
								v285 = (l64(a0)[first(&v274) & 7] as u64);
								v287 = eq64(a0, splat64(v285 as u64));
								v288 = bic_r(v274, v287);
								v289 = any(&v288);
								if v289 {
									v292 = (fp as u64).wrapping_add(24576);
									v293 = (fp as u64).wrapping_add(55808);
									i0ffc06e7adfb7bb8(cx, fp.wrapping_add(37376), v274[0], v274[1], a0[0], a0[1], a0[2], a0[3], v212[0], v212[1], v292.wrapping_sub(v293));
									break 'b45;
								} else {
									v297 = (fp as u64).wrapping_add(24576);
									v298 = (fp as u64).wrapping_add(55808);
									iff83f045f382973f(cx, fp.wrapping_add(37376), v274[0], v274[1], v285, v212[0], v212[1], v297.wrapping_sub(v298));
									break 'b45;
								}
							}
							cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v274, 384);
							v303 = if388b471eb8303d6(cx, fp.wrapping_add(37376), v274[0], v274[1], v283[0], v283[1], v283[2], v283[3]);
							v304 = bsl_r(v274, v303, v272);
							v305 = orr_r(v273, v274);
							(v278, v279) = (v305, v304);
							break 'b37;
						} else {
							(v278, v279) = (v273, v272);
							break 'b37;
						}
					} else {
						(v278, v279) = (v135, v136);
						break 'b37;
					}
				}
				v280 = bic_r(v137, v278);
				v281 = any(&v280);
				if v281 {
					'b50: {
						v307 = v246;
						v308 = and_r(v280, v307);
						v309 = bic_r(v280, v307);
						v310 = any(&v308);
						if v310 {
							'b53: {
								v313 = bic_r(v308, v250);
								v314 = any(&v313);
								if v314 {
									'b56: {
										v328 = fla((fp as u64).wrapping_add(43264), 80);
										v329 = (l64(a0)[first(&v313) & 7] as u64);
										v331 = eq64(a0, splat64(v329 as u64));
										v332 = bic_r(v313, v331);
										v333 = any(&v332);
										if v333 {
											v339 = (fp as u64).wrapping_add(43264);
											v340 = (fp as u64).wrapping_add(55296);
											ie6602ad39e268666(cx, fp.wrapping_add(46592), v313[0], v313[1], a0[0], a0[1], a0[2], a0[3], v219[0], v219[1], v339.wrapping_sub(v340));
											break 'b56;
										} else {
											v344 = (fp as u64).wrapping_add(43264);
											v345 = (fp as u64).wrapping_add(55296);
											ifb83bfaadca1cf06(cx, fp.wrapping_add(46592), v313[0], v313[1], v329, v219[0], v219[1], v344.wrapping_sub(v345));
											break 'b56;
										}
									}
									v350 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v351 = bsl_r(v313, v350, splat(0u32 as u32));
									v336 = v351;
									break 'b53;
								} else {
									v336 = splat(0u32 as u32);
									break 'b53;
								}
							}
							v337 = sub_r(v336, v234);
							v317 = v337;
							break 'b50;
						} else {
							v317 = splat(v13 as u32);
							break 'b50;
						}
					}
					v318 = bsl_r(v309, splat(0u32 as u32), v317);
					v321 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])));
					v322 = and_r(v280, v321);
					v323 = bsl_r(v322, v318, v279);
					v324 = orr_r(v278, v322);
					v325 = bic_r(v280, v324);
					v326 = any(&v325);
					if v326 {
						(v355, v356) = (v325, v219);
						'l57: loop {
							'b62: {
								v357 = any(&v355);
								if v357 {
									v368 = cne_r(v356, splat(4294967295u32 as u32));
									v371 = and_r(v368, cne_r(v356, v212));
									v372 = and_r(v355, v371);
									v373 = any(&v372);
									if v373 {
										'b67: {
											v376 = fla((fp as u64).wrapping_add(12800), 80);
											v377 = (l64(a0)[first(&v372) & 7] as u64);
											v379 = eq64(a0, splat64(v377 as u64));
											v380 = bic_r(v372, v379);
											v381 = any(&v380);
											if v381 {
												v384 = (fp as u64).wrapping_add(12800);
												v385 = (fp as u64).wrapping_add(46080);
												ie6602ad39e268666(cx, fp.wrapping_add(37376), v372[0], v372[1], a0[0], a0[1], a0[2], a0[3], v356[0], v356[1], v384.wrapping_sub(v385));
												break 'b67;
											} else {
												v389 = (fp as u64).wrapping_add(12800);
												v390 = (fp as u64).wrapping_add(46080);
												ifb83bfaadca1cf06(cx, fp.wrapping_add(37376), v372[0], v372[1], v377, v356[0], v356[1], v389.wrapping_sub(v390));
												break 'b67;
											}
										}
										v395 = ld_u32(((fp as u64).wrapping_add(12800).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v396 = bsl_r(v372, v395, v356);
										v397 = bic_r(v372, v324);
										(v355, v356) = (v397, v396);
										continue 'l57;
									} else {
										break 'b62;
									}
								} else {
									break 'b62;
								}
							}
							v360 = cne_r(v356, v212);
							v361 = and_r(v325, v360);
							v363 = bsl_r(v361, add_r(v318, v234), v323);
							v364 = orr_r(v324, v361);
							v365 = bic_r(v325, v364);
							v366 = any(&v365);
							if v366 {
								(v401, v402, v403) = (v365, v219, v318);
								'l68: loop {
									'b73: {
										v404 = any(&v401);
										if v404 {
											v409 = cne_r(v402, v212);
											v410 = and_r(v401, v409);
											v411 = any(&v410);
											if v411 {
												'b76: {
													v414 = fla((fp as u64).wrapping_add(12800), 80);
													v415 = fla((fp as u64).wrapping_add(15360), 80);
													v416 = (l64(a0)[first(&v410) & 7] as u64);
													v418 = eq64(a0, splat64(v416 as u64));
													v419 = bic_r(v410, v418);
													v420 = any(&v419);
													if v420 {
														v423 = (fp as u64).wrapping_add(15360);
														v424 = (fp as u64).wrapping_add(46080);
														ie6602ad39e268666(cx, fp.wrapping_add(37376), v410[0], v410[1], a0[0], a0[1], a0[2], a0[3], v402[0], v402[1], v423.wrapping_sub(v424));
														break 'b76;
													} else {
														v428 = (fp as u64).wrapping_add(15360);
														v429 = (fp as u64).wrapping_add(46080);
														ifb83bfaadca1cf06(cx, fp.wrapping_add(37376), v410[0], v410[1], v416, v402[0], v402[1], v428.wrapping_sub(v429));
														break 'b76;
													}
												}
												cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(15360), &v410, 80);
												v435 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v436 = ibdef143e38c1715e(cx, fp.wrapping_add(37376), v410[0], v410[1], v414[0], v414[1], v414[2], v414[3]);
												v438 = bsl_r(v410, add_r(v403, v436), v403);
												v439 = bsl_r(v410, v435, v402);
												v440 = bic_r(v410, v364);
												(v401, v402, v403) = (v440, v439, v438);
												continue 'l68;
											} else {
												break 'b73;
											}
										} else {
											break 'b73;
										}
									}
									v406 = bsl_r(v365, v403, v363);
									v54 = v406;
									break 'b5;
								}
							} else {
								v54 = v363;
								break 'b5;
							}
						}
					} else {
						v54 = v323;
						break 'b5;
					}
				} else {
					v54 = v279;
					break 'b5;
				}
			} else {
				v54 = v136;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `ch_rank_seen`, called.
pub(super) unsafe extern "C" fn i67ff7a58ad283a10(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32, a8_0: uint32x4_t, a8_1: uint32x4_t, a8_2: uint32x4_t, a8_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a8 = R([a8_0, a8_1, a8_2, a8_3]);
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v16: bool;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v73: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v134: R<2>;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v22 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a7)) {
			(v25, v26, v27, v28) = (v3, 0u32, splat(if v16 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				v29 = fla((fp as u64).wrapping_add(9216), 8);
				v30 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v26 as u32); ief193da2587506fd(cx, fp.wrapping_add(34304), v25[0], v25[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a6[0], a6[1], c2[0], c2[1], v29[0], v29[1], v29[2], v29[3]) };
				v31 = ceq_r(v30, splat(1u32 as u32));
				v32 = v31;
				v33 = and_r(v25, v32);
				v34 = ld64n((fp as u64).wrapping_add(9216) as u64);
				v37 = and_r(v31, eq64(v34, a8));
				v38 = and_r(v25, v37);
				v39 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v27);
				v40 = orr_r(v28, v38);
				v41 = bic_r(v25, v40);
				v42 = any(&v41);
				if v42 {
					v51 = v26.wrapping_add(1u32);
					if v42 {
						if ((v51 < a7)) {
							(v25, v26, v27, v28) = (v41, v51, v39, v40);
							continue 'l3;
						} else {
							(v44, v45) = (v40, v39);
							break 'b4;
						}
					} else {
						(v44, v45) = (v40, v39);
						break 'b4;
					}
				} else {
					(v44, v45) = (v40, v39);
					break 'b4;
				}
			}
		} else {
			(v44, v45) = (v14, splat(if v16 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v46 = bic_r(v3, v44);
		v47 = any(&v46);
		if v47 {
			v59 = fla((fp as u64).wrapping_add(8960), 384);
			v60 = fla((fp as u64).wrapping_add(41728), 384);
			v61 = (fp as u64).wrapping_add(41728);
			v62 = (fp as u64).wrapping_add(98304);
			i2b9ec4c6a092bf0a(cx, fp.wrapping_add(66560), v46[0], v46[1], a0, v22, 0u32, a2[0], a2[1], a2[2], a2[3], 1u32, a3[0], a3[1], a3[2], a3[3], v61.wrapping_sub(v62));
			v65 = fla((fp as u64).wrapping_add(54272), 4);
			v67 = fla((fp as u64).wrapping_add(21248), 4);
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(41728), &v46, 384);
			v70 = i287fc33d2de4e71c(cx, fp.wrapping_add(34304), v46[0], v46[1], v59[0], v59[1], v59[2], v59[3]);
			(v75, v76, v77, v78) = (v46, v70, v45, v44);
			'l11: loop {
				'b19: {
					v79 = any(&v75);
					if v79 {
						v87 = cne_r(v76, splat(4294967295u32 as u32));
						v88 = and_r(v75, v87);
						v89 = any(&v88);
						if v89 {
							'b22: {
								v92 = i267563597462cdb0(cx, fp.wrapping_add(41984), v88[0], v88[1], a0, v22, v76[0], v76[1], 2u32);
								v93 = eq64(v92, a4);
								v94 = v93;
								v95 = and_r(v88, v94);
								v96 = any(&v95);
								if v96 {
									v99 = i267563597462cdb0(cx, fp.wrapping_add(41984), v95[0], v95[1], a0, v22, v76[0], v76[1], 3u32);
									v101 = bsl_r(v95, ge64s(v99, splat64((0i64 as i64) as u64)), v93);
									v104 = v101;
									break 'b22;
								} else {
									v104 = v93;
									break 'b22;
								}
							}
							'b25: {
								v106 = and_r(v104, cne_r(v76, a5));
								v107 = v106;
								v108 = and_r(v88, v107);
								v109 = any(&v108);
								if v109 {
									v111 = i267563597462cdb0(cx, fp.wrapping_add(41984), v108[0], v108[1], a0, v22, v76[0], v76[1], 3u32);
									v112 = i267563597462cdb0(cx, fp.wrapping_add(41984), v108[0], v108[1], a0, v22, a6[0], a6[1], 3u32);
									v114 = bsl_r(v108, lt64s(v111, v112), v106);
									v117 = v114;
									break 'b25;
								} else {
									v117 = v106;
									break 'b25;
								}
							}
							'b28: {
								v118 = v117;
								v119 = and_r(v88, v118);
								v120 = any(&v119);
								if v120 {
									v122 = i35042b0416157b7f(cx, fp.wrapping_add(34304), v119[0], v119[1], a0, a1, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v76[0], v76[1], a8[0], a8[1], a8[2], a8[3]);
									v123 = bsl_r(v119, v122, v117);
									v126 = v123;
									break 'b28;
								} else {
									v126 = v117;
									break 'b28;
								}
							}
							v127 = v126;
							v128 = and_r(v88, v127);
							v129 = bsl_r(v128, splat(if true { u32::MAX } else { 0 }), v77);
							v130 = orr_r(v78, v128);
							v131 = bic_r(v88, v130);
							v132 = any(&v131);
							if v132 {
								v134 = i287fc33d2de4e71c(cx, fp.wrapping_add(34304), v131[0], v131[1], v59[0], v59[1], v59[2], v59[3]);
								(v75, v76, v77, v78) = (v131, v134, v129, v130);
								continue 'l11;
							} else {
								(v81, v82) = (v130, v129);
								break 'b19;
							}
						} else {
							(v81, v82) = (v78, v77);
							break 'b19;
						}
					} else {
						(v81, v82) = (v78, v77);
						break 'b19;
					}
				}
				v83 = bic_r(v46, v81);
				v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v82);
				v73 = v84;
				break 'b12;
			}
		} else {
			v73 = v45;
			break 'b12;
		}
	}
	return v73;
}

/// `wv_settled`, called.
pub(super) unsafe extern "C" fn i68115aefcd584597(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v21), 1);
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32))));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
		v34 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32))));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v34), 1);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v31.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v78 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v81 = ldg_u32_o(base_on(&v75, 0u64.wrapping_add((a1 as u64))), ix_on(v75, v78), 1);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 2]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `wave_head_header_inner`, called.
pub(super) unsafe extern "C" fn i683ae24a521ea179(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v123: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v147: u32;
	let mut v142: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v160: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v174: u32;
	let mut v200: u32;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v213: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u64;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v241: u32;
	let mut v245: u32;
	let mut v227: u32;
	let mut v253: u32;
	let mut v248: u32;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v266: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u32;
	let mut v294: u32;
	let mut v298: u32;
	let mut v280: u32;
	let mut v306: u32;
	let mut v301: u32;
	let mut v308: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v319: u32;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v328: u64;
	let mut v341: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v345: u32;
	let mut v347: u32;
	let mut v351: u32;
	let mut v333: u32;
	let mut v359: u32;
	let mut v354: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v372: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v381: u64;
	let mut v394: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: u32;
	let mut v404: u32;
	let mut v386: u32;
	let mut v412: u32;
	let mut v407: u32;
	let mut v414: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v419: u64;
	let mut v420: u32;
	let mut v421: u64;
	let mut v425: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v447: u64;
	let mut v448: u32;
	let mut v449: u64;
	let mut v451: u32;
	let mut v453: u32;
	let mut v457: u32;
	let mut v439: u32;
	let mut v465: u32;
	let mut v460: u32;
	let mut v467: u32;
	let mut v468: u64;
	let mut v469: u32;
	let mut v472: u64;
	let mut v473: u32;
	let mut v474: u64;
	let mut v478: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v487: u64;
	let mut v500: u64;
	let mut v501: u32;
	let mut v502: u64;
	let mut v504: u32;
	let mut v506: u32;
	let mut v510: u32;
	let mut v492: u32;
	let mut v513: u32;
	let mut v515: u32;
	let mut v516: u64;
	let mut v517: u32;
	let mut v520: u64;
	let mut v521: u32;
	let mut v522: u64;
	let mut v526: u32;
	let mut v529: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v535: u64;
	let mut v540: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(37888);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20992), v13[0], v13[1], v67.wrapping_sub(v68));
	v71 = fla((fp as u64).wrapping_add(7936), 176);
	v72 = (l64(v71)[first(&v13) & 7] as u64);
	core::ptr::copy((v72 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v75 = (((v67.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v76 = i21caf6f2fed31640(cx, fp.wrapping_add(20992), v13[0], v13[1], a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20992), v13[0], v13[1], v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v65) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v97 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v98 = (v97 != 0u32);
			if v98 {
				v105 = v98;
				break 'b5;
			} else {
				v102 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v103 = (v102 != 0u32);
				v105 = v103;
				break 'b5;
			}
		}
		if v105 {
			return ;
		} else {
			v110 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v115 = (((v94.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v110, splat(v115 as u32));
			v118 = and_r(v13, v117);
			v119 = bic_r(v13, v118);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v122 = v87.wrapping_add(16u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v123.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v129 = v84.wrapping_add(52u64);
							v130 = (((v129 as u64)) as *const u32).read_unaligned();
							v131 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v130);
							v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v135 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v139 = v133.wrapping_add(128u32.wrapping_mul(v135.wrapping_mul(8u32).wrapping_add(0u32)));
							if v120 {
								v147 = 0u32;
								'l15: loop {
									v149 = (((v84.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v150 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v149);
									v151 = 4u32.wrapping_mul(v147);
									v154 = v150.wrapping_add(((344u32.wrapping_add(v151) as u64)));
									v155 = (((v129 as u64)) as *const u32).read_unaligned();
									v156 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v155);
									v160 = (((v156.wrapping_add(((v139.wrapping_add(v151) as u64))) as u64)) as *const u32).read_unaligned();
									(((v154 as u64)) as *mut u32).write_unaligned(v160);
									if v120 {
										v174 = v147.wrapping_add(1u32);
										if v120 {
											if ((v174 < 32u32)) {
												v147 = v174;
												continue 'l15;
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
							} else {
								break 'b16;
							}
						}
						v163 = v84.wrapping_add(20u64);
						v164 = (((v163 as u64)) as *const u32).read_unaligned();
						v165 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v164);
						v166 = (((v163 as u64)) as *const u32).read_unaligned();
						v167 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v119[0], v119[1], v75, v166);
						v169 = (((v167.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v119[0], v119[1], v165, v169);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v142 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v142.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v182 = v84.wrapping_add(52u64);
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							v184 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v183);
							v186 = (((v184.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v188 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v192 = v186.wrapping_add(128u32.wrapping_mul(v188.wrapping_mul(8u32).wrapping_add(1u32)));
							if v120 {
								v200 = 0u32;
								'l26: loop {
									v202 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v203 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v202);
									v204 = 4u32.wrapping_mul(v200);
									v207 = v203.wrapping_add(((344u32.wrapping_add(v204) as u64)));
									v208 = (((v182 as u64)) as *const u32).read_unaligned();
									v209 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v208);
									v213 = (((v209.wrapping_add(((v192.wrapping_add(v204) as u64))) as u64)) as *const u32).read_unaligned();
									(((v207 as u64)) as *mut u32).write_unaligned(v213);
									if v120 {
										v227 = v200.wrapping_add(1u32);
										if v120 {
											if ((v227 < 32u32)) {
												v200 = v227;
												continue 'l26;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								}
							} else {
								break 'b27;
							}
						}
						v216 = v84.wrapping_add(24u64);
						v217 = (((v216 as u64)) as *const u32).read_unaligned();
						v218 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v217);
						v219 = (((v216 as u64)) as *const u32).read_unaligned();
						v220 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v119[0], v119[1], v75, v219);
						v222 = (((v220.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v119[0], v119[1], v218, v222);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v195 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v195.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v235 = v84.wrapping_add(52u64);
							v236 = (((v235 as u64)) as *const u32).read_unaligned();
							v237 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v236);
							v239 = (((v237.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v241 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v245 = v239.wrapping_add(128u32.wrapping_mul(v241.wrapping_mul(8u32).wrapping_add(2u32)));
							if v120 {
								v253 = 0u32;
								'l39: loop {
									v255 = (((v84.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v256 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v255);
									v257 = 4u32.wrapping_mul(v253);
									v260 = v256.wrapping_add(((344u32.wrapping_add(v257) as u64)));
									v261 = (((v235 as u64)) as *const u32).read_unaligned();
									v262 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v261);
									v266 = (((v262.wrapping_add(((v245.wrapping_add(v257) as u64))) as u64)) as *const u32).read_unaligned();
									(((v260 as u64)) as *mut u32).write_unaligned(v266);
									if v120 {
										v280 = v253.wrapping_add(1u32);
										if v120 {
											if ((v280 < 32u32)) {
												v253 = v280;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v269 = v84.wrapping_add(28u64);
						v270 = (((v269 as u64)) as *const u32).read_unaligned();
						v271 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v270);
						v272 = (((v269 as u64)) as *const u32).read_unaligned();
						v273 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v119[0], v119[1], v75, v272);
						v275 = (((v273.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v119[0], v119[1], v271, v275);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v248 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v248.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v288 = v84.wrapping_add(52u64);
							v289 = (((v288 as u64)) as *const u32).read_unaligned();
							v290 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v289);
							v292 = (((v290.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v294 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v298 = v292.wrapping_add(128u32.wrapping_mul(v294.wrapping_mul(8u32).wrapping_add(3u32)));
							if v120 {
								v306 = 0u32;
								'l52: loop {
									v308 = (((v84.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v309 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v308);
									v310 = 4u32.wrapping_mul(v306);
									v313 = v309.wrapping_add(((344u32.wrapping_add(v310) as u64)));
									v314 = (((v288 as u64)) as *const u32).read_unaligned();
									v315 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v314);
									v319 = (((v315.wrapping_add(((v298.wrapping_add(v310) as u64))) as u64)) as *const u32).read_unaligned();
									(((v313 as u64)) as *mut u32).write_unaligned(v319);
									if v120 {
										v333 = v306.wrapping_add(1u32);
										if v120 {
											if ((v333 < 32u32)) {
												v306 = v333;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v322 = v84.wrapping_add(32u64);
						v323 = (((v322 as u64)) as *const u32).read_unaligned();
						v324 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v323);
						v325 = (((v322 as u64)) as *const u32).read_unaligned();
						v326 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v119[0], v119[1], v75, v325);
						v328 = (((v326.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v119[0], v119[1], v324, v328);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v301 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v301.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v341 = v84.wrapping_add(52u64);
							v342 = (((v341 as u64)) as *const u32).read_unaligned();
							v343 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v342);
							v345 = (((v343.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v347 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v351 = v345.wrapping_add(128u32.wrapping_mul(v347.wrapping_mul(8u32).wrapping_add(4u32)));
							if v120 {
								v359 = 0u32;
								'l65: loop {
									v361 = (((v84.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v362 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v361);
									v363 = 4u32.wrapping_mul(v359);
									v366 = v362.wrapping_add(((344u32.wrapping_add(v363) as u64)));
									v367 = (((v341 as u64)) as *const u32).read_unaligned();
									v368 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v367);
									v372 = (((v368.wrapping_add(((v351.wrapping_add(v363) as u64))) as u64)) as *const u32).read_unaligned();
									(((v366 as u64)) as *mut u32).write_unaligned(v372);
									if v120 {
										v386 = v359.wrapping_add(1u32);
										if v120 {
											if ((v386 < 32u32)) {
												v359 = v386;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v375 = v84.wrapping_add(36u64);
						v376 = (((v375 as u64)) as *const u32).read_unaligned();
						v377 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v376);
						v378 = (((v375 as u64)) as *const u32).read_unaligned();
						v379 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v119[0], v119[1], v75, v378);
						v381 = (((v379.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v119[0], v119[1], v377, v381);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v354 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v354.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v394 = v84.wrapping_add(52u64);
							v395 = (((v394 as u64)) as *const u32).read_unaligned();
							v396 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v395);
							v398 = (((v396.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v400 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v404 = v398.wrapping_add(128u32.wrapping_mul(v400.wrapping_mul(8u32).wrapping_add(5u32)));
							if v120 {
								v412 = 0u32;
								'l78: loop {
									v414 = (((v84.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v415 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v414);
									v416 = 4u32.wrapping_mul(v412);
									v419 = v415.wrapping_add(((344u32.wrapping_add(v416) as u64)));
									v420 = (((v394 as u64)) as *const u32).read_unaligned();
									v421 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v420);
									v425 = (((v421.wrapping_add(((v404.wrapping_add(v416) as u64))) as u64)) as *const u32).read_unaligned();
									(((v419 as u64)) as *mut u32).write_unaligned(v425);
									if v120 {
										v439 = v412.wrapping_add(1u32);
										if v120 {
											if ((v439 < 32u32)) {
												v412 = v439;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v428 = v84.wrapping_add(40u64);
						v429 = (((v428 as u64)) as *const u32).read_unaligned();
						v430 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v429);
						v431 = (((v428 as u64)) as *const u32).read_unaligned();
						v432 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v119[0], v119[1], v75, v431);
						v434 = (((v432.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v119[0], v119[1], v430, v434);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v407 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v407.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v447 = v84.wrapping_add(52u64);
							v448 = (((v447 as u64)) as *const u32).read_unaligned();
							v449 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v448);
							v451 = (((v449.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v453 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v457 = v451.wrapping_add(128u32.wrapping_mul(v453.wrapping_mul(8u32).wrapping_add(6u32)));
							if v120 {
								v465 = 0u32;
								'l91: loop {
									v467 = (((v84.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v468 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v467);
									v469 = 4u32.wrapping_mul(v465);
									v472 = v468.wrapping_add(((344u32.wrapping_add(v469) as u64)));
									v473 = (((v447 as u64)) as *const u32).read_unaligned();
									v474 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v473);
									v478 = (((v474.wrapping_add(((v457.wrapping_add(v469) as u64))) as u64)) as *const u32).read_unaligned();
									(((v472 as u64)) as *mut u32).write_unaligned(v478);
									if v120 {
										v492 = v465.wrapping_add(1u32);
										if v120 {
											if ((v492 < 32u32)) {
												v465 = v492;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v481 = v84.wrapping_add(44u64);
						v482 = (((v481 as u64)) as *const u32).read_unaligned();
						v483 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v482);
						v484 = (((v481 as u64)) as *const u32).read_unaligned();
						v485 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v119[0], v119[1], v75, v484);
						v487 = (((v485.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v119[0], v119[1], v483, v487);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v460 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v460.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v500 = v84.wrapping_add(52u64);
						v501 = (((v500 as u64)) as *const u32).read_unaligned();
						v502 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v501);
						v504 = (((v502.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v506 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v510 = v504.wrapping_add(128u32.wrapping_mul(v506.wrapping_mul(8u32).wrapping_add(7u32)));
						if v120 {
							v513 = 0u32;
							'l103: loop {
								v515 = (((v84.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v516 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v515);
								v517 = 4u32.wrapping_mul(v513);
								v520 = v516.wrapping_add(((344u32.wrapping_add(v517) as u64)));
								v521 = (((v500 as u64)) as *const u32).read_unaligned();
								v522 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v521);
								v526 = (((v522.wrapping_add(((v510.wrapping_add(v517) as u64))) as u64)) as *const u32).read_unaligned();
								(((v520 as u64)) as *mut u32).write_unaligned(v526);
								if v120 {
									v540 = v513.wrapping_add(1u32);
									if v120 {
										if ((v540 < 32u32)) {
											v513 = v540;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v529 = v84.wrapping_add(48u64);
					v530 = (((v529 as u64)) as *const u32).read_unaligned();
					v531 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v119[0], v119[1], v67, v530);
					v532 = (((v529 as u64)) as *const u32).read_unaligned();
					v533 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v119[0], v119[1], v75, v532);
					v535 = (((v533.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20992), v119[0], v119[1], v531, v535);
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

/// `ch_is_agg`, called.
pub(super) unsafe extern "C" fn i683d8eef90c59fb4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	'b3: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = (l64(a1)[first(&v1) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
			v20 = { let c0: R<2> = splat(4u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(8192), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v19[0], v19[1], a2[0], a2[1], c0[0], c0[1]) };
			v22 = lda_u32_o(add64(a1, splat64(432u64 as u64)), v1);
			v24 = eq64(v20, cat_w(v22, R([vdupq_n_u32(0); 2])));
			v28 = v24;
			break 'b3;
		} else {
			v26 = i9b8b844978af3f6f(cx, fp.wrapping_add(0), v1[0], v1[1], v7, v11, a2[0], a2[1]);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `wave_join_write_items`'s chunk of every lane.
pub(super) unsafe fn i688a6cb2ad3156b8(cx: Cx) {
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
	ia63d070897e84161(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `po_rel`, called.
pub(super) unsafe extern "C" fn i68a4d894e1ba92a8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = clt_r(a2, splat(64u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v18);
		v21 = any(&v19);
		if v21 {
			v24 = v15.wrapping_add(1712u32).wrapping_add(2200u32);
			v26 = add_r(splat(v24 as u32), mul_r(splat(8u32 as u32), a2));
			v29 = ldg_u64_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v19, v26), 1);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v20);
		if v33 {
			v35 = a1.wrapping_add(72u64);
			v36 = i8a99bc9135b3af1c(cx, fp.wrapping_add(11776), v20[0], v20[1], a0, a1, a2[0], a2[1]);
			v37 = i644a920f2e602e31(cx, fp.wrapping_add(11776), v20[0], v20[1], a0, v16, v35, v36[0], v36[1]);
			v38 = bsl_w(v20, v37, v32);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v32;
			break 'b6;
		}
	}
	return v41;
}

/// `wv_counts`, called.
pub(super) unsafe extern "C" fn i68bd8d8e7e511d7d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v85: u32;
	let mut v36: u32;
	let mut v42: bool;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v59: bool;
	let mut v57: bool;
	let mut v64: bool;
	let mut v62: bool;
	let mut v69: bool;
	let mut v67: bool;
	let mut v74: bool;
	let mut v72: bool;
	let mut v83: u32;
	'b3: {
		v1 = k;
		v19 = iafca34f60cb4db6d(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, a3, a4);
		v20 = a2.wrapping_add(324u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v28 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v21.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = ib7895ca422e7f5ad(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, v28, a4);
		if ((v19 == 4294967295u32)) {
			v85 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (((a0.wrapping_add(((v29.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((!((((v36 & 16777216u32)) != 0u32)))) {
				v85 = 4294967295u32;
				break 'b3;
			} else {
				v42 = i3687063f21585c01(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, v29);
				if v42 {
					v85 = 4294967295u32;
					break 'b3;
				} else {
					'b10: {
						v45 = (((v20 as u64)) as *const u32).read_unaligned();
						v52 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v45.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v53 = ie7243c39e06cbb82(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v52);
						v54 = (v53 == 0u32);
						if v54 {
							v59 = v54;
							break 'b10;
						} else {
							v57 = (v53 == 5u32);
							v59 = v57;
							break 'b10;
						}
					}
					'b13: {
						if v59 {
							v64 = v59;
							break 'b13;
						} else {
							v62 = (v53 == 6u32);
							v64 = v62;
							break 'b13;
						}
					}
					'b16: {
						if v64 {
							v69 = v64;
							break 'b16;
						} else {
							v67 = (v53 == 10u32);
							v69 = v67;
							break 'b16;
						}
					}
					'b19: {
						if v69 {
							v74 = v69;
							break 'b19;
						} else {
							v72 = (v53 == 11u32);
							v74 = v72;
							break 'b19;
						}
					}
					if v74 {
						v85 = 4294967295u32;
						break 'b3;
					} else {
						v83 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v19).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v85 = v83;
						break 'b3;
					}
				}
			}
		}
	}
	return v85;
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe extern "C" fn i68f878073d18c831(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v25: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v32: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v33: R<2>;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v11 = ia5cb58a73e8dcb0e(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a1, a2, a3[0], a3[1]);
		v13 = lo::<2, 4>(shr64(v11, (32u64 as u32) % 64));
		v14 = lo::<2, 4>(v11);
		v16 = ceq_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i45ec0de87a6a1376(cx, fp.wrapping_add(3072), v18[0], v18[1], a0, v13[0], v13[1], 0u32, 4u32);
			v22 = lo::<2, 4>(v21);
			(v27, v28, v29) = (v18, 1u32, v22);
			'l3: loop {
				'b9: {
					v30 = any(&v27);
					if v30 {
						v36 = cle_r(splat(v28 as u32), v14);
						v37 = and_r(v27, v36);
						v38 = any(&v37);
						if v38 {
							v43 = { let c0: R<2> = add_r(sub_r(a3, v14), splat(v28 as u32)); i6c1e44d3669793b9(cx, fp.wrapping_add(3072), v37[0], v37[1], a0, a1, a2, v13[0], v13[1], v28, 1u32, 2u32, c0[0], c0[1]) };
							v45 = bsl_r(v37, add_r(v29, v43), v29);
							v46 = bic_r(v37, v17);
							v47 = any(&v46);
							if v47 {
								v50 = v28.wrapping_add(1u32);
								(v27, v28, v29) = (v46, v50, v45);
								continue 'l3;
							} else {
								v32 = v45;
								break 'b9;
							}
						} else {
							v32 = v29;
							break 'b9;
						}
					} else {
						v32 = v29;
						break 'b9;
					}
				}
				v33 = bsl_r(v18, v32, splat(0u32 as u32));
				v25 = v33;
				break 'b4;
			}
		} else {
			v25 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v25;
}

/// `enc_dict`, called.
pub(super) unsafe extern "C" fn i69304ed566cc7ce1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v19: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v3 = k;
		v16 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const i64).read_unaligned();
		v19 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v21 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v24 = (fp as u64).wrapping_add(8192);
		v25 = (fp as u64).wrapping_add(17920);
		ie8ae46afbc9a9e18(cx, fp.wrapping_add(15360), v3[0], v3[1], v16, v17, v24.wrapping_sub(v25));
		if v19 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v16 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v21 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v23)) {
					v57 = (fp as u64).wrapping_add(13312);
					v58 = a2.wrapping_add(v57);
					core::ptr::copy((v24 as u64) as *const u8, (v58 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v24 as u64)) as *mut u32).write_unaligned(5u32);
					v62 = (fp as u64).wrapping_add(8196);
					(((v62 as u64)) as *mut u32).write_unaligned(v21);
					v64 = (fp as u64).wrapping_add(8200);
					(((v64 as u64)) as *mut u32).write_unaligned(v41);
					v66 = (fp as u64).wrapping_add(8204);
					(((v66 as u64)) as *mut u32).write_unaligned(a1);
					v68 = (fp as u64).wrapping_add(8240);
					(((v68 as u64)) as *mut u64).write_unaligned(v47);
					v70 = (fp as u64).wrapping_add(8248);
					(((v70 as u64)) as *mut u64).write_unaligned(v53);
					v72 = (fp as u64).wrapping_add(13312);
					v73 = a2.wrapping_add(v72);
					core::ptr::copy((v24 as u64) as *const u8, (v73 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v29 = (fp as u64).wrapping_add(13312);
	v30 = a2.wrapping_add(v29);
	core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `probe_open_within`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i6937377c5c1c9fd1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v59: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v81: bool;
	let mut v84: bool;
	let mut v61: u32;
	let mut v65: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v88: bool;
	let mut v91: bool;
	let mut v94: bool;
	let mut v119: u8;
	let mut v120: u32;
	let mut v121: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v243: u32;
	let mut v241: u32;
	let mut v98: u8;
	let mut v99: u32;
	let mut v101: u64;
	let mut v107: bool;
	let mut v110: bool;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v155: bool;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: bool;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v263: u32;
	let mut v265: bool;
	let mut v268: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v270: u64;
	let mut v274: u16;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: bool;
	let mut v281: bool;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<4>;
	let mut v193: i64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v206: bool;
	let mut v282: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v305: bool;
	let mut v225: R<2>;
	let mut v226: u32;
	let mut v227: R<4>;
	let mut v229: i64;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v311: bool;
	let mut v314: bool;
	let mut v306: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v332: bool;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: bool;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v287: u64;
	let mut v291: u16;
	let mut v292: u32;
	let mut v294: u64;
	let mut v301: bool;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v459: u32;
	let mut v346: i64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v355: i64;
	let mut v358: i32;
	let mut v366: u64;
	let mut v370: u32;
	let mut v318: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u32;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v321: bool;
	let mut v382: bool;
	let mut v324: bool;
	let mut v327: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v394: R<2>;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v405: R<4>;
	let mut v407: i64;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v435: R<2>;
	let mut v437: u64;
	let mut v439: u32;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<4>;
	let mut v448: i64;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v424: bool;
	let mut v425: R<2>;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v38 = false;
		v40 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v48 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v49 = (((a1 as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(360u64);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		if ((v51 == 4294967295u32)) {
			v59 = false;
			break 'b3;
		} else {
			'b6: {
				v56 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v57 = (0u32 < v56);
				if v57 {
					v68 = (0u32 < v40);
					v71 = v68;
					break 'b6;
				} else {
					v71 = v57;
					break 'b6;
				}
			}
			'b9: {
				if v71 {
					v74 = (((v42.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v75 = (v74 as u32);
					v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v81 = (v75 == ((((v77.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v84 = v81;
					break 'b9;
				} else {
					v84 = v71;
					break 'b9;
				}
			}
			'b13: {
				if v84 {
					v61 = 0u32;
					'l12: loop {
						v62 = v61.wrapping_add(1u32);
						v63 = any(&v10);
						if v63 {
							'b23: {
								v88 = (v62 < v56);
								if v88 {
									v91 = (v62 < v40);
									v94 = v91;
									break 'b23;
								} else {
									v94 = v88;
									break 'b23;
								}
							}
							'b32: {
								if v94 {
									v98 = (((v42.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
									v99 = (v98 as u32);
									v101 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v107 = (v99 == ((((v101.wrapping_shr(((4u32.wrapping_mul(v62) as u64)) as u32) as u32)) & 15u32)));
									v110 = v107;
									break 'b32;
								} else {
									v110 = v94;
									break 'b32;
								}
							}
							if v110 {
								v61 = v62;
								continue 'l12;
							} else {
								v65 = v62;
								break 'b13;
							}
						} else {
							v65 = v62;
							break 'b13;
						}
					}
				} else {
					v65 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v65 == v56)) {
					if ((v56 < v40)) {
						v119 = (((v42.wrapping_add(((v56 as u64))) as u64)) as *const u8).read_unaligned();
						v120 = (v119 as u32);
						v121 = (((v50 as u64)) as *const u32).read_unaligned();
						if ((v120 == v121)) {
							(v128, v129, v130) = (v10, splat(v44 as u32), splat(v46 as u32));
							'l30: loop {
								'b41: {
									v131 = any(&v128);
									if v131 {
										v134 = clt_r(v129, v130);
										v135 = and_r(v128, v134);
										v136 = any(&v135);
										if v136 {
											v141 = add_r(v129, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v130, v129).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
											v142 = { let c0: R<2> = splat(v56 as u32); i3e71b10bc2dc8550(cx, fp.wrapping_add(6144), v135[0], v135[1], a0, a1, v141[0], v141[1], c0[0], c0[1]) };
											v144 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v142.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v145 = and_r(v135, v144);
											v146 = bic_r(v135, v144);
											v148 = bsl_r(v145, add_r(v141, splat(1u32 as u32)), v129);
											v149 = bsl_r(v146, v141, v130);
											(v128, v129, v130) = (v135, v148, v149);
											continue 'l30;
										} else {
											(v152, v153, v154) = (v10, v129, splat(v46 as u32));
											break 'b41;
										}
									} else {
										(v152, v153, v154) = (v10, v129, splat(v46 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b50: {
										v155 = any(&v152);
										if v155 {
											v158 = clt_r(v153, v154);
											v159 = and_r(v152, v158);
											v160 = any(&v159);
											if v160 {
												v165 = add_r(v153, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v154, v153).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
												v166 = { let c0: R<2> = splat(v56 as u32); i3e71b10bc2dc8550(cx, fp.wrapping_add(6144), v159[0], v159[1], a0, a1, v165[0], v165[1], c0[0], c0[1]) };
												v168 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v166.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v169 = and_r(v159, v168);
												v170 = bic_r(v159, v168);
												v172 = bsl_r(v169, add_r(v165, splat(1u32 as u32)), v153);
												v173 = bsl_r(v170, v165, v154);
												(v152, v153, v154) = (v159, v172, v173);
												continue 'l41;
											} else {
												(v176, v177, v178) = (v10, v129, v153);
												break 'b50;
											}
										} else {
											(v176, v177, v178) = (v10, v129, v153);
											break 'b50;
										}
									}
									'l50: loop {
										'b58: {
											v179 = any(&v176);
											if v179 {
												v182 = clt_r(v177, v178);
												v183 = and_r(v176, v182);
												v184 = any(&v183);
												if v184 {
													v189 = add_r(v177, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v178, v177).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
													v190 = (((v50 as u64)) as *const u32).read_unaligned();
													v191 = { let c0: R<2> = splat(v190 as u32); i66598410ebdce7f2(cx, fp.wrapping_add(6144), v183[0], v183[1], a1, v189[0], v189[1], c0[0], c0[1]) };
													v193 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
													v195 = lt64s(v191, splat64(v193 as u64));
													v196 = and_r(v183, v195);
													v197 = bic_r(v183, v195);
													v199 = bsl_r(v196, add_r(v189, splat(1u32 as u32)), v177);
													v200 = bsl_r(v197, v189, v178);
													(v176, v177, v178) = (v183, v199, v200);
													continue 'l50;
												} else {
													(v203, v204, v205) = (v10, v177, v153);
													break 'b58;
												}
											} else {
												(v203, v204, v205) = (v10, v177, v153);
												break 'b58;
											}
										}
										'l58: loop {
											'b66: {
												v206 = any(&v203);
												if v206 {
													v218 = clt_r(v204, v205);
													v219 = and_r(v203, v218);
													v220 = any(&v219);
													if v220 {
														v225 = add_r(v204, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v205, v204).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														v226 = (((v50 as u64)) as *const u32).read_unaligned();
														v227 = { let c0: R<2> = splat(v226 as u32); i66598410ebdce7f2(cx, fp.wrapping_add(6144), v219[0], v219[1], a1, v225[0], v225[1], c0[0], c0[1]) };
														v229 = (((a0.wrapping_add(376u64) as u64)) as *const i64).read_unaligned();
														v231 = ge64s(splat64(v229 as u64), v227);
														v232 = and_r(v219, v231);
														v233 = bic_r(v219, v231);
														v235 = bsl_r(v232, add_r(v225, splat(1u32 as u32)), v204);
														v236 = bsl_r(v233, v225, v205);
														(v203, v204, v205) = (v219, v235, v236);
														continue 'l58;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
											(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v56);
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v177)[last(&v10)] as u32));
											(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v204)[last(&v10)] as u32));
											v59 = true;
											break 'b3;
										}
									}
								}
							}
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
			'b31: {
				if v48 {
					v243 = 0u32;
					break 'b31;
				} else {
					v241 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v243 = v241;
					break 'b31;
				}
			}
			'b43: {
				if ((0u32 < v243)) {
					(v246, v247, v248, v249) = (v10, 0u32, v16, v38);
					'l42: loop {
						'b51: {
							v250 = i55f2b49d0a64fd3f(cx, fp.wrapping_add(6144), v246[0], v246[1], a1, v247);
							v252 = (((base_on(&v246, (v250.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
							v253 = (v252 == 2u32);
							if v253 {
								v263 = (((base_on(&v246, (v250.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v265 = if any(&v246) { ((v263 > v56)) } else { v253 };
								v268 = v265;
								break 'b51;
							} else {
								v268 = v253;
								break 'b51;
							}
						}
						'b59: {
							if v268 {
								v270 = v250.wrapping_add(8u64);
								v274 = (((base_on(&v246, (v270.wrapping_add(((2u32.wrapping_mul(v56) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v275 = (v274 as u32);
								v276 = (((base_on(&v246, (v50 as u64)) as u64)) as *const u32).read_unaligned();
								v278 = if any(&v246) { ((v275 == v276)) } else { v268 };
								v281 = v278;
								break 'b59;
							} else {
								v281 = v268;
								break 'b59;
							}
						}
						'b69: {
							v282 = any(&v246);
							if v282 {
								'b70: {
									if v57 {
										v311 = if any(&v246) { v281 } else { v57 };
										v314 = v311;
										break 'b70;
									} else {
										v314 = v57;
										break 'b70;
									}
								}
								if v314 {
									(v284, v285, v286) = (v246, 0u32, v281);
									'l78: loop {
										v287 = v250.wrapping_add(8u64);
										v291 = (((base_on(&v284, (v287.wrapping_add(((2u32.wrapping_mul(v285) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
										v292 = (v291 as u32);
										v294 = (((base_on(&v284, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
										v301 = if any(&v284) { ((v292 == ((((v294.wrapping_shr(((4u32.wrapping_mul(v285) as u64)) as u32) as u32)) & 15u32)))) } else { v286 };
										v302 = bic_r(v284, v248);
										v303 = any(&v302);
										if v303 {
											v318 = v285.wrapping_add(1u32);
											if v303 {
												'b97: {
													v321 = (v318 < v56);
													if v321 {
														v324 = if any(&v302) { v301 } else { v321 };
														v327 = v324;
														break 'b97;
													} else {
														v327 = v321;
														break 'b97;
													}
												}
												if v327 {
													(v284, v285, v286) = (v302, v318, v301);
													continue 'l78;
												} else {
													v305 = v301;
													break 'b69;
												}
											} else {
												v305 = v301;
												break 'b69;
											}
										} else {
											v305 = v301;
											break 'b69;
										}
									}
								} else {
									v305 = v281;
									break 'b69;
								}
							} else {
								v305 = v281;
								break 'b69;
							}
						}
						'b75: {
							v306 = bic_r(v246, v248);
							if ((!v305)) {
								(v334, v335) = (v248, v249);
								break 'b75;
							} else {
								v332 = any(&v306);
								if v332 {
									'b87: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v56 != 0u32)) {
											i08263d181d9902d3(cx, fp.wrapping_add(6144), v306[0], v306[1], a0, v250);
											break 'b87;
										} else {
											v346 = (v250 as i64);
											v350 = (v346.wrapping_sub(((v49 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v351 = a0.wrapping_add(340u64);
											v352 = v350.wrapping_add(40u32);
											v355 = (((v352 & ((!3u32)))) as i64);
											v358 = (((v49.wrapping_add(((v352 as u64))) as u64)) as *const i32).read_unaligned();
											(((v351 as u64)) as *mut u32).write_unaligned(((v355.wrapping_add((((v358 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v366 = a0.wrapping_add(332u64);
											v370 = (((v49.wrapping_add(((v352.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v366 as u64)) as *mut u32).write_unaligned(v370);
											break 'b87;
										}
									}
									v373 = a0.wrapping_add(328u64);
									v374 = (((v373 as u64)) as *const u32).read_unaligned();
									v375 = a0.wrapping_add(332u64);
									v376 = (((v375 as u64)) as *const u32).read_unaligned();
									v377 = (((v375 as u64)) as *const u32).read_unaligned();
									(v379, v380, v381) = (v306, splat(v374 as u32), splat(v376 as u32));
									'l92: loop {
										'b100: {
											v382 = any(&v379);
											if v382 {
												v387 = clt_r(v380, v381);
												v388 = and_r(v379, v387);
												v389 = any(&v388);
												if v389 {
													v394 = add_r(v380, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v381, v380).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
													v396 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
													v398 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
													v400 = add_r(splat(v398 as u32), mul_r(splat(4u32 as u32), v394));
													v403 = ld_u32((0u64.wrapping_add((v396 as u64))) as *const u8, ix_on(v388, v400), 1);
													v404 = (((v50 as u64)) as *const u32).read_unaligned();
													v405 = i95f13249315e9a4a(cx, fp.wrapping_add(6144), v388[0], v388[1], a1, v403[0], v403[1], v404);
													v407 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
													v409 = lt64s(v405, splat64(v407 as u64));
													v410 = and_r(v388, v409);
													v411 = bic_r(v388, v409);
													v413 = bsl_r(v410, add_r(v394, splat(1u32 as u32)), v380);
													v414 = bsl_r(v411, v394, v381);
													v415 = bic_r(v388, v248);
													(v379, v380, v381) = (v415, v413, v414);
													continue 'l92;
												} else {
													break 'b100;
												}
											} else {
												break 'b100;
											}
										}
										(((v373 as u64)) as *mut u32).write_unaligned((words2(v380)[last(&v306)] as u32));
										(v418, v419, v420) = (v306, v380, splat(v377 as u32));
										'l103: loop {
											'b108: {
												v421 = any(&v418);
												if v421 {
													v428 = clt_r(v419, v420);
													v429 = and_r(v418, v428);
													v430 = any(&v429);
													if v430 {
														v435 = add_r(v419, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v420, v419).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														v437 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v439 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v441 = add_r(splat(v439 as u32), mul_r(splat(4u32 as u32), v435));
														v444 = ld_u32((0u64.wrapping_add((v437 as u64))) as *const u8, ix_on(v429, v441), 1);
														v445 = (((v50 as u64)) as *const u32).read_unaligned();
														v446 = i95f13249315e9a4a(cx, fp.wrapping_add(6144), v429[0], v429[1], a1, v444[0], v444[1], v445);
														v448 = (((a0.wrapping_add(376u64) as u64)) as *const i64).read_unaligned();
														v450 = ge64s(splat64(v448 as u64), v446);
														v451 = and_r(v429, v450);
														v452 = bic_r(v429, v450);
														v454 = bsl_r(v451, add_r(v435, splat(1u32 as u32)), v419);
														v455 = bsl_r(v452, v435, v420);
														v456 = bic_r(v429, v248);
														(v418, v419, v420) = (v456, v454, v455);
														continue 'l103;
													} else {
														break 'b108;
													}
												} else {
													break 'b108;
												}
											}
											(((v375 as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v306)] as u32));
											v424 = if any(&v306) { true } else { v249 };
											v425 = orr_r(v248, v306);
											(v334, v335) = (v425, v424);
											break 'b75;
										}
									}
								} else {
									(v334, v335) = (v248, v249);
									break 'b75;
								}
							}
						}
						v336 = bic_r(v246, v334);
						v337 = any(&v336);
						if v337 {
							v459 = v247.wrapping_add(1u32);
							if v337 {
								if ((v459 < v243)) {
									(v246, v247, v248, v249) = (v336, v459, v334, v335);
									continue 'l42;
								} else {
									(v255, v256) = (v334, v335);
									break 'b43;
								}
							} else {
								(v255, v256) = (v334, v335);
								break 'b43;
							}
						} else {
							(v255, v256) = (v334, v335);
							break 'b43;
						}
					}
				} else {
					(v255, v256) = (v16, v38);
					break 'b43;
				}
			}
			v257 = bic_r(v10, v255);
			v258 = if any(&v257) { false } else { v256 };
			v59 = v258;
			break 'b3;
		}
	}
	return v59;
}

/// `clif_rel_group_row`, called.
pub(super) unsafe extern "C" fn i693db61924948190(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v38: u32;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v38 = (((a0.wrapping_add(((v33.wrapping_add(a3.wrapping_mul(4u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v38;
}

/// `ch_pv_step`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i697024119d56a2b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v31: i64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v41: u32;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v72: u32;
	let mut v75: i64;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	'b5: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v26 = (((a2.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2 as u64)) as *const i64).read_unaligned();
		v33 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v26 == 2u32)) {
			v41 = (((a1.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v41 != 0u32)) {
				if ((v30 != 1u32)) {
					v49 = ceq_r(a3, splat(0u32 as u32));
					v50 = and_r(v3, v49);
					v51 = bic_r(v3, v50);
					v52 = sub_r(a3, splat(1u32 as u32));
					(v55, v56, v57, v58) = (v51, 4294967294u32, v50, v52);
					break 'b5;
				} else {
					(v55, v56, v57, v58) = (v3, v17, v12, a3);
					break 'b5;
				}
			} else {
				(v55, v56, v57, v58) = (v3, v17, v12, a3);
				break 'b5;
			}
		} else {
			(v55, v56, v57, v58) = (v3, v17, v12, a3);
			break 'b5;
		}
	}
	'b12: {
		v59 = any(&v55);
		if v59 {
			if ((v30 == 2u32)) {
				v66 = bsl_r(v55, splat(4294967295u32 as u32), splat(v56 as u32));
				v64 = v66;
				break 'b12;
			} else {
				if v59 {
					v72 = (((a1.wrapping_add(((v28.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
					v75 = ((((v72 & 1008u32)).wrapping_shr(4u32 as u32)) as i64);
					v76 = i99bc863c6ee7d5d2(cx, fp.wrapping_add(10752), v55[0], v55[1], a0, v31, v33, true, (0i64 as i64), (0i64 as i64));
					(v79, v80, v81, v82, v83) = (v55, v76, v57, v58, splat(v56 as u32));
					'l15: loop {
						'b20: {
							v84 = any(&v79);
							if v84 {
								v92 = cne_r(v80, splat(4294967295u32 as u32));
								v93 = and_r(v79, v92);
								v94 = any(&v93);
								if v94 {
									'b25: {
										v97 = i3be3006262a45565(cx, fp.wrapping_add(10752), v93[0], v93[1], a0, a1, v26, v28, v80[0], v80[1]);
										v98 = ceq_r(v97, R([vdupq_n_u32(0); 2]));
										v99 = v98;
										v100 = bic_r(v93, v99);
										v101 = any(&v100);
										if v101 {
											'b26: {
												v104 = (v30 == 1u32);
												if v104 {
													v124 = i267563597462cdb0(cx, fp.wrapping_add(18432), v100[0], v100[1], a0, v35, v80[0], v80[1], 3u32);
													v126 = bsl_r(v100, eq64(v124, splat64(v75 as u64)), splat(if v104 { u32::MAX } else { 0 }));
													v129 = v126;
													break 'b26;
												} else {
													v129 = splat(if v104 { u32::MAX } else { 0 });
													break 'b26;
												}
											}
											v130 = bsl_r(v100, v129, v98);
											v107 = v130;
											break 'b25;
										} else {
											v107 = v98;
											break 'b25;
										}
									}
									v108 = v107;
									v109 = and_r(v93, v108);
									v110 = bic_r(v93, v109);
									v111 = bic_r(v110, v81);
									v113 = ceq_r(v82, splat(0u32 as u32));
									v114 = and_r(v111, v113);
									v115 = bsl_r(v114, v80, v83);
									v116 = orr_r(v81, v114);
									v117 = bic_r(v111, v109);
									v118 = bic_r(v117, v116);
									v120 = bsl_r(v118, sub_r(v82, splat(1u32 as u32)), v82);
									v121 = bic_r(v93, v116);
									v122 = any(&v121);
									if v122 {
										v132 = i267563597462cdb0(cx, fp.wrapping_add(18432), v121[0], v121[1], a0, v35, v80[0], v80[1], 2u32);
										v133 = i267563597462cdb0(cx, fp.wrapping_add(18432), v121[0], v121[1], a0, v35, v80[0], v80[1], 3u32);
										v134 = i0e15777938cd95f2(cx, fp.wrapping_add(10752), v121[0], v121[1], a0, v31, v33, false, v132[0], v132[1], v132[2], v132[3], v133[0], v133[1], v133[2], v133[3]);
										(v79, v80, v81, v82, v83) = (v121, v134, v116, v120, v115);
										continue 'l15;
									} else {
										(v86, v87) = (v116, v115);
										break 'b20;
									}
								} else {
									(v86, v87) = (v81, v83);
									break 'b20;
								}
							} else {
								(v86, v87) = (v81, v83);
								break 'b20;
							}
						}
						v88 = bic_r(v55, v86);
						v89 = bsl_r(v88, splat(4294967295u32 as u32), v87);
						v64 = v89;
						break 'b12;
					}
				} else {
					v64 = splat(v56 as u32);
					break 'b12;
				}
			}
		} else {
			v64 = splat(v56 as u32);
			break 'b12;
		}
	}
	return v64;
}

/// `wave_seed_seed_items_inner`, called.
pub(super) unsafe extern "C" fn i6a07d6fddc5a0ab8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v8: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: u64;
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
	let mut v164: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: u32;
	v8 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v8[0], v8[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v8, v61);
	v63 = bic_r(v8, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v46 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = i8de33ad058794304(cx, fp.wrapping_add(27136), v63[0], v63[1], v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v48)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v63, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v63, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v63, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v63, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v144 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v145 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v145 as u64) as *mut u8, 176);
								v148 = (((v141.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v149 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v114[0], v114[1], v145, v148);
								v151 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v152 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v114[0], v114[1], v145, v151);
								v154 = (((v141.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v155 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v114[0], v114[1], v145, v154);
								v157 = (((v141.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v158 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v114[0], v114[1], v145, v157);
								v160 = (((v141.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v161 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v114[0], v114[1], v145, v160);
								v163 = (((v144.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v164 = ic9ad3f9d3627c299(cx, fp.wrapping_add(28672), v114[0], v114[1], v149, v152, v155, v158, v161, v163);
								v167 = v164;
								break 'b25;
							} else {
								v167 = v45;
								break 'b25;
							}
						}
						v169 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v167 as u32)))[first(&v63) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v63[0], v63[1], v91, v169);
						if v64 {
							v172 = v84.wrapping_add(1u32);
							if v64 {
								if ((v172 < v48)) {
									v84 = v172;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v63[0], v63[1]);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe extern "C" fn i6a4c51a5461a99c6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v46: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<2, 4>(v17);
			v20 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
			v21 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v23 = orr_r(v21, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v24 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v26 = orr_r(v24, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v36 = eor_r(v32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v38 = eor_r(v34, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v40 = eor_r(v36, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 2]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i4037287f00aa27c2(cx, fp.wrapping_add(0), v4[0], v4[1], v11, a1, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3]);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `text_ok`, called.
pub(super) unsafe extern "C" fn i6a640e8ea5e4bbd8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: bool;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla((fp as u64).wrapping_add(768), 4);
			v18 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
			{ let p = ((fp as u64).wrapping_add(768)) as *mut u32; let v: R<2> = v18; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla((fp as u64).wrapping_add(1024), 4);
						v35 = i34d235c47eda73c5(cx, fp.wrapping_add(2048), v25[0], v25[1], a0[0], a0[1], a0[2], a0[3], v16[0], v16[1], v16[2], v16[3], v34[0], v34[1], v34[2], v34[3]);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = i1cd92a24b8e7cba0(cx, fp.wrapping_add(0), v2[0], v2[1], v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `clif_tape_number`, called.
pub(super) unsafe extern "C" fn i6a6e21961169582b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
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
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i0717d35c0bbb79c5(cx, fp.wrapping_add(1536), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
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
				v49 = ie0dcc4d7354d0448(cx, fp.wrapping_add(1536), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ia7d021deefbac6ba(cx, fp.wrapping_add(0), v0[0], v0[1], v11, v15, v20, a3[0], a3[1]);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}


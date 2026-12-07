//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_enc`, called.
pub(super) unsafe extern "C" fn i46d7e2fbe108b66b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v6: R<2>;
	let mut v20: i64;
	let mut v27: u64;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v153: R<4>;
	let mut v164: R<2>;
	let mut v165: u32;
	let mut v162: R<4>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v174: R<4>;
	let mut v175: u64;
	let mut v176: u64;
	let mut v498: u64;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v500: u64;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v502: u64;
	let mut v189: R<4>;
	let mut v504: u64;
	let mut v190: R<4>;
	let mut v191: i64;
	let mut v193: R<4>;
	let mut v506: u64;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v508: u64;
	let mut v198: R<4>;
	let mut v201: R<4>;
	let mut v510: u64;
	let mut v204: R<4>;
	let mut v512: u64;
	let mut v207: R<4>;
	let mut v514: u64;
	let mut v210: R<4>;
	let mut v211: u64;
	let mut v516: u64;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v229: bool;
	let mut v218: u32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v231: R<2>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v400: R<2>;
	let mut v401: u32;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v402: bool;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v277: bool;
	let mut v410: R<4>;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v414: R<4>;
	let mut v415: R<2>;
	let mut v421: R<2>;
	let mut v422: R<4>;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: u64;
	let mut v427: u64;
	let mut v538: u64;
	let mut v429: R<4>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v540: u64;
	let mut v437: R<4>;
	let mut v439: R<4>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v542: u64;
	let mut v445: R<4>;
	let mut v447: R<4>;
	let mut v450: R<4>;
	let mut v451: R<4>;
	let mut v544: u64;
	let mut v453: R<4>;
	let mut v455: R<4>;
	let mut v458: R<4>;
	let mut v459: R<4>;
	let mut v546: u64;
	let mut v461: R<4>;
	let mut v463: R<4>;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v548: u64;
	let mut v469: R<4>;
	let mut v471: R<4>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v476: u64;
	let mut v550: u64;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v482: R<2>;
	let mut v485: R<2>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: u64;
	let mut v296: u64;
	let mut v518: u64;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v305: R<4>;
	let mut v520: u64;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v315: u64;
	let mut v522: u64;
	let mut v316: R<4>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v524: u64;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v332: R<4>;
	let mut v526: u64;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v528: u64;
	let mut v337: R<4>;
	let mut v338: u64;
	let mut v339: u64;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v530: u64;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v532: u64;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v534: u64;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v536: u64;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v364: u64;
	let mut v365: u64;
	let mut v370: R<4>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v376: u64;
	let mut v381: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v394: u32;
	let mut v397: R<2>;
	let mut v494: u32;
	v6 = k;
	v20 = 0i64;
	v27 = 0u64;
	v35 = add64(a0, splat64(336u64 as u64));
	v36 = lda_u32(v35, v6);
	v37 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v36); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v38 = lda_u32(v35, v6);
	v39 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v38); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v40 = add64(a0, splat64(248u64 as u64));
	v42 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v43 = i6371e71ecd075e5e(cx, fp.wrapping_add(37376), v6[0], v6[1], v40[0], v40[1], v40[2], v40[3], v42[0], v42[1], v42[2], v42[3], v37[0], v37[1]);
	v45 = ceq_r(v43, splat(0u32 as u32));
	v46 = and_r(v6, v45);
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v51 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
			v53 = ceq_r(v51, splat(2u32 as u32));
			v54 = bic_r(v47, v53);
			v55 = mul_r(v39, splat(128u32 as u32));
			v57 = bsl_r(v54, splat(0u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v55.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v58 = fla((fp as u64).wrapping_add(12544), 32);
			v59 = (l64(v40)[first(&v47) & 7] as u64);
			v61 = eq64(v40, splat64(v59 as u64));
			v62 = bic_r(v47, v61);
			v63 = any(&v62);
			if v63 {
				v66 = (fp as u64).wrapping_add(12544);
				v67 = (fp as u64).wrapping_add(42496);
				{ let c0: R<2> = splat(0u32 as u32); i7b43a0a151a0fef2(cx, fp.wrapping_add(37376), v47[0], v47[1], v40[0], v40[1], v40[2], v40[3], v37[0], v37[1], c0[0], c0[1], v57[0], v57[1], v66.wrapping_sub(v67)) };
				break 'b5;
			} else {
				v71 = (fp as u64).wrapping_add(12544);
				v72 = (fp as u64).wrapping_add(42496);
				i07abdf007a6fe5d4(cx, fp.wrapping_add(37376), v47[0], v47[1], v59, v37[0], v37[1], 0u32, v57[0], v57[1], v71.wrapping_sub(v72));
				break 'b5;
			}
		}
		'b8: {
			v77 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v79 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v80 = sub_r(v55, v77);
			v81 = add_r(v80, splat(128u32 as u32));
			v83 = clt_r(v79, v81);
			v84 = bic_r(v47, v83);
			v85 = bsl_r(v84, v81, v79);
			v86 = ceq_r(v43, splat(6u32 as u32));
			v87 = { let c0: R<2> = splat(0u32 as u32); i38b0ce3a0e16a3e2(cx, fp.wrapping_add(37376), v47[0], v47[1], a0[0], a0[1], a0[2], a0[3], v58[0], v58[1], v58[2], v58[3], c0[0], c0[1]) };
			v88 = fla((fp as u64).wrapping_add(48896), 32);
			cpyb((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v47, 32);
			v90 = v86;
			v91 = and_r(v47, v90);
			v92 = ld_u32(((fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
			v95 = and_r(v86, ceq_r(v92, splat(0u32 as u32)));
			v96 = and_r(v47, v95);
			v97 = bic_r(v47, v95);
			v98 = any(&v96);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(48912), 32);
				v101 = ld_u32(((fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
				v103 = { let c0: R<2> = add_r(v101, splat(0u32 as u32)); let c1: R<2> = splat(0u32 as u32); i162d125f651eed03(cx, fp.wrapping_add(51200), v96[0], v96[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c1[0], c1[1]) };
				v106 = v103;
				break 'b8;
			} else {
				v106 = splat64(v20 as u64);
				break 'b8;
			}
		}
		'b11: {
			v107 = bsl_w(v97, splat64((0i64 as i64) as u64), v106);
			v108 = sub_r(v79, splat(1u32 as u32));
			v109 = i38b0ce3a0e16a3e2(cx, fp.wrapping_add(37376), v47[0], v47[1], a0[0], a0[1], a0[2], a0[3], v58[0], v58[1], v58[2], v58[3], v108[0], v108[1]);
			cpyb((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v47, 32);
			v111 = ld_u32(((fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
			v114 = and_r(v86, ceq_r(v111, splat(0u32 as u32)));
			v115 = and_r(v47, v114);
			v116 = bic_r(v47, v114);
			v117 = any(&v115);
			if v117 {
				v119 = fla((fp as u64).wrapping_add(48912), 32);
				v120 = ld_u32(((fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
				v122 = { let c0: R<2> = add_r(v120, v108); let c1: R<2> = splat(0u32 as u32); i162d125f651eed03(cx, fp.wrapping_add(51200), v115[0], v115[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c1[0], c1[1]) };
				v125 = v122;
				break 'b11;
			} else {
				v125 = splat64(v20 as u64);
				break 'b11;
			}
		}
		'b14: {
			v126 = bsl_w(v116, splat64((0i64 as i64) as u64), v125);
			v127 = cgt_r(v80, splat(0u32 as u32));
			v128 = v127;
			v129 = and_r(v47, v128);
			v130 = bic_r(v47, v128);
			v131 = any(&v129);
			if v131 {
				v134 = { let c0: R<2> = sub_r(v80, splat(1u32 as u32)); i38b0ce3a0e16a3e2(cx, fp.wrapping_add(37376), v129[0], v129[1], a0[0], a0[1], a0[2], a0[3], v58[0], v58[1], v58[2], v58[3], c0[0], c0[1]) };
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat64(v20 as u64);
				break 'b14;
			}
		}
		'b19: {
			v138 = bsl_w(v130, splat64((0i64 as i64) as u64), v137);
			if v131 {
				'b20: {
					v140 = sub_r(v80, splat(1u32 as u32));
					cpyb((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v129, 32);
					v142 = and_r(v129, v90);
					v143 = ld_u32(((fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
					v146 = and_r(v86, ceq_r(v143, splat(0u32 as u32)));
					v147 = and_r(v129, v146);
					v148 = bic_r(v129, v146);
					v149 = any(&v147);
					if v149 {
						v155 = fla((fp as u64).wrapping_add(48912), 32);
						v156 = ld_u32(((fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
						v158 = { let c0: R<2> = add_r(v156, v140); let c1: R<2> = splat(0u32 as u32); i162d125f651eed03(cx, fp.wrapping_add(51200), v147[0], v147[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c1[0], c1[1]) };
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat64(v20 as u64);
						break 'b20;
					}
				}
				v162 = bsl_w(v148, splat64((0i64 as i64) as u64), v161);
				v152 = v162;
				break 'b19;
			} else {
				v152 = splat64(v20 as u64);
				break 'b19;
			}
		}
		v153 = bsl_w(v130, splat64((0i64 as i64) as u64), v152);
		(v164, v165) = (v47, 0u32);
		'l21: loop {
			'b26: {
				v166 = any(&v164);
				if v166 {
					v169 = clt_r(splat(v165 as u32), v43);
					v170 = and_r(v164, v169);
					v171 = any(&v170);
					if v171 {
						v174 = fla((fp as u64).wrapping_add(15360), 4);
						v175 = (v165 as u64);
						v176 = v175.wrapping_mul(8u64);
						v498 = v176.wrapping_shl(5u64 as u32);
						v177 = add64(v174, splat64(v498 as u64));
						v178 = i276434acda589038(cx, fp.wrapping_add(37376), v170[0], v170[1], v165, v87[0], v87[1], v87[2], v87[3], v107[0], v107[1], v107[2], v107[3]);
						{ let v: R<4> = v178; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v498 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v498 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v498 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v498 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v180 = fla((fp as u64).wrapping_add(16896), 4);
						v500 = v176.wrapping_shl(5u64 as u32);
						v181 = add64(v180, splat64(v500 as u64));
						v182 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v498 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v498 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v183 = i276434acda589038(cx, fp.wrapping_add(37376), v170[0], v170[1], v165, v109[0], v109[1], v109[2], v109[3], v126[0], v126[1], v126[2], v126[3]);
						v184 = i4f00863c0854aac3(cx, fp.wrapping_add(37376), v170[0], v170[1], v182[0], v182[1], v182[2], v182[3], v183[0], v183[1], v183[2], v183[3], v79[0], v79[1]);
						{ let v: R<4> = v184; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v500 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v500 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v500 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v500 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v186 = fla((fp as u64).wrapping_add(18432), 4);
						v502 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<4> = splat64((9223372036854775807i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v502 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v502 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v502 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v502 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v189 = fla((fp as u64).wrapping_add(19968), 4);
						v504 = v176.wrapping_shl(5u64 as u32);
						v190 = add64(v189, splat64(v504 as u64));
						v191 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let v: R<4> = splat64(v191 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v504 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v504 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v504 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v504 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v193 = fla((fp as u64).wrapping_add(21504), 4);
						v506 = v176.wrapping_shl(5u64 as u32);
						v194 = add64(v193, splat64(v506 as u64));
						v195 = i276434acda589038(cx, fp.wrapping_add(37376), v170[0], v170[1], v165, v138[0], v138[1], v138[2], v138[3], v153[0], v153[1], v153[2], v153[3]);
						{ let v: R<4> = v195; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v506 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v506 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v506 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v506 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v197 = fla((fp as u64).wrapping_add(23040), 4);
						v508 = v176.wrapping_shl(5u64 as u32);
						v198 = add64(v197, splat64(v508 as u64));
						{ let v: R<4> = splat64(((!0u64)) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v508 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v508 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v508 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v508 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v201 = fla((fp as u64).wrapping_add(26112), 4);
						v510 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<4> = splat64((9223372036854775807i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v510 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v510 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v510 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v510 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v204 = fla((fp as u64).wrapping_add(24576), 4);
						v512 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v512 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v512 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v512 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v512 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v207 = fla((fp as u64).wrapping_add(27648), 4);
						v514 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<4> = splat64(v191 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v514 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v514 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v514 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v514 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v210 = fla((fp as u64).wrapping_add(29184), 4);
						v211 = v175.wrapping_mul(4u64);
						v516 = v211.wrapping_shl(5u64 as u32);
						{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v516 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v516 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v214 = bic_r(v170, v46);
						v215 = any(&v214);
						if v215 {
							v218 = v165.wrapping_add(1u32);
							(v164, v165) = (v214, v218);
							continue 'l21;
						} else {
							(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
							break 'b26;
						}
					} else {
						(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
						break 'b26;
					}
				} else {
					(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
					break 'b26;
				}
			}
			'l26: loop {
				'b33: {
					v229 = any(&v221);
					if v229 {
						v234 = clt_r(v222, v85);
						v235 = and_r(v221, v234);
						v236 = any(&v235);
						if v236 {
							'b37: {
								v239 = i38b0ce3a0e16a3e2(cx, fp.wrapping_add(37376), v235[0], v235[1], a0[0], a0[1], a0[2], a0[3], v58[0], v58[1], v58[2], v58[3], v222[0], v222[1]);
								cpyb((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v235, 32);
								v241 = and_r(v235, v90);
								v242 = ld_u32(((fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
								v245 = and_r(v86, ceq_r(v242, splat(0u32 as u32)));
								v246 = and_r(v235, v245);
								v247 = bic_r(v235, v245);
								v248 = any(&v246);
								if v248 {
									v251 = fla((fp as u64).wrapping_add(48912), 32);
									v252 = ld_u32(((fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
									v254 = { let c0: R<2> = add_r(v252, v222); let c1: R<2> = splat(0u32 as u32); i162d125f651eed03(cx, fp.wrapping_add(51200), v246[0], v246[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c1[0], c1[1]) };
									v257 = v254;
									break 'b37;
								} else {
									v257 = splat64(v20 as u64);
									break 'b37;
								}
							}
							v258 = bsl_w(v247, splat64((0i64 as i64) as u64), v257);
							v259 = v239;
							v262 = sub64(v259, v258);
							v263 = eor_r(v239, v258);
							v269 = bsl_r(v235, orr_r(v223, and_r(v86, lt64s(and_r(v263, eor_r(v239, v262)), splat64((0i64 as i64) as u64)))), v223);
							(v271, v272, v273, v274, v275, v276) = (v235, 0u32, v225, v226, v227, v228);
							'l40: loop {
								'b49: {
									v277 = any(&v271);
									if v277 {
										v288 = clt_r(splat(v272 as u32), v43);
										v289 = and_r(v271, v288);
										v290 = any(&v289);
										if v290 {
											v293 = i276434acda589038(cx, fp.wrapping_add(37376), v289[0], v289[1], v272, v239[0], v239[1], v239[2], v239[3], v258[0], v258[1], v258[2], v258[3]);
											v294 = fla((fp as u64).wrapping_add(18432), 4);
											v295 = (v272 as u64);
											v296 = v295.wrapping_mul(8u64);
											v518 = v296.wrapping_shl(5u64 as u32);
											v297 = add64(v294, splat64(v518 as u64));
											v298 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v518 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v518 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v300 = lt64s(v293, v298);
											v301 = bic_r(v289, v300);
											v302 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v518 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v518 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											{ let v: R<4> = bsl_w(v301, v302, v293); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v518 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v518 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v518 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v518 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v305 = fla((fp as u64).wrapping_add(19968), 4);
											v520 = v296.wrapping_shl(5u64 as u32);
											v306 = add64(v305, splat64(v520 as u64));
											v307 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v520 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v520 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v309 = lt64s(v307, v293);
											v310 = bic_r(v289, v309);
											v311 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v520 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v520 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											{ let v: R<4> = bsl_w(v310, v311, v293); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v520 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v520 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v520 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v520 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v314 = fla((fp as u64).wrapping_add(29184), 4);
											v315 = v295.wrapping_mul(4u64);
											v522 = v315.wrapping_shl(5u64 as u32);
											v316 = add64(v314, splat64(v522 as u64));
											v317 = ceq_r(v224, R([vdupq_n_u32(0); 2]));
											v318 = v317;
											v319 = bic_r(v289, v318);
											v320 = fla((fp as u64).wrapping_add(21504), 4);
											v524 = v296.wrapping_shl(5u64 as u32);
											v321 = add64(v320, splat64(v524 as u64));
											v322 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v524 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v524 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v325 = orr_r(v317, ne64(v293, v322));
											v326 = bic_r(v289, v325);
											v327 = bsl_r(v326, splat(0u32 as u32), splat(1u32 as u32));
											v328 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v522 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											{ let v = add_r(v328, v327); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v522 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v522 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											{ let v: R<4> = v293; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v524 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v524 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v524 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v524 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v332 = fla((fp as u64).wrapping_add(15360), 4);
											v526 = v296.wrapping_shl(5u64 as u32);
											v334 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v526 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v526 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v335 = fla((fp as u64).wrapping_add(16896), 4);
											v528 = v296.wrapping_shl(5u64 as u32);
											v337 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v528 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v528 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v338 = (fp as u64).wrapping_add(33536);
											v339 = (fp as u64).wrapping_add(41984);
											i2147c22a8b2251fc(cx, fp.wrapping_add(37376), v289[0], v289[1], v293[0], v293[1], v293[2], v293[3], v334[0], v334[1], v334[2], v334[3], v222[0], v222[1], v337[0], v337[1], v337[2], v337[3], v338.wrapping_sub(v339));
											v342 = fla((fp as u64).wrapping_add(34560), 16);
											v343 = fla((fp as u64).wrapping_add(23040), 4);
											v530 = v296.wrapping_shl(5u64 as u32);
											v344 = add64(v343, splat64(v530 as u64));
											v345 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v530 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v530 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											stj_u64(v289, v345, |j| (((fp as u64).wrapping_add(34560)).wrapping_add(j as u64 * 16)) as *mut u8);
											v347 = fla((fp as u64).wrapping_add(34568), 16);
											v348 = fla((fp as u64).wrapping_add(26112), 4);
											v532 = v296.wrapping_shl(5u64 as u32);
											v349 = add64(v348, splat64(v532 as u64));
											v350 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v532 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v532 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											stj_u64(v289, v350, |j| (((fp as u64).wrapping_add(34568)).wrapping_add(j as u64 * 16)) as *mut u8);
											v352 = fla((fp as u64).wrapping_add(35072), 16);
											v353 = fla((fp as u64).wrapping_add(24576), 4);
											v534 = v296.wrapping_shl(5u64 as u32);
											v354 = add64(v353, splat64(v534 as u64));
											v355 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v534 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v534 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											stj_u64(v289, v355, |j| (((fp as u64).wrapping_add(35072)).wrapping_add(j as u64 * 16)) as *mut u8);
											v357 = fla((fp as u64).wrapping_add(35080), 16);
											v358 = fla((fp as u64).wrapping_add(27648), 4);
											v536 = v296.wrapping_shl(5u64 as u32);
											v359 = add64(v358, splat64(v536 as u64));
											v360 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v536 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v536 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											stj_u64(v289, v360, |j| (((fp as u64).wrapping_add(35080)).wrapping_add(j as u64 * 16)) as *mut u8);
											v362 = fla((fp as u64).wrapping_add(33536), 16);
											v363 = fla((fp as u64).wrapping_add(35584), 16);
											v364 = (fp as u64).wrapping_add(35584);
											v365 = (fp as u64).wrapping_add(38912);
											i3b116fd83e9155d1(cx, fp.wrapping_add(37376), v289[0], v289[1], v342[0], v342[1], v342[2], v342[3], v362[0], v362[1], v362[2], v362[3], v364.wrapping_sub(v365));
											cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(35584), &v289, 16);
											v370 = ld_u64(((fp as u64).wrapping_add(35584).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v372 = ld_u64(((fp as u64).wrapping_add(35584).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v373 = bsl_w(v289, v370, v273);
											v374 = bsl_w(v289, v372, v274);
											v375 = fla((fp as u64).wrapping_add(36096), 16);
											v376 = (fp as u64).wrapping_add(36096);
											i6fdb0fd0c743fd11(cx, fp.wrapping_add(37376), v289[0], v289[1], v352[0], v352[1], v352[2], v352[3], v362[0], v362[1], v362[2], v362[3], v376.wrapping_sub(v365));
											cpyb((fp as u64).wrapping_add(35072), (fp as u64).wrapping_add(36096), &v289, 16);
											v381 = ld_u64(((fp as u64).wrapping_add(36096).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v383 = ld_u64(((fp as u64).wrapping_add(36096).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v384 = bsl_w(v289, v381, v275);
											v385 = bsl_w(v289, v383, v276);
											{ let v: R<4> = v373; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v530 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v530 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v530 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v530 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											{ let v: R<4> = v374; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v532 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v532 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v532 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v532 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											{ let v: R<4> = v384; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v534 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v534 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v534 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v534 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											{ let v: R<4> = v385; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v536 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v536 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v536 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v536 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v390 = bic_r(v289, v46);
											v391 = any(&v390);
											if v391 {
												v394 = v272.wrapping_add(1u32);
												(v271, v272, v273, v274, v275, v276) = (v390, v394, v373, v374, v384, v385);
												continue 'l40;
											} else {
												(v279, v280, v281, v282) = (v373, v374, v384, v385);
												break 'b49;
											}
										} else {
											(v279, v280, v281, v282) = (v273, v274, v275, v276);
											break 'b49;
										}
									} else {
										(v279, v280, v281, v282) = (v273, v274, v275, v276);
										break 'b49;
									}
								}
								v283 = bic_r(v235, v46);
								v284 = bsl_r(v283, splat(if true { u32::MAX } else { 0 }), v224);
								v285 = any(&v283);
								if v285 {
									v397 = add_r(v222, splat(1u32 as u32));
									(v221, v222, v223, v224, v225, v226, v227, v228) = (v283, v397, v269, v284, v279, v280, v281, v282);
									continue 'l26;
								} else {
									v231 = v269;
									break 'b33;
								}
							}
						} else {
							v231 = v223;
							break 'b33;
						}
					} else {
						v231 = v223;
						break 'b33;
					}
				}
				(v400, v401) = (v47, 0u32);
				'l36: loop {
					v402 = any(&v400);
					if v402 {
						v405 = clt_r(splat(v401 as u32), v43);
						v406 = and_r(v400, v405);
						v407 = any(&v406);
						if v407 {
							'b50: {
								v410 = fla((fp as u64).wrapping_add(37376), 104);
								cpy(at((fp as u64).wrapping_add(37376), iota(0), 104), l64(v40), &v406, 104);
								v412 = fla((fp as u64).wrapping_add(37412), 104);
								v413 = ld_u32(((fp as u64).wrapping_add(37412)) as *const u8, iota(0), 104);
								v414 = fla((fp as u64).wrapping_add(37464), 104);
								v415 = ld_u32(((fp as u64).wrapping_add(37464)) as *const u8, iota(0), 104);
								v421 = add_r(v413, mul_r(add_r(mul_r(add_r(mul_r(v37, v415), v39), splat(6u32 as u32)), splat(v401 as u32)), splat(64u32 as u32)));
								v422 = lda_u64(v40, v406);
								v424 = add64(v422, cat_w(v421, R([vdupq_n_u32(0); 2])));
								v425 = fla((fp as u64).wrapping_add(18432), 4);
								v426 = (v401 as u64);
								v427 = v426.wrapping_mul(8u64);
								v538 = v427.wrapping_shl(5u64 as u32);
								v429 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v538 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v538 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v424, v406, v429);
								v431 = lda_u64(v40, v406);
								v434 = add64(v431, cat_w(add_r(v421, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v435 = fla((fp as u64).wrapping_add(19968), 4);
								v540 = v427.wrapping_shl(5u64 as u32);
								v437 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v540 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v540 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v434, v406, v437);
								v439 = lda_u64(v40, v406);
								v442 = add64(v439, cat_w(add_r(v421, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
								v443 = fla((fp as u64).wrapping_add(23040), 4);
								v542 = v427.wrapping_shl(5u64 as u32);
								v445 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v542 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v542 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v442, v406, v445);
								v447 = lda_u64(v40, v406);
								v450 = add64(v447, cat_w(add_r(v421, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
								v451 = fla((fp as u64).wrapping_add(26112), 4);
								v544 = v427.wrapping_shl(5u64 as u32);
								v453 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v544 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v544 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v450, v406, v453);
								v455 = lda_u64(v40, v406);
								v458 = add64(v455, cat_w(add_r(v421, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
								v459 = fla((fp as u64).wrapping_add(24576), 4);
								v546 = v427.wrapping_shl(5u64 as u32);
								v461 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v546 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v546 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v458, v406, v461);
								v463 = lda_u64(v40, v406);
								v466 = add64(v463, cat_w(add_r(v421, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
								v467 = fla((fp as u64).wrapping_add(27648), 4);
								v548 = v427.wrapping_shl(5u64 as u32);
								v469 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v548 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v548 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v466, v406, v469);
								v471 = lda_u64(v40, v406);
								v474 = add64(v471, cat_w(add_r(v421, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
								v475 = fla((fp as u64).wrapping_add(29184), 4);
								v476 = v426.wrapping_mul(4u64);
								v550 = v476.wrapping_shl(5u64 as u32);
								v478 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v550 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v479 = (v401 == 0u32);
								if v479 {
									v482 = bsl_r(v406, v231, splat(if v479 { u32::MAX } else { 0 }));
									v485 = v482;
									break 'b50;
								} else {
									v485 = splat(if v479 { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v486 = v485;
							v487 = bic_r(v406, v486);
							sta_u32(v474, v406, orr_r(v478, bsl_r(v487, splat(0u32 as u32), splat(65536u32 as u32))));
							v491 = bic_r(v406, v46);
							v492 = any(&v491);
							if v492 {
								v494 = v401.wrapping_add(1u32);
								(v400, v401) = (v491, v494);
								continue 'l36;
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
	} else {
		return ;
	}
}

/// `semi_group`, called.
pub(super) unsafe extern "C" fn i46e566b3488ba4f9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32, a8: u64, a9: u64) {
	let k = R([k_0, k_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v3: R<2>;
	let mut v21: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v57: bool;
	let mut v59: bool;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v63: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v74: R<4>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: u64;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v115: i32;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v156: bool;
	let mut v136: R<4>;
	let mut v536: u64;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v174: u32;
	let mut v175: R<4>;
	let mut v537: u64;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v149: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v213: u64;
	let mut v193: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v218: u32;
	let mut v219: R<4>;
	let mut v221: u32;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v210: R<2>;
	let mut v229: u64;
	let mut v241: bool;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v231: u32;
	let mut v234: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v538: u64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v373: bool;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v375: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v386: R<4>;
	let mut v539: u64;
	let mut v388: R<4>;
	let mut v390: u32;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: u32;
	let mut v398: bool;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v377: u32;
	let mut v378: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v418: u32;
	let mut v420: u32;
	let mut v421: R<4>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: u64;
	let mut v280: u64;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: u64;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v326: u64;
	let mut v327: u32;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: u64;
	let mut v440: u64;
	let mut v443: R<2>;
	let mut v444: u64;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: u64;
	let mut v303: u32;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: u64;
	let mut v318: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: u32;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v462: R<2>;
	let mut v304: R<2>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v333: u32;
	let mut v365: u32;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v485: u64;
	let mut v486: R<2>;
	let mut v336: u32;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v501: u32;
	let mut v503: u32;
	let mut v504: R<4>;
	let mut v523: u64;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v516: R<4>;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v533: u32;
	'b5: {
		v3 = k;
		v21 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (fp as u64).wrapping_add(7940);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v45 as u64) as *mut u8, 0, 8);
		v48 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48 as u32)));
		v51 = (fp as u64).wrapping_add(8452);
		v53 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v51 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v56 = (((v40 as u64)) as *const u32).read_unaligned();
		v57 = (v56 != 4294967295u32);
		if v57 {
			v59 = (!a2);
			if v59 {
				v62 = v59;
				break 'b5;
			} else {
				v66 = (((v51 as u64)) as *const u32).read_unaligned();
				v67 = (v66 != 4294967295u32);
				v62 = v67;
				break 'b5;
			}
		} else {
			v62 = v57;
			break 'b5;
		}
	}
	'b8: {
		v63 = (a5 != 0u64);
		if v63 {
			v69 = (((v51 as u64)) as *const u32).read_unaligned();
			v70 = (v69 != 4294967295u32);
			v73 = v70;
			break 'b8;
		} else {
			v73 = v63;
			break 'b8;
		}
	}
	'b11: {
		v74 = fla((fp as u64).wrapping_add(9472), 24);
		v75 = (fp as u64).wrapping_add(9472);
		v76 = (fp as u64).wrapping_add(31232);
		{ let c0: R<4> = splat64(a0 as u64); ic182d26f0cef4948(cx, fp.wrapping_add(18944), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], v35, v75.wrapping_sub(v76)) };
		v80 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(16u64)) as *const u8, iota(0), 24);
		v82 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(20u64)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
		v83 = fla((fp as u64).wrapping_add(11008), 24);
		v84 = (fp as u64).wrapping_add(11008);
		{ let c0: R<4> = splat64(a0 as u64); ic182d26f0cef4948(cx, fp.wrapping_add(18944), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], v45, v84.wrapping_sub(v76)) };
		v88 = ld_u32(((fp as u64).wrapping_add(11008).wrapping_add(16u64)) as *const u8, iota(0), 24);
		if v62 {
			v92 = v80;
			break 'b11;
		} else {
			v92 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v73 {
				v96 = splat(if v73 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v62 {
					v103 = ceq_r(v82, R([vdupq_n_u32(0); 2]));
					v96 = v103;
					break 'b16;
				} else {
					v96 = splat(if v62 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v96 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v97 = v96;
		v98 = bic_r(v3, v97);
		v99 = bsl_r(v98, splat(0u32 as u32), v88);
		if v62 {
			v108 = a2;
			break 'b21;
		} else {
			v108 = v62;
			break 'b21;
		}
	}
	'b24: {
		if v108 {
			v110 = ceq_r(v82, R([vdupq_n_u32(0); 2]));
			v113 = v110;
			break 'b24;
		} else {
			v113 = splat(if v108 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v115 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v116 = (v115 as u32);
	(v118, v119, v120) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v121 = any(&v118);
			if v121 {
				v124 = clt_r(v119, v92);
				v125 = and_r(v118, v124);
				v126 = any(&v125);
				if v126 {
					'b35: {
						v129 = { let c0: R<4> = splat64(a0 as u64); i19c6a74f3254a158(cx, fp.wrapping_add(18944), v125[0], v125[1], c0[0], c0[1], c0[2], c0[3], v74[0], v74[1], v74[2], v74[3], v119[0], v119[1]) };
						v130 = cne_r(v129, splat(4294967295u32 as u32));
						v131 = v130;
						v132 = and_r(v125, v131);
						v133 = any(&v132);
						if v133 {
							v136 = fla((fp as u64).wrapping_add(14336), 4);
							v536 = (fp as u64).wrapping_add(14336);
							v137 = { let c0: R<4> = splat64(a0 as u64); i42b8ec2815ea87d2(cx, fp.wrapping_add(18944), v132[0], v132[1], c0[0], c0[1], c0[2], c0[3], a1, a2, v129[0], v129[1], v536) };
							v139 = bsl_r(v132, cne_r(v137, splat((0i64 as i32) as u32)), v130);
							v142 = v139;
							break 'b35;
						} else {
							v142 = v130;
							break 'b35;
						}
					}
					v143 = v142;
					v144 = bic_r(v125, v143);
					v147 = bsl_r(v125, add_r(v120, bsl_r(v144, splat(0u32 as u32), splat(1u32 as u32))), v120);
					if v126 {
						v149 = add_r(v119, splat(a7 as u32));
						(v118, v119, v120) = (v125, v149, v147);
						continue 'l25;
					} else {
						(v152, v153, v154, v155) = (v3, a6, splat(0u32 as u32), v147);
						break 'b30;
					}
				} else {
					(v152, v153, v154, v155) = (v3, a6, splat(0u32 as u32), v120);
					break 'b30;
				}
			} else {
				(v152, v153, v154, v155) = (v3, a6, splat(0u32 as u32), v120);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v156 = any(&v152);
				if v156 {
					v168 = clt_r(v153, v99);
					v169 = and_r(v152, v168);
					v170 = any(&v169);
					if v170 {
						'b47: {
							v174 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v175 = fla((fp as u64).wrapping_add(14336), 4);
							v537 = (fp as u64).wrapping_add(14336);
							v176 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v45 as u64); i90e7797072167895(cx, fp.wrapping_add(18944), v169[0], v169[1], c0[0], c0[1], c0[2], c0[3], v83[0], v83[1], v83[2], v83[3], c1[0], c1[1], c1[2], c1[3], v174, v153[0], v153[1], v537) };
							v180 = ceq_r(v176, splat((0i64 as i32) as u32));
							v181 = and_r(v169, v180);
							v182 = bic_r(v169, v181);
							v183 = any(&v182);
							if v183 {
								'b51: {
									if v73 {
										v193 = 1u32;
										break 'b51;
									} else {
										v193 = 0u32;
										break 'b51;
									}
								}
								v195 = bsl_r(v182, add_r(v154, splat(v193 as u32)), v154);
								v196 = v113;
								v197 = and_r(v182, v196);
								v198 = any(&v197);
								if v198 {
									v201 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v203 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v204 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v205 = { let c0: R<2> = splat((0i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); let c2: R<2> = splat(0u32 as u32); ibc1c980d6c98669e(cx, fp.wrapping_add(18944), v197[0], v197[1], a0, v35, v201, v203, v204[0], v204[1], v204[2], v204[3], c0[0], c0[1], 0u64, c1[0], c1[1], 0u64, c2[0], c2[1], v116) };
									v207 = bsl_r(v197, add_r(v155, v205), v155);
									(v188, v189) = (v195, v207);
									break 'b47;
								} else {
									(v188, v189) = (v195, v155);
									break 'b47;
								}
							} else {
								(v188, v189) = (v154, v155);
								break 'b47;
							}
						}
						if v170 {
							v210 = add_r(v153, splat(a7 as u32));
							(v152, v153, v154, v155) = (v169, v210, v188, v189);
							continue 'l30;
						} else {
							(v158, v159) = (v189, v188);
							break 'b38;
						}
					} else {
						(v158, v159) = (v155, v154);
						break 'b38;
					}
				} else {
					(v158, v159) = (v155, v154);
					break 'b38;
				}
			}
			'b50: {
				v160 = ie37235c5b47f07a6(cx, fp.wrapping_add(18944), v3[0], v3[1], v158[0], v158[1], a6[0], a6[1], a7, a8);
				v161 = ie37235c5b47f07a6(cx, fp.wrapping_add(18944), v3[0], v3[1], v159[0], v159[1], a6[0], a6[1], a7, a8);
				v163 = ceq_r(a6, splat(0u32 as u32));
				v164 = and_r(v3, v163);
				v165 = any(&v164);
				if v165 {
					'b54: {
						v213 = a9.wrapping_add(0u64);
						if v62 {
							v224 = i76ea9d4889931dc6(cx, fp.wrapping_add(18944), v164[0], v164[1], a3, v160);
							v227 = v224;
							break 'b54;
						} else {
							v227 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v213 as u64)) as *mut u32).write_unaligned(v227);
						v229 = a9.wrapping_add(4u64);
						if v73 {
							v231 = i76ea9d4889931dc6(cx, fp.wrapping_add(18944), v164[0], v164[1], a5, v161);
							v234 = v231;
							break 'b62;
						} else {
							v234 = 4294967295u32;
							break 'b62;
						}
					}
					(((v229 as u64)) as *mut u32).write_unaligned(v234);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v218 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v219 = fla((fp as u64).wrapping_add(14336), 4);
			v221 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let v = splat(v221 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v237, v238, v239, v240) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v241 = any(&v237);
					if v241 {
						v244 = clt_r(splat(v238 as u32), v92);
						v245 = and_r(v237, v244);
						v246 = any(&v245);
						if v246 {
							'b70: {
								v249 = add_r(splat(v238 as u32), a6);
								v250 = fla((fp as u64).wrapping_add(15872), 4);
								v538 = (fp as u64).wrapping_add(15872);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v245, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v253 = clt_r(v249, v92);
								v254 = and_r(v245, v253);
								v255 = bic_r(v245, v253);
								v256 = any(&v254);
								if v256 {
									v259 = { let c0: R<4> = splat64(a0 as u64); i19c6a74f3254a158(cx, fp.wrapping_add(18944), v254[0], v254[1], c0[0], c0[1], c0[2], c0[3], v74[0], v74[1], v74[2], v74[3], v249[0], v249[1]) };
									v262 = v259;
									break 'b70;
								} else {
									v262 = splat(v21 as u32);
									break 'b70;
								}
							}
							'b78: {
								v263 = bsl_r(v255, splat(4294967295u32 as u32), v262);
								v265 = cne_r(v263, splat(4294967295u32 as u32));
								v266 = and_r(v245, v265);
								v267 = bic_r(v245, v265);
								v268 = any(&v266);
								if v268 {
									v270 = { let c0: R<4> = splat64(a0 as u64); i42b8ec2815ea87d2(cx, fp.wrapping_add(18944), v266[0], v266[1], c0[0], c0[1], c0[2], c0[3], a1, a2, v263[0], v263[1], v538) };
									v273 = v270;
									break 'b78;
								} else {
									v273 = splat(v29 as u32);
									break 'b78;
								}
							}
							'b86: {
								v274 = bsl_r(v267, splat((0i64 as i32) as u32), v273);
								v275 = cne_r(v274, splat((0i64 as i32) as u32));
								v276 = v275;
								v277 = bic_r(v245, v276);
								v278 = bsl_r(v277, splat(0u32 as u32), splat(1u32 as u32));
								v279 = (fp as u64).wrapping_add(16640);
								v280 = (fp as u64).wrapping_add(22016);
								i7f14204c8602f79f(cx, fp.wrapping_add(18944), v245[0], v245[1], v278[0], v278[1], a6[0], a6[1], a7, a8, v279.wrapping_sub(v280));
								v286 = and_r(v275, ceq_r(v274, splat(v116 as u32)));
								v287 = bic_r(v245, v286);
								v288 = bsl_r(v287, splat(0u32 as u32), splat(1u32 as u32));
								v289 = (fp as u64).wrapping_add(17152);
								i7f14204c8602f79f(cx, fp.wrapping_add(18944), v245[0], v245[1], v288[0], v288[1], a6[0], a6[1], a7, a8, v289.wrapping_sub(v280));
								v294 = and_r(v275, splat(if ((v218 != 4294967295u32)) { u32::MAX } else { 0 }));
								v295 = and_r(v245, v294);
								v296 = any(&v295);
								if v296 {
									'b90: {
										if v296 {
											v326 = a1.wrapping_add(32u64);
											v327 = (((v326 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v327)) {
												v303 = 0u32;
												'l95: loop {
													v304 = add_r(splat(v218 as u32), v239);
													v305 = fla((fp as u64).wrapping_add(16640), 8);
													v306 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v307 = add_r(v304, v306);
													v308 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v309 = { let c0: R<2> = splat(v303 as u32); if2696be006aa24a7(cx, fp.wrapping_add(18944), v295[0], v295[1], a0, v308[0], v308[1], v263[0], v263[1], c0[0], c0[1]) };
													{ let c0: R<2> = splat(v303 as u32); i9561afe9d339cb2e(cx, fp.wrapping_add(18944), v295[0], v295[1], a3, v307[0], v307[1], c0[0], c0[1], v309[0], v309[1], v309[2], v309[3]) };
													if v296 {
														v333 = v303.wrapping_add(1u32);
														if v296 {
															v336 = (((v326 as u64)) as *const u32).read_unaligned();
															if ((v333 < v336)) {
																v303 = v333;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v312 = add_r(splat(v218 as u32), v239);
									v313 = fla((fp as u64).wrapping_add(16640), 8);
									v314 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v315 = add_r(v312, v314);
									v317 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v318 = mul_r(splat(4u32 as u32), v315);
									{ let i = words2(v318); stj_u32(v295, v274, |j| ((0u64.wrapping_add((v317 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i8103ce9591db82a5(cx, fp.wrapping_add(20480), v295[0], v295[1], a3, v315[0], v315[1], v274[0], v274[1]);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v300 = and_r(v245, v286);
								v301 = any(&v300);
								if v301 {
									v342 = fla((fp as u64).wrapping_add(17152), 8);
									v343 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v344 = add_r(v240, v343);
									v345 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v347 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v348 = { let c0: R<2> = splat(v347 as u32); if2696be006aa24a7(cx, fp.wrapping_add(18944), v300[0], v300[1], a0, v345[0], v345[1], v263[0], v263[1], c0[0], c0[1]) };
									v350 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v344));
									{ let i = words2(v350); stj_u64(v300, v348, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v356 = fla((fp as u64).wrapping_add(16644), 8);
							v357 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v359 = bsl_r(v245, add_r(v239, v357), v239);
							v360 = fla((fp as u64).wrapping_add(17156), 8);
							v361 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v363 = bsl_r(v245, add_r(v240, v361), v240);
							if v246 {
								v365 = v238.wrapping_add(a7);
								(v237, v238, v239, v240) = (v245, v365, v359, v363);
								continue 'l55;
							} else {
								(v368, v369, v370, v371, v372) = (v3, 0u32, splat(0u32 as u32), v359, v363);
								break 'b65;
							}
						} else {
							(v368, v369, v370, v371, v372) = (v3, 0u32, splat(0u32 as u32), v239, v240);
							break 'b65;
						}
					} else {
						(v368, v369, v370, v371, v372) = (v3, 0u32, splat(0u32 as u32), v239, v240);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v373 = any(&v368);
						if v373 {
							v381 = clt_r(splat(v369 as u32), v99);
							v382 = and_r(v368, v381);
							v383 = any(&v382);
							if v383 {
								'b79: {
									v386 = fla((fp as u64).wrapping_add(15616), 4);
									v539 = (fp as u64).wrapping_add(15616);
									{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v382, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v382, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v388 = fla((fp as u64).wrapping_add(15872), 4);
									v390 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v392 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v45 as u64); let c2: R<2> = add_r(splat(v369 as u32), a6); i90e7797072167895(cx, fp.wrapping_add(18944), v382[0], v382[1], c0[0], c0[1], c0[2], c0[3], v83[0], v83[1], v83[2], v83[3], c1[0], c1[1], c1[2], c1[3], v390, c2[0], c2[1], v539) };
									{ let v = v392; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v382, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v394 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v395 = ceq_r(v394, splat((1i64 as i32) as u32));
									v397 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v398 = (v397 != 0u32);
									v399 = and_r(v395, splat(1));
									v402 = cne_r(v399, splat(((v398 as i32)) as u32));
									v403 = bic_r(v382, v402);
									v405 = bsl_r(v403, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v406 = v113;
									v407 = and_r(v382, v406);
									v408 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v411 = and_r(v113, cne_r(v408, splat((0i64 as i32) as u32)));
									v412 = and_r(v382, v411);
									v413 = bic_r(v382, v411);
									v414 = any(&v412);
									if v414 {
										v418 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v420 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v421 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										v423 = { let c0: R<2> = splat(0u32 as u32); let c1: R<2> = splat(0u32 as u32); ibc1c980d6c98669e(cx, fp.wrapping_add(18944), v412[0], v412[1], a0, v35, v418, v420, v421[0], v421[1], v421[2], v421[3], v405[0], v405[1], 0u64, c0[0], c0[1], 0u64, c1[0], c1[1], v116) };
										v426 = v423;
										break 'b79;
									} else {
										v426 = splat(v21 as u32);
										break 'b79;
									}
								}
								'b87: {
									v428 = bsl_r(v413, splat(0u32 as u32), v426);
									if v73 {
										v430 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v432 = bsl_r(v382, cne_r(v430, splat((0i64 as i32) as u32)), splat(if v73 { u32::MAX } else { 0 }));
										v435 = v432;
										break 'b87;
									} else {
										v435 = splat(if v73 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v436 = v435;
									v437 = bic_r(v382, v436);
									v438 = bsl_r(v437, splat(0u32 as u32), splat(1u32 as u32));
									v439 = (fp as u64).wrapping_add(16640);
									v440 = (fp as u64).wrapping_add(22016);
									i7f14204c8602f79f(cx, fp.wrapping_add(18944), v382[0], v382[1], v438[0], v438[1], a6[0], a6[1], a7, a8, v439.wrapping_sub(v440));
									v443 = v428;
									v444 = (fp as u64).wrapping_add(17152);
									i7f14204c8602f79f(cx, fp.wrapping_add(18944), v382[0], v382[1], v443[0], v443[1], a6[0], a6[1], a7, a8, v444.wrapping_sub(v440));
									v447 = v405;
									v450 = ceq_r(v447, splat(v116 as u32));
									v451 = bic_r(v382, v450);
									v452 = bsl_r(v451, splat(0u32 as u32), v443);
									v453 = (fp as u64).wrapping_add(17920);
									i7f14204c8602f79f(cx, fp.wrapping_add(18944), v382[0], v382[1], v452[0], v452[1], a6[0], a6[1], a7, a8, v453.wrapping_sub(v440));
									if v73 {
										v457 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v459 = bsl_r(v382, cne_r(v457, splat((0i64 as i32) as u32)), splat(if v73 { u32::MAX } else { 0 }));
										v462 = v459;
										break 'b97;
									} else {
										v462 = splat(if v73 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v463 = v462;
									v464 = and_r(v382, v463);
									v465 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v468 = and_r(v462, cne_r(v465, splat(4294967295u32 as u32)));
									v469 = and_r(v382, v468);
									v470 = any(&v469);
									if v470 {
										v472 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v473 = add_r(v472, v370);
										v474 = fla((fp as u64).wrapping_add(16640), 8);
										v475 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v476 = add_r(v473, v475);
										v477 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										{ let c0: R<2> = splat(0u32 as u32); i9561afe9d339cb2e(cx, fp.wrapping_add(18944), v469[0], v469[1], a5, v476[0], v476[1], c0[0], c0[1], v477[0], v477[1], v477[2], v477[3]) };
										v479 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v480 = add_r(v479, v370);
										v481 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v482 = add_r(v480, v481);
										v483 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v485 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v486 = mul_r(splat(4u32 as u32), v482);
										{ let i = words2(v486); stj_u32(v469, v483, |j| ((0u64.wrapping_add((v485 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i8103ce9591db82a5(cx, fp.wrapping_add(20480), v469[0], v469[1], a5, v482[0], v482[1], v483[0], v483[1]);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v496 = cne_r(v443, splat(0u32 as u32));
									v497 = and_r(v382, v496);
									v498 = any(&v497);
									if v498 {
										'b114: {
											v501 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v503 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v504 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											if ((v218 != 4294967295u32)) {
												v523 = a3;
												break 'b114;
											} else {
												v523 = 0u64;
												break 'b114;
											}
										}
										v524 = add_r(splat(v218 as u32), v371);
										v525 = fla((fp as u64).wrapping_add(17152), 8);
										v526 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v527 = add_r(v524, v526);
										v528 = fla((fp as u64).wrapping_add(17920), 8);
										v529 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 8);
										v531 = { let c0: R<2> = add_r(v372, v529); ibc1c980d6c98669e(cx, fp.wrapping_add(18944), v497[0], v497[1], a0, v35, v501, v503, v504[0], v504[1], v504[2], v504[3], v447[0], v447[1], v523, v527[0], v527[1], a4, c0[0], c0[1], v116) };
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v508 = fla((fp as u64).wrapping_add(16644), 8);
								v509 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v511 = bsl_r(v382, add_r(v370, v509), v370);
								v512 = fla((fp as u64).wrapping_add(17156), 8);
								v513 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v515 = bsl_r(v382, add_r(v371, v513), v371);
								v516 = fla((fp as u64).wrapping_add(17924), 8);
								v517 = ld_u32(((fp as u64).wrapping_add(17924)) as *const u8, iota(0), 8);
								v519 = bsl_r(v382, add_r(v372, v517), v372);
								if v383 {
									v533 = v369.wrapping_add(a7);
									(v368, v369, v370, v371, v372) = (v382, v533, v511, v515, v519);
									continue 'l65;
								} else {
									v375 = v519;
									break 'b73;
								}
							} else {
								v375 = v372;
								break 'b73;
							}
						} else {
							v375 = v372;
							break 'b73;
						}
					}
					v377 = (words2(v375)[first(&v3) & 7] as u32);
					v378 = i9a835267d9e295d1(cx, fp.wrapping_add(18944), v3[0], v3[1], a4, v377, a6[0], a6[1], a7, a8);
					return ;
				}
			}
		}
	}
}

/// `sk_atomic_register`, called.
pub(super) unsafe extern "C" fn i470e8eebd0aa627c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })));
				v35 = { let mut b = bits(&v27); let mut o = [0; 8]; if b != 0 { let _ix = words2(v11); let _ab: u64 = 0u64.wrapping_add((v9 as u64)); let xs = words2(v19); let ys = words2(orr_r(v32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `k0_is_shape`, called.
pub(super) unsafe extern "C" fn i4713ef05509a924c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b3: {
		v2 = k;
		v10 = add64(a0, splat64(224u64 as u64));
		v11 = lda_u64(v10, v2);
		v12 = eq64(v11, splat64((0i64 as i64) as u64));
		v13 = v12;
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i6e8f1f5389b6ed8e(cx, fp.wrapping_add(2560), v14[0], v14[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
			v20 = bsl_r(v14, cne_r(and_r(v17, splat(65535u32 as u32)), splat(18u32 as u32)), v12);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v12;
			break 'b3;
		}
	}
	'b8: {
		v24 = v23;
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b9: {
				v29 = i80266c01fed2ca84(cx, fp.wrapping_add(1536), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], 2u32);
				v30 = cne_r(v29, splat(4294967295u32 as u32));
				v31 = v30;
				v32 = and_r(v26, v31);
				v33 = any(&v32);
				if v33 {
					v38 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(1536), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], v29[0], v29[1]);
					v39 = lda_u64(v10, v32);
					v41 = bsl_r(v32, eq64(v38, v39), v30);
					v44 = v41;
					break 'b9;
				} else {
					v44 = v30;
					break 'b9;
				}
			}
			v45 = bsl_r(v26, v44, splat(if false { u32::MAX } else { 0 }));
			v36 = v45;
			break 'b8;
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v36;
}

/// `merge_place_inner`, called.
pub(super) unsafe extern "C" fn i4755e20a862422b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(56832);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(39936), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(8704), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = i21caf6f2fed31640(cx, fp.wrapping_add(39936), v6[0], v6[1], a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i7ae4700ab417ae6a(cx, fp.wrapping_add(39936), v6[0], v6[1], v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = (fp as u64).wrapping_add(20992);
			v123 = (fp as u64).wrapping_add(59904);
			i5eb1e57870d622e9(cx, fp.wrapping_add(39936), v6[0], v6[1], v51, v66, v69, false, v122.wrapping_sub(v123));
			v127 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = ifb64803d849ff25c(cx, fp.wrapping_add(39936), v6[0], v6[1], v51, v129);
			v131 = (fp as u64).wrapping_add(34816);
			v132 = (fp as u64).wrapping_add(43008);
			i7489e3539928ab5c(cx, fp.wrapping_add(39936), v6[0], v6[1], v130, v127[0], v127[1], v131.wrapping_sub(v132));
			v135 = (((v128 as u64)) as *const u32).read_unaligned();
			v136 = ifb64803d849ff25c(cx, fp.wrapping_add(39936), v6[0], v6[1], v51, v135);
			v137 = fla((fp as u64).wrapping_add(34816), 64);
			{ let c0: R<4> = splat64(v136 as u64); ia63fa2cc26c0b14d(cx, fp.wrapping_add(39936), v6[0], v6[1], v121[0], v121[1], v121[2], v121[3], v137[0], v137[1], v137[2], v137[3], c0[0], c0[1], c0[2], c0[3], v78, a30[0], a30[1], a31, a27) };
			return ;
		}
	}
}

/// `merge_header_items_inner`, called.
pub(super) unsafe extern "C" fn i4770f77e4d7d64a8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}


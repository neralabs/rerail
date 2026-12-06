//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `phase_enc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if539a629e0e3989d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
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
	let mut v50: R<4>;
	let mut v498: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<4>;
	let mut v72: R<4>;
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
	let mut v500: u64;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v502: u64;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v504: u64;
	let mut v189: R<4>;
	let mut v506: u64;
	let mut v190: R<4>;
	let mut v191: i64;
	let mut v193: R<4>;
	let mut v508: u64;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v510: u64;
	let mut v198: R<4>;
	let mut v201: R<4>;
	let mut v512: u64;
	let mut v204: R<4>;
	let mut v514: u64;
	let mut v207: R<4>;
	let mut v516: u64;
	let mut v210: R<4>;
	let mut v211: u64;
	let mut v518: u64;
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
	let mut v399: R<2>;
	let mut v400: u32;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v401: bool;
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
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v277: bool;
	let mut v409: R<4>;
	let mut v411: R<4>;
	let mut v412: R<2>;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v420: R<2>;
	let mut v421: R<4>;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v425: u64;
	let mut v426: u64;
	let mut v541: u64;
	let mut v428: R<4>;
	let mut v430: R<4>;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v543: u64;
	let mut v436: R<4>;
	let mut v438: R<4>;
	let mut v441: R<4>;
	let mut v442: R<4>;
	let mut v545: u64;
	let mut v444: R<4>;
	let mut v446: R<4>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v547: u64;
	let mut v452: R<4>;
	let mut v454: R<4>;
	let mut v457: R<4>;
	let mut v458: R<4>;
	let mut v549: u64;
	let mut v460: R<4>;
	let mut v462: R<4>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v551: u64;
	let mut v468: R<4>;
	let mut v470: R<4>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v475: u64;
	let mut v553: u64;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: u64;
	let mut v296: u64;
	let mut v520: u64;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v305: R<4>;
	let mut v522: u64;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v315: u64;
	let mut v524: u64;
	let mut v316: R<4>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v526: u64;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v332: R<4>;
	let mut v539: u64;
	let mut v333: R<4>;
	let mut v528: u64;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v530: u64;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v341: R<4>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v532: u64;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v534: u64;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v536: u64;
	let mut v356: R<4>;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v538: u64;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v370: R<4>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v393: u32;
	let mut v396: R<2>;
	let mut v493: u32;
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
	v43 = i4ef38ee4e75b3963(cx, fp.wrapping_add(37376), v6, v40, v42, v37);
	v45 = ceq_r(v43, splat(0u32 as u32));
	v46 = and_r(v6, v45);
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla((fp as u64).wrapping_add(12544), 4);
			v498 = (fp as u64).wrapping_add(12544);
			v52 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
			v54 = ceq_r(v52, splat(2u32 as u32));
			v55 = bic_r(v47, v54);
			v56 = mul_r(v39, splat(128u32 as u32));
			v58 = bsl_r(v55, splat(0u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v56.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v59 = fla((fp as u64).wrapping_add(13568), 4);
			v60 = (l64(v40)[first(&v47) & 7] as u64);
			v62 = eq64(v40, splat64(v60 as u64));
			v63 = bic_r(v47, v62);
			v64 = any(&v63);
			if v64 {
				i9cc15ad54e79f5f3(cx, fp.wrapping_add(37376), v47, v40, v37, splat(0u32 as u32), v58);
				v68 = fla((fp as u64).wrapping_add(42496), 4);
				cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			} else {
				i1ce30cfc78349307(cx, fp.wrapping_add(37376), v47, v60, v37, 0u32, v58);
				v72 = fla((fp as u64).wrapping_add(42496), 4);
				cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(13568), &v47, 32);
			v77 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v79 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v80 = sub_r(v56, v77);
			v81 = add_r(v80, splat(128u32 as u32));
			v83 = clt_r(v79, v81);
			v84 = bic_r(v47, v83);
			v85 = bsl_r(v84, v81, v79);
			v86 = ceq_r(v43, splat(6u32 as u32));
			v87 = i84a80960db3dc592(cx, fp.wrapping_add(37376), v47, a0, v498, splat(0u32 as u32));
			v88 = fla((fp as u64).wrapping_add(48896), 4);
			cpyw((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v47, 32);
			v90 = v86;
			v91 = and_r(v47, v90);
			v92 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(48896)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v95 = and_r(v86, ceq_r(v92, splat(0u32 as u32)));
			v96 = and_r(v47, v95);
			v97 = bic_r(v47, v95);
			v98 = any(&v96);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(49408), 4);
				v101 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(49408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v103 = i627f9085c153e22d(cx, fp.wrapping_add(51200), v96, a0, add_r(v101, splat(0u32 as u32)), splat(0u32 as u32));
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
			v109 = i84a80960db3dc592(cx, fp.wrapping_add(37376), v47, a0, v498, v108);
			cpyw((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v47, 32);
			v111 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(48896)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v114 = and_r(v86, ceq_r(v111, splat(0u32 as u32)));
			v115 = and_r(v47, v114);
			v116 = bic_r(v47, v114);
			v117 = any(&v115);
			if v117 {
				v119 = fla((fp as u64).wrapping_add(49408), 4);
				v120 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(49408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v122 = i627f9085c153e22d(cx, fp.wrapping_add(51200), v115, a0, add_r(v120, v108), splat(0u32 as u32));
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
				v134 = i84a80960db3dc592(cx, fp.wrapping_add(37376), v129, a0, v498, sub_r(v80, splat(1u32 as u32)));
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
					cpyw((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v129, 32);
					v142 = and_r(v129, v90);
					v143 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(48896)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v146 = and_r(v86, ceq_r(v143, splat(0u32 as u32)));
					v147 = and_r(v129, v146);
					v148 = bic_r(v129, v146);
					v149 = any(&v147);
					if v149 {
						v155 = fla((fp as u64).wrapping_add(49408), 4);
						v156 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(49408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v158 = i627f9085c153e22d(cx, fp.wrapping_add(51200), v147, a0, add_r(v156, v140), splat(0u32 as u32));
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
						v500 = v176.wrapping_shl(5u64 as u32);
						v177 = add64(v174, splat64(v500 as u64));
						v178 = i07b8d762e328d002(cx, fp.wrapping_add(37376), v170, v165, v87, v107);
						{ let v: R<4> = v178; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v180 = fla((fp as u64).wrapping_add(16896), 4);
						v502 = v176.wrapping_shl(5u64 as u32);
						v181 = add64(v180, splat64(v502 as u64));
						v182 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v183 = i07b8d762e328d002(cx, fp.wrapping_add(37376), v170, v165, v109, v126);
						v184 = ida0f5c322c8361a4(cx, fp.wrapping_add(37376), v170, v182, v183, v79);
						{ let v: R<4> = v184; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v502 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v502 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v502 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v502 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v186 = fla((fp as u64).wrapping_add(18432), 4);
						v504 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<4> = splat64((9223372036854775807i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v504 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v504 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v504 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v504 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v189 = fla((fp as u64).wrapping_add(19968), 4);
						v506 = v176.wrapping_shl(5u64 as u32);
						v190 = add64(v189, splat64(v506 as u64));
						v191 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let v: R<4> = splat64(v191 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v506 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v506 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v506 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v506 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v193 = fla((fp as u64).wrapping_add(21504), 4);
						v508 = v176.wrapping_shl(5u64 as u32);
						v194 = add64(v193, splat64(v508 as u64));
						v195 = i07b8d762e328d002(cx, fp.wrapping_add(37376), v170, v165, v138, v153);
						{ let v: R<4> = v195; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v508 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v508 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v508 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v508 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v197 = fla((fp as u64).wrapping_add(23040), 4);
						v510 = v176.wrapping_shl(5u64 as u32);
						v198 = add64(v197, splat64(v510 as u64));
						{ let v: R<4> = splat64(((!0u64)) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v510 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v510 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v510 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v510 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v201 = fla((fp as u64).wrapping_add(26112), 4);
						v512 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<4> = splat64((9223372036854775807i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v512 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v512 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v512 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v512 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v204 = fla((fp as u64).wrapping_add(24576), 4);
						v514 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v514 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v514 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v514 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v514 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v207 = fla((fp as u64).wrapping_add(27648), 4);
						v516 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<4> = splat64(v191 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v516 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v516 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v516 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v516 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v210 = fla((fp as u64).wrapping_add(29184), 4);
						v211 = v175.wrapping_mul(4u64);
						v518 = v211.wrapping_shl(5u64 as u32);
						{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v518 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v170, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v518 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
								v239 = i84a80960db3dc592(cx, fp.wrapping_add(37376), v235, a0, v498, v222);
								cpyw((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v235, 32);
								v241 = and_r(v235, v90);
								v242 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(48896)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v245 = and_r(v86, ceq_r(v242, splat(0u32 as u32)));
								v246 = and_r(v235, v245);
								v247 = bic_r(v235, v245);
								v248 = any(&v246);
								if v248 {
									v251 = fla((fp as u64).wrapping_add(49408), 4);
									v252 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(49408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v254 = i627f9085c153e22d(cx, fp.wrapping_add(51200), v246, a0, add_r(v252, v222), splat(0u32 as u32));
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
											v293 = i07b8d762e328d002(cx, fp.wrapping_add(37376), v289, v272, v239, v258);
											v294 = fla((fp as u64).wrapping_add(18432), 4);
											v295 = (v272 as u64);
											v296 = v295.wrapping_mul(8u64);
											v520 = v296.wrapping_shl(5u64 as u32);
											v297 = add64(v294, splat64(v520 as u64));
											v298 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v300 = lt64s(v293, v298);
											v301 = bic_r(v289, v300);
											v302 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											{ let v: R<4> = bsl_w(v301, v302, v293); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v305 = fla((fp as u64).wrapping_add(19968), 4);
											v522 = v296.wrapping_shl(5u64 as u32);
											v306 = add64(v305, splat64(v522 as u64));
											v307 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v309 = lt64s(v307, v293);
											v310 = bic_r(v289, v309);
											v311 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											{ let v: R<4> = bsl_w(v310, v311, v293); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v314 = fla((fp as u64).wrapping_add(29184), 4);
											v315 = v295.wrapping_mul(4u64);
											v524 = v315.wrapping_shl(5u64 as u32);
											v316 = add64(v314, splat64(v524 as u64));
											v317 = ceq_r(v224, R([vdupq_n_u32(0); 2]));
											v318 = v317;
											v319 = bic_r(v289, v318);
											v320 = fla((fp as u64).wrapping_add(21504), 4);
											v526 = v296.wrapping_shl(5u64 as u32);
											v321 = add64(v320, splat64(v526 as u64));
											v322 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v325 = orr_r(v317, ne64(v293, v322));
											v326 = bic_r(v289, v325);
											v327 = bsl_r(v326, splat(0u32 as u32), splat(1u32 as u32));
											v328 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v524 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											{ let v = add_r(v328, v327); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v524 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v524 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											{ let v: R<4> = v293; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v332 = fla((fp as u64).wrapping_add(33536), 4);
											v539 = (fp as u64).wrapping_add(33536);
											v333 = fla((fp as u64).wrapping_add(15360), 4);
											v528 = v296.wrapping_shl(5u64 as u32);
											v335 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v528 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v528 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v336 = fla((fp as u64).wrapping_add(16896), 4);
											v530 = v296.wrapping_shl(5u64 as u32);
											v338 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v530 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v530 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v339 = fla((fp as u64).wrapping_add(34048), 4);
											i8c62c1389f6831bd(cx, fp.wrapping_add(37376), v289, v293, v335, v222, v338);
											v341 = fla((fp as u64).wrapping_add(41984), 4);
											cpyw((fp as u64).wrapping_add(34048), (fp as u64).wrapping_add(41984), &v289, 16);
											cpyw((fp as u64).wrapping_add(33536), (fp as u64).wrapping_add(34048), &v289, 16);
											v344 = fla((fp as u64).wrapping_add(34560), 16);
											v345 = fla((fp as u64).wrapping_add(23040), 4);
											v532 = v296.wrapping_shl(5u64 as u32);
											v346 = add64(v345, splat64(v532 as u64));
											v347 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											stj_u64(v289, v347, |j| (((fp as u64).wrapping_add(34560)).wrapping_add(j as u64 * 16)) as *mut u8);
											v349 = fla((fp as u64).wrapping_add(34568), 16);
											v350 = fla((fp as u64).wrapping_add(26112), 4);
											v534 = v296.wrapping_shl(5u64 as u32);
											v351 = add64(v350, splat64(v534 as u64));
											v352 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											stj_u64(v289, v352, |j| (((fp as u64).wrapping_add(34568)).wrapping_add(j as u64 * 16)) as *mut u8);
											v354 = fla((fp as u64).wrapping_add(35072), 16);
											v355 = fla((fp as u64).wrapping_add(24576), 4);
											v536 = v296.wrapping_shl(5u64 as u32);
											v356 = add64(v355, splat64(v536 as u64));
											v357 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											stj_u64(v289, v357, |j| (((fp as u64).wrapping_add(35072)).wrapping_add(j as u64 * 16)) as *mut u8);
											v359 = fla((fp as u64).wrapping_add(35080), 16);
											v360 = fla((fp as u64).wrapping_add(27648), 4);
											v538 = v296.wrapping_shl(5u64 as u32);
											v361 = add64(v360, splat64(v538 as u64));
											v362 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											stj_u64(v289, v362, |j| (((fp as u64).wrapping_add(35080)).wrapping_add(j as u64 * 16)) as *mut u8);
											v364 = fla((fp as u64).wrapping_add(35584), 16);
											ibcec618071bd1449(cx, fp.wrapping_add(37376), v289, v344, v539);
											v366 = fla((fp as u64).wrapping_add(38912), 16);
											cpyb((fp as u64).wrapping_add(35584), (fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(35584), &v289, 16);
											v370 = ld_u64(((fp as u64).wrapping_add(35584).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v372 = ld_u64(((fp as u64).wrapping_add(35584).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v373 = bsl_w(v289, v370, v273);
											v374 = bsl_w(v289, v372, v274);
											v375 = fla((fp as u64).wrapping_add(36096), 16);
											ic22d7ce9a8615e4f(cx, fp.wrapping_add(37376), v289, v354, v539);
											cpyb((fp as u64).wrapping_add(36096), (fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((fp as u64).wrapping_add(35072), (fp as u64).wrapping_add(36096), &v289, 16);
											v380 = ld_u64(((fp as u64).wrapping_add(36096).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v382 = ld_u64(((fp as u64).wrapping_add(36096).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v383 = bsl_w(v289, v380, v275);
											v384 = bsl_w(v289, v382, v276);
											{ let v: R<4> = v373; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											{ let v: R<4> = v374; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											{ let v: R<4> = v383; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											{ let v: R<4> = v384; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v289, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v389 = bic_r(v289, v46);
											v390 = any(&v389);
											if v390 {
												v393 = v272.wrapping_add(1u32);
												(v271, v272, v273, v274, v275, v276) = (v389, v393, v373, v374, v383, v384);
												continue 'l40;
											} else {
												(v279, v280, v281, v282) = (v373, v374, v383, v384);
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
									v396 = add_r(v222, splat(1u32 as u32));
									(v221, v222, v223, v224, v225, v226, v227, v228) = (v283, v396, v269, v284, v279, v280, v281, v282);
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
				(v399, v400) = (v47, 0u32);
				'l36: loop {
					v401 = any(&v399);
					if v401 {
						v404 = clt_r(splat(v400 as u32), v43);
						v405 = and_r(v399, v404);
						v406 = any(&v405);
						if v406 {
							'b50: {
								v409 = fla((fp as u64).wrapping_add(37376), 104);
								cpy(at((fp as u64).wrapping_add(37376), iota(0), 104), l64(v40), &v405, 104);
								v411 = fla((fp as u64).wrapping_add(37412), 104);
								v412 = ld_u32(((fp as u64).wrapping_add(37412)) as *const u8, iota(0), 104);
								v413 = fla((fp as u64).wrapping_add(37464), 104);
								v414 = ld_u32(((fp as u64).wrapping_add(37464)) as *const u8, iota(0), 104);
								v420 = add_r(v412, mul_r(add_r(mul_r(add_r(mul_r(v37, v414), v39), splat(6u32 as u32)), splat(v400 as u32)), splat(64u32 as u32)));
								v421 = lda_u64(v40, v405);
								v423 = add64(v421, cat_w(v420, R([vdupq_n_u32(0); 2])));
								v424 = fla((fp as u64).wrapping_add(18432), 4);
								v425 = (v400 as u64);
								v426 = v425.wrapping_mul(8u64);
								v541 = v426.wrapping_shl(5u64 as u32);
								v428 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v541 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v541 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v423, v405, v428);
								v430 = lda_u64(v40, v405);
								v433 = add64(v430, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v434 = fla((fp as u64).wrapping_add(19968), 4);
								v543 = v426.wrapping_shl(5u64 as u32);
								v436 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v543 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v543 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v433, v405, v436);
								v438 = lda_u64(v40, v405);
								v441 = add64(v438, cat_w(add_r(v420, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
								v442 = fla((fp as u64).wrapping_add(23040), 4);
								v545 = v426.wrapping_shl(5u64 as u32);
								v444 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v545 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v545 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v441, v405, v444);
								v446 = lda_u64(v40, v405);
								v449 = add64(v446, cat_w(add_r(v420, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
								v450 = fla((fp as u64).wrapping_add(26112), 4);
								v547 = v426.wrapping_shl(5u64 as u32);
								v452 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v547 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v547 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v449, v405, v452);
								v454 = lda_u64(v40, v405);
								v457 = add64(v454, cat_w(add_r(v420, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
								v458 = fla((fp as u64).wrapping_add(24576), 4);
								v549 = v426.wrapping_shl(5u64 as u32);
								v460 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v549 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v549 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v457, v405, v460);
								v462 = lda_u64(v40, v405);
								v465 = add64(v462, cat_w(add_r(v420, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
								v466 = fla((fp as u64).wrapping_add(27648), 4);
								v551 = v426.wrapping_shl(5u64 as u32);
								v468 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v551 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v551 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								sta_u64(v465, v405, v468);
								v470 = lda_u64(v40, v405);
								v473 = add64(v470, cat_w(add_r(v420, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
								v474 = fla((fp as u64).wrapping_add(29184), 4);
								v475 = v425.wrapping_mul(4u64);
								v553 = v475.wrapping_shl(5u64 as u32);
								v477 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v553 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v478 = (v400 == 0u32);
								if v478 {
									v481 = bsl_r(v405, v231, splat(if v478 { u32::MAX } else { 0 }));
									v484 = v481;
									break 'b50;
								} else {
									v484 = splat(if v478 { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v485 = v484;
							v486 = bic_r(v405, v485);
							sta_u32(v473, v405, orr_r(v477, bsl_r(v486, splat(0u32 as u32), splat(65536u32 as u32))));
							v490 = bic_r(v405, v46);
							v491 = any(&v490);
							if v491 {
								v493 = v400.wrapping_add(1u32);
								(v399, v400) = (v490, v493);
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

/// `cache_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if53f08fca524fb61(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `sk_label_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if54060e6272ea084(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			i252fd9d32ca5d801(cx, fp.wrapping_add(1536), v2, a0);
			v17 = i7c7e4c299a763f3b(cx, fp.wrapping_add(1536), v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `fx_checked_here`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if57b195e0f1be3f6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = false;
		v16 = add64(a0, splat64(8u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32_o(add64(v17, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v25 = add64(a0, splat64(52u64 as u64));
		v26 = lda_u32(v25, v0);
		v27 = ceq_r(v26, splat(4u32 as u32));
		v28 = v27;
		v29 = and_r(v0, v28);
		v31 = lda_u32(add64(a0, splat64(44u64 as u64)), v29);
		v34 = and_r(v27, ceq_r(v31, splat(1u32 as u32)));
		v35 = and_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = ceq_r(v24, splat(1u32 as u32));
			v39 = v38;
			v40 = and_r(v35, v39);
			v41 = lda_u64(v16, v40);
			v47 = lda_u32_o(add64(v41, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v40);
			v49 = lda_u32(add64(a0, splat64(48u64 as u64)), v40);
			v51 = and_r(v38, ceq_r(v47, v49));
			(v54, v55) = (v35, v51);
			break 'b3;
		} else {
			(v54, v55) = (v9, splat(if v13 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	v56 = bic_r(v0, v54);
	v57 = lda_u32(v25, v56);
	v59 = ceq_r(v57, splat(4u32 as u32));
	v60 = and_r(v56, v59);
	v62 = bsl_r(v60, ceq_r(v24, splat(3u32 as u32)), v55);
	v63 = orr_r(v54, v60);
	v64 = bic_r(v56, v63);
	return bsl_r(v64, ceq_r(v24, splat(0u32 as u32)), v62);
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5f22e7700c5da20(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ic837c5b07cd92445(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5ff166cae1e0ad1(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v15: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v132: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: u32;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v178: u32;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v185: u32;
	let mut v209: u32;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v198: R<2>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v243: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v235: u32;
	v15 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(23040), v15);
	v66 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ia215259217eebe44(cx, fp.wrapping_add(23040), v15, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i6506bd37c82c5674(cx, fp.wrapping_add(23040), v15, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v15, v110);
			v112 = bic_r(v15, v111);
			v113 = any(&v112);
			if v113 {
				'b12: {
					v116 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v117 = ic615d51c72033cfa(cx, fp.wrapping_add(23040), v112, v63, v116);
					v119 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = ic615d51c72033cfa(cx, fp.wrapping_add(23040), v112, v63, v119);
					v122 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v123 = ic615d51c72033cfa(cx, fp.wrapping_add(23040), v112, v63, v122);
					v125 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v126 = v123.wrapping_add(324u64);
					v127 = (((v126 as u64)) as *const u32).read_unaligned();
					v128 = (((v126 as u64)) as *const u32).read_unaligned();
					v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v128 as u32), v103), splat(0u32 as u32))));
					if ((v125 == 0u32)) {
						v137 = (((v117.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
						v138 = bsl_r(v112, { let w0 = words2(v103); let w1 = words2(splat(v137 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
						v140 = (((v117.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
						v142 = add_r(splat(v140 as u32), mul_r(splat(4u32 as u32), v138));
						v145 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v112, v142), 1);
						v146 = bsl_r(v112, { let w0 = words2(v103); let w1 = words2(splat(v137 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
						(v150, v151, v152) = (v145, v146, splat(0u32 as u32));
						break 'b12;
					} else {
						if ((v125 == 1u32)) {
							v155 = (((v117.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
							v157 = add_r(splat(v155 as u32), mul_r(splat(4u32 as u32), v103));
							v160 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v112, v157), 1);
							(v150, v151, v152) = (v160, splat(0u32 as u32), splat(0u32 as u32));
							break 'b12;
						} else {
							if ((v125 == 2u32)) {
								v164 = i3aa13241067857ce(cx, fp.wrapping_add(23040), v112, v117, v120);
								v165 = add_r(splat(v164 as u32), v103);
								v167 = (((v117.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
								v169 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v165));
								v172 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v112, v169), 1);
								(v150, v151, v152) = (v172, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							} else {
								'b27: {
									v175 = (((v117.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
									v176 = bsl_r(v112, { let w0 = words2(v103); let w1 = words2(splat(v175 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
									v178 = (((v117.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
									v180 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v176));
									v183 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v112, v180), 1);
									v185 = (((v120.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v185 != 0u32)) {
										v189 = (((v77.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v190 = ic615d51c72033cfa(cx, fp.wrapping_add(23040), v112, v63, v189);
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v112, { let w0 = words2(v103); let w1 = words2(splat(v175 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]))));
										v196 = ldg_u32_o((0u64.wrapping_add((v190 as u64))) as *const u8, ix_on(v112, v193), 1);
										v200 = v196;
										break 'b27;
									} else {
										v198 = bsl_r(v112, { let w0 = words2(v103); let w1 = words2(splat(v175 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
										v200 = v198;
										break 'b27;
									}
								}
								v204 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v200), splat(1u32 as u32))));
								v207 = ldg_u32_o((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v112, v204), 1);
								(v150, v151, v152) = (v183, v200, v207);
								break 'b12;
							}
						}
					}
				}
				'b21: {
					if v113 {
						if ((0u32 < v127)) {
							v209 = 0u32;
							'l24: loop {
								v210 = 4u32.wrapping_mul(v209);
								v211 = add_r(v132, splat(v210 as u32));
								{ let i = words2(v211); stj_u32(v112, splat(0u32 as u32), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v113 {
									v235 = v209.wrapping_add(1u32);
									if v113 {
										if ((v235 < v127)) {
											v209 = v235;
											continue 'l24;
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
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v216 = add_r(v132, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v216, 1, v112, v150);
				v220 = add_r(v132, splat(4u32 as u32));
				stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v220, 1, v112, v151);
				v224 = add_r(v132, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v224, 1, v112, splat(1u32 as u32));
				if ((v127 > 4u32)) {
					v243 = add_r(v132, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v243, 1, v112, v152);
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

/// `runs_first`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if601153184e010e9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v19: u32;
	let mut v23: u32;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v23 = (if true { AtomicU32::from_ptr((v11.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v23 == a1.wrapping_add(1u32)));
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if65189b54b0a9627(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64_o(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32_o(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16_o(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8_o(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `wave_map_write_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if6693751077402b2(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `rr_view`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if67d16dac7c02bda(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v24: R<2>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v200: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v198: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v239: R<4>;
	let mut v244: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: u32;
	v24 = k;
	v38 = 0u32;
	v49 = (l64(a0)[first(&v24) & 7] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24) & 7] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v171 = orr_r(v169, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))); r += 1; } R(_o) }));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							v235 = 0u32;
							'l33: loop {
								v239 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v244 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								sta_u32(v239, v112, v244);
								if v157 {
									v257 = v235.wrapping_add(1u32);
									if v157 {
										if ((v257 < 8u32)) {
											v235 = v257;
											continue 'l33;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					}
					v247 = add64(a2, splat64(96u64 as u64));
					v249 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v247, v112, v249);
					v252 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v253 = bsl_r(v112, v252, v156);
					v179 = v253;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 2])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v267 = mul_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(8u32 as u32));
					v270 = v267;
					break 'b30;
				} else {
					v270 = splat(v38 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v270));
			return ;
		}
	} else {
		i34b063edf0539bbd(cx, fp.wrapping_add(0), v24, v49, a1, v53);
		return ;
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if6a6b7d6cb1393d9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ibb713840efbdcce7(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i904eb4706d063f33(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_sketch_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7350f6661ce498d(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v7: R<2>;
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
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(39936), v7);
	v56 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(39936), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(39936), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			i04dca891f5788662(cx, fp.wrapping_add(39936), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ic615d51c72033cfa(cx, fp.wrapping_add(39936), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			i21153c6e1143428c(cx, fp.wrapping_add(39936), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ic615d51c72033cfa(cx, fp.wrapping_add(39936), v7, v53, v139);
			v142 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = ic615d51c72033cfa(cx, fp.wrapping_add(39936), v7, v53, v142);
			i7e572207376bf662(cx, fp.wrapping_add(39936), v7, v122, v140, v143, v79, a30, a31, a27, a28, v78);
			return ;
		}
	}
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if759477829c8a117(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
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
					v41 = i729c76c183c5c717(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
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
				v49 = id7ea12a543faf8e2(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i8b2bee5a9d0a63ff(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7bcedd0f2ee1c66(cx: Cx) {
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
	i6d1b547d2fddcc37(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `intern_made_hash_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7f947f078b14889(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v9: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u32;
	let mut v73: bool;
	let mut v80: bool;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u64;
	let mut v113: u64;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v141: R<2>;
	let mut v143: R<4>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(23040), v9);
	v51 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(23040), v9, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(23040), v9, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v72 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v73 = (v72 != 0u32);
			if v73 {
				v80 = v73;
				break 'b5;
			} else {
				v77 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 0u32);
				v80 = v78;
				break 'b5;
			}
		}
		if v80 {
			return ;
		} else {
			v85 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v90 = (((v69.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v85, splat(v90 as u32));
			v93 = and_r(v9, v92);
			v94 = bic_r(v9, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v99 = ic615d51c72033cfa(cx, fp.wrapping_add(23040), v94, v48, v98);
				v100 = (fp as u64).wrapping_add(20224);
				v102 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v103 = ic615d51c72033cfa(cx, fp.wrapping_add(23040), v94, v48, v102);
				v104 = (fp as u64).wrapping_add(23296);
				core::ptr::write_bytes((v104 as u64) as *mut u8, 0, 16);
				(((v104 as u64)) as *mut u64).write_unaligned(v103);
				v107 = (fp as u64).wrapping_add(23304);
				v109 = (((v103.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v107 as u64)) as *mut u32).write_unaligned(v109);
				v111 = (fp as u64).wrapping_add(24064);
				core::ptr::copy((v104 as u64) as *const u8, (v111 as u64) as *mut u8, 16);
				v113 = (fp as u64).wrapping_add(20736);
				core::ptr::copy((v111 as u64) as *const u8, (v113 as u64) as *mut u8, 16);
				core::ptr::copy((v113 as u64) as *const u8, (v100 as u64) as *mut u8, 16);
				v117 = (((v99.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v118 = add_r(splat(v117 as u32), v85);
				v120 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = ic615d51c72033cfa(cx, fp.wrapping_add(23040), v94, v48, v120);
				v122 = fla((fp as u64).wrapping_add(21504), 24);
				v123 = i1e7920678faf02ae(cx, fp.wrapping_add(23040), v94, v99, v121, v118, v122);
				v125 = ceq_r(v123, R([vdupq_n_u32(0); 2]));
				v126 = and_r(v94, v125);
				v127 = orr_r(v93, v126);
				v128 = bic_r(v94, v127);
				v129 = any(&v128);
				if v129 {
					v132 = ie4980220a42099d2(cx, fp.wrapping_add(23040), v128, v122);
					v133 = ic4d50a3d46d1f23c(cx, fp.wrapping_add(23040), v128, splat64(v100 as u64), v122, v132);
					v135 = cne_r(v133, splat(4294967295u32 as u32));
					v136 = and_r(v128, v135);
					v137 = any(&v136);
					if v137 {
						v141 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v118));
						v143 = add64(splat64(v99 as u64), cat_w(v141, R([vdupq_n_u32(0); 2])));
						stg_u64_o((0u64.wrapping_add((v99 as u64))) as *mut u8, v141, 1, v136, cat_w(v133, R([vdupq_n_u32(0); 2])));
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
		}
	}
}


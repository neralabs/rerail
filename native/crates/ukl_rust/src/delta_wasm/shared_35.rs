//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `phase_enc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98331c834cdf87eb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v6: R<2>;
	let mut v18: i64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v152: R<4>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v161: R<4>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v173: R<4>;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: i64;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v201: R<4>;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v210: R<4>;
	let mut v211: u64;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v225: bool;
	let mut v218: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v227: R<2>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v250: R<4>;
	let mut v253: R<4>;
	let mut v381: bool;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: u32;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v269: bool;
	let mut v389: R<4>;
	let mut v391: R<4>;
	let mut v392: R<2>;
	let mut v393: R<4>;
	let mut v394: R<2>;
	let mut v400: R<2>;
	let mut v401: R<4>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: u64;
	let mut v406: u64;
	let mut v408: R<4>;
	let mut v410: R<4>;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v416: R<4>;
	let mut v418: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v424: R<4>;
	let mut v426: R<4>;
	let mut v429: R<4>;
	let mut v430: R<4>;
	let mut v432: R<4>;
	let mut v434: R<4>;
	let mut v437: R<4>;
	let mut v438: R<4>;
	let mut v440: R<4>;
	let mut v442: R<4>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v448: R<4>;
	let mut v450: R<4>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v455: u64;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: u64;
	let mut v284: u64;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<4>;
	let mut v302: R<4>;
	let mut v303: u64;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v329: R<4>;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v357: R<4>;
	let mut v361: R<4>;
	let mut v363: R<4>;
	let mut v365: R<4>;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v373: u32;
	let mut v376: R<2>;
	let mut v473: u32;
	v6 = k;
	v18 = 0i64;
	v31 = add64(a0, splat64(328u64 as u64));
	v32 = lda_u32(v31, v6);
	v33 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v32); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v34 = lda_u32(v31, v6);
	v35 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v34); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v36 = add64(a0, splat64(240u64 as u64));
	v38 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v39 = i8826e8a8d92e38e7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v36, v38, v33);
	v41 = ceq_r(v39, splat(0u32 as u32));
	v42 = and_r(v6, v41);
	v43 = bic_r(v6, v42);
	v44 = any(&v43);
	if v44 {
		'b5: {
			v46 = fla((cx.fp as u64).wrapping_add(12288), 32);
			v48 = lda_u32(add64(a0, splat64(312u64 as u64)), v43);
			v50 = ceq_r(v48, splat(2u32 as u32));
			v51 = bic_r(v43, v50);
			v52 = mul_r(v35, splat(128u32 as u32));
			v54 = bsl_r(v51, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v55 = fla((cx.fp as u64).wrapping_add(13312), 32);
			v56 = (l64(v36)[first(&v43) & 7] as u64);
			v58 = eq64(v36, splat64(v56 as u64));
			v59 = bic_r(v43, v58);
			v60 = any(&v59);
			if v60 {
				i7efce79ee6df0477(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, v36, v33, splat(0u32 as u32), v54);
				v64 = fla((cx.fp as u64).wrapping_add(41984), 32);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v43, 32);
				break 'b5;
			} else {
				ib7b3e2e2f583e211(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, v56, v33, splat(0u32 as u32), v54);
				v68 = fla((cx.fp as u64).wrapping_add(41984), 32);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v43, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v43, 32);
			v72 = fla((cx.fp as u64).wrapping_add(12304), 32);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(12304)) as *const u8, iota(0), 32);
			v74 = sub_r(v52, v73);
			v75 = fla((cx.fp as u64).wrapping_add(12308), 32);
			v76 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v77 = add_r(v74, splat(128u32 as u32));
			v79 = clt_r(v76, v77);
			v80 = bic_r(v43, v79);
			v81 = bsl_r(v80, v77, v76);
			v82 = ceq_r(v39, splat(6u32 as u32));
			v83 = i89d9114b4b3eb26f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, a0, v46, splat(0u32 as u32));
			v84 = fla((cx.fp as u64).wrapping_add(48128), 32);
			cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v43, 32);
			v86 = v82;
			v87 = and_r(v43, v86);
			v88 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
			v91 = and_r(v82, ceq_r(v88, splat(0u32 as u32)));
			v92 = and_r(v43, v91);
			v93 = bic_r(v43, v91);
			v94 = any(&v92);
			if v94 {
				v96 = fla((cx.fp as u64).wrapping_add(48144), 32);
				v97 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
				v99 = if1448c72f81cffc5(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v92, a0, add_r(v97, splat(0u32 as u32)), splat(0u32 as u32));
				v102 = v99;
				break 'b8;
			} else {
				v102 = splat64(v18 as u64);
				break 'b8;
			}
		}
		'b11: {
			v103 = bsl_w(v93, splat64((0i64 as i64) as u64), v102);
			v104 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v106 = i89d9114b4b3eb26f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, a0, v46, sub_r(v104, splat(1u32 as u32)));
			v107 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v108 = sub_r(v107, splat(1u32 as u32));
			cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v43, 32);
			v110 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
			v113 = and_r(v82, ceq_r(v110, splat(0u32 as u32)));
			v114 = and_r(v43, v113);
			v115 = bic_r(v43, v113);
			v116 = any(&v114);
			if v116 {
				v118 = fla((cx.fp as u64).wrapping_add(48144), 32);
				v119 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
				v121 = if1448c72f81cffc5(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v114, a0, add_r(v119, v108), splat(0u32 as u32));
				v124 = v121;
				break 'b11;
			} else {
				v124 = splat64(v18 as u64);
				break 'b11;
			}
		}
		'b14: {
			v125 = bsl_w(v115, splat64((0i64 as i64) as u64), v124);
			v126 = cgt_r(v74, splat(0u32 as u32));
			v127 = v126;
			v128 = and_r(v43, v127);
			v129 = bic_r(v43, v127);
			v130 = any(&v128);
			if v130 {
				v133 = i89d9114b4b3eb26f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v128, a0, v46, sub_r(v74, splat(1u32 as u32)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat64(v18 as u64);
				break 'b14;
			}
		}
		'b19: {
			v137 = bsl_w(v129, splat64((0i64 as i64) as u64), v136);
			if v130 {
				'b20: {
					v139 = sub_r(v74, splat(1u32 as u32));
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v128, 32);
					v141 = and_r(v128, v86);
					v142 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
					v145 = and_r(v82, ceq_r(v142, splat(0u32 as u32)));
					v146 = and_r(v128, v145);
					v147 = bic_r(v128, v145);
					v148 = any(&v146);
					if v148 {
						v154 = fla((cx.fp as u64).wrapping_add(48144), 32);
						v155 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
						v157 = if1448c72f81cffc5(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v146, a0, add_r(v155, v139), splat(0u32 as u32));
						v160 = v157;
						break 'b20;
					} else {
						v160 = splat64(v18 as u64);
						break 'b20;
					}
				}
				v161 = bsl_w(v147, splat64((0i64 as i64) as u64), v160);
				v151 = v161;
				break 'b19;
			} else {
				v151 = splat64(v18 as u64);
				break 'b19;
			}
		}
		v152 = bsl_w(v129, splat64((0i64 as i64) as u64), v151);
		(v163, v164) = (v43, 0u32);
		'l21: loop {
			'b26: {
				v165 = any(&v163);
				if v165 {
					v168 = clt_r(splat(v164 as u32), v39);
					v169 = and_r(v163, v168);
					v170 = any(&v169);
					if v170 {
						v173 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v174 = (v164 as u64);
						v175 = v174.wrapping_mul(8u64);
						v176 = add64(v173, splat64(v175 as u64));
						v177 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v164, v83, v103);
						{ let i = words2(iota(0)); stj_u64(v169, v177, |j| (((cx.fp as u64).wrapping_add(15104).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v179 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v180 = add64(v179, splat64(v175 as u64));
						v181 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v175 as u64))) as *const u8, iota(0), 48);
						v182 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v164, v106, v125);
						v183 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
						v184 = i2fd3b6484b37c108(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v181, v182, v183);
						{ let i = words2(iota(0)); stj_u64(v169, v184, |j| (((cx.fp as u64).wrapping_add(16640).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v186 = fla((cx.fp as u64).wrapping_add(18176), 48);
						{ let i = words2(iota(0)); stj_u64(v169, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v189 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v190 = add64(v189, splat64(v175 as u64));
						v191 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words2(iota(0)); stj_u64(v169, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v193 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v194 = add64(v193, splat64(v175 as u64));
						v195 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v164, v137, v152);
						{ let i = words2(iota(0)); stj_u64(v169, v195, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v197 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v198 = add64(v197, splat64(v175 as u64));
						{ let i = words2(iota(0)); stj_u64(v169, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v201 = fla((cx.fp as u64).wrapping_add(25856), 48);
						{ let i = words2(iota(0)); stj_u64(v169, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v204 = fla((cx.fp as u64).wrapping_add(24320), 48);
						{ let i = words2(iota(0)); stj_u64(v169, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v207 = fla((cx.fp as u64).wrapping_add(27392), 48);
						{ let i = words2(iota(0)); stj_u64(v169, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v210 = fla((cx.fp as u64).wrapping_add(28928), 24);
						v211 = v174.wrapping_mul(4u64);
						{ let i = words2(iota(0)); stj_u32(v169, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v211 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v214 = bic_r(v169, v42);
						v215 = any(&v214);
						if v215 {
							v218 = v164.wrapping_add(1u32);
							(v163, v164) = (v214, v218);
							continue 'l21;
						} else {
							(v221, v222, v223, v224) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v126);
							break 'b26;
						}
					} else {
						(v221, v222, v223, v224) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v126);
						break 'b26;
					}
				} else {
					(v221, v222, v223, v224) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v126);
					break 'b26;
				}
			}
			'l26: loop {
				'b33: {
					v225 = any(&v221);
					if v225 {
						v230 = clt_r(v222, v81);
						v231 = and_r(v221, v230);
						v232 = any(&v231);
						if v232 {
							'b37: {
								v235 = i89d9114b4b3eb26f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v231, a0, v46, v222);
								cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v231, 32);
								v237 = and_r(v231, v86);
								v238 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
								v241 = and_r(v82, ceq_r(v238, splat(0u32 as u32)));
								v242 = and_r(v231, v241);
								v243 = bic_r(v231, v241);
								v244 = any(&v242);
								if v244 {
									v247 = fla((cx.fp as u64).wrapping_add(48144), 32);
									v248 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
									v250 = if1448c72f81cffc5(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v242, a0, add_r(v248, v222), splat(0u32 as u32));
									v253 = v250;
									break 'b37;
								} else {
									v253 = splat64(v18 as u64);
									break 'b37;
								}
							}
							v254 = bsl_w(v243, splat64((0i64 as i64) as u64), v253);
							v255 = v235;
							v258 = sub64(v255, v254);
							v259 = eor_r(v235, v254);
							v265 = bsl_r(v231, orr_r(v223, and_r(v82, lt64s(and_r(v259, eor_r(v235, v258)), splat64((0i64 as i64) as u64)))), v223);
							(v267, v268) = (v231, 0u32);
							'l40: loop {
								'b49: {
									v269 = any(&v267);
									if v269 {
										v276 = clt_r(splat(v268 as u32), v39);
										v277 = and_r(v267, v276);
										v278 = any(&v277);
										if v278 {
											v281 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v268, v235, v254);
											v282 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v283 = (v268 as u64);
											v284 = v283.wrapping_mul(8u64);
											v285 = add64(v282, splat64(v284 as u64));
											v286 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v288 = lt64s(v281, v286);
											v289 = bic_r(v277, v288);
											v290 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v277, bsl_w(v289, v290, v281), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v293 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v294 = add64(v293, splat64(v284 as u64));
											v295 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v297 = lt64s(v295, v281);
											v298 = bic_r(v277, v297);
											v299 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v277, bsl_w(v298, v299, v281), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v302 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v303 = v283.wrapping_mul(4u64);
											v304 = add64(v302, splat64(v303 as u64));
											v305 = ceq_r(v224, R([vdupq_n_u32(0); 2]));
											v306 = v305;
											v307 = bic_r(v277, v306);
											v308 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v309 = add64(v308, splat64(v284 as u64));
											v310 = ld_u64(((cx.fp as u64).wrapping_add(21248).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v313 = orr_r(v305, ne64(v281, v310));
											v314 = bic_r(v277, v313);
											v315 = bsl_r(v314, splat(0u32 as u32), splat(1u32 as u32));
											v316 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v303 as u64))) as *const u8, iota(0), 24);
											{ let i = words2(iota(0)); stj_u32(v277, add_r(v316, v315), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v277, v281, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v320 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v321 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v323 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v324 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v326 = ld_u64(((cx.fp as u64).wrapping_add(16640).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v327 = fla((cx.fp as u64).wrapping_add(33792), 16);
											i6aa6b4c134099418(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v281, v323, v222, v326);
											v329 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v277, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v277, 16);
											v332 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v333 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v334 = add64(v333, splat64(v284 as u64));
											v335 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v277, v335, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v337 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v338 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v339 = add64(v338, splat64(v284 as u64));
											v340 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v277, v340, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v342 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v343 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v344 = add64(v343, splat64(v284 as u64));
											v345 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v277, v345, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v347 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v348 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v349 = add64(v348, splat64(v284 as u64));
											v350 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v277, v350, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v352 = fla((cx.fp as u64).wrapping_add(35328), 16);
											i03c065b3183d2f67(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v332, v320);
											v354 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v277, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v277, 16);
											v357 = fla((cx.fp as u64).wrapping_add(35840), 16);
											ieb11ef3804b5602b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v342, v320);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v277, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v277, 16);
											v361 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u64(v277, v361, |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v363 = ld_u64(((cx.fp as u64).wrapping_add(34312)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u64(v277, v363, |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v365 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u64(v277, v365, |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v367 = ld_u64(((cx.fp as u64).wrapping_add(34824)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u64(v277, v367, |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v369 = bic_r(v277, v42);
											v370 = any(&v369);
											if v370 {
												v373 = v268.wrapping_add(1u32);
												(v267, v268) = (v369, v373);
												continue 'l40;
											} else {
												break 'b49;
											}
										} else {
											break 'b49;
										}
									} else {
										break 'b49;
									}
								}
								v271 = bic_r(v231, v42);
								v272 = bsl_r(v271, splat(if true { u32::MAX } else { 0 }), v224);
								v273 = any(&v271);
								if v273 {
									v376 = add_r(v222, splat(1u32 as u32));
									(v221, v222, v223, v224) = (v271, v376, v265, v272);
									continue 'l26;
								} else {
									v227 = v265;
									break 'b33;
								}
							}
						} else {
							v227 = v223;
							break 'b33;
						}
					} else {
						v227 = v223;
						break 'b33;
					}
				}
				(v379, v380) = (v43, 0u32);
				'l36: loop {
					v381 = any(&v379);
					if v381 {
						v384 = clt_r(splat(v380 as u32), v39);
						v385 = and_r(v379, v384);
						v386 = any(&v385);
						if v386 {
							'b50: {
								v389 = fla((cx.fp as u64).wrapping_add(36864), 104);
								cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), l64(v36), &v385, 104);
								v391 = fla((cx.fp as u64).wrapping_add(36900), 104);
								v392 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
								v393 = fla((cx.fp as u64).wrapping_add(36952), 104);
								v394 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
								v400 = add_r(v392, mul_r(add_r(mul_r(add_r(mul_r(v33, v394), v35), splat(6u32 as u32)), splat(v380 as u32)), splat(64u32 as u32)));
								v401 = lda_u64(v36, v385);
								v403 = add64(v401, cat_w(v400, R([vdupq_n_u32(0); 2])));
								v404 = fla((cx.fp as u64).wrapping_add(18176), 48);
								v405 = (v380 as u64);
								v406 = v405.wrapping_mul(8u64);
								v408 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v403, v385, v408);
								v410 = lda_u64(v36, v385);
								v413 = add64(v410, cat_w(add_r(v400, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v414 = fla((cx.fp as u64).wrapping_add(19712), 48);
								v416 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v413, v385, v416);
								v418 = lda_u64(v36, v385);
								v421 = add64(v418, cat_w(add_r(v400, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
								v422 = fla((cx.fp as u64).wrapping_add(22784), 48);
								v424 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v421, v385, v424);
								v426 = lda_u64(v36, v385);
								v429 = add64(v426, cat_w(add_r(v400, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
								v430 = fla((cx.fp as u64).wrapping_add(25856), 48);
								v432 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v429, v385, v432);
								v434 = lda_u64(v36, v385);
								v437 = add64(v434, cat_w(add_r(v400, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
								v438 = fla((cx.fp as u64).wrapping_add(24320), 48);
								v440 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v437, v385, v440);
								v442 = lda_u64(v36, v385);
								v445 = add64(v442, cat_w(add_r(v400, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
								v446 = fla((cx.fp as u64).wrapping_add(27392), 48);
								v448 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v445, v385, v448);
								v450 = lda_u64(v36, v385);
								v453 = add64(v450, cat_w(add_r(v400, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
								v454 = fla((cx.fp as u64).wrapping_add(28928), 24);
								v455 = v405.wrapping_mul(4u64);
								v457 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v455 as u64))) as *const u8, iota(0), 24);
								v458 = (v380 == 0u32);
								if v458 {
									v461 = bsl_r(v385, v227, splat(if v458 { u32::MAX } else { 0 }));
									v464 = v461;
									break 'b50;
								} else {
									v464 = splat(if v458 { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v465 = v464;
							v466 = bic_r(v385, v465);
							sta_u32(v453, v385, orr_r(v457, bsl_r(v466, splat(0u32 as u32), splat(65536u32 as u32))));
							v470 = bic_r(v385, v42);
							v471 = any(&v470);
							if v471 {
								v473 = v380.wrapping_add(1u32);
								(v379, v380) = (v470, v473);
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

/// `square_map_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9842da9f5c893517(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v102: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: R<4>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words2(v74); stj_u64(v93, mul64(v123, v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i985c392f7fc84a1d(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v26: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v28: R<2>;
	let mut v48: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v51: u64;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, 64u64, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(splat64(v24 as u64), cat_w(v17, R([vdupq_n_u32(0); 2])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v51 = v24.wrapping_mul(16u64);
								(v23, v24, v25) = (v43, v51, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = i3e64643060ba5488(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9867b4d1acdad210(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v110: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v216: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v219: R<4>;
	let mut v221: R<4>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(105984);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v114 = fla((cx.fp as u64).wrapping_add(26624), 208);
				if8563c48286bdd7d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v68, v71, true);
				v116 = fla((cx.fp as u64).wrapping_add(108544), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(108544), &v101, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v101, 208);
				v119 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v121);
				v123 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v125 = fla((cx.fp as u64).wrapping_add(35328), 64);
				ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v122, v124);
				v127 = fla((cx.fp as u64).wrapping_add(92160), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(92160), &v101, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v101, 64);
				v130 = (((v120 as u64)) as *const u32).read_unaligned();
				v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v130);
				v132 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v134 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v135 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v134);
				v136 = fla((cx.fp as u64).wrapping_add(89088), 64);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
				v138 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v101);
				v141 = fla((cx.fp as u64).wrapping_add(40960), 104);
				i78d9941430597ae6(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, splat64(v135 as u64), v113, v140);
				v143 = fla((cx.fp as u64).wrapping_add(114688), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(114688), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
				v147 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(0u64 as u64)), v101);
				v151 = clt_r(v82, v149);
				v152 = and_r(v101, v151);
				v153 = any(&v152);
				if v153 {
					if58f1cd99ee56b74(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v152, v113, v119, v82);
					i34475410637f5a8e(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v152, v113, v119, v82);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v160 = fla((cx.fp as u64).wrapping_add(44288), 216);
				i001ef22b1f105af1(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
				v162 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(104448), &v101, 216);
				v164 = ld_u32(((cx.fp as u64).wrapping_add(44288)) as *const u8, iota(0), 216);
				v165 = fla((cx.fp as u64).wrapping_add(51200), 216);
				i001ef22b1f105af1(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
				cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(104448), &v101, 216);
				v169 = ld_u32(((cx.fp as u64).wrapping_add(51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v170 = add_r(v164, v169);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
				v172 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(4u64 as u64)), v101);
				v177 = clt_r(v82, mul_r(v170, v174));
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					v181 = fla((cx.fp as u64).wrapping_add(58112), 472);
					ia3b6e90a82b3aec0(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, v113, splat64(v131 as u64));
					v183 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(58112), (cx.fp as u64).wrapping_add(125952), &v178, 472);
					i014012fbef941a96(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, splat64(v131 as u64), v132, v181, v82);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v188 = fla((cx.fp as u64).wrapping_add(20152), 208);
			v189 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 208);
			v190 = ia360491dff90ebd2(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v189);
			cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
			v192 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
			v194 = lda_u32(add64(v192, splat64(4u64 as u64)), v101);
			v197 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v194, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v199, v200) = (v101, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v201 = any(&v199);
					if v201 {
						v210 = clt_r(v200, v197);
						v211 = and_r(v199, v210);
						v212 = any(&v211);
						if v212 {
							v216 = bsl_r(v211, mul_r(v200, splat(2u32 as u32)), v200);
							(v199, v200) = (v211, v216);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v205 = clt_r(v82, mul_r(v190, v200));
				v206 = and_r(v101, v205);
				v207 = any(&v206);
				if v207 {
					v219 = fla((cx.fp as u64).wrapping_add(73216), 472);
					ia3b6e90a82b3aec0(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v206, v113, splat64(v131 as u64));
					v221 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(73216), (cx.fp as u64).wrapping_add(125952), &v206, 472);
					i6e0c7245d24dc5c0(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v206, v113, splat64(v131 as u64), v219, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i986840b133b34f11(cx: Cx) {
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
	i39455bcf62085a76(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9879eca620635579(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v60: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<2>;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v130: R<2>;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v131: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v197: u32;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v283: u64;
	let mut v286: R<2>;
	let mut v288: R<4>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v294: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v300: u32;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v319: u64;
	let mut v322: R<2>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v328: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v269: u32;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v461: u32;
	let mut v465: R<2>;
	let mut v338: R<2>;
	let mut v339: u64;
	let mut v340: u32;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v358: R<2>;
	let mut v361: R<4>;
	let mut v363: R<4>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v359: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v438: R<4>;
	let mut v440: R<4>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v459: R<2>;
	let mut v402: R<4>;
	let mut v404: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: R<2>;
	let mut v413: R<2>;
	let mut v414: R<4>;
	let mut v416: R<2>;
	let mut v418: R<4>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v60 = false;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(7936);
	v75 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v102 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v107 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v102, splat(v107 as u32));
			v109 = v108;
			v110 = bic_r(v17, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v114 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v115 = (v114 != 0u32);
					if v115 {
						v130 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v126 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v128 = bsl_r(v110, splat(if ((v126 != 0u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
						v130 = v128;
						break 'b8;
					}
				}
				v131 = bsl_r(v110, v130, v108);
				v118 = v131;
				break 'b7;
			} else {
				v118 = v108;
				break 'b7;
			}
		}
		v119 = v118;
		v120 = and_r(v17, v119);
		v121 = bic_r(v17, v120);
		v122 = any(&v121);
		if v122 {
			v134 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v135 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v134);
			v137 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v137);
			v140 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v141 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v140);
			v143 = (((v88.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v144 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v143);
			v146 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v147 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v146);
			v149 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v150 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v149);
			v151 = v147.wrapping_add(324u64);
			v152 = (((v151 as u64)) as *const u32).read_unaligned();
			v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v102), splat(3u32 as u32))));
			v159 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v121, v156), 1);
			v162 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v163 = and_r(v121, v162);
			v164 = orr_r(v120, v163);
			v165 = bic_r(v121, v164);
			v166 = any(&v165);
			if v166 {
				'b17: {
					v169 = (((v91 as u64)) as *const u32).read_unaligned();
					v171 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = i0c14940c01a64901(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169);
					v173 = (((v151 as u64)) as *const u32).read_unaligned();
					v177 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v173 as u32), v102), splat(0u32 as u32))));
					v180 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v177), 1);
					v181 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v180, v169);
					v183 = (((v150.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v184 = v183.wrapping_sub(1u32);
					v185 = (cx.fp as u64).wrapping_add(22784);
					v187 = (((v88.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v188 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v187);
					v190 = (((v88.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v191 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v190);
					v192 = (cx.fp as u64).wrapping_add(24320);
					i2403111aea3db20f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, v188, v191, 5u32, v171, 2u32);
					v194 = (cx.fp as u64).wrapping_add(36352);
					core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 48);
					core::ptr::copy((v192 as u64) as *const u8, (v185 as u64) as *mut u8, 48);
					v197 = (((v151 as u64)) as *const u32).read_unaligned();
					v201 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v197 as u32), v102), splat(2u32 as u32))));
					v204 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v201), 1);
					v205 = v204;
					v206 = id4ecb20dffc7f138(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169);
					v207 = cne_r(v206, splat(4294967295u32 as u32));
					v208 = ieab9781089b6e6bb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169, v171);
					v209 = ic48db6968c4e8688(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v135, v138, v141, v144, v185, v147, v102, v181, v208);
					v210 = and_r(v209, splat(v184 as u32));
					if v166 {
						if ((0u32 <= v184)) {
							(v213, v214, v215, v216, v217) = (v165, v210, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
							'l18: loop {
								'b25: {
									v218 = v150.wrapping_add(384u64);
									v219 = mul_r(splat(16u32 as u32), v214);
									v221 = add64(splat64(v218 as u64), cat_w(v219, R([vdupq_n_u32(0); 2])));
									v222 = { let a = at(0u64.wrapping_add((v218 as u64)), v219, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v213); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v224 = ceq_r(v222, splat(0u32 as u32));
									v225 = and_r(v213, v224);
									v226 = any(&v225);
									if v226 {
										v237 = { let a = at(0u64.wrapping_add((v218 as u64)), v219, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v102, splat(1u32 as u32))); let b = bits(&v225); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v238 = bsl_r(v225, v237, v222);
										v241 = v238;
										break 'b25;
									} else {
										v241 = v222;
										break 'b25;
									}
								}
								'b31: {
									v243 = ceq_r(v241, splat(0u32 as u32));
									v244 = and_r(v213, v243);
									v245 = bsl_r(v244, splat(if true { u32::MAX } else { 0 }), v215);
									v246 = orr_r(v216, v244);
									v247 = bic_r(v213, v246);
									v248 = bic_r(v247, v164);
									v249 = any(&v248);
									if v249 {
										v252 = i2541a8d70a47d767(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v248, v74, v135, v138, v141, v144, v185, v147, v102, v181, v208, sub_r(v241, splat(1u32 as u32)), v169, v171);
										v253 = v252;
										v254 = and_r(v248, v253);
										v255 = orr_r(v246, v254);
										v256 = bic_r(v248, v255);
										v257 = bic_r(v256, v164);
										v260 = bsl_r(v257, and_r(add_r(v214, splat(1u32 as u32)), splat(v184 as u32)), v214);
										(v263, v264) = (v255, v260);
										break 'b31;
									} else {
										(v263, v264) = (v246, v214);
										break 'b31;
									}
								}
								v265 = bic_r(v213, v263);
								v266 = bic_r(v265, v164);
								v267 = any(&v266);
								if v267 {
									v269 = v217.wrapping_add(1u32);
									if v267 {
										if ((v269 <= v184)) {
											(v213, v214, v215, v216, v217) = (v266, v264, v245, v263, v269);
											continue 'l18;
										} else {
											(v228, v229) = (v264, v245);
											break 'b17;
										}
									} else {
										(v228, v229) = (v264, v245);
										break 'b17;
									}
								} else {
									(v228, v229) = (v264, v245);
									break 'b17;
								}
							}
						} else {
							(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
							break 'b17;
						}
					} else {
						(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
						break 'b17;
					}
				}
				if v166 {
					'b26: {
						v277 = v207;
						v278 = and_r(v165, v277);
						v279 = bic_r(v165, v277);
						v280 = any(&v278);
						if v280 {
							v283 = v150.wrapping_add(384u64);
							v286 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(1u32 as u32)));
							v288 = add64(splat64(v283 as u64), cat_w(v286, R([vdupq_n_u32(0); 2])));
							{ let a = at(0u64.wrapping_add((v283 as u64)), v286, 1); let xs = words2(v205); let ys = [0; 8]; let b = bits(&v278); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v293 = v229;
							break 'b26;
						} else {
							v293 = splat(if v60 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b34: {
						v294 = any(&v279);
						if v294 {
							'b37: {
								v296 = and_r(v208, splat(2147483647u32 as u32));
								v298 = add_r(splat(v171.wrapping_mul(8u32) as u32), v296);
								v300 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v303 = add_r(add_r(splat(v300 as u32), mul_r(splat(128u32 as u32), v298)), splat(8u32 as u32));
								v306 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v279, v303), 1);
								v307 = cne_r(v306, splat(0u32 as u32));
								v308 = v307;
								v309 = and_r(v279, v308);
								v310 = any(&v309);
								if v310 {
									v319 = v150.wrapping_add(384u64);
									v322 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(2u32 as u32)));
									v324 = add64(splat64(v319 as u64), cat_w(v322, R([vdupq_n_u32(0); 2])));
									v325 = ibb0f5693403ff9d2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, v74, v135, v144, v185, v147, v102);
									{ let a = at(0u64.wrapping_add((v319 as u64)), v322, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v325)))); let ys = [0; 8]; let b = bits(&v309); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v332 = ceq_r(v229, R([vdupq_n_u32(0); 2]));
							v333 = and_r(v279, v332);
							v334 = bic_r(v279, v332);
							v335 = bsl_r(v333, splat(if false { u32::MAX } else { 0 }), v293);
							v336 = any(&v334);
							if v336 {
								'b50: {
									v338 = and_r(v334, v308);
									v339 = (cx.fp as u64).wrapping_add(22816);
									v340 = (((base_on(&v338, (v339 as u64)) as u64)) as *const u32).read_unaligned();
									v343 = and_r(v307, splat(if ((v340 != 0u32)) { u32::MAX } else { 0 }));
									v344 = and_r(v334, v343);
									v345 = bic_r(v334, v343);
									v346 = any(&v344);
									if v346 {
										'b51: {
											v349 = fla((cx.fp as u64).wrapping_add(27904), 128);
											v350 = i7cd0bd6fdbca68c2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v344, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v185 as u64), splat64(v147 as u64), v102, v181, v349);
											v351 = i86fbcc4ff4b2bfc6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v344, splat64(v74 as u64), splat64(v144 as u64), splat64(v185 as u64), v296, v349, v350);
											v352 = cne_r(v172, splat(4294967295u32 as u32));
											v353 = v352;
											v354 = and_r(v344, v353);
											v355 = any(&v354);
											if v355 {
												v361 = fla((cx.fp as u64).wrapping_add(33280), 176);
												cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 8], &v354, 176);
												v363 = fla((cx.fp as u64).wrapping_add(39936), 48);
												cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 48), [(v185 as u64); 8], &v354, 48);
												v368 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
												v371 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v354, v368), 1);
												v372 = i4d348d17b8557e6b(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v354, v361, splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v363, splat64(v147 as u64), v102, v181, v371);
												v374 = bsl_r(v354, cne_r(v372, splat(4294967295u32 as u32)), v352);
												v377 = v374;
												break 'b51;
											} else {
												v377 = v352;
												break 'b51;
											}
										}
										v379 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v380 = and_r(v344, v379);
										v381 = bic_r(v344, v379);
										v382 = ceq_r(v351, splat(0u32 as u32));
										v384 = bsl_r(v380, and_r(v382, v377), v335);
										v385 = any(&v381);
										if v385 {
											v387 = v382;
											v388 = and_r(v381, v387);
											v389 = bic_r(v381, v387);
											v391 = bsl_r(v388, ceq_r(v377, R([vdupq_n_u32(0); 2])), v384);
											v392 = any(&v389);
											if v392 {
												'b63: {
													v396 = ceq_r(and_r(v351, splat(2147483648u32 as u32)), splat(0u32 as u32));
													v397 = v396;
													v398 = and_r(v389, v397);
													v399 = any(&v398);
													if v399 {
														v402 = fla((cx.fp as u64).wrapping_add(33280), 176);
														cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 8], &v398, 176);
														v404 = fla((cx.fp as u64).wrapping_add(38912), 48);
														cpy(at((cx.fp as u64).wrapping_add(38912), iota(0), 48), [(v185 as u64); 8], &v398, 48);
														v406 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 48);
														v407 = fla((cx.fp as u64).wrapping_add(38936), 48);
														v408 = ld_u32(((cx.fp as u64).wrapping_add(38936)) as *const u8, iota(0), 48);
														v413 = lda_u32(add64(v406, mul64(cat_w(add_r(v408, v296), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v398);
														v414 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v398, v402, v413);
														v416 = sub_r(and_r(v351, splat(268435455u32 as u32)), splat(1u32 as u32));
														v418 = lda_u64(add64(v414, splat64(600u64 as u64)), v398);
														v424 = lda_u32(add64(v414, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 2])))), v398);
														v426 = bsl_r(v398, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v424.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v396);
														v429 = v426;
														break 'b63;
													} else {
														v429 = v396;
														break 'b63;
													}
												}
												v430 = bsl_r(v389, v429, v391);
												v358 = v430;
												break 'b50;
											} else {
												v358 = v391;
												break 'b50;
											}
										} else {
											v358 = v384;
											break 'b50;
										}
									} else {
										v358 = v335;
										break 'b50;
									}
								}
								v359 = any(&v345);
								if v359 {
									'b60: {
										v432 = ceq_r(v172, splat(4294967295u32 as u32));
										v433 = v432;
										v434 = bic_r(v345, v433);
										v435 = any(&v434);
										if v435 {
											v438 = fla((cx.fp as u64).wrapping_add(33280), 176);
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 8], &v434, 176);
											v440 = fla((cx.fp as u64).wrapping_add(39936), 48);
											cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 48), [(v185 as u64); 8], &v434, 48);
											v445 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
											v448 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v434, v445), 1);
											v449 = i4d348d17b8557e6b(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v434, v438, splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v440, splat64(v147 as u64), v102, v181, v448);
											v450 = cne_r(v449, splat(4294967295u32 as u32));
											v451 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v452 = and_r(v450, splat(1));
											v455 = bsl_r(v434, ceq_r(v452, and_r(v451, splat(1))), v432);
											v458 = v455;
											break 'b60;
										} else {
											v458 = v432;
											break 'b60;
										}
									}
									v459 = bsl_r(v345, v458, v358);
									v313 = v459;
									break 'b34;
								} else {
									v313 = v358;
									break 'b34;
								}
							} else {
								v313 = v335;
								break 'b34;
							}
						} else {
							v313 = v293;
							break 'b34;
						}
					}
					v315 = ceq_r(v313, R([vdupq_n_u32(0); 2]));
					v316 = and_r(v165, v315);
					v317 = any(&v316);
					if v317 {
						v461 = (((v151 as u64)) as *const u32).read_unaligned();
						v465 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v461 as u32), v102), splat(3u32 as u32))));
						{ let i = words2(v465); stj_u32(v316, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		} else {
			return ;
		}
	}
}

/// `text_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98946b3d38ded017(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: u32;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v64: u32;
	let mut v166: u32;
	let mut v164: u32;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v167: u32;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = i429935aa4061c541(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 92u32, a2);
							v41 = v101;
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = i429935aa4061c541(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 34u32, a2);
															(v111, v112) = (v11, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v21);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v21);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v21);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v21);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v21);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, v21);
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = i429935aa4061c541(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v111, 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v11, v144);
													break 'b28;
												} else {
													v41 = v112;
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = i429935aa4061c541(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v11, v148);
												break 'b30;
											} else {
												v41 = v116;
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = i429935aa4061c541(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v119, 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v11, v152);
											break 'b29;
										} else {
											v41 = v120;
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = i429935aa4061c541(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v11, v156);
										break 'b31;
									} else {
										v41 = v124;
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = ia43a73d06361c00e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = 4294967295u32;
											break 'b51;
										} else {
											v164 = i429935aa4061c541(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, v159, a2);
											v166 = v164;
											break 'b51;
										}
									}
									v167 = if any(&v127) { v166 } else { v128 };
									(v131, v132) = (v11, v167);
									break 'b32;
								} else {
									v41 = v128;
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v169 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v169.wrapping_sub(1u32));
								v172 = i429935aa4061c541(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v131, 92u32, a2);
								v173 = if any(&v131) { v172 } else { v132 };
								v41 = v173;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = v55;
								break 'b3;
							}
						} else {
							v41 = v55;
							break 'b3;
						}
					} else {
						v41 = v55;
						break 'b3;
					}
				}
			} else {
				v41 = v55;
				break 'b3;
			}
		}
	}
	return v41;
}

/// `wv_rhead`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98a9bdbd682e7662(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v22: u32;
	let mut v30: u32;
	let mut v39: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v46: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v56: u32;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = 8u32.wrapping_mul(a1);
		v22 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v22 != 4294967295u32)) {
			v30 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v30;
			break 'b3;
		} else {
			'b6: {
				v32 = a0.wrapping_add(208u64);
				v33 = (cx.fp as u64).wrapping_add(9728);
				core::ptr::copy((v32 as u64) as *const u8, (v33 as u64) as *mut u8, 48);
				v35 = (cx.fp as u64).wrapping_add(9760);
				v36 = (((v35 as u64)) as *const u32).read_unaligned();
				v37 = (v36 <= 1u32);
				if v37 {
					v46 = v37;
					break 'b6;
				} else {
					v42 = (cx.fp as u64).wrapping_add(9764);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v43 == 2u32);
					v46 = v44;
					break 'b6;
				}
			}
			if ((!v46)) {
				v54 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v39 = v54;
				break 'b3;
			} else {
				v56 = i0c7ecd8476d1d252(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v15, a1, a2, a3);
				v39 = v56;
				break 'b3;
			}
		}
	}
	return v39;
}

/// `intern_hash_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98c748ce6a3212ca(cx: Cx) {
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
	i96b05c79bf3099ed(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_passes_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98cbf7cee16043d8(cx: Cx) {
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
	ic90a05868db948ee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98d2c737fb3c46dc(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v15 = ceq_r(a1, splat(2u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(8u64);
			v20 = (((v19 as u64)) as *const u64).read_unaligned();
			v21 = a0.wrapping_add(32u64);
			v22 = (((v19 as u64)) as *const u64).read_unaligned();
			v23 = i2771c92429ec0ecb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v16, v20, v21, v22, a3);
			v24 = (((v19 as u64)) as *const u64).read_unaligned();
			v25 = (((v19 as u64)) as *const u64).read_unaligned();
			v26 = i2771c92429ec0ecb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v16, v24, v21, v25, a2);
			v28 = clt_r(v23, v26);
			v29 = bic_r(v16, v28);
			v30 = bsl_r(v29, splat(4294967295u32 as u32), v23);
			(v33, v34) = (v16, v30);
			break 'b3;
		} else {
			(v33, v34) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v35 = bic_r(v0, v33);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v39 = ceq_r(a1, splat(3u32 as u32));
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v46 = add_r(a3, splat(1u32 as u32));
					v49 = (((a0.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v51 = clt_r(v46, splat(v49 as u32));
					v52 = bic_r(v40, v51);
					v54 = bsl_r(v40, bsl_r(v52, splat(4294967295u32 as u32), v46), v34);
					v55 = orr_r(v33, v40);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v33, v34);
					break 'b9;
				}
			}
			v60 = bic_r(v35, v58);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v59);
			v44 = v61;
			break 'b8;
		} else {
			v44 = v34;
			break 'b8;
		}
	}
	return v44;
}

/// `src_item`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9919b3dd75a7b930(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<4>;
	let mut v28: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v82: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v105: R<4>;
	let mut v109: R<4>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v13 = fla((cx.fp as u64).wrapping_add(7424), 80);
		v15 = lda_u32(add64(a0, splat64(192u64 as u64)), v2);
		v16 = fla((cx.fp as u64).wrapping_add(9984), 80);
		v17 = (l64(a0)[first(&v2) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v15);
			v24 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		} else {
			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v17, v15);
			v28 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v2, 80);
	(v33, v34, v35, v36) = (v2, a1, 0u32, v8);
	'l4: loop {
		'b9: {
			v37 = fla((cx.fp as u64).wrapping_add(7472), 80);
			v38 = ld_u32(((cx.fp as u64).wrapping_add(7472)) as *const u8, iota(0), 80);
			v39 = fla((cx.fp as u64).wrapping_add(7468), 80);
			v40 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
			v41 = sub_r(v38, v40);
			v42 = i73dc42a164bd9452(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v33, v13);
			v43 = add_r(v41, v42);
			v44 = clt_r(v34, v43);
			v45 = v44;
			v46 = bic_r(v33, v45);
			v47 = v35.wrapping_add(1u32);
			v49 = lda_u32(add64(a0, splat64(196u64 as u64)), v46);
			v52 = orr_r(v44, ceq_r(splat(v47 as u32), v49));
			v53 = and_r(v33, v52);
			v54 = any(&v53);
			if v54 {
				'b10: {
					sta_u8(a3, v53, and_r(cge_r(v34, v41), splat(1)));
					v58 = cne_r(lda_u8(a3, v53), R([vdupq_n_u32(0); 2]));
					v59 = v58;
					v60 = and_r(v53, v59);
					v61 = bic_r(v53, v59);
					v62 = any(&v60);
					if v62 {
						v69 = fla((cx.fp as u64).wrapping_add(7440), 80);
						v70 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v71 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v60);
						v76 = i133d5d784c23d34f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v60, v70, 0u32, sub_r(add_r(v73, v34), v41), splat(1u32 as u32), 0u64);
						v78 = lo::<2, 4>(v76);
						v81 = v78;
						break 'b10;
					} else {
						v81 = splat(v12 as u32);
						break 'b10;
					}
				}
				v82 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
				sta_u32(a2, v53, bsl_r(v61, add_r(v82, v34), v81));
				v86 = fla((cx.fp as u64).wrapping_add(15872), 80);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(7424), &v53, 80);
				v88 = orr_r(v36, v53);
				v65 = v88;
				break 'b9;
			} else {
				v65 = v36;
				break 'b9;
			}
		}
		'b15: {
			v66 = bic_r(v33, v65);
			v67 = any(&v66);
			if v67 {
				'b16: {
					v91 = bsl_r(v66, sub_r(v34, v43), v34);
					v92 = fla((cx.fp as u64).wrapping_add(7476), 80);
					v93 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
					v94 = fla((cx.fp as u64).wrapping_add(13312), 80);
					v95 = (l64(a0)[first(&v66) & 7] as u64);
					v97 = eq64(a0, splat64(v95 as u64));
					v98 = bic_r(v66, v97);
					v99 = any(&v98);
					if v99 {
						idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v66, a0, v93);
						v105 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v66, 80);
						break 'b16;
					} else {
						i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v66, v95, v93);
						v109 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v66, 80);
						break 'b16;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(13312), &v66, 80);
				v102 = v91;
				break 'b15;
			} else {
				v102 = v34;
				break 'b15;
			}
		}
		if v67 {
			if v67 {
				(v33, v34, v35, v36) = (v66, v102, v47, v65);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `same_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i994a1e487bdf7a27(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<2>, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v41: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, a0, a1, a2);
				v20 = fla((cx.fp as u64).wrapping_add(14080), 80);
				i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, a0, v19);
				v22 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v15, 80);
				v24 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v15, v20, a2, splat(v16 as u32));
				v25 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a3, a4, v16);
				v27 = ne64(v24, v25);
				v28 = and_r(v15, v27);
				v29 = bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v17);
				v30 = orr_r(v18, v28);
				v31 = bic_r(v15, v30);
				v32 = any(&v31);
				if v32 {
					v41 = v16.wrapping_add(1u32);
					if v32 {
						if ((v41 < a5)) {
							(v15, v16, v17, v18) = (v31, v41, v29, v30);
							continue 'l3;
						} else {
							(v34, v35) = (v30, v29);
							break 'b4;
						}
					} else {
						(v34, v35) = (v30, v29);
						break 'b4;
					}
				} else {
					(v34, v35) = (v30, v29);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v36 = bic_r(v2, v34);
	return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i998d8a9df993f630(cx: Cx) {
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
	ibfa59a43a95bf391(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}


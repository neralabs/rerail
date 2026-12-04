//! `label_parents` at 16 lanes (1 registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<2>) -> [u64; 16] {
	let x = words2(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 16] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 16]) -> R<2> {
	regs2(core::array::from_fn(|j| if j < 16 { a[j] as u32 } else { (a[j - 16] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<1>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}

/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the
/// group's threadgroup memory, the kernel's arguments.
#[derive(Clone, Copy)]
struct Cx<'a> {
	l: &'a Launch,
	lid0: u32,
	fp: *mut u8,
	tg: *mut u8,
	argv: *const *const u8,
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b1_clif_f16_get(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v0: u64;
	let mut v1: u32;
	let mut v2: u32;
	let mut v3: u64;
	let mut v4: u32;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: bool;
	let mut v9: bool;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v74: R<1>;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v132: R<1>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v123: R<2>;
	let mut v133: u32;
	let mut v134: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v145: R<1>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v185: R<1>;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v223: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v236: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: u64;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v267: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: u64;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v337: R<1>;
	let mut v331: u32;
	let mut v332: u64;
	let mut v333: u64;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v338: u32;
	let mut v339: u32;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	'b3: {
		v0 = 65535u64;
		v1 = 3u32;
		v2 = 255u32;
		v3 = 32u64;
		v4 = 1023u32;
		v5 = 1u64;
		v6 = 0u64;
		v7 = 10u32;
		v8 = false;
		v9 = true;
		v10 = k;
		v11 = a0;
		v12 = a1;
		v13 = a3;
		v14 = a4;
		v15 = 16u32;
		v16 = 0u32;
		v17 = 12u32;
		v18 = 0u32;
		v19 = 4u32;
		v20 = 4u64;
		v21 = 15u32;
		v22 = 1u32;
		v23 = 40u32;
		v24 = 20u32;
		v25 = 1024u32;
		v26 = 8u32;
		v27 = 0u64;
		v28 = 2u32;
		v29 = 44u32;
		v30 = 60u32;
		v31 = 9259542123273814144u64;
		v32 = 72340172838076673u64;
		v33 = 31u32;
		v34 = v15.checked_div(v19).unwrap_or(0);
		v35 = (v34 as u64);
		v36 = v35.wrapping_mul(v20);
		v37 = add64(v12, splat64(v36 as u64));
		v38 = lda_u32(v37, v10);
		v39 = v19.wrapping_mul(v13);
		v40 = R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((v39 as u32) % 32) as i32)))));
		v41 = and_r(v40, splat(v21 as u32));
		v42 = v22.wrapping_add(v13);
		v43 = R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v7 as u32) % 32) as i32)))));
		v44 = v23.checked_div(v19).unwrap_or(0);
		v45 = (v44 as u64);
		v46 = v45.wrapping_mul(v20);
		v47 = add64(v12, splat64(v46 as u64));
		v48 = lda_u32(v47, v10);
		v49 = mul_r(v43, v48);
		v50 = v24.checked_div(v19).unwrap_or(0);
		v51 = (v50 as u64);
		v52 = v51.wrapping_mul(v20);
		v53 = add64(v12, splat64(v52 as u64));
		v54 = lda_u32(v53, v10);
		v55 = add_r(v49, v54);
		v56 = (v42 == v16);
		if v56 {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v59 = v19.checked_div(v19).unwrap_or(0);
				v60 = (v59 as u64);
				v61 = v60.wrapping_mul(v20);
				v62 = add64(v12, splat64(v61 as u64));
				v63 = lda_u32(v62, v10);
				v64 = R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((v7 as u32) % 32) as i32)))));
				v65 = sub_r(v63, v64);
				v66 = clt_r(v65, splat(v25 as u32));
				v67 = v66;
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(v25 as u32), v65);
				v70 = v19.wrapping_mul(v42);
				v71 = v24.wrapping_add(v70);
				v72 = (v71 == v17);
				if v72 {
					v110 = splat(v15 as u32);
					break 'b8;
				} else {
					v104 = v71.checked_div(v19).unwrap_or(0);
					v105 = (v104 as u64);
					v106 = v105.wrapping_mul(v20);
					v107 = add64(v12, splat64(v106 as u64));
					v108 = lda_u32(v107, v10);
					v110 = v108;
					break 'b8;
				}
			}
			v111 = mul_r(v69, v110);
			v112 = add_r(v55, v111);
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v75 = cge_r(v41, splat(v26 as u32));
		v76 = v75;
		v77 = bic_r(v10, v76);
		v78 = (!v6);
		v79 = mul_r(v41, splat(v26 as u32));
		v80 = cat_w(v79, R([vdupq_n_u32(0); 1]));
		v81 = shlv64(splat64(v5 as u64), and_r(lo::<1, 2>(v80), splat(63)));
		v82 = sub64(v81, splat64(v5 as u64));
		v83 = bsl_w(v77, v82, splat64(v78 as u64));
		v84 = and_r(v14, splat(v4 as u32));
		v85 = mul_r(v84, v41);
		v86 = cat_w(v74, R([vdupq_n_u32(0); 1]));
		v87 = cat_w(v85, R([vdupq_n_u32(0); 1]));
		v88 = add64(v86, v87);
		v89 = v88;
		v90 = v89;
		v91 = v90;
		v92 = add64(v11, v91);
		v93 = lda_u64(v92, v10);
		v94 = v93;
		v95 = v94;
		v96 = and_r(v95, v83);
		v97 = eq64(v96, v83);
		v98 = v97;
		v99 = and_r(v10, v98);
		v100 = bic_r(v10, v98);
		v101 = any(&v99);
		if v101 {
			'b12: {
				v114 = v13.wrapping_add(v22);
				v115 = v19.wrapping_mul(v114);
				v116 = v29.wrapping_add(v115);
				v117 = (v116 == v17);
				v118 = bsl_r(v99, splat(if v117 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v119 = v117;
				if v119 {
					v132 = splat(v15 as u32);
					break 'b12;
				} else {
					v126 = v116.checked_div(v19).unwrap_or(0);
					v127 = (v126 as u64);
					v128 = v127.wrapping_mul(v20);
					v129 = add64(v12, splat64(v128 as u64));
					v130 = lda_u32(v129, v99);
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = v30.wrapping_add(v115);
				v134 = (v133 == v17);
				v135 = bsl_r(v99, splat(if v134 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v136 = v134;
				if v136 {
					v145 = splat(v15 as u32);
					break 'b15;
				} else {
					v139 = v133.checked_div(v19).unwrap_or(0);
					v140 = (v139 as u64);
					v141 = v140.wrapping_mul(v20);
					v142 = add64(v12, splat64(v141 as u64));
					v143 = lda_u32(v142, v99);
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(v19 as u32));
				v147 = cat_w(v145, R([vdupq_n_u32(0); 1]));
				v148 = cat_w(v146, R([vdupq_n_u32(0); 1]));
				v149 = add64(v147, v148);
				if v101 {
					v160 = v149;
					v161 = add64(v11, v160);
					v162 = lda_u32(v161, v99);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 1]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v152 = v5.wrapping_shl(v3 as u32);
				v153 = v152.wrapping_sub(v5);
				v154 = and_r(v151, splat64(v153 as u64));
				v155 = lo::<1, 2>(v154);
				v156 = add_r(v146, splat(v19 as u32));
				v157 = cat_w(v156, R([vdupq_n_u32(0); 1]));
				v158 = add64(v147, v157);
				if v101 {
					v172 = v158;
					v173 = add64(v11, v172);
					v174 = lda_u32(v173, v99);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 1]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v167 = and_r(v166, splat64(v153 as u64));
				v168 = lo::<1, 2>(v167);
				v169 = bsl_r(v99, splat(if v8 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v170 = v8;
				if v170 {
					v185 = splat(v15 as u32);
					break 'b24;
				} else {
					v179 = v19.checked_div(v19).unwrap_or(0);
					v180 = (v179 as u64);
					v181 = v180.wrapping_mul(v20);
					v182 = add64(v12, splat64(v181 as u64));
					v183 = lda_u32(v182, v99);
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v186 = add_r(v185, splat(v2 as u32));
				v187 = R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((v26 as u32) % 32) as i32)))));
				v188 = sub_r(v187, v146);
				v189 = clt_r(splat(v19 as u32), v188);
				v190 = v189;
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(v19 as u32));
				v193 = R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v26 as u32) % 32) as i32)))));
				v194 = and_r(v193, splat(v1 as u32));
				v195 = ceq_r(v194, splat(v16 as u32));
				v196 = v195;
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v200 = sub_r(v194, splat(v22 as u32));
						v201 = mul_r(splat(v28 as u32), v200);
						v202 = add_r(v155, v201);
						v203 = clt_r(v202, v168);
						v204 = v203;
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v168, v202);
						v207 = cat_w(v132, R([vdupq_n_u32(0); 1]));
						v208 = cat_w(v206, R([vdupq_n_u32(0); 1]));
						v209 = add64(v207, v208);
						if v198 {
							if v198 {
								v230 = v209;
								v231 = add64(v11, v230);
								v232 = lda_u16(v231, v197);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 1]));
								v223 = v233;
								break 'b32;
							} else {
								v223 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v223 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v224 = and_r(v223, splat64(v0 as u64));
					v225 = lo::<1, 2>(v224);
					v226 = bsl_r(v197, v225, splat(v16 as u32));
					v212 = v226;
					break 'b29;
				} else {
					v212 = splat(v16 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = mul_r(splat(v28 as u32), v194);
				v214 = add_r(v155, v213);
				v215 = clt_r(v214, v168);
				v216 = v215;
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v168, v214);
				v219 = cat_w(v132, R([vdupq_n_u32(0); 1]));
				v220 = cat_w(v218, R([vdupq_n_u32(0); 1]));
				v221 = add64(v219, v220);
				if v101 {
					if v101 {
						v249 = v221;
						v250 = add64(v11, v249);
						v251 = lda_u16(v250, v99);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 1]));
						v236 = v252;
						break 'b37;
					} else {
						v236 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v236 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v237 = and_r(v236, splat64(v0 as u64));
			v238 = lo::<1, 2>(v237);
			v239 = mul_r(splat(v28 as u32), v192);
			v240 = add_r(v155, v239);
			v241 = and_r(v14, splat(v2 as u32));
			v242 = (v31 as u64);
			v243 = cat_w(v241, R([vdupq_n_u32(0); 1]));
			v244 = mul64(v243, splat64(v32 as u64));
			v245 = v244;
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v269 = clt_r(v256, v238);
						v270 = v269;
						v271 = and_r(v255, v270);
						v272 = any(&v271);
						if v272 {
							v275 = add_r(v240, v256);
							v276 = clt_r(v275, v168);
							v277 = v276;
							v278 = and_r(v271, v277);
							v279 = bic_r(v271, v277);
							v280 = bsl_r(v278, v275, v257);
							v281 = bsl_r(v279, v168, v280);
							v282 = bsl_r(v271, v281, v258);
							v283 = cat_w(v282, R([vdupq_n_u32(0); 1]));
							v284 = add64(v219, v283);
							v285 = v284;
							v286 = add64(v11, v285);
							v287 = lda_u64(v286, v271);
							v288 = bsl_w(v271, v287, v259);
							v289 = bsl_w(v271, v288, v260);
							v290 = bsl_w(v271, v289, v261);
							v291 = (v242 as u64);
							v292 = orr_r(v290, splat64(v291 as u64));
							v293 = v245;
							v294 = (!v291);
							v295 = and_r(v293, splat64(v294 as u64));
							v296 = sub64(v292, v295);
							v297 = mvn_r(v290);
							v298 = and_r(v297, v293);
							v299 = eor_r(v290, v293);
							v300 = mvn_r(v299);
							v301 = mvn_r(v296);
							v302 = and_r(v300, v301);
							v303 = orr_r(v298, v302);
							v304 = and_r(splat64(v291 as u64), v303);
							v305 = sub_r(v238, v256);
							v306 = cge_r(v305, splat(v26 as u32));
							v307 = v306;
							v308 = and_r(v271, v307);
							v309 = bic_r(v271, v307);
							v310 = bsl_w(v308, v304, v262);
							v311 = mul_r(splat(v26 as u32), v305);
							v312 = cat_w(v311, R([vdupq_n_u32(0); 1]));
							v313 = shlv64(splat64(v5 as u64), and_r(lo::<1, 2>(v312), splat(63)));
							v314 = sub64(v313, splat64(v5 as u64));
							v315 = and_r(v304, v314);
							v316 = bsl_w(v309, v315, v310);
							v317 = v316;
							v318 = v317;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v320 = lo::<1, 2>(v319);
							v321 = bsl_r(v271, v320, v263);
							v322 = add_r(v264, v321);
							v323 = bsl_r(v271, v322, v264);
							if v272 {
								v326 = add_r(v256, splat(v26 as u32));
								v327 = bsl_r(v271, v326, v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v327, v281, v282, v288, v289, v290, v316, v321, v323);
								continue 'l38;
							} else {
								v267 = v323;
								break 'b43;
							}
						} else {
							v267 = v264;
							break 'b43;
						}
					} else {
						v267 = v264;
						break 'b43;
					}
				}
				'b48: {
					if v170 {
						v337 = splat(v15 as u32);
						break 'b48;
					} else {
						v331 = v15.checked_div(v19).unwrap_or(0);
						v332 = (v331 as u64);
						v333 = v332.wrapping_mul(v20);
						v334 = add64(v12, splat64(v333 as u64));
						v335 = lda_u32(v334, v99);
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v338 = v115.wrapping_add(v15);
					v339 = (v338 & v33);
					v340 = R(core::array::from_fn(|r| vshlq_u32(v337.0[r], vdupq_n_s32(-(((v339 as u32) % 32) as i32)))));
					v341 = and_r(v340, splat(v21 as u32));
					v342 = sub_r(v192, splat(v22 as u32));
					v343 = mul_r(splat(v28 as u32), v342);
					v344 = add_r(v155, v343);
					v345 = clt_r(v344, v168);
					v346 = v345;
					v347 = bic_r(v99, v346);
					v348 = bsl_r(v347, v168, v344);
					v349 = cat_w(v348, R([vdupq_n_u32(0); 1]));
					v350 = add64(v219, v349);
					if v101 {
						if v101 {
							v379 = v350;
							v380 = add64(v11, v379);
							v381 = lda_u16(v380, v99);
							v382 = cat_w(v381, R([vdupq_n_u32(0); 1]));
							v352 = v382;
							break 'b53;
						} else {
							v352 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v353 = and_r(v352, splat64(v0 as u64));
				v354 = lo::<1, 2>(v353);
				v355 = add_r(v240, v354);
				v356 = mul_r(v267, v341);
				v357 = add_r(v355, v356);
				v358 = clt_r(v357, v168);
				v359 = v358;
				v360 = bic_r(v99, v359);
				v361 = bsl_r(v360, v168, v357);
				v362 = cat_w(v361, R([vdupq_n_u32(0); 1]));
				v363 = add64(v219, v362);
				v364 = v363;
				v365 = add64(v11, v364);
				v366 = lda_u64(v365, v99);
				v367 = cge_r(v341, splat(v26 as u32));
				v368 = v367;
				v369 = bic_r(v99, v368);
				v370 = mul_r(v341, splat(v26 as u32));
				v371 = cat_w(v370, R([vdupq_n_u32(0); 1]));
				v372 = shlv64(splat64(v5 as u64), and_r(lo::<1, 2>(v371), splat(63)));
				v373 = sub64(v372, splat64(v5 as u64));
				v374 = bsl_w(v369, v373, splat64(v78 as u64));
				v375 = and_r(v366, v374);
				v122 = v375;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	v123 = bsl_w(v100, v96, v122);
	return v123;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b2_clif_f16_get(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v0: u64;
	let mut v1: u32;
	let mut v2: u32;
	let mut v3: u64;
	let mut v4: u32;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: bool;
	let mut v9: bool;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v74: R<1>;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: bool;
	let mut v75: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v132: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v123: R<2>;
	let mut v133: u32;
	let mut v134: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v145: u32;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v146: R<1>;
	let mut v147: u64;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v185: u32;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v183: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v223: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v236: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: u64;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v267: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: u64;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v337: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v333: u64;
	let mut v334: u64;
	let mut v335: u32;
	let mut v338: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v341: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u64;
	let mut v373: u64;
	let mut v374: R<2>;
	let mut v375: R<2>;
	'b3: {
		v0 = 65535u64;
		v1 = 3u32;
		v2 = 255u32;
		v3 = 32u64;
		v4 = 1023u32;
		v5 = 1u64;
		v6 = 0u64;
		v7 = 10u32;
		v8 = false;
		v9 = true;
		v10 = k;
		v11 = a0;
		v12 = a1;
		v13 = a3;
		v14 = a4;
		v15 = 16u32;
		v16 = 0u32;
		v17 = 12u32;
		v18 = 0u32;
		v19 = 4u32;
		v20 = 4u64;
		v21 = 15u32;
		v22 = 1u32;
		v23 = 40u32;
		v24 = 20u32;
		v25 = 1024u32;
		v26 = 8u32;
		v27 = 0u64;
		v28 = 2u32;
		v29 = 44u32;
		v30 = 60u32;
		v31 = 9259542123273814144u64;
		v32 = 72340172838076673u64;
		v33 = 31u32;
		v34 = v15.checked_div(v19).unwrap_or(0);
		v35 = (v34 as u64);
		v36 = v35.wrapping_mul(v20);
		v37 = v12.wrapping_add(v36);
		v38 = (((v37 as u64)) as *const u32).read_unaligned();
		v39 = v19.wrapping_mul(v13);
		v40 = v38.wrapping_shr(v39 as u32);
		v41 = (v40 & v21);
		v42 = v22.wrapping_add(v13);
		v43 = R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v7 as u32) % 32) as i32)))));
		v44 = v23.checked_div(v19).unwrap_or(0);
		v45 = (v44 as u64);
		v46 = v45.wrapping_mul(v20);
		v47 = v12.wrapping_add(v46);
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		v49 = mul_r(v43, splat(v48 as u32));
		v50 = v24.checked_div(v19).unwrap_or(0);
		v51 = (v50 as u64);
		v52 = v51.wrapping_mul(v20);
		v53 = v12.wrapping_add(v52);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		v55 = add_r(v49, splat(v54 as u32));
		v56 = (v42 == v16);
		if v56 {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v59 = v19.checked_div(v19).unwrap_or(0);
				v60 = (v59 as u64);
				v61 = v60.wrapping_mul(v20);
				v62 = v12.wrapping_add(v61);
				v63 = (((v62 as u64)) as *const u32).read_unaligned();
				v64 = R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((v7 as u32) % 32) as i32)))));
				v65 = sub_r(splat(v63 as u32), v64);
				v66 = clt_r(v65, splat(v25 as u32));
				v67 = v66;
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(v25 as u32), v65);
				v70 = v19.wrapping_mul(v42);
				v71 = v24.wrapping_add(v70);
				v72 = (v71 == v17);
				if v72 {
					v110 = v15;
					break 'b8;
				} else {
					v104 = v71.checked_div(v19).unwrap_or(0);
					v105 = (v104 as u64);
					v106 = v105.wrapping_mul(v20);
					v107 = v12.wrapping_add(v106);
					v108 = (((v107 as u64)) as *const u32).read_unaligned();
					v110 = v108;
					break 'b8;
				}
			}
			v111 = mul_r(v69, splat(v110 as u32));
			v112 = add_r(v55, v111);
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v75 = (v41 >= v26);
		v76 = splat(if v75 { u32::MAX } else { 0 });
		v77 = bic_r(v10, v76);
		v78 = (!v6);
		v79 = v41.wrapping_mul(v26);
		v80 = (v79 as u64);
		v81 = v5.wrapping_shl(v80 as u32);
		v82 = v81.wrapping_sub(v5);
		v83 = bsl_w(v77, splat64(v82 as u64), splat64(v78 as u64));
		v84 = and_r(v14, splat(v4 as u32));
		v85 = mul_r(v84, splat(v41 as u32));
		v86 = cat_w(v74, R([vdupq_n_u32(0); 1]));
		v87 = cat_w(v85, R([vdupq_n_u32(0); 1]));
		v88 = add64(v86, v87);
		v89 = v88;
		v90 = v89;
		v91 = v90;
		v92 = add64(splat64(v11 as u64), v91);
		v93 = lda_u64(v92, v10);
		v94 = v93;
		v95 = v94;
		v96 = and_r(v95, v83);
		v97 = eq64(v96, v83);
		v98 = v97;
		v99 = and_r(v10, v98);
		v100 = bic_r(v10, v98);
		v101 = any(&v99);
		if v101 {
			'b12: {
				v114 = v13.wrapping_add(v22);
				v115 = v19.wrapping_mul(v114);
				v116 = v29.wrapping_add(v115);
				v117 = (v116 == v17);
				v118 = bsl_r(v99, splat(if v117 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v119 = v117;
				if v119 {
					v132 = v15;
					break 'b12;
				} else {
					v126 = v116.checked_div(v19).unwrap_or(0);
					v127 = (v126 as u64);
					v128 = v127.wrapping_mul(v20);
					v129 = v12.wrapping_add(v128);
					v130 = (((v129 as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = v30.wrapping_add(v115);
				v134 = (v133 == v17);
				v135 = bsl_r(v99, splat(if v134 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v136 = v134;
				if v136 {
					v145 = v15;
					break 'b15;
				} else {
					v139 = v133.checked_div(v19).unwrap_or(0);
					v140 = (v139 as u64);
					v141 = v140.wrapping_mul(v20);
					v142 = v12.wrapping_add(v141);
					v143 = (((v142 as u64)) as *const u32).read_unaligned();
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(v19 as u32));
				v147 = (v145 as u64);
				v148 = cat_w(v146, R([vdupq_n_u32(0); 1]));
				v149 = add64(splat64(v147 as u64), v148);
				if v101 {
					v160 = v149;
					v161 = add64(splat64(v11 as u64), v160);
					v162 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v146), 1);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 1]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v152 = v5.wrapping_shl(v3 as u32);
				v153 = v152.wrapping_sub(v5);
				v154 = and_r(v151, splat64(v153 as u64));
				v155 = lo::<1, 2>(v154);
				v156 = add_r(v146, splat(v19 as u32));
				v157 = cat_w(v156, R([vdupq_n_u32(0); 1]));
				v158 = add64(splat64(v147 as u64), v157);
				if v101 {
					v172 = v158;
					v173 = add64(splat64(v11 as u64), v172);
					v174 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v156), 1);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 1]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v167 = and_r(v166, splat64(v153 as u64));
				v168 = lo::<1, 2>(v167);
				v169 = bsl_r(v99, splat(if v8 { u32::MAX } else { 0 }), splat(if v9 { u32::MAX } else { 0 }));
				v170 = v8;
				if v170 {
					v185 = v15;
					break 'b24;
				} else {
					v179 = v19.checked_div(v19).unwrap_or(0);
					v180 = (v179 as u64);
					v181 = v180.wrapping_mul(v20);
					v182 = v12.wrapping_add(v181);
					v183 = (((v182 as u64)) as *const u32).read_unaligned();
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v186 = v185.wrapping_add(v2);
				v187 = v186.wrapping_shr(v26 as u32);
				v188 = sub_r(splat(v187 as u32), v146);
				v189 = clt_r(splat(v19 as u32), v188);
				v190 = v189;
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(v19 as u32));
				v193 = R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v26 as u32) % 32) as i32)))));
				v194 = and_r(v193, splat(v1 as u32));
				v195 = ceq_r(v194, splat(v16 as u32));
				v196 = v195;
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v200 = sub_r(v194, splat(v22 as u32));
						v201 = mul_r(splat(v28 as u32), v200);
						v202 = add_r(v155, v201);
						v203 = clt_r(v202, v168);
						v204 = v203;
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v168, v202);
						v207 = (v132 as u64);
						v208 = cat_w(v206, R([vdupq_n_u32(0); 1]));
						v209 = add64(splat64(v207 as u64), v208);
						if v198 {
							if v198 {
								v230 = v209;
								v231 = add64(splat64(v11 as u64), v230);
								v232 = ld_u16((0u64.wrapping_add((v207 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v197, v206), 1);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 1]));
								v223 = v233;
								break 'b32;
							} else {
								v223 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v223 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v224 = and_r(v223, splat64(v0 as u64));
					v225 = lo::<1, 2>(v224);
					v226 = bsl_r(v197, v225, splat(v16 as u32));
					v212 = v226;
					break 'b29;
				} else {
					v212 = splat(v16 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = mul_r(splat(v28 as u32), v194);
				v214 = add_r(v155, v213);
				v215 = clt_r(v214, v168);
				v216 = v215;
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v168, v214);
				v219 = (v132 as u64);
				v220 = cat_w(v218, R([vdupq_n_u32(0); 1]));
				v221 = add64(splat64(v219 as u64), v220);
				if v101 {
					if v101 {
						v249 = v221;
						v250 = add64(splat64(v11 as u64), v249);
						v251 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v218), 1);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 1]));
						v236 = v252;
						break 'b37;
					} else {
						v236 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v236 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v237 = and_r(v236, splat64(v0 as u64));
			v238 = lo::<1, 2>(v237);
			v239 = mul_r(splat(v28 as u32), v192);
			v240 = add_r(v155, v239);
			v241 = and_r(v14, splat(v2 as u32));
			v242 = (v31 as u64);
			v243 = cat_w(v241, R([vdupq_n_u32(0); 1]));
			v244 = mul64(v243, splat64(v32 as u64));
			v245 = v244;
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v269 = clt_r(v256, v238);
						v270 = v269;
						v271 = and_r(v255, v270);
						v272 = any(&v271);
						if v272 {
							v275 = add_r(v240, v256);
							v276 = clt_r(v275, v168);
							v277 = v276;
							v278 = and_r(v271, v277);
							v279 = bic_r(v271, v277);
							v280 = bsl_r(v278, v275, v257);
							v281 = bsl_r(v279, v168, v280);
							v282 = bsl_r(v271, v281, v258);
							v283 = cat_w(v282, R([vdupq_n_u32(0); 1]));
							v284 = add64(splat64(v219 as u64), v283);
							v285 = v284;
							v286 = add64(splat64(v11 as u64), v285);
							v287 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v271, v282), 1);
							v288 = bsl_w(v271, v287, v259);
							v289 = bsl_w(v271, v288, v260);
							v290 = bsl_w(v271, v289, v261);
							v291 = (v242 as u64);
							v292 = orr_r(v290, splat64(v291 as u64));
							v293 = v245;
							v294 = (!v291);
							v295 = and_r(v293, splat64(v294 as u64));
							v296 = sub64(v292, v295);
							v297 = mvn_r(v290);
							v298 = and_r(v297, v293);
							v299 = eor_r(v290, v293);
							v300 = mvn_r(v299);
							v301 = mvn_r(v296);
							v302 = and_r(v300, v301);
							v303 = orr_r(v298, v302);
							v304 = and_r(splat64(v291 as u64), v303);
							v305 = sub_r(v238, v256);
							v306 = cge_r(v305, splat(v26 as u32));
							v307 = v306;
							v308 = and_r(v271, v307);
							v309 = bic_r(v271, v307);
							v310 = bsl_w(v308, v304, v262);
							v311 = mul_r(splat(v26 as u32), v305);
							v312 = cat_w(v311, R([vdupq_n_u32(0); 1]));
							v313 = shlv64(splat64(v5 as u64), and_r(lo::<1, 2>(v312), splat(63)));
							v314 = sub64(v313, splat64(v5 as u64));
							v315 = and_r(v304, v314);
							v316 = bsl_w(v309, v315, v310);
							v317 = v316;
							v318 = v317;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v320 = lo::<1, 2>(v319);
							v321 = bsl_r(v271, v320, v263);
							v322 = add_r(v264, v321);
							v323 = bsl_r(v271, v322, v264);
							if v272 {
								v326 = add_r(v256, splat(v26 as u32));
								v327 = bsl_r(v271, v326, v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v327, v281, v282, v288, v289, v290, v316, v321, v323);
								continue 'l38;
							} else {
								v267 = v323;
								break 'b43;
							}
						} else {
							v267 = v264;
							break 'b43;
						}
					} else {
						v267 = v264;
						break 'b43;
					}
				}
				'b48: {
					if v170 {
						v337 = v15;
						break 'b48;
					} else {
						v331 = v15.checked_div(v19).unwrap_or(0);
						v332 = (v331 as u64);
						v333 = v332.wrapping_mul(v20);
						v334 = v12.wrapping_add(v333);
						v335 = (((v334 as u64)) as *const u32).read_unaligned();
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v338 = v115.wrapping_add(v15);
					v339 = (v338 & v33);
					v340 = v337.wrapping_shr(v339 as u32);
					v341 = (v340 & v21);
					v342 = sub_r(v192, splat(v22 as u32));
					v343 = mul_r(splat(v28 as u32), v342);
					v344 = add_r(v155, v343);
					v345 = clt_r(v344, v168);
					v346 = v345;
					v347 = bic_r(v99, v346);
					v348 = bsl_r(v347, v168, v344);
					v349 = cat_w(v348, R([vdupq_n_u32(0); 1]));
					v350 = add64(splat64(v219 as u64), v349);
					if v101 {
						if v101 {
							v379 = v350;
							v380 = add64(splat64(v11 as u64), v379);
							v381 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v348), 1);
							v382 = cat_w(v381, R([vdupq_n_u32(0); 1]));
							v352 = v382;
							break 'b53;
						} else {
							v352 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v353 = and_r(v352, splat64(v0 as u64));
				v354 = lo::<1, 2>(v353);
				v355 = add_r(v240, v354);
				v356 = mul_r(v267, splat(v341 as u32));
				v357 = add_r(v355, v356);
				v358 = clt_r(v357, v168);
				v359 = v358;
				v360 = bic_r(v99, v359);
				v361 = bsl_r(v360, v168, v357);
				v362 = cat_w(v361, R([vdupq_n_u32(0); 1]));
				v363 = add64(splat64(v219 as u64), v362);
				v364 = v363;
				v365 = add64(splat64(v11 as u64), v364);
				v366 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v99, v361), 1);
				v367 = (v341 >= v26);
				v368 = splat(if v367 { u32::MAX } else { 0 });
				v369 = bic_r(v99, v368);
				v370 = v341.wrapping_mul(v26);
				v371 = (v370 as u64);
				v372 = v5.wrapping_shl(v371 as u32);
				v373 = v372.wrapping_sub(v5);
				v374 = bsl_w(v369, splat64(v373 as u64), splat64(v78 as u64));
				v375 = and_r(v366, v374);
				v122 = v375;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	v123 = bsl_w(v100, v96, v122);
	return v123;
}

/// `label_parents`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p0(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v0: u64;
	let mut v1: u64;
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
	let mut v13: R<1>;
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
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u32;
	let mut v61: bool;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v135: bool;
	let mut v81: u32;
	let mut v82: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u64;
	let mut v220: R<1>;
	let mut v221: u64;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v463: u64;
	let mut v464: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v252: R<2>;
	let mut v253: u64;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u64;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v469: u32;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: R<2>;
	let mut v269: bool;
	let mut v271: R<2>;
	let mut v272: u64;
	let mut v273: u64;
	let mut v274: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v286: u64;
	let mut v287: u32;
	let mut v288: u64;
	let mut v289: u64;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v299: R<2>;
	let mut v301: bool;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v305: u64;
	let mut v306: u32;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u64;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v331: R<2>;
	let mut v333: bool;
	let mut v335: R<2>;
	let mut v336: u64;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: u64;
	let mut v348: R<2>;
	let mut v349: u64;
	let mut v350: u64;
	let mut v351: u32;
	let mut v352: u64;
	let mut v353: u64;
	let mut v354: R<2>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v363: R<2>;
	let mut v365: bool;
	let mut v367: R<2>;
	let mut v368: u64;
	let mut v369: u64;
	let mut v370: u32;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v380: R<2>;
	let mut v381: u64;
	let mut v382: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v385: u64;
	let mut v386: R<2>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v395: R<2>;
	let mut v397: bool;
	let mut v399: R<2>;
	let mut v400: u64;
	let mut v401: u64;
	let mut v402: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: u64;
	let mut v412: R<2>;
	let mut v413: u64;
	let mut v414: u64;
	let mut v415: u32;
	let mut v416: u64;
	let mut v417: u64;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v427: R<2>;
	let mut v429: bool;
	let mut v431: R<2>;
	let mut v432: u64;
	let mut v433: u64;
	let mut v434: u32;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: u64;
	let mut v444: R<2>;
	let mut v445: u64;
	let mut v446: u64;
	let mut v447: u32;
	let mut v448: u64;
	let mut v449: u64;
	let mut v450: R<2>;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v459: R<2>;
	let mut v461: R<2>;
	'b5: {
		v0 = 32u64;
		v1 = 2u64;
		v2 = 0u64;
		v3 = 1u64;
		v4 = 1024u64;
		v5 = 60u64;
		v6 = 52u64;
		v7 = 44u64;
		v8 = 36u64;
		v9 = 28u64;
		v10 = 20u64;
		v11 = 12u64;
		v12 = 0u64;
		v13 = k;
		v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as u64);
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v28 = 4u64;
		v29 = 1u32;
		v30 = 2u32;
		v31 = R([vdupq_n_u32(0); 1]);
		v32 = (cx.tg as u64 + 0);
		v33 = (cx.tg as u64 + 8192);
		v34 = 40u64;
		v35 = 136u64;
		v36 = 63u64;
		v37 = 0u64;
		v38 = 0u32;
		v39 = 0u32;
		v40 = 136u64;
		v41 = 8u64;
		v42 = 32u32;
		v43 = 32u64;
		v44 = 4294967295u32;
		v45 = 124u64;
		v46 = 64u64;
		v47 = 0u64;
		v48 = 16u64;
		v49 = 3u32;
		v50 = 24u64;
		v51 = 48u64;
		v52 = 56u64;
		v53 = 64u32;
		v54 = 256u32;
		v55 = 72u64;
		v56 = 2147483648u32;
		v57 = v16.wrapping_add(v34);
		v58 = (((v57 as u64)) as *const u32).read_unaligned();
		v59 = v16.wrapping_add(v43);
		v60 = (((v59 as u64)) as *const u32).read_unaligned();
		v61 = (v26 != 0);
		if v61 {
			v63 = (if (v38 as usize) < 3 { cx.l.group[(v38 as usize)] } else { 0 }) as u32;
			v64 = (v27 as u64);
			v65 = v64.wrapping_mul(v28);
			v66 = v26.wrapping_add(v65);
			v67 = (((v66 as u64)) as *const u32).read_unaligned();
			v68 = (v63 >= v67);
			if v68 {
				return 4294967295;
			} else {
				v72 = (if (v29 as usize) < 3 { cx.l.group[(v29 as usize)] } else { 0 }) as u32;
				v73 = v27.wrapping_add(v29);
				v74 = (v73 as u64);
				v75 = v74.wrapping_mul(v28);
				v76 = v26.wrapping_add(v75);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v72 >= v77);
				if v78 {
					return 4294967295;
				} else {
					v81 = (if (v30 as usize) < 3 { cx.l.group[(v30 as usize)] } else { 0 }) as u32;
					v82 = v27.wrapping_add(v30);
					v83 = (v82 as u64);
					v84 = v83.wrapping_mul(v28);
					v85 = v26.wrapping_add(v84);
					v86 = (((v85 as u64)) as *const u32).read_unaligned();
					v87 = (v81 >= v86);
					if v87 {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v92 = (if (v38 as usize) < 3 { cx.l.group[(v38 as usize)] } else { 0 }) as u32;
	v93 = iota(cx.lid0);
	v94 = r64(core::array::from_fn(|j| cx.fp as u64 + 12032 + j as u64 * 80));
	v95 = r64(core::array::from_fn(|j| cx.fp as u64 + 29440 + j as u64 * 72));
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v17 as u64), |j| (((cx.fp as u64 + 29440)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v97 = r64(core::array::from_fn(|j| cx.fp as u64 + 29448 + j as u64 * 72));
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v18 as u64), |j| (((cx.fp as u64 + 29448)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v99 = r64(core::array::from_fn(|j| cx.fp as u64 + 29456 + j as u64 * 72));
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v19 as u64), |j| (((cx.fp as u64 + 29456)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v101 = r64(core::array::from_fn(|j| cx.fp as u64 + 29464 + j as u64 * 72));
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v20 as u64), |j| (((cx.fp as u64 + 29464)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v103 = r64(core::array::from_fn(|j| cx.fp as u64 + 29472 + j as u64 * 72));
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v21 as u64), |j| (((cx.fp as u64 + 29472)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v105 = r64(core::array::from_fn(|j| cx.fp as u64 + 29480 + j as u64 * 72));
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v22 as u64), |j| (((cx.fp as u64 + 29480)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v107 = r64(core::array::from_fn(|j| cx.fp as u64 + 29488 + j as u64 * 72));
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v23 as u64), |j| (((cx.fp as u64 + 29488)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v109 = r64(core::array::from_fn(|j| cx.fp as u64 + 29496 + j as u64 * 72));
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v24 as u64), |j| (((cx.fp as u64 + 29496)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v111 = r64(core::array::from_fn(|j| cx.fp as u64 + 29504 + j as u64 * 72));
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v25 as u64), |j| (((cx.fp as u64 + 29504)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v113 = r64(core::array::from_fn(|j| cx.fp as u64 + 31744 + j as u64 * 72));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 31744).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 29440).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v115 = r64(core::array::from_fn(|j| cx.fp as u64 + 17152 + j as u64 * 72));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 17152).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 31744).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v117 = r64(core::array::from_fn(|j| cx.fp as u64 + 27136 + j as u64 * 72));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 27136).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 17152).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v119 = r64(core::array::from_fn(|j| cx.fp as u64 + 29952 + j as u64 * 80));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 29952).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 27136).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v121 = r64(core::array::from_fn(|j| cx.fp as u64 + 30024 + j as u64 * 80));
	v122 = (v58 as u64);
	v123 = v122.wrapping_mul(v35);
	v124 = v123.wrapping_add(v36);
	v125 = (!v36);
	v126 = (v124 & v125);
	v127 = (v126 as u64);
	v128 = v14.wrapping_add(v127);
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v128 as u64), |j| (((cx.fp as u64 + 30024)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v130 = r64(core::array::from_fn(|j| cx.fp as u64 + 32768 + j as u64 * 80));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 32768).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 29952).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	v132 = r64(core::array::from_fn(|j| cx.fp as u64 + 14592 + j as u64 * 80));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 14592).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 32768).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 12032).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 14592).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	v135 = (v58 == v38);
	if v135 {
		return 4294967295;
	} else {
		(v139, v140, v141) = (v13, splat(v58 as u32), splat(v38 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v185 = sub_r(v140, v141);
					v186 = cgt_r(v185, splat(v29 as u32));
					v187 = v186;
					v188 = and_r(v139, v187);
					v189 = any(&v188);
					if v189 {
						v192 = add_r(v141, v140);
						v193 = R(core::array::from_fn(|r| vshlq_u32(v192.0[r], vdupq_n_s32(-1))));
						v194 = cat_w(v193, R([vdupq_n_u32(0); 1]));
						v195 = mul64(v194, splat64(v40 as u64));
						v196 = add64(splat64(v14 as u64), v195);
						v197 = add64(v196, splat64(v41 as u64));
						v198 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v188, v193), 136);
						v199 = R(core::array::from_fn(|r| vshlq_u32(v198.0[r], vdupq_n_s32(-5))));
						v200 = mul_r(splat(v30 as u32), v193);
						v201 = add_r(v199, v200);
						v202 = cle_r(v201, v91);
						v203 = v202;
						v204 = and_r(v188, v203);
						v205 = bic_r(v188, v203);
						v206 = bsl_r(v204, v193, v141);
						v207 = bsl_r(v205, v193, v140);
						(v139, v140, v141) = (v188, v207, v206);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v144 = cat_w(v141, R([vdupq_n_u32(0); 1]));
				v145 = mul64(v144, splat64(v40 as u64));
				v146 = add64(splat64(v14 as u64), v145);
				v147 = add64(v146, splat64(v41 as u64));
				v148 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v13, v141), 136);
				v149 = R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-5))));
				v150 = mul_r(splat(v30 as u32), v141);
				v151 = add_r(v149, v150);
				v152 = add64(v146, splat64(v28 as u64));
				v153 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v13, v141), 136);
				v154 = sub_r(v91, v151);
				v155 = cge_r(v91, v151);
				v156 = clt_r(v91, splat(v60 as u32));
				v157 = and_r(v155, v156);
				v158 = mul_r(v154, splat(v42 as u32));
				v159 = clt_r(v158, v153);
				v160 = and_r(v157, v159);
				v161 = ceq_r(v160, R([vdupq_n_u32(0); 1]));
				v162 = v161;
				v163 = bic_r(v13, v162);
				v164 = add_r(v158, splat(v42 as u32));
				v165 = cle_r(v164, v153);
				v166 = v165;
				v167 = bic_r(v163, v166);
				v168 = sub_r(v153, v158);
				v169 = R(core::array::from_fn(|r| vshlq_u32(splat(v29 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v168.0[r], vdupq_n_u32(31))))));
				v170 = sub_r(v169, splat(v29 as u32));
				v171 = bsl_r(v167, v170, splat(v44 as u32));
				v172 = bsl_r(v163, v171, splat(v38 as u32));
				v173 = add64(v146, splat64(v45 as u64));
				v174 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v13, v141), 136);
				v175 = add64(v94, splat64(v46 as u64));
				v176 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v177 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v13) as u64 * 80)) as *const u64).read_unaligned();
				v178 = v177.wrapping_add(v12);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = ceq_r(splat(v179 as u32), v174);
				v181 = v180;
				v182 = and_r(v13, v181);
				v183 = any(&v182);
				if v183 {
					v210 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
					v211 = (((cx.fp as u64 + 12032).wrapping_add(first(&v182) as u64 * 80)) as *const u64).read_unaligned();
					v212 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
					v213 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v182) as u64 * 80)) as *const u64).read_unaligned();
					v214 = v213.wrapping_add(v28);
					v215 = (((v214 as u64)) as *const u32).read_unaligned();
					v216 = (v215 as u64);
					v217 = v211.wrapping_sub(v216);
					(v220, v221) = (v182, v217);
					break 'b20;
				} else {
					(v220, v221) = (v31, v47);
					break 'b20;
				}
			}
			'b23: {
				v222 = bic_r(v13, v220);
				v223 = (v179 == v38);
				if v223 {
					v225 = bsl_w(v222, splat64(v12 as u64), splat64(v221 as u64));
					v229 = v225;
					break 'b23;
				} else {
					v227 = any(&v222);
					if v227 {
						'b31: {
							v239 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
							v240 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v222) as u64 * 80)) as *const u64).read_unaligned();
							v241 = v240.wrapping_add(v41);
							v242 = (((v241 as u64)) as *const u32).read_unaligned();
							v243 = ceq_r(splat(v242 as u32), v174);
							v244 = v243;
							v245 = and_r(v222, v244);
							v246 = any(&v245);
							if v246 {
								v249 = add64(v94, splat64(v41 as u64));
								v250 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
								v251 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v245) as u64 * 80)) as *const u64).read_unaligned();
								v252 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v253 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v245) as u64 * 80)) as *const u64).read_unaligned();
								v254 = v253.wrapping_add(v11);
								v255 = (((v254 as u64)) as *const u32).read_unaligned();
								v256 = (v255 as u64);
								v257 = v251.wrapping_sub(v256);
								v258 = bsl_w(v245, splat64(v257 as u64), splat64(v221 as u64));
								v259 = orr_r(v220, v245);
								(v262, v263) = (v259, v258);
								break 'b31;
							} else {
								(v262, v263) = (v220, splat64(v221 as u64));
								break 'b31;
							}
						}
						v264 = bic_r(v222, v262);
						v265 = (v242 == v38);
						if v265 {
							v267 = bsl_w(v264, splat64(v12 as u64), v263);
							v229 = v267;
							break 'b23;
						} else {
							v269 = any(&v264);
							if v269 {
								'b38: {
									v271 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v272 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v264) as u64 * 80)) as *const u64).read_unaligned();
									v273 = v272.wrapping_add(v48);
									v274 = (((v273 as u64)) as *const u32).read_unaligned();
									v275 = ceq_r(splat(v274 as u32), v174);
									v276 = v275;
									v277 = and_r(v264, v276);
									v278 = any(&v277);
									if v278 {
										v281 = add64(v94, splat64(v48 as u64));
										v282 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
										v283 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v277) as u64 * 80)) as *const u64).read_unaligned();
										v284 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v285 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v277) as u64 * 80)) as *const u64).read_unaligned();
										v286 = v285.wrapping_add(v10);
										v287 = (((v286 as u64)) as *const u32).read_unaligned();
										v288 = (v287 as u64);
										v289 = v283.wrapping_sub(v288);
										v290 = bsl_w(v277, splat64(v289 as u64), v263);
										v291 = orr_r(v262, v277);
										(v294, v295) = (v291, v290);
										break 'b38;
									} else {
										(v294, v295) = (v262, v263);
										break 'b38;
									}
								}
								v296 = bic_r(v264, v294);
								v297 = (v274 == v38);
								if v297 {
									v299 = bsl_w(v296, splat64(v12 as u64), v295);
									v229 = v299;
									break 'b23;
								} else {
									v301 = any(&v296);
									if v301 {
										'b45: {
											v303 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v304 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v296) as u64 * 80)) as *const u64).read_unaligned();
											v305 = v304.wrapping_add(v50);
											v306 = (((v305 as u64)) as *const u32).read_unaligned();
											v307 = ceq_r(splat(v306 as u32), v174);
											v308 = v307;
											v309 = and_r(v296, v308);
											v310 = any(&v309);
											if v310 {
												v313 = add64(v94, splat64(v50 as u64));
												v314 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
												v315 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v309) as u64 * 80)) as *const u64).read_unaligned();
												v316 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v317 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v309) as u64 * 80)) as *const u64).read_unaligned();
												v318 = v317.wrapping_add(v9);
												v319 = (((v318 as u64)) as *const u32).read_unaligned();
												v320 = (v319 as u64);
												v321 = v315.wrapping_sub(v320);
												v322 = bsl_w(v309, splat64(v321 as u64), v295);
												v323 = orr_r(v294, v309);
												(v326, v327) = (v323, v322);
												break 'b45;
											} else {
												(v326, v327) = (v294, v295);
												break 'b45;
											}
										}
										v328 = bic_r(v296, v326);
										v329 = (v306 == v38);
										if v329 {
											v331 = bsl_w(v328, splat64(v12 as u64), v327);
											v229 = v331;
											break 'b23;
										} else {
											v333 = any(&v328);
											if v333 {
												'b52: {
													v335 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v336 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v328) as u64 * 80)) as *const u64).read_unaligned();
													v337 = v336.wrapping_add(v43);
													v338 = (((v337 as u64)) as *const u32).read_unaligned();
													v339 = ceq_r(splat(v338 as u32), v174);
													v340 = v339;
													v341 = and_r(v328, v340);
													v342 = any(&v341);
													if v342 {
														v345 = add64(v94, splat64(v43 as u64));
														v346 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
														v347 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v341) as u64 * 80)) as *const u64).read_unaligned();
														v348 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v349 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v341) as u64 * 80)) as *const u64).read_unaligned();
														v350 = v349.wrapping_add(v8);
														v351 = (((v350 as u64)) as *const u32).read_unaligned();
														v352 = (v351 as u64);
														v353 = v347.wrapping_sub(v352);
														v354 = bsl_w(v341, splat64(v353 as u64), v327);
														v355 = orr_r(v326, v341);
														(v358, v359) = (v355, v354);
														break 'b52;
													} else {
														(v358, v359) = (v326, v327);
														break 'b52;
													}
												}
												v360 = bic_r(v328, v358);
												v361 = (v338 == v38);
												if v361 {
													v363 = bsl_w(v360, splat64(v12 as u64), v359);
													v229 = v363;
													break 'b23;
												} else {
													v365 = any(&v360);
													if v365 {
														'b59: {
															v367 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v368 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v360) as u64 * 80)) as *const u64).read_unaligned();
															v369 = v368.wrapping_add(v34);
															v370 = (((v369 as u64)) as *const u32).read_unaligned();
															v371 = ceq_r(splat(v370 as u32), v174);
															v372 = v371;
															v373 = and_r(v360, v372);
															v374 = any(&v373);
															if v374 {
																v377 = add64(v94, splat64(v34 as u64));
																v378 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
																v379 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v373) as u64 * 80)) as *const u64).read_unaligned();
																v380 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v381 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v373) as u64 * 80)) as *const u64).read_unaligned();
																v382 = v381.wrapping_add(v7);
																v383 = (((v382 as u64)) as *const u32).read_unaligned();
																v384 = (v383 as u64);
																v385 = v379.wrapping_sub(v384);
																v386 = bsl_w(v373, splat64(v385 as u64), v359);
																v387 = orr_r(v358, v373);
																(v390, v391) = (v387, v386);
																break 'b59;
															} else {
																(v390, v391) = (v358, v359);
																break 'b59;
															}
														}
														v392 = bic_r(v360, v390);
														v393 = (v370 == v38);
														if v393 {
															v395 = bsl_w(v392, splat64(v12 as u64), v391);
															v229 = v395;
															break 'b23;
														} else {
															v397 = any(&v392);
															if v397 {
																'b66: {
																	v399 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v400 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v392) as u64 * 80)) as *const u64).read_unaligned();
																	v401 = v400.wrapping_add(v51);
																	v402 = (((v401 as u64)) as *const u32).read_unaligned();
																	v403 = ceq_r(splat(v402 as u32), v174);
																	v404 = v403;
																	v405 = and_r(v392, v404);
																	v406 = any(&v405);
																	if v406 {
																		v409 = add64(v94, splat64(v51 as u64));
																		v410 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
																		v411 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v405) as u64 * 80)) as *const u64).read_unaligned();
																		v412 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v413 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v405) as u64 * 80)) as *const u64).read_unaligned();
																		v414 = v413.wrapping_add(v6);
																		v415 = (((v414 as u64)) as *const u32).read_unaligned();
																		v416 = (v415 as u64);
																		v417 = v411.wrapping_sub(v416);
																		v418 = bsl_w(v405, splat64(v417 as u64), v391);
																		v419 = orr_r(v390, v405);
																		(v422, v423) = (v419, v418);
																		break 'b66;
																	} else {
																		(v422, v423) = (v390, v391);
																		break 'b66;
																	}
																}
																v424 = bic_r(v392, v422);
																v425 = (v402 == v38);
																if v425 {
																	v427 = bsl_w(v424, splat64(v12 as u64), v423);
																	v229 = v427;
																	break 'b23;
																} else {
																	v429 = any(&v424);
																	if v429 {
																		'b73: {
																			v431 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v432 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v424) as u64 * 80)) as *const u64).read_unaligned();
																			v433 = v432.wrapping_add(v52);
																			v434 = (((v433 as u64)) as *const u32).read_unaligned();
																			v435 = ceq_r(splat(v434 as u32), v174);
																			v436 = v435;
																			v437 = and_r(v424, v436);
																			v438 = any(&v437);
																			if v438 {
																				v441 = add64(v94, splat64(v52 as u64));
																				v442 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
																				v443 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v437) as u64 * 80)) as *const u64).read_unaligned();
																				v444 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v445 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v437) as u64 * 80)) as *const u64).read_unaligned();
																				v446 = v445.wrapping_add(v5);
																				v447 = (((v446 as u64)) as *const u32).read_unaligned();
																				v448 = (v447 as u64);
																				v449 = v443.wrapping_sub(v448);
																				v450 = bsl_w(v437, splat64(v449 as u64), v423);
																				v451 = orr_r(v422, v437);
																				(v454, v455) = (v451, v450);
																				break 'b73;
																			} else {
																				(v454, v455) = (v422, v423);
																				break 'b73;
																			}
																		}
																		v456 = bic_r(v424, v454);
																		v457 = (v434 == v38);
																		if v457 {
																			v459 = bsl_w(v456, splat64(v12 as u64), v455);
																			v229 = v459;
																			break 'b23;
																		} else {
																			v461 = bsl_w(v456, splat64(v12 as u64), v455);
																			v229 = v461;
																			break 'b23;
																		}
																	} else {
																		v229 = v423;
																		break 'b23;
																	}
																}
															} else {
																v229 = v391;
																break 'b23;
															}
														}
													} else {
														v229 = v359;
														break 'b23;
													}
												}
											} else {
												v229 = v327;
												break 'b23;
											}
										}
									} else {
										v229 = v295;
										break 'b23;
									}
								}
							} else {
								v229 = v263;
								break 'b23;
							}
						}
					} else {
						v229 = splat64(v221 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v230 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v13, v141), 136);
				v231 = cat_w(v230, R([vdupq_n_u32(0); 1]));
				v232 = add64(v229, v231);
				v233 = v92.wrapping_mul(v53);
				v234 = ceq_r(v93, splat(v38 as u32));
				v235 = v234;
				v236 = and_r(v13, v235);
				v237 = any(&v236);
				if v237 {
					v463 = v33.wrapping_add(v4);
					{ let a = [(v463 as u64); 16]; let xs = words1(splat(v38 as u32)); let ys = [0; 16]; let b = bits(&v236); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v13);
			(st.add(80) as *mut u32).write_unaligned(v58);
			(st.add(96) as *mut R<2>).write_unaligned(v94);
			(st.add(224) as *mut R<2>).write_unaligned(v146);
			(st.add(352) as *mut R<1>).write_unaligned(v151);
			(st.add(416) as *mut R<1>).write_unaligned(v156);
			(st.add(480) as *mut R<1>).write_unaligned(v158);
			(st.add(544) as *mut R<1>).write_unaligned(v172);
			(st.add(608) as *mut R<2>).write_unaligned(v175);
			(st.add(736) as *mut R<2>).write_unaligned(v232);
			(st.add(864) as *mut u32).write_unaligned(v233);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(467, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v146: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v172: R<1>;
	let mut v175: R<2>;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v38: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v29: u32;
	let mut v55: u64;
	let mut v44: u32;
	let mut v53: u32;
	let mut v93: R<1>;
	let mut v28: u64;
	let mut v32: u64;
	let mut v30: u32;
	let mut v56: u32;
	let mut v42: u32;
	let mut v33: u64;
	let mut v4: u64;
	let mut v54: u32;
	let mut v3: u64;
	let mut v2: u64;
	let mut v1: u64;
	let mut v0: u64;
	let mut v469: u32;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: u64;
	let mut v499: R<1>;
	let mut v500: u64;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: u64;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v538: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v524: u32;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v530: bool;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: u32;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v765: u32;
	let mut v573: u64;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v768: bool;
	let mut v492: u64;
	let mut v493: u32;
	let mut v494: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v591: bool;
	let mut v593: R<2>;
	let mut v594: u64;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: u64;
	let mut v599: R<2>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v604: R<1>;
	let mut v605: u64;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: u64;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v627: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v671: R<1>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v676: bool;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v681: u64;
	let mut v682: R<2>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v651: R<1>;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<2>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: u64;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v698: R<1>;
	let mut v699: u64;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: u64;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v722: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v714: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v734: R<2>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<2>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v746: R<1>;
	let mut v747: R<2>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<2>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	v38 = 0u32;
	v37 = 0u64;
	v39 = 0u32;
	v29 = 1u32;
	v55 = 72u64;
	v44 = 4294967295u32;
	v53 = 64u32;
	v93 = iota(cx.lid0);
	v28 = 4u64;
	v32 = (cx.tg as u64 + 0);
	v30 = 2u32;
	v56 = 2147483648u32;
	v42 = 32u32;
	v33 = (cx.tg as u64 + 8192);
	v4 = 1024u64;
	v54 = 256u32;
	v3 = 1u64;
	v2 = 0u64;
	v1 = 2u64;
	v0 = 32u64;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v58 = (st.add(80) as *const u32).read_unaligned();
	v94 = (st.add(96) as *const R<2>).read_unaligned();
	v146 = (st.add(224) as *const R<2>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v158 = (st.add(480) as *const R<1>).read_unaligned();
	v172 = (st.add(544) as *const R<1>).read_unaligned();
	v175 = (st.add(608) as *const R<2>).read_unaligned();
	v232 = (st.add(736) as *const R<2>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	let h497 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478, v479, v480) = (v38, splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32), splat(v39 as u32), splat(v39 as u32), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64));
	'l1: loop {
		'b6: {
			v481 = add_r(v158, splat(v469 as u32));
			v482 = R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((v469 as u32) % 32) as i32)))));
			v483 = and_r(v482, splat(v29 as u32));
			v484 = cne_r(v483, splat(v38 as u32));
			v485 = cgt_r(v481, splat(v38 as u32));
			v486 = and_r(v484, v485);
			v487 = v486;
			v488 = and_r(v13, v487);
			v489 = any(&v488);
			if v489 {
				'b7: {
					v496 = add64(v94, splat64(v55 as u64));
					v497 = h497;
					v498 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v488) as u64 * 80)) as *const u64).read_unaligned();
					v499 = sub_r(v481, splat(v29 as u32));
					v500 = (l64(v232)[first(&v488)] as u64);
					v501 = eq64(v232, splat64(v500 as u64));
					v502 = v501;
					v503 = bic_r(v488, v502);
					v504 = (l64(v146)[first(&v488)] as u64);
					v505 = eq64(v146, splat64(v504 as u64));
					v506 = v505;
					v507 = bic_r(v488, v506);
					v508 = orr_r(v503, v507);
					v509 = any(&v508);
					if v509 {
						v532 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v488, v232, v146, v498, v38, v499);
						v533 = bsl_w(v488, v532, v470);
						v538 = v533;
						break 'b7;
					} else {
						v535 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v488, v500, v504, v498, v38, v499);
						v536 = bsl_w(v488, v535, v470);
						v538 = v536;
						break 'b7;
					}
				}
				v539 = bsl_w(v488, v538, v471);
				v540 = lo::<1, 2>(v539);
				v541 = and_r(v540, splat(v29 as u32));
				v542 = ceq_r(v541, splat(v38 as u32));
				v543 = v542;
				v544 = and_r(v488, v543);
				v545 = bic_r(v488, v543);
				v546 = bsl_r(v544, v499, v472);
				v547 = and_r(v540, splat(v30 as u32));
				v548 = cne_r(v547, splat(v38 as u32));
				v549 = v548;
				v550 = and_r(v545, v549);
				v551 = bic_r(v545, v549);
				v552 = R(core::array::from_fn(|r| vshlq_u32(v540.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32)))));
				v553 = sub_r(v481, v552);
				v554 = bsl_r(v550, v553, v473);
				v555 = orr_r(splat(v56 as u32), v553);
				v556 = bsl_r(v551, v555, v554);
				v557 = bsl_r(v545, v556, v546);
				v558 = bsl_r(v488, v557, splat(v44 as u32));
				v559 = and_r(v558, splat(v56 as u32));
				v560 = cne_r(v559, splat(v38 as u32));
				v561 = v560;
				v562 = and_r(v488, v561);
				v563 = (!v56);
				v564 = and_r(v558, splat(v563 as u32));
				v565 = R(core::array::from_fn(|r| vshlq_u32(v564.0[r], vdupq_n_s32(-5))));
				v566 = add_r(v151, v565);
				v567 = clt_r(v566, splat(v233 as u32));
				v568 = and_r(v560, v567);
				v569 = v568;
				v570 = and_r(v488, v569);
				v571 = any(&v570);
				if v571 {
					'b19: {
						v573 = v33.wrapping_add(v4);
						v574 = { let b = bits(&v570); let x = (v29 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v573 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v575 = bsl_r(v570, v574, v474);
						v576 = clt_r(v575, splat(v54 as u32));
						v577 = v576;
						v578 = and_r(v570, v577);
						v579 = bic_r(v570, v577);
						v580 = any(&v578);
						if v580 {
							v583 = cat_w(v575, R([vdupq_n_u32(0); 1]));
							v584 = mul64(v583, splat64(v28 as u64));
							v585 = add64(splat64(v33 as u64), v584);
							v586 = mul_r(v93, splat(v42 as u32));
							v587 = add_r(v586, splat(v469 as u32));
							{ let i = words1(v575); stj_u32(v578, v587, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v591 = any(&v579);
					if v591 {
						'b26: {
							v593 = h497;
							v594 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v579) as u64 * 80)) as *const u64).read_unaligned();
							v595 = ceq_r(v564, splat(v38 as u32));
							v596 = v595;
							v597 = and_r(v579, v596);
							v598 = (v44 as u64);
							v599 = bsl_w(v597, splat64(v598 as u64), v475);
							v600 = bic_r(v579, v597);
							v601 = any(&v600);
							if v601 {
								'b27: {
									v604 = sub_r(v564, splat(v29 as u32));
									v605 = (l64(v232)[first(&v600)] as u64);
									v606 = eq64(v232, splat64(v605 as u64));
									v607 = v606;
									v608 = bic_r(v600, v607);
									v609 = (l64(v146)[first(&v600)] as u64);
									v610 = eq64(v146, splat64(v609 as u64));
									v611 = v610;
									v612 = bic_r(v600, v611);
									v613 = orr_r(v608, v612);
									v614 = any(&v613);
									if v614 {
										v621 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v600, v232, v146, v594, v38, v604);
										v622 = bsl_w(v600, v621, v476);
										v627 = v622;
										break 'b27;
									} else {
										v624 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v600, v605, v609, v594, v38, v604);
										v625 = bsl_w(v600, v624, v476);
										v627 = v625;
										break 'b27;
									}
								}
								v628 = bsl_w(v600, v627, v477);
								v629 = and_r(v628, splat64(v3 as u64));
								v630 = eq64(v629, splat64(v2 as u64));
								v631 = v630;
								v632 = and_r(v600, v631);
								v633 = cat_w(v604, R([vdupq_n_u32(0); 1]));
								v634 = bsl_w(v632, v633, v599);
								v635 = orr_r(v597, v632);
								v636 = bic_r(v600, v635);
								v637 = any(&v636);
								if v637 {
									v639 = shr64(v628, (v1 as u32) % 64);
									v640 = lo::<1, 2>(v639);
									v641 = sub_r(v640, splat(v29 as u32));
									v642 = cge_r(v641, v564);
									v643 = v642;
									v644 = and_r(v636, v643);
									v645 = bsl_w(v644, splat64(v598 as u64), v634);
									v646 = orr_r(v635, v644);
									v647 = bic_r(v636, v646);
									v648 = any(&v647);
									if v648 {
										v651 = sub_r(v564, v640);
										v652 = and_r(v628, splat64(v1 as u64));
										v653 = ne64(v652, splat64(v2 as u64));
										v654 = v653;
										v655 = and_r(v647, v654);
										v656 = cat_w(v651, R([vdupq_n_u32(0); 1]));
										v657 = bsl_w(v655, v656, v645);
										v658 = orr_r(v646, v655);
										v659 = bic_r(v647, v658);
										v660 = ceq_r(v651, splat(v38 as u32));
										v661 = v660;
										v662 = and_r(v659, v661);
										v663 = bsl_w(v662, splat64(v598 as u64), v657);
										v664 = orr_r(v658, v662);
										v665 = bic_r(v659, v664);
										v666 = v3.wrapping_shl(v0 as u32);
										v667 = orr_r(splat64(v666 as u64), v656);
										v668 = bsl_w(v665, v667, v663);
										(v617, v618, v619) = (v668, v627, v628);
										break 'b26;
									} else {
										(v617, v618, v619) = (v645, v627, v628);
										break 'b26;
									}
								} else {
									(v617, v618, v619) = (v634, v627, v628);
									break 'b26;
								}
							} else {
								(v617, v618, v619) = (v599, v476, v477);
								break 'b26;
							}
						}
						(v671, v672, v673, v674, v675) = (v579, v617, v478, v479, v480);
						'l28: loop {
							'b37: {
								v676 = any(&v671);
								if v676 {
									v681 = v3.wrapping_shl(v0 as u32);
									v682 = and_r(v672, splat64(v681 as u64));
									v683 = ne64(v682, splat64(v2 as u64));
									v684 = v683;
									v685 = and_r(v671, v684);
									v686 = any(&v685);
									if v686 {
										'b42: {
											v689 = lo::<1, 2>(v672);
											v690 = ceq_r(v689, splat(v38 as u32));
											v691 = v690;
											v692 = and_r(v685, v691);
											v693 = bsl_w(v692, splat64(v598 as u64), v673);
											v694 = bic_r(v685, v692);
											v695 = any(&v694);
											if v695 {
												'b43: {
													v698 = sub_r(v689, splat(v29 as u32));
													v699 = (l64(v232)[first(&v694)] as u64);
													v700 = eq64(v232, splat64(v699 as u64));
													v701 = v700;
													v702 = bic_r(v694, v701);
													v703 = (l64(v146)[first(&v694)] as u64);
													v704 = eq64(v146, splat64(v703 as u64));
													v705 = v704;
													v706 = bic_r(v694, v705);
													v707 = orr_r(v702, v706);
													v708 = any(&v707);
													if v708 {
														v716 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v694, v232, v146, v594, v38, v698);
														v717 = bsl_w(v694, v716, v674);
														v722 = v717;
														break 'b43;
													} else {
														v719 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v694, v699, v703, v594, v38, v698);
														v720 = bsl_w(v694, v719, v674);
														v722 = v720;
														break 'b43;
													}
												}
												v723 = bsl_w(v694, v722, v675);
												v724 = and_r(v723, splat64(v3 as u64));
												v725 = eq64(v724, splat64(v2 as u64));
												v726 = v725;
												v727 = and_r(v694, v726);
												v728 = cat_w(v698, R([vdupq_n_u32(0); 1]));
												v729 = bsl_w(v727, v728, v693);
												v730 = orr_r(v692, v727);
												v731 = bic_r(v694, v730);
												v732 = any(&v731);
												if v732 {
													v734 = shr64(v723, (v1 as u32) % 64);
													v735 = lo::<1, 2>(v734);
													v736 = sub_r(v735, splat(v29 as u32));
													v737 = cge_r(v736, v689);
													v738 = v737;
													v739 = and_r(v731, v738);
													v740 = bsl_w(v739, splat64(v598 as u64), v729);
													v741 = orr_r(v730, v739);
													v742 = bic_r(v731, v741);
													v743 = any(&v742);
													if v743 {
														v746 = sub_r(v689, v735);
														v747 = and_r(v723, splat64(v1 as u64));
														v748 = ne64(v747, splat64(v2 as u64));
														v749 = v748;
														v750 = and_r(v742, v749);
														v751 = cat_w(v746, R([vdupq_n_u32(0); 1]));
														v752 = bsl_w(v750, v751, v740);
														v753 = orr_r(v741, v750);
														v754 = bic_r(v742, v753);
														v755 = ceq_r(v746, splat(v38 as u32));
														v756 = v755;
														v757 = and_r(v754, v756);
														v758 = bsl_w(v757, splat64(v598 as u64), v752);
														v759 = orr_r(v753, v757);
														v760 = bic_r(v754, v759);
														v761 = orr_r(splat64(v681 as u64), v751);
														v762 = bsl_w(v760, v761, v758);
														(v711, v712, v713) = (v762, v722, v723);
														break 'b42;
													} else {
														(v711, v712, v713) = (v740, v722, v723);
														break 'b42;
													}
												} else {
													(v711, v712, v713) = (v729, v722, v723);
													break 'b42;
												}
											} else {
												(v711, v712, v713) = (v693, v674, v675);
												break 'b42;
											}
										}
										v714 = bsl_w(v685, v711, v672);
										(v671, v672, v673, v674, v675) = (v685, v714, v711, v712, v713);
										continue 'l28;
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
							v678 = lo::<1, 2>(v672);
							v679 = bsl_r(v579, v678, v558);
							(v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523) = (v679, v538, v539, v557, v556, v575, v617, v618, v619, v673, v674, v675);
							break 'b6;
						}
					} else {
						(v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523) = (v558, v538, v539, v557, v556, v575, v475, v476, v477, v478, v479, v480);
						break 'b6;
					}
				} else {
					(v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523) = (v558, v538, v539, v557, v556, v474, v475, v476, v477, v478, v479, v480);
					break 'b6;
				}
			} else {
				(v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523) = (splat(v44 as u32), v470, v471, v472, v473, v474, v475, v476, v477, v478, v479, v480);
				break 'b6;
			}
		}
		'b14: {
			v524 = v469.wrapping_mul(v53);
			v525 = add_r(splat(v524 as u32), v93);
			v526 = cat_w(v525, R([vdupq_n_u32(0); 1]));
			v527 = mul64(v526, splat64(v28 as u64));
			v528 = add64(splat64(v32 as u64), v527);
			stj_u32(v13, v512, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v524 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v530 = any(&v13);
			if v530 {
				v765 = v469.wrapping_add(v29);
				if v530 {
					v768 = (v765 < v42);
					if v768 {
						(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478, v479, v480) = (v765, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523);
						continue 'l1;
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
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(80) as *mut u32).write_unaligned(v58);
		(st.add(96) as *mut R<2>).write_unaligned(v94);
		(st.add(352) as *mut R<1>).write_unaligned(v151);
		(st.add(416) as *mut R<1>).write_unaligned(v156);
		(st.add(608) as *mut R<2>).write_unaligned(v175);
		(st.add(864) as *mut u32).write_unaligned(v233);
		(st.add(880) as *mut bool).write_unaligned(v530);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(491, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v175: R<2>;
	let mut v233: u32;
	let mut v530: bool;
	let mut v33: u64;
	let mut v4: u64;
	let mut v54: u32;
	let mut v38: u32;
	let mut v93: R<1>;
	let mut v47: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v28: u64;
	let mut v42: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v40: u64;
	let mut v14: u64;
	let mut v41: u64;
	let mut v53: u32;
	let mut v32: u64;
	let mut v45: u64;
	let mut v12: u64;
	let mut v31: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v44: u32;
	let mut v11: u64;
	let mut v3: u64;
	let mut v2: u64;
	let mut v1: u64;
	let mut v0: u64;
	let mut v48: u64;
	let mut v10: u64;
	let mut v50: u64;
	let mut v9: u64;
	let mut v43: u64;
	let mut v8: u64;
	let mut v34: u64;
	let mut v7: u64;
	let mut v51: u64;
	let mut v6: u64;
	let mut v52: u64;
	let mut v5: u64;
	let mut v492: u64;
	let mut v493: u32;
	let mut v494: bool;
	let mut v775: u32;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v1285: u32;
	let mut v809: bool;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: bool;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<1>;
	let mut v822: R<2>;
	let mut v823: u64;
	let mut v824: u64;
	let mut v825: u32;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v856: R<2>;
	let mut v857: u64;
	let mut v858: R<2>;
	let mut v859: u64;
	let mut v860: u64;
	let mut v861: u32;
	let mut v862: u64;
	let mut v863: u64;
	let mut v864: R<2>;
	let mut v867: R<1>;
	let mut v868: R<2>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v872: R<2>;
	let mut v876: R<2>;
	let mut v874: bool;
	let mut v877: R<1>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: u64;
	let mut v884: R<1>;
	let mut v885: u32;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: u64;
	let mut v891: R<2>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v895: R<2>;
	let mut v896: u64;
	let mut v897: u64;
	let mut v898: u32;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v1119: R<1>;
	let mut v1120: u64;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: u64;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: bool;
	let mut v1132: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: u64;
	let mut v908: R<2>;
	let mut v909: u64;
	let mut v910: u64;
	let mut v911: u32;
	let mut v912: u64;
	let mut v913: u64;
	let mut v914: R<2>;
	let mut v915: R<1>;
	let mut v918: R<1>;
	let mut v919: R<2>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1142: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1186: R<1>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v920: R<1>;
	let mut v921: bool;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: bool;
	let mut v1191: bool;
	let mut v923: R<2>;
	let mut v925: bool;
	let mut v1154: R<2>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<2>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: bool;
	let mut v1197: u64;
	let mut v1198: R<2>;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: bool;
	let mut v927: R<2>;
	let mut v928: u64;
	let mut v929: u64;
	let mut v930: u32;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: bool;
	let mut v1166: R<1>;
	let mut v1167: R<2>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<2>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: u64;
	let mut v1182: R<2>;
	let mut v1183: R<2>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<2>;
	let mut v1210: R<1>;
	let mut v1211: bool;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: u64;
	let mut v940: R<2>;
	let mut v941: u64;
	let mut v942: u64;
	let mut v943: u32;
	let mut v944: u64;
	let mut v945: u64;
	let mut v946: R<2>;
	let mut v947: R<1>;
	let mut v950: R<1>;
	let mut v951: R<2>;
	let mut v1214: R<1>;
	let mut v1215: u64;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1219: u64;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1224: bool;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1281: R<1>;
	let mut v1282: R<1>;
	let mut v952: R<1>;
	let mut v953: bool;
	let mut v1232: R<2>;
	let mut v1233: R<2>;
	let mut v1238: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1230: R<2>;
	let mut v955: R<2>;
	let mut v957: bool;
	let mut v1239: R<2>;
	let mut v1240: R<2>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<2>;
	let mut v1245: R<2>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: bool;
	let mut v959: R<2>;
	let mut v960: u64;
	let mut v961: u64;
	let mut v962: u32;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: bool;
	let mut v1250: R<2>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<2>;
	let mut v1257: R<1>;
	let mut v1258: R<1>;
	let mut v1259: bool;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v971: u64;
	let mut v972: R<2>;
	let mut v973: u64;
	let mut v974: u64;
	let mut v975: u32;
	let mut v976: u64;
	let mut v977: u64;
	let mut v978: R<2>;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v983: R<2>;
	let mut v1262: R<1>;
	let mut v1263: R<2>;
	let mut v1264: R<1>;
	let mut v1265: R<1>;
	let mut v1266: R<1>;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<1>;
	let mut v1270: R<1>;
	let mut v1271: R<1>;
	let mut v1272: R<1>;
	let mut v1273: R<1>;
	let mut v1274: R<2>;
	let mut v1275: R<1>;
	let mut v1276: R<1>;
	let mut v1277: R<2>;
	let mut v1278: R<2>;
	let mut v984: R<1>;
	let mut v985: bool;
	let mut v987: R<2>;
	let mut v989: bool;
	let mut v991: R<2>;
	let mut v992: u64;
	let mut v993: u64;
	let mut v994: u32;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: bool;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: u64;
	let mut v1004: R<2>;
	let mut v1005: u64;
	let mut v1006: u64;
	let mut v1007: u32;
	let mut v1008: u64;
	let mut v1009: u64;
	let mut v1010: R<2>;
	let mut v1011: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<2>;
	let mut v1016: R<1>;
	let mut v1017: bool;
	let mut v1019: R<2>;
	let mut v1021: bool;
	let mut v1023: R<2>;
	let mut v1024: u64;
	let mut v1025: u64;
	let mut v1026: u32;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: bool;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: u64;
	let mut v1036: R<2>;
	let mut v1037: u64;
	let mut v1038: u64;
	let mut v1039: u32;
	let mut v1040: u64;
	let mut v1041: u64;
	let mut v1042: R<2>;
	let mut v1043: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<2>;
	let mut v1048: R<1>;
	let mut v1049: bool;
	let mut v1051: R<2>;
	let mut v1053: bool;
	let mut v1055: R<2>;
	let mut v1056: u64;
	let mut v1057: u64;
	let mut v1058: u32;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: bool;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v1067: u64;
	let mut v1068: R<2>;
	let mut v1069: u64;
	let mut v1070: u64;
	let mut v1071: u32;
	let mut v1072: u64;
	let mut v1073: u64;
	let mut v1074: R<2>;
	let mut v1075: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<2>;
	let mut v1080: R<1>;
	let mut v1081: bool;
	let mut v1083: R<2>;
	let mut v1085: bool;
	let mut v1087: R<2>;
	let mut v1088: u64;
	let mut v1089: u64;
	let mut v1090: u32;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: bool;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1099: u64;
	let mut v1100: R<2>;
	let mut v1101: u64;
	let mut v1102: u64;
	let mut v1103: u32;
	let mut v1104: u64;
	let mut v1105: u64;
	let mut v1106: R<2>;
	let mut v1107: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<2>;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v1115: R<2>;
	let mut v1117: R<2>;
	v33 = (cx.tg as u64 + 8192);
	v4 = 1024u64;
	v54 = 256u32;
	v38 = 0u32;
	v93 = iota(cx.lid0);
	v47 = 0u64;
	v37 = 0u64;
	v39 = 0u32;
	v28 = 4u64;
	v42 = 32u32;
	v29 = 1u32;
	v30 = 2u32;
	v40 = 136u64;
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v41 = 8u64;
	v53 = 64u32;
	v32 = (cx.tg as u64 + 0);
	v45 = 124u64;
	v12 = 0u64;
	v31 = R([vdupq_n_u32(0); 1]);
	v55 = 72u64;
	v56 = 2147483648u32;
	v44 = 4294967295u32;
	v11 = 12u64;
	v3 = 1u64;
	v2 = 0u64;
	v1 = 2u64;
	v0 = 32u64;
	v48 = 16u64;
	v10 = 20u64;
	v50 = 24u64;
	v9 = 28u64;
	v43 = 32u64;
	v8 = 36u64;
	v34 = 40u64;
	v7 = 44u64;
	v51 = 48u64;
	v6 = 52u64;
	v52 = 56u64;
	v5 = 60u64;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v58 = (st.add(80) as *const u32).read_unaligned();
	v94 = (st.add(96) as *const R<2>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v175 = (st.add(608) as *const R<2>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	let h822 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
	let h856 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
	let h906 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
	let h938 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
	let h970 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
	let h1002 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
	let h1034 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
	let h1066 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
	let h1098 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
	let h882 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	'b3: {
		v492 = v33.wrapping_add(v4);
		v493 = (if true { AtomicU32::from_ptr((v492 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		v494 = (v493 < v54);
		if v494 {
			v775 = v493;
			break 'b3;
		} else {
			v775 = v54;
			break 'b3;
		}
	}
	(v777, v778, v779, v780, v781, v782, v783, v784, v785, v786, v787) = (v13, v93, splat64(v47 as u64), splat64(v47 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32));
	'l4: loop {
		'b9: {
			v788 = any(&v777);
			if v788 {
				v792 = clt_r(v778, splat(v775 as u32));
				v793 = v792;
				v794 = and_r(v777, v793);
				v795 = any(&v794);
				if v795 {
					v798 = cat_w(v778, R([vdupq_n_u32(0); 1]));
					v799 = mul64(v798, splat64(v28 as u64));
					v800 = add64(splat64(v33 as u64), v799);
					v801 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v794, v778), 4);
					v802 = R(core::array::from_fn(|r| vshlq_u32(v801.0[r], vdupq_n_s32(-5))));
					v803 = add_r(splat(v233 as u32), v802);
					(v806, v807, v808) = (v794, splat(v58 as u32), splat(v38 as u32));
					'l10: loop {
						'b15: {
							v809 = any(&v806);
							if v809 {
								v831 = sub_r(v807, v808);
								v832 = cgt_r(v831, splat(v29 as u32));
								v833 = v832;
								v834 = and_r(v806, v833);
								v835 = any(&v834);
								if v835 {
									v838 = add_r(v808, v807);
									v839 = R(core::array::from_fn(|r| vshlq_u32(v838.0[r], vdupq_n_s32(-1))));
									v840 = cat_w(v839, R([vdupq_n_u32(0); 1]));
									v841 = mul64(v840, splat64(v40 as u64));
									v842 = add64(splat64(v14 as u64), v841);
									v843 = add64(v842, splat64(v41 as u64));
									v844 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v834, v839), 136);
									v845 = R(core::array::from_fn(|r| vshlq_u32(v844.0[r], vdupq_n_s32(-5))));
									v846 = mul_r(splat(v30 as u32), v839);
									v847 = add_r(v845, v846);
									v848 = cle_r(v847, v803);
									v849 = v848;
									v850 = and_r(v834, v849);
									v851 = bic_r(v834, v849);
									v852 = bsl_r(v850, v839, v808);
									v853 = bsl_r(v851, v839, v807);
									(v806, v807, v808) = (v834, v853, v852);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v811 = cat_w(v808, R([vdupq_n_u32(0); 1]));
							v812 = mul64(v811, splat64(v40 as u64));
							v813 = add64(splat64(v14 as u64), v812);
							v814 = and_r(v801, splat(31));
							v815 = mul_r(v814, splat(v53 as u32));
							v816 = add_r(v815, v802);
							v817 = cat_w(v816, R([vdupq_n_u32(0); 1]));
							v818 = mul64(v817, splat64(v28 as u64));
							v819 = add64(splat64(v32 as u64), v818);
							v820 = add64(v813, splat64(v45 as u64));
							v821 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v794, v808), 136);
							v822 = h822;
							v823 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v794) as u64 * 80)) as *const u64).read_unaligned();
							v824 = v823.wrapping_add(v12);
							v825 = (((v824 as u64)) as *const u32).read_unaligned();
							v826 = ceq_r(splat(v825 as u32), v821);
							v827 = v826;
							v828 = and_r(v794, v827);
							v829 = any(&v828);
							if v829 {
								v856 = h856;
								v857 = (((cx.fp as u64 + 12032).wrapping_add(first(&v828) as u64 * 80)) as *const u64).read_unaligned();
								v858 = h822;
								v859 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v828) as u64 * 80)) as *const u64).read_unaligned();
								v860 = v859.wrapping_add(v28);
								v861 = (((v860 as u64)) as *const u32).read_unaligned();
								v862 = (v861 as u64);
								v863 = v857.wrapping_sub(v862);
								v864 = bsl_w(v828, splat64(v863 as u64), v779);
								(v867, v868) = (v828, v864);
								break 'b18;
							} else {
								(v867, v868) = (v31, v779);
								break 'b18;
							}
						}
						'b21: {
							v869 = bic_r(v794, v867);
							v870 = (v825 == v38);
							if v870 {
								v872 = bsl_w(v869, splat64(v12 as u64), v868);
								v876 = v872;
								break 'b21;
							} else {
								v874 = any(&v869);
								if v874 {
									'b31: {
										v895 = h822;
										v896 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v869) as u64 * 80)) as *const u64).read_unaligned();
										v897 = v896.wrapping_add(v41);
										v898 = (((v897 as u64)) as *const u32).read_unaligned();
										v899 = ceq_r(splat(v898 as u32), v821);
										v900 = v899;
										v901 = and_r(v869, v900);
										v902 = any(&v901);
										if v902 {
											v905 = add64(v94, splat64(v41 as u64));
											v906 = h906;
											v907 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v901) as u64 * 80)) as *const u64).read_unaligned();
											v908 = h822;
											v909 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v901) as u64 * 80)) as *const u64).read_unaligned();
											v910 = v909.wrapping_add(v11);
											v911 = (((v910 as u64)) as *const u32).read_unaligned();
											v912 = (v911 as u64);
											v913 = v907.wrapping_sub(v912);
											v914 = bsl_w(v901, splat64(v913 as u64), v868);
											v915 = orr_r(v867, v901);
											(v918, v919) = (v915, v914);
											break 'b31;
										} else {
											(v918, v919) = (v867, v868);
											break 'b31;
										}
									}
									v920 = bic_r(v869, v918);
									v921 = (v898 == v38);
									if v921 {
										v923 = bsl_w(v920, splat64(v12 as u64), v919);
										v876 = v923;
										break 'b21;
									} else {
										v925 = any(&v920);
										if v925 {
											'b53: {
												v927 = h822;
												v928 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v920) as u64 * 80)) as *const u64).read_unaligned();
												v929 = v928.wrapping_add(v48);
												v930 = (((v929 as u64)) as *const u32).read_unaligned();
												v931 = ceq_r(splat(v930 as u32), v821);
												v932 = v931;
												v933 = and_r(v920, v932);
												v934 = any(&v933);
												if v934 {
													v937 = add64(v94, splat64(v48 as u64));
													v938 = h938;
													v939 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v933) as u64 * 80)) as *const u64).read_unaligned();
													v940 = h822;
													v941 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v933) as u64 * 80)) as *const u64).read_unaligned();
													v942 = v941.wrapping_add(v10);
													v943 = (((v942 as u64)) as *const u32).read_unaligned();
													v944 = (v943 as u64);
													v945 = v939.wrapping_sub(v944);
													v946 = bsl_w(v933, splat64(v945 as u64), v919);
													v947 = orr_r(v918, v933);
													(v950, v951) = (v947, v946);
													break 'b53;
												} else {
													(v950, v951) = (v918, v919);
													break 'b53;
												}
											}
											v952 = bic_r(v920, v950);
											v953 = (v930 == v38);
											if v953 {
												v955 = bsl_w(v952, splat64(v12 as u64), v951);
												v876 = v955;
												break 'b21;
											} else {
												v957 = any(&v952);
												if v957 {
													'b68: {
														v959 = h822;
														v960 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v952) as u64 * 80)) as *const u64).read_unaligned();
														v961 = v960.wrapping_add(v50);
														v962 = (((v961 as u64)) as *const u32).read_unaligned();
														v963 = ceq_r(splat(v962 as u32), v821);
														v964 = v963;
														v965 = and_r(v952, v964);
														v966 = any(&v965);
														if v966 {
															v969 = add64(v94, splat64(v50 as u64));
															v970 = h970;
															v971 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v965) as u64 * 80)) as *const u64).read_unaligned();
															v972 = h822;
															v973 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v965) as u64 * 80)) as *const u64).read_unaligned();
															v974 = v973.wrapping_add(v9);
															v975 = (((v974 as u64)) as *const u32).read_unaligned();
															v976 = (v975 as u64);
															v977 = v971.wrapping_sub(v976);
															v978 = bsl_w(v965, splat64(v977 as u64), v951);
															v979 = orr_r(v950, v965);
															(v982, v983) = (v979, v978);
															break 'b68;
														} else {
															(v982, v983) = (v950, v951);
															break 'b68;
														}
													}
													v984 = bic_r(v952, v982);
													v985 = (v962 == v38);
													if v985 {
														v987 = bsl_w(v984, splat64(v12 as u64), v983);
														v876 = v987;
														break 'b21;
													} else {
														v989 = any(&v984);
														if v989 {
															'b75: {
																v991 = h822;
																v992 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v984) as u64 * 80)) as *const u64).read_unaligned();
																v993 = v992.wrapping_add(v43);
																v994 = (((v993 as u64)) as *const u32).read_unaligned();
																v995 = ceq_r(splat(v994 as u32), v821);
																v996 = v995;
																v997 = and_r(v984, v996);
																v998 = any(&v997);
																if v998 {
																	v1001 = add64(v94, splat64(v43 as u64));
																	v1002 = h1002;
																	v1003 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v997) as u64 * 80)) as *const u64).read_unaligned();
																	v1004 = h822;
																	v1005 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v997) as u64 * 80)) as *const u64).read_unaligned();
																	v1006 = v1005.wrapping_add(v8);
																	v1007 = (((v1006 as u64)) as *const u32).read_unaligned();
																	v1008 = (v1007 as u64);
																	v1009 = v1003.wrapping_sub(v1008);
																	v1010 = bsl_w(v997, splat64(v1009 as u64), v983);
																	v1011 = orr_r(v982, v997);
																	(v1014, v1015) = (v1011, v1010);
																	break 'b75;
																} else {
																	(v1014, v1015) = (v982, v983);
																	break 'b75;
																}
															}
															v1016 = bic_r(v984, v1014);
															v1017 = (v994 == v38);
															if v1017 {
																v1019 = bsl_w(v1016, splat64(v12 as u64), v1015);
																v876 = v1019;
																break 'b21;
															} else {
																v1021 = any(&v1016);
																if v1021 {
																	'b82: {
																		v1023 = h822;
																		v1024 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1016) as u64 * 80)) as *const u64).read_unaligned();
																		v1025 = v1024.wrapping_add(v34);
																		v1026 = (((v1025 as u64)) as *const u32).read_unaligned();
																		v1027 = ceq_r(splat(v1026 as u32), v821);
																		v1028 = v1027;
																		v1029 = and_r(v1016, v1028);
																		v1030 = any(&v1029);
																		if v1030 {
																			v1033 = add64(v94, splat64(v34 as u64));
																			v1034 = h1034;
																			v1035 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v1029) as u64 * 80)) as *const u64).read_unaligned();
																			v1036 = h822;
																			v1037 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1029) as u64 * 80)) as *const u64).read_unaligned();
																			v1038 = v1037.wrapping_add(v7);
																			v1039 = (((v1038 as u64)) as *const u32).read_unaligned();
																			v1040 = (v1039 as u64);
																			v1041 = v1035.wrapping_sub(v1040);
																			v1042 = bsl_w(v1029, splat64(v1041 as u64), v1015);
																			v1043 = orr_r(v1014, v1029);
																			(v1046, v1047) = (v1043, v1042);
																			break 'b82;
																		} else {
																			(v1046, v1047) = (v1014, v1015);
																			break 'b82;
																		}
																	}
																	v1048 = bic_r(v1016, v1046);
																	v1049 = (v1026 == v38);
																	if v1049 {
																		v1051 = bsl_w(v1048, splat64(v12 as u64), v1047);
																		v876 = v1051;
																		break 'b21;
																	} else {
																		v1053 = any(&v1048);
																		if v1053 {
																			'b89: {
																				v1055 = h822;
																				v1056 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1048) as u64 * 80)) as *const u64).read_unaligned();
																				v1057 = v1056.wrapping_add(v51);
																				v1058 = (((v1057 as u64)) as *const u32).read_unaligned();
																				v1059 = ceq_r(splat(v1058 as u32), v821);
																				v1060 = v1059;
																				v1061 = and_r(v1048, v1060);
																				v1062 = any(&v1061);
																				if v1062 {
																					v1065 = add64(v94, splat64(v51 as u64));
																					v1066 = h1066;
																					v1067 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v1061) as u64 * 80)) as *const u64).read_unaligned();
																					v1068 = h822;
																					v1069 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1061) as u64 * 80)) as *const u64).read_unaligned();
																					v1070 = v1069.wrapping_add(v6);
																					v1071 = (((v1070 as u64)) as *const u32).read_unaligned();
																					v1072 = (v1071 as u64);
																					v1073 = v1067.wrapping_sub(v1072);
																					v1074 = bsl_w(v1061, splat64(v1073 as u64), v1047);
																					v1075 = orr_r(v1046, v1061);
																					(v1078, v1079) = (v1075, v1074);
																					break 'b89;
																				} else {
																					(v1078, v1079) = (v1046, v1047);
																					break 'b89;
																				}
																			}
																			v1080 = bic_r(v1048, v1078);
																			v1081 = (v1058 == v38);
																			if v1081 {
																				v1083 = bsl_w(v1080, splat64(v12 as u64), v1079);
																				v876 = v1083;
																				break 'b21;
																			} else {
																				v1085 = any(&v1080);
																				if v1085 {
																					'b96: {
																						v1087 = h822;
																						v1088 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1080) as u64 * 80)) as *const u64).read_unaligned();
																						v1089 = v1088.wrapping_add(v52);
																						v1090 = (((v1089 as u64)) as *const u32).read_unaligned();
																						v1091 = ceq_r(splat(v1090 as u32), v821);
																						v1092 = v1091;
																						v1093 = and_r(v1080, v1092);
																						v1094 = any(&v1093);
																						if v1094 {
																							v1097 = add64(v94, splat64(v52 as u64));
																							v1098 = h1098;
																							v1099 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v1093) as u64 * 80)) as *const u64).read_unaligned();
																							v1100 = h822;
																							v1101 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1093) as u64 * 80)) as *const u64).read_unaligned();
																							v1102 = v1101.wrapping_add(v5);
																							v1103 = (((v1102 as u64)) as *const u32).read_unaligned();
																							v1104 = (v1103 as u64);
																							v1105 = v1099.wrapping_sub(v1104);
																							v1106 = bsl_w(v1093, splat64(v1105 as u64), v1079);
																							v1107 = orr_r(v1078, v1093);
																							(v1110, v1111) = (v1107, v1106);
																							break 'b96;
																						} else {
																							(v1110, v1111) = (v1078, v1079);
																							break 'b96;
																						}
																					}
																					v1112 = bic_r(v1080, v1110);
																					v1113 = (v1090 == v38);
																					if v1113 {
																						v1115 = bsl_w(v1112, splat64(v12 as u64), v1111);
																						v876 = v1115;
																						break 'b21;
																					} else {
																						v1117 = bsl_w(v1112, splat64(v12 as u64), v1111);
																						v876 = v1117;
																						break 'b21;
																					}
																				} else {
																					v876 = v1079;
																					break 'b21;
																				}
																			}
																		} else {
																			v876 = v1047;
																			break 'b21;
																		}
																	}
																} else {
																	v876 = v1015;
																	break 'b21;
																}
															}
														} else {
															v876 = v983;
															break 'b21;
														}
													}
												} else {
													v876 = v951;
													break 'b21;
												}
											}
										} else {
											v876 = v919;
											break 'b21;
										}
									}
								} else {
									v876 = v868;
									break 'b21;
								}
							}
						}
						'b30: {
							v877 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v794, v808), 136);
							v878 = cat_w(v877, R([vdupq_n_u32(0); 1]));
							v879 = add64(v876, v878);
							v880 = bsl_w(v794, v879, v780);
							v881 = add64(v94, splat64(v55 as u64));
							v882 = h882;
							v883 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v794) as u64 * 80)) as *const u64).read_unaligned();
							v884 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v794, v816), 4);
							v885 = (!v56);
							v886 = and_r(v884, splat(v885 as u32));
							v887 = ceq_r(v886, splat(v38 as u32));
							v888 = v887;
							v889 = and_r(v794, v888);
							v890 = (v44 as u64);
							v891 = bsl_w(v889, splat64(v890 as u64), v781);
							v892 = bic_r(v794, v889);
							v893 = any(&v892);
							if v893 {
								'b32: {
									v1119 = sub_r(v886, splat(v29 as u32));
									v1120 = (l64(v880)[first(&v892)] as u64);
									v1121 = eq64(v880, splat64(v1120 as u64));
									v1122 = v1121;
									v1123 = bic_r(v892, v1122);
									v1124 = (l64(v813)[first(&v892)] as u64);
									v1125 = eq64(v813, splat64(v1124 as u64));
									v1126 = v1125;
									v1127 = bic_r(v892, v1126);
									v1128 = orr_r(v1123, v1127);
									v1129 = any(&v1128);
									if v1129 {
										v1136 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v892, v880, v813, v883, v38, v1119);
										v1137 = bsl_w(v892, v1136, v782);
										v1142 = v1137;
										break 'b32;
									} else {
										v1139 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v892, v1120, v1124, v883, v38, v1119);
										v1140 = bsl_w(v892, v1139, v782);
										v1142 = v1140;
										break 'b32;
									}
								}
								v1143 = bsl_w(v892, v1142, v783);
								v1144 = and_r(v1143, splat64(v3 as u64));
								v1145 = eq64(v1144, splat64(v2 as u64));
								v1146 = v1145;
								v1147 = and_r(v892, v1146);
								v1148 = cat_w(v1119, R([vdupq_n_u32(0); 1]));
								v1149 = bsl_w(v1147, v1148, v891);
								v1150 = orr_r(v889, v1147);
								v1151 = bic_r(v892, v1150);
								v1152 = any(&v1151);
								if v1152 {
									v1154 = shr64(v1143, (v1 as u32) % 64);
									v1155 = lo::<1, 2>(v1154);
									v1156 = sub_r(v1155, splat(v29 as u32));
									v1157 = cge_r(v1156, v886);
									v1158 = v1157;
									v1159 = and_r(v1151, v1158);
									v1160 = bsl_w(v1159, splat64(v890 as u64), v1149);
									v1161 = orr_r(v1150, v1159);
									v1162 = bic_r(v1151, v1161);
									v1163 = any(&v1162);
									if v1163 {
										v1166 = sub_r(v886, v1155);
										v1167 = and_r(v1143, splat64(v1 as u64));
										v1168 = ne64(v1167, splat64(v2 as u64));
										v1169 = v1168;
										v1170 = and_r(v1162, v1169);
										v1171 = cat_w(v1166, R([vdupq_n_u32(0); 1]));
										v1172 = bsl_w(v1170, v1171, v1160);
										v1173 = orr_r(v1161, v1170);
										v1174 = bic_r(v1162, v1173);
										v1175 = ceq_r(v1166, splat(v38 as u32));
										v1176 = v1175;
										v1177 = and_r(v1174, v1176);
										v1178 = bsl_w(v1177, splat64(v890 as u64), v1172);
										v1179 = orr_r(v1173, v1177);
										v1180 = bic_r(v1174, v1179);
										v1181 = v3.wrapping_shl(v0 as u32);
										v1182 = orr_r(splat64(v1181 as u64), v1171);
										v1183 = bsl_w(v1180, v1182, v1178);
										(v1132, v1133, v1134) = (v1183, v1142, v1143);
										break 'b30;
									} else {
										(v1132, v1133, v1134) = (v1160, v1142, v1143);
										break 'b30;
									}
								} else {
									(v1132, v1133, v1134) = (v1149, v1142, v1143);
									break 'b30;
								}
							} else {
								(v1132, v1133, v1134) = (v891, v782, v783);
								break 'b30;
							}
						}
						(v1186, v1187, v1188, v1189, v1190) = (v794, v1132, v784, v785, v786);
						'l33: loop {
							'b46: {
								v1191 = any(&v1186);
								if v1191 {
									v1197 = v3.wrapping_shl(v0 as u32);
									v1198 = and_r(v1187, splat64(v1197 as u64));
									v1199 = ne64(v1198, splat64(v2 as u64));
									v1200 = v1199;
									v1201 = and_r(v1186, v1200);
									v1202 = any(&v1201);
									if v1202 {
										'b56: {
											v1205 = lo::<1, 2>(v1187);
											v1206 = ceq_r(v1205, splat(v38 as u32));
											v1207 = v1206;
											v1208 = and_r(v1201, v1207);
											v1209 = bsl_w(v1208, splat64(v890 as u64), v1188);
											v1210 = bic_r(v1201, v1208);
											v1211 = any(&v1210);
											if v1211 {
												'b59: {
													v1214 = sub_r(v1205, splat(v29 as u32));
													v1215 = (l64(v880)[first(&v1210)] as u64);
													v1216 = eq64(v880, splat64(v1215 as u64));
													v1217 = v1216;
													v1218 = bic_r(v1210, v1217);
													v1219 = (l64(v813)[first(&v1210)] as u64);
													v1220 = eq64(v813, splat64(v1219 as u64));
													v1221 = v1220;
													v1222 = bic_r(v1210, v1221);
													v1223 = orr_r(v1218, v1222);
													v1224 = any(&v1223);
													if v1224 {
														v1232 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1210, v880, v813, v883, v38, v1214);
														v1233 = bsl_w(v1210, v1232, v1189);
														v1238 = v1233;
														break 'b59;
													} else {
														v1235 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1210, v1215, v1219, v883, v38, v1214);
														v1236 = bsl_w(v1210, v1235, v1189);
														v1238 = v1236;
														break 'b59;
													}
												}
												v1239 = bsl_w(v1210, v1238, v1190);
												v1240 = and_r(v1239, splat64(v3 as u64));
												v1241 = eq64(v1240, splat64(v2 as u64));
												v1242 = v1241;
												v1243 = and_r(v1210, v1242);
												v1244 = cat_w(v1214, R([vdupq_n_u32(0); 1]));
												v1245 = bsl_w(v1243, v1244, v1209);
												v1246 = orr_r(v1208, v1243);
												v1247 = bic_r(v1210, v1246);
												v1248 = any(&v1247);
												if v1248 {
													v1250 = shr64(v1239, (v1 as u32) % 64);
													v1251 = lo::<1, 2>(v1250);
													v1252 = sub_r(v1251, splat(v29 as u32));
													v1253 = cge_r(v1252, v1205);
													v1254 = v1253;
													v1255 = and_r(v1247, v1254);
													v1256 = bsl_w(v1255, splat64(v890 as u64), v1245);
													v1257 = orr_r(v1246, v1255);
													v1258 = bic_r(v1247, v1257);
													v1259 = any(&v1258);
													if v1259 {
														v1262 = sub_r(v1205, v1251);
														v1263 = and_r(v1239, splat64(v1 as u64));
														v1264 = ne64(v1263, splat64(v2 as u64));
														v1265 = v1264;
														v1266 = and_r(v1258, v1265);
														v1267 = cat_w(v1262, R([vdupq_n_u32(0); 1]));
														v1268 = bsl_w(v1266, v1267, v1256);
														v1269 = orr_r(v1257, v1266);
														v1270 = bic_r(v1258, v1269);
														v1271 = ceq_r(v1262, splat(v38 as u32));
														v1272 = v1271;
														v1273 = and_r(v1270, v1272);
														v1274 = bsl_w(v1273, splat64(v890 as u64), v1268);
														v1275 = orr_r(v1269, v1273);
														v1276 = bic_r(v1270, v1275);
														v1277 = orr_r(splat64(v1197 as u64), v1267);
														v1278 = bsl_w(v1276, v1277, v1274);
														(v1227, v1228, v1229) = (v1278, v1238, v1239);
														break 'b56;
													} else {
														(v1227, v1228, v1229) = (v1256, v1238, v1239);
														break 'b56;
													}
												} else {
													(v1227, v1228, v1229) = (v1245, v1238, v1239);
													break 'b56;
												}
											} else {
												(v1227, v1228, v1229) = (v1209, v1189, v1190);
												break 'b56;
											}
										}
										v1230 = bsl_w(v1201, v1227, v1187);
										(v1186, v1187, v1188, v1189, v1190) = (v1201, v1230, v1227, v1228, v1229);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1193 = lo::<1, 2>(v1187);
							v1194 = bsl_r(v794, v1193, v787);
							{ let i = words1(v816); stj_u32(v794, v1194, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v795 {
								v1281 = add_r(v778, splat(v53 as u32));
								v1282 = bsl_r(v794, v1281, v778);
								(v777, v778, v779, v780, v781, v782, v783, v784, v785, v786, v787) = (v794, v1282, v876, v880, v1132, v1133, v1134, v1188, v1189, v1190, v1194);
								continue 'l4;
							} else {
								break 'b9;
							}
						}
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(352) as *mut R<1>).write_unaligned(v151);
		(st.add(416) as *mut R<1>).write_unaligned(v156);
		(st.add(864) as *mut u32).write_unaligned(v233);
		(st.add(880) as *mut bool).write_unaligned(v530);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(790, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v233: u32;
	let mut v530: bool;
	let mut v38: u32;
	let mut v1285: u32;
	v38 = 0u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	v1285 = v38;
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(352) as *mut R<1>).write_unaligned(v151);
	(st.add(416) as *mut R<1>).write_unaligned(v156);
	(st.add(864) as *mut u32).write_unaligned(v233);
	(st.add(880) as *mut bool).write_unaligned(v530);
	(st.add(896) as *mut u32).write_unaligned(v1285);
	return 4;
}

/// `label_parents`'s region 4 (Join(221)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v233: u32;
	let mut v530: bool;
	let mut v1285: u32;
	let mut v38: u32;
	let mut v53: u32;
	let mut v93: R<1>;
	let mut v28: u64;
	let mut v32: u64;
	let mut v44: u32;
	let mut v56: u32;
	let mut v42: u32;
	let mut v29: u32;
	let mut v1291: u32;
	let mut v1292: u32;
	let mut v1293: R<1>;
	let mut v1294: R<2>;
	let mut v1295: R<2>;
	let mut v1296: R<2>;
	let mut v1297: R<1>;
	let mut v1298: R<1>;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1305: bool;
	let mut v1310: u32;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1313: R<1>;
	let mut v1314: R<1>;
	let mut v1315: u32;
	let mut v1316: R<1>;
	let mut v1317: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1320: bool;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v1326: R<1>;
	let mut v1327: R<1>;
	let mut v1328: R<2>;
	let mut v1329: R<2>;
	let mut v1330: R<2>;
	let mut v1331: R<1>;
	let mut v1335: u32;
	let mut v1338: bool;
	v38 = 0u32;
	v53 = 64u32;
	v93 = iota(cx.lid0);
	v28 = 4u64;
	v32 = (cx.tg as u64 + 0);
	v44 = 4294967295u32;
	v56 = 2147483648u32;
	v42 = 32u32;
	v29 = 1u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	v1285 = (st.add(896) as *const u32).read_unaligned();
	'b4: {
		if v530 {
			v1291 = v38;
			'l3: loop {
				'b11: {
					v1292 = v1291.wrapping_mul(v53);
					v1293 = add_r(splat(v1292 as u32), v93);
					v1294 = cat_w(v1293, R([vdupq_n_u32(0); 1]));
					v1295 = mul64(v1294, splat64(v28 as u64));
					v1296 = add64(splat64(v32 as u64), v1295);
					v1297 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v13, v1293), 4);
					v1298 = ceq_r(v1297, splat(v44 as u32));
					v1299 = and_r(v1297, splat(v56 as u32));
					v1300 = ceq_r(v1299, splat(v38 as u32));
					v1301 = orr_r(v1298, v1300);
					v1302 = v1301;
					v1303 = and_r(v13, v1302);
					v1304 = bic_r(v13, v1303);
					v1305 = any(&v1304);
					if v1305 {
						v1310 = (!v56);
						v1311 = and_r(v1297, splat(v1310 as u32));
						v1312 = R(core::array::from_fn(|r| vshlq_u32(v1311.0[r], vdupq_n_s32(-5))));
						v1313 = add_r(v151, v1312);
						v1314 = cge_r(v1313, splat(v233 as u32));
						v1315 = v233.wrapping_add(v53);
						v1316 = clt_r(v1313, splat(v1315 as u32));
						v1317 = and_r(v1314, v1316);
						v1318 = v1317;
						v1319 = and_r(v1304, v1318);
						v1320 = any(&v1319);
						if v1320 {
							v1324 = and_r(v1311, splat(31));
							v1325 = mul_r(v1324, splat(v53 as u32));
							v1326 = sub_r(v1313, splat(v233 as u32));
							v1327 = add_r(v1325, v1326);
							v1328 = cat_w(v1327, R([vdupq_n_u32(0); 1]));
							v1329 = mul64(v1328, splat64(v28 as u64));
							v1330 = add64(splat64(v32 as u64), v1329);
							v1331 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1319, v1327), 4);
							stj_u32(v1319, v1331, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v1292 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v530 {
					v1335 = v1291.wrapping_add(v29);
					if v530 {
						v1338 = (v1335 < v42);
						if v1338 {
							v1291 = v1335;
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
	if v530 {
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(352) as *mut R<1>).write_unaligned(v151);
		(st.add(416) as *mut R<1>).write_unaligned(v156);
		(st.add(864) as *mut u32).write_unaligned(v233);
		(st.add(880) as *mut bool).write_unaligned(v530);
		(st.add(896) as *mut u32).write_unaligned(v1285);
		return 5;
	} else {
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(352) as *mut R<1>).write_unaligned(v151);
		(st.add(416) as *mut R<1>).write_unaligned(v156);
		(st.add(864) as *mut u32).write_unaligned(v233);
		(st.add(880) as *mut bool).write_unaligned(v530);
		(st.add(896) as *mut u32).write_unaligned(v1285);
		return 6;
	}
}

/// `label_parents`'s region 5 (Split(1343, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p5(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v233: u32;
	let mut v530: bool;
	let mut v1285: u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	v1285 = (st.add(896) as *const u32).read_unaligned();
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(352) as *mut R<1>).write_unaligned(v151);
	(st.add(416) as *mut R<1>).write_unaligned(v156);
	(st.add(864) as *mut u32).write_unaligned(v233);
	(st.add(880) as *mut bool).write_unaligned(v530);
	(st.add(896) as *mut u32).write_unaligned(v1285);
	return 6;
}

/// `label_parents`'s region 6 (Join(240)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v233: u32;
	let mut v530: bool;
	let mut v1285: u32;
	let mut v29: u32;
	let mut v49: u32;
	let mut v38: u32;
	let mut v91: R<1>;
	let mut v42: u32;
	let mut v28: u64;
	let mut v15: u64;
	let mut v53: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v1347: u32;
	let mut v1350: bool;
	let mut v1287: R<1>;
	let mut v1288: R<1>;
	let mut v1289: bool;
	let mut v1357: u32;
	let mut v1358: R<1>;
	let mut v1359: R<1>;
	let mut v1360: R<2>;
	let mut v1361: R<2>;
	let mut v1362: R<2>;
	let mut v1363: u32;
	let mut v1364: R<1>;
	let mut v1365: R<2>;
	let mut v1366: R<2>;
	let mut v1367: R<2>;
	let mut v1368: R<1>;
	let mut v1373: u32;
	let mut v1376: bool;
	v29 = 1u32;
	v49 = 3u32;
	v38 = 0u32;
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v42 = 32u32;
	v28 = 4u64;
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v53 = 64u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	v1285 = (st.add(896) as *const u32).read_unaligned();
	'b5: {
		if v530 {
			v1347 = v1285.wrapping_add(v29);
			if v530 {
				v1350 = (v1347 < v49);
				if v1350 {
					v1285 = v1347;
					(st.add(16) as *mut R<1>).write_unaligned(v13);
					(st.add(352) as *mut R<1>).write_unaligned(v151);
					(st.add(416) as *mut R<1>).write_unaligned(v156);
					(st.add(864) as *mut u32).write_unaligned(v233);
					(st.add(880) as *mut bool).write_unaligned(v530);
					(st.add(896) as *mut u32).write_unaligned(v1285);
					return 4;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v1287 = v156;
	v1288 = and_r(v13, v1287);
	v1289 = any(&v1288);
	if v1289 {
		if v1289 {
			v1357 = v38;
			'l12: loop {
				v1358 = mul_r(v91, splat(v42 as u32));
				v1359 = add_r(v1358, splat(v1357 as u32));
				v1360 = cat_w(v1359, R([vdupq_n_u32(0); 1]));
				v1361 = mul64(v1360, splat64(v28 as u64));
				v1362 = add64(splat64(v15 as u64), v1361);
				v1363 = v1357.wrapping_mul(v53);
				v1364 = add_r(splat(v1363 as u32), v93);
				v1365 = cat_w(v1364, R([vdupq_n_u32(0); 1]));
				v1366 = mul64(v1365, splat64(v28 as u64));
				v1367 = add64(splat64(v32 as u64), v1366);
				v1368 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1288, v1364), 4);
				{ let i = words1(v1359); stj_u32(v1288, v1368, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v1289 {
					v1373 = v1357.wrapping_add(v29);
					if v1289 {
						v1376 = (v1373 < v42);
						if v1376 {
							v1357 = v1373;
							continue 'l12;
						} else {
							return 4294967295;
						}
					} else {
						return 4294967295;
					}
				} else {
					return 4294967295;
				}
			}
		} else {
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `label_parents`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_label_parents_p0(cx, k, st),
		1 => b0_label_parents_p1(cx, k, st),
		2 => b0_label_parents_p2(cx, k, st),
		3 => b0_label_parents_p3(cx, k, st),
		4 => b0_label_parents_p4(cx, k, st),
		5 => b0_label_parents_p5(cx, k, st),
		6 => b0_label_parents_p6(cx, k, st),
		_ => 4294967295,
	}
}

/// `label_parents`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f0(cx: Cx, st: *mut u8) -> u32 {
	let mut v0: u64;
	let mut v1: u64;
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
	let mut v13: R<1>;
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
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u32;
	let mut v61: bool;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v135: bool;
	let mut v81: u32;
	let mut v82: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u64;
	let mut v219: R<1>;
	let mut v220: u64;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v226: bool;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u32;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v237: R<2>;
	let mut v238: u64;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v461: u64;
	let mut v462: R<1>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: u64;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u64;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v467: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: R<2>;
	let mut v267: bool;
	let mut v269: R<2>;
	let mut v270: u64;
	let mut v271: u64;
	let mut v272: u32;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v287: u64;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v297: R<2>;
	let mut v299: bool;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v303: u64;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: u64;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v316: u64;
	let mut v317: u32;
	let mut v318: u64;
	let mut v319: u64;
	let mut v320: R<2>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v329: R<2>;
	let mut v331: bool;
	let mut v333: R<2>;
	let mut v334: u64;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: u64;
	let mut v346: R<2>;
	let mut v347: u64;
	let mut v348: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v351: u64;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v361: R<2>;
	let mut v363: bool;
	let mut v365: R<2>;
	let mut v366: u64;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: u64;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v380: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v393: R<2>;
	let mut v395: bool;
	let mut v397: R<2>;
	let mut v398: u64;
	let mut v399: u64;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: u64;
	let mut v410: R<2>;
	let mut v411: u64;
	let mut v412: u64;
	let mut v413: u32;
	let mut v414: u64;
	let mut v415: u64;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v425: R<2>;
	let mut v427: bool;
	let mut v429: R<2>;
	let mut v430: u64;
	let mut v431: u64;
	let mut v432: u32;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: u64;
	let mut v442: R<2>;
	let mut v443: u64;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v447: u64;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v457: R<2>;
	let mut v459: R<2>;
	'b5: {
		v0 = 32u64;
		v1 = 2u64;
		v2 = 0u64;
		v3 = 1u64;
		v4 = 1024u64;
		v5 = 60u64;
		v6 = 52u64;
		v7 = 44u64;
		v8 = 36u64;
		v9 = 28u64;
		v10 = 20u64;
		v11 = 12u64;
		v12 = 0u64;
		v13 = R([vdupq_n_u32(u32::MAX); 1]);
		v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as u64);
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v28 = 4u64;
		v29 = 1u32;
		v30 = 2u32;
		v31 = R([vdupq_n_u32(0); 1]);
		v32 = (cx.tg as u64 + 0);
		v33 = (cx.tg as u64 + 8192);
		v34 = 40u64;
		v35 = 136u64;
		v36 = 63u64;
		v37 = 0u64;
		v38 = 0u32;
		v39 = 0u32;
		v40 = 136u64;
		v41 = 8u64;
		v42 = 32u32;
		v43 = 32u64;
		v44 = 4294967295u32;
		v45 = 124u64;
		v46 = 64u64;
		v47 = 0u64;
		v48 = 16u64;
		v49 = 3u32;
		v50 = 24u64;
		v51 = 48u64;
		v52 = 56u64;
		v53 = 64u32;
		v54 = 256u32;
		v55 = 72u64;
		v56 = 2147483648u32;
		v57 = v16.wrapping_add(v34);
		v58 = (((v57 as u64)) as *const u32).read_unaligned();
		v59 = v16.wrapping_add(v43);
		v60 = (((v59 as u64)) as *const u32).read_unaligned();
		v61 = (v26 != 0);
		if v61 {
			v63 = (if (v38 as usize) < 3 { cx.l.group[(v38 as usize)] } else { 0 }) as u32;
			v64 = (v27 as u64);
			v65 = v64.wrapping_mul(v28);
			v66 = v26.wrapping_add(v65);
			v67 = (((v66 as u64)) as *const u32).read_unaligned();
			v68 = (v63 >= v67);
			if v68 {
				return 4294967295;
			} else {
				v72 = (if (v29 as usize) < 3 { cx.l.group[(v29 as usize)] } else { 0 }) as u32;
				v73 = v27.wrapping_add(v29);
				v74 = (v73 as u64);
				v75 = v74.wrapping_mul(v28);
				v76 = v26.wrapping_add(v75);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v72 >= v77);
				if v78 {
					return 4294967295;
				} else {
					v81 = (if (v30 as usize) < 3 { cx.l.group[(v30 as usize)] } else { 0 }) as u32;
					v82 = v27.wrapping_add(v30);
					v83 = (v82 as u64);
					v84 = v83.wrapping_mul(v28);
					v85 = v26.wrapping_add(v84);
					v86 = (((v85 as u64)) as *const u32).read_unaligned();
					v87 = (v81 >= v86);
					if v87 {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v92 = (if (v38 as usize) < 3 { cx.l.group[(v38 as usize)] } else { 0 }) as u32;
	v93 = iota(cx.lid0);
	v94 = r64(core::array::from_fn(|j| cx.fp as u64 + 12032 + j as u64 * 80));
	v95 = r64(core::array::from_fn(|j| cx.fp as u64 + 29440 + j as u64 * 72));
	{ let i = words1(iota(0)); stjf_u64(splat64(v17 as u64), |j| (((cx.fp as u64 + 29440)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v97 = r64(core::array::from_fn(|j| cx.fp as u64 + 29448 + j as u64 * 72));
	{ let i = words1(iota(0)); stjf_u64(splat64(v18 as u64), |j| (((cx.fp as u64 + 29448)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v99 = r64(core::array::from_fn(|j| cx.fp as u64 + 29456 + j as u64 * 72));
	{ let i = words1(iota(0)); stjf_u64(splat64(v19 as u64), |j| (((cx.fp as u64 + 29456)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v101 = r64(core::array::from_fn(|j| cx.fp as u64 + 29464 + j as u64 * 72));
	{ let i = words1(iota(0)); stjf_u64(splat64(v20 as u64), |j| (((cx.fp as u64 + 29464)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v103 = r64(core::array::from_fn(|j| cx.fp as u64 + 29472 + j as u64 * 72));
	{ let i = words1(iota(0)); stjf_u64(splat64(v21 as u64), |j| (((cx.fp as u64 + 29472)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v105 = r64(core::array::from_fn(|j| cx.fp as u64 + 29480 + j as u64 * 72));
	{ let i = words1(iota(0)); stjf_u64(splat64(v22 as u64), |j| (((cx.fp as u64 + 29480)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v107 = r64(core::array::from_fn(|j| cx.fp as u64 + 29488 + j as u64 * 72));
	{ let i = words1(iota(0)); stjf_u64(splat64(v23 as u64), |j| (((cx.fp as u64 + 29488)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v109 = r64(core::array::from_fn(|j| cx.fp as u64 + 29496 + j as u64 * 72));
	{ let i = words1(iota(0)); stjf_u64(splat64(v24 as u64), |j| (((cx.fp as u64 + 29496)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v111 = r64(core::array::from_fn(|j| cx.fp as u64 + 29504 + j as u64 * 72));
	{ let i = words1(iota(0)); stjf_u64(splat64(v25 as u64), |j| (((cx.fp as u64 + 29504)).wrapping_add(i[j] as u64 * 72)) as *mut u8); }
	v113 = r64(core::array::from_fn(|j| cx.fp as u64 + 31744 + j as u64 * 72));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 31744).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 29440).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v115 = r64(core::array::from_fn(|j| cx.fp as u64 + 17152 + j as u64 * 72));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 17152).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 31744).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v117 = r64(core::array::from_fn(|j| cx.fp as u64 + 27136 + j as u64 * 72));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 27136).wrapping_add(i[j] as u64 * 72)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 17152).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v119 = r64(core::array::from_fn(|j| cx.fp as u64 + 29952 + j as u64 * 80));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 29952).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 27136).wrapping_add(i[j] as u64 * 72)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 72); } } }
	v121 = r64(core::array::from_fn(|j| cx.fp as u64 + 30024 + j as u64 * 80));
	v122 = (v58 as u64);
	v123 = v122.wrapping_mul(v35);
	v124 = v123.wrapping_add(v36);
	v125 = (!v36);
	v126 = (v124 & v125);
	v127 = (v126 as u64);
	v128 = v14.wrapping_add(v127);
	{ let i = words1(iota(0)); stjf_u64(splat64(v128 as u64), |j| (((cx.fp as u64 + 30024)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v130 = r64(core::array::from_fn(|j| cx.fp as u64 + 32768 + j as u64 * 80));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 32768).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 29952).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	v132 = r64(core::array::from_fn(|j| cx.fp as u64 + 14592 + j as u64 * 80));
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 14592).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 32768).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	{ let t = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 12032).wrapping_add(i[j] as u64 * 80)) }; let f = { let i = words1(iota(0)); core::array::from_fn::<u64, 16, _>(|j| (cx.fp as u64 + 14592).wrapping_add(i[j] as u64 * 80)) }; let b = bits(&v13); for j in 0..16 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 80); } } }
	v135 = (v58 == v38);
	if v135 {
		return 4294967295;
	} else {
		(v139, v140, v141) = (v13, splat(v58 as u32), splat(v38 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v184 = sub_r(v140, v141);
					v185 = cgt_r(v184, splat(v29 as u32));
					v186 = v185;
					v187 = and_r(v139, v186);
					v188 = any(&v187);
					if v188 {
						v191 = add_r(v141, v140);
						v192 = R(core::array::from_fn(|r| vshlq_u32(v191.0[r], vdupq_n_s32(-1))));
						v193 = cat_w(v192, R([vdupq_n_u32(0); 1]));
						v194 = mul64(v193, splat64(v40 as u64));
						v195 = add64(splat64(v14 as u64), v194);
						v196 = add64(v195, splat64(v41 as u64));
						v197 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v187, v192), 136);
						v198 = R(core::array::from_fn(|r| vshlq_u32(v197.0[r], vdupq_n_s32(-5))));
						v199 = mul_r(splat(v30 as u32), v192);
						v200 = add_r(v198, v199);
						v201 = cle_r(v200, v91);
						v202 = v201;
						v203 = and_r(v187, v202);
						v204 = bic_r(v187, v202);
						v205 = bsl_r(v203, v192, v141);
						v206 = bsl_r(v204, v192, v140);
						(v139, v140, v141) = (v187, v206, v205);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v144 = cat_w(v141, R([vdupq_n_u32(0); 1]));
				v145 = mul64(v144, splat64(v40 as u64));
				v146 = add64(splat64(v14 as u64), v145);
				v147 = add64(v146, splat64(v41 as u64));
				v148 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v149 = R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-5))));
				v150 = mul_r(splat(v30 as u32), v141);
				v151 = add_r(v149, v150);
				v152 = add64(v146, splat64(v28 as u64));
				v153 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(4u64)) as *const u8, v141, 136);
				v154 = sub_r(v91, v151);
				v155 = cge_r(v91, v151);
				v156 = clt_r(v91, splat(v60 as u32));
				v157 = and_r(v155, v156);
				v158 = mul_r(v154, splat(v42 as u32));
				v159 = clt_r(v158, v153);
				v160 = and_r(v157, v159);
				v161 = ceq_r(v160, R([vdupq_n_u32(0); 1]));
				v162 = v161;
				v163 = bic_r(v13, v162);
				v164 = add_r(v158, splat(v42 as u32));
				v165 = cle_r(v164, v153);
				v166 = v165;
				v167 = bic_r(v163, v166);
				v168 = sub_r(v153, v158);
				v169 = R(core::array::from_fn(|r| vshlq_u32(splat(v29 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v168.0[r], vdupq_n_u32(31))))));
				v170 = sub_r(v169, splat(v29 as u32));
				v171 = bsl_r(v167, v170, splat(v44 as u32));
				v172 = bsl_r(v163, v171, splat(v38 as u32));
				v173 = add64(v146, splat64(v45 as u64));
				v174 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, v141, 136);
				v175 = add64(v94, splat64(v46 as u64));
				v176 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v177 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v13) as u64 * 80)) as *const u64).read_unaligned();
				v178 = v177.wrapping_add(v12);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = ceq_r(splat(v179 as u32), v174);
				v181 = v180;
				v182 = any(&v181);
				if v182 {
					v209 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
					v210 = (((cx.fp as u64 + 12032).wrapping_add(first(&v181) as u64 * 80)) as *const u64).read_unaligned();
					v211 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
					v212 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v181) as u64 * 80)) as *const u64).read_unaligned();
					v213 = v212.wrapping_add(v28);
					v214 = (((v213 as u64)) as *const u32).read_unaligned();
					v215 = (v214 as u64);
					v216 = v210.wrapping_sub(v215);
					(v219, v220) = (v181, v216);
					break 'b20;
				} else {
					(v219, v220) = (v31, v47);
					break 'b20;
				}
			}
			'b23: {
				v221 = bic_r(v13, v219);
				v222 = (v179 == v38);
				if v222 {
					v224 = bsl_w(v221, splat64(v12 as u64), splat64(v220 as u64));
					v228 = v224;
					break 'b23;
				} else {
					v226 = any(&v221);
					if v226 {
						'b31: {
							v237 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
							v238 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v221) as u64 * 80)) as *const u64).read_unaligned();
							v239 = v238.wrapping_add(v41);
							v240 = (((v239 as u64)) as *const u32).read_unaligned();
							v241 = ceq_r(splat(v240 as u32), v174);
							v242 = v241;
							v243 = and_r(v221, v242);
							v244 = any(&v243);
							if v244 {
								v247 = add64(v94, splat64(v41 as u64));
								v248 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
								v249 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v243) as u64 * 80)) as *const u64).read_unaligned();
								v250 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v251 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v243) as u64 * 80)) as *const u64).read_unaligned();
								v252 = v251.wrapping_add(v11);
								v253 = (((v252 as u64)) as *const u32).read_unaligned();
								v254 = (v253 as u64);
								v255 = v249.wrapping_sub(v254);
								v256 = bsl_w(v243, splat64(v255 as u64), splat64(v220 as u64));
								v257 = orr_r(v219, v243);
								(v260, v261) = (v257, v256);
								break 'b31;
							} else {
								(v260, v261) = (v219, splat64(v220 as u64));
								break 'b31;
							}
						}
						v262 = bic_r(v221, v260);
						v263 = (v240 == v38);
						if v263 {
							v265 = bsl_w(v262, splat64(v12 as u64), v261);
							v228 = v265;
							break 'b23;
						} else {
							v267 = any(&v262);
							if v267 {
								'b38: {
									v269 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v270 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v262) as u64 * 80)) as *const u64).read_unaligned();
									v271 = v270.wrapping_add(v48);
									v272 = (((v271 as u64)) as *const u32).read_unaligned();
									v273 = ceq_r(splat(v272 as u32), v174);
									v274 = v273;
									v275 = and_r(v262, v274);
									v276 = any(&v275);
									if v276 {
										v279 = add64(v94, splat64(v48 as u64));
										v280 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
										v281 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v275) as u64 * 80)) as *const u64).read_unaligned();
										v282 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v283 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v275) as u64 * 80)) as *const u64).read_unaligned();
										v284 = v283.wrapping_add(v10);
										v285 = (((v284 as u64)) as *const u32).read_unaligned();
										v286 = (v285 as u64);
										v287 = v281.wrapping_sub(v286);
										v288 = bsl_w(v275, splat64(v287 as u64), v261);
										v289 = orr_r(v260, v275);
										(v292, v293) = (v289, v288);
										break 'b38;
									} else {
										(v292, v293) = (v260, v261);
										break 'b38;
									}
								}
								v294 = bic_r(v262, v292);
								v295 = (v272 == v38);
								if v295 {
									v297 = bsl_w(v294, splat64(v12 as u64), v293);
									v228 = v297;
									break 'b23;
								} else {
									v299 = any(&v294);
									if v299 {
										'b45: {
											v301 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v302 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v294) as u64 * 80)) as *const u64).read_unaligned();
											v303 = v302.wrapping_add(v50);
											v304 = (((v303 as u64)) as *const u32).read_unaligned();
											v305 = ceq_r(splat(v304 as u32), v174);
											v306 = v305;
											v307 = and_r(v294, v306);
											v308 = any(&v307);
											if v308 {
												v311 = add64(v94, splat64(v50 as u64));
												v312 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
												v313 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v307) as u64 * 80)) as *const u64).read_unaligned();
												v314 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v315 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v307) as u64 * 80)) as *const u64).read_unaligned();
												v316 = v315.wrapping_add(v9);
												v317 = (((v316 as u64)) as *const u32).read_unaligned();
												v318 = (v317 as u64);
												v319 = v313.wrapping_sub(v318);
												v320 = bsl_w(v307, splat64(v319 as u64), v293);
												v321 = orr_r(v292, v307);
												(v324, v325) = (v321, v320);
												break 'b45;
											} else {
												(v324, v325) = (v292, v293);
												break 'b45;
											}
										}
										v326 = bic_r(v294, v324);
										v327 = (v304 == v38);
										if v327 {
											v329 = bsl_w(v326, splat64(v12 as u64), v325);
											v228 = v329;
											break 'b23;
										} else {
											v331 = any(&v326);
											if v331 {
												'b52: {
													v333 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v334 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v326) as u64 * 80)) as *const u64).read_unaligned();
													v335 = v334.wrapping_add(v43);
													v336 = (((v335 as u64)) as *const u32).read_unaligned();
													v337 = ceq_r(splat(v336 as u32), v174);
													v338 = v337;
													v339 = and_r(v326, v338);
													v340 = any(&v339);
													if v340 {
														v343 = add64(v94, splat64(v43 as u64));
														v344 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
														v345 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v339) as u64 * 80)) as *const u64).read_unaligned();
														v346 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v347 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v339) as u64 * 80)) as *const u64).read_unaligned();
														v348 = v347.wrapping_add(v8);
														v349 = (((v348 as u64)) as *const u32).read_unaligned();
														v350 = (v349 as u64);
														v351 = v345.wrapping_sub(v350);
														v352 = bsl_w(v339, splat64(v351 as u64), v325);
														v353 = orr_r(v324, v339);
														(v356, v357) = (v353, v352);
														break 'b52;
													} else {
														(v356, v357) = (v324, v325);
														break 'b52;
													}
												}
												v358 = bic_r(v326, v356);
												v359 = (v336 == v38);
												if v359 {
													v361 = bsl_w(v358, splat64(v12 as u64), v357);
													v228 = v361;
													break 'b23;
												} else {
													v363 = any(&v358);
													if v363 {
														'b59: {
															v365 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v366 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v358) as u64 * 80)) as *const u64).read_unaligned();
															v367 = v366.wrapping_add(v34);
															v368 = (((v367 as u64)) as *const u32).read_unaligned();
															v369 = ceq_r(splat(v368 as u32), v174);
															v370 = v369;
															v371 = and_r(v358, v370);
															v372 = any(&v371);
															if v372 {
																v375 = add64(v94, splat64(v34 as u64));
																v376 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
																v377 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v371) as u64 * 80)) as *const u64).read_unaligned();
																v378 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v379 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v371) as u64 * 80)) as *const u64).read_unaligned();
																v380 = v379.wrapping_add(v7);
																v381 = (((v380 as u64)) as *const u32).read_unaligned();
																v382 = (v381 as u64);
																v383 = v377.wrapping_sub(v382);
																v384 = bsl_w(v371, splat64(v383 as u64), v357);
																v385 = orr_r(v356, v371);
																(v388, v389) = (v385, v384);
																break 'b59;
															} else {
																(v388, v389) = (v356, v357);
																break 'b59;
															}
														}
														v390 = bic_r(v358, v388);
														v391 = (v368 == v38);
														if v391 {
															v393 = bsl_w(v390, splat64(v12 as u64), v389);
															v228 = v393;
															break 'b23;
														} else {
															v395 = any(&v390);
															if v395 {
																'b66: {
																	v397 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v398 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v390) as u64 * 80)) as *const u64).read_unaligned();
																	v399 = v398.wrapping_add(v51);
																	v400 = (((v399 as u64)) as *const u32).read_unaligned();
																	v401 = ceq_r(splat(v400 as u32), v174);
																	v402 = v401;
																	v403 = and_r(v390, v402);
																	v404 = any(&v403);
																	if v404 {
																		v407 = add64(v94, splat64(v51 as u64));
																		v408 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
																		v409 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v403) as u64 * 80)) as *const u64).read_unaligned();
																		v410 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v411 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v403) as u64 * 80)) as *const u64).read_unaligned();
																		v412 = v411.wrapping_add(v6);
																		v413 = (((v412 as u64)) as *const u32).read_unaligned();
																		v414 = (v413 as u64);
																		v415 = v409.wrapping_sub(v414);
																		v416 = bsl_w(v403, splat64(v415 as u64), v389);
																		v417 = orr_r(v388, v403);
																		(v420, v421) = (v417, v416);
																		break 'b66;
																	} else {
																		(v420, v421) = (v388, v389);
																		break 'b66;
																	}
																}
																v422 = bic_r(v390, v420);
																v423 = (v400 == v38);
																if v423 {
																	v425 = bsl_w(v422, splat64(v12 as u64), v421);
																	v228 = v425;
																	break 'b23;
																} else {
																	v427 = any(&v422);
																	if v427 {
																		'b73: {
																			v429 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v430 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v422) as u64 * 80)) as *const u64).read_unaligned();
																			v431 = v430.wrapping_add(v52);
																			v432 = (((v431 as u64)) as *const u32).read_unaligned();
																			v433 = ceq_r(splat(v432 as u32), v174);
																			v434 = v433;
																			v435 = and_r(v422, v434);
																			v436 = any(&v435);
																			if v436 {
																				v439 = add64(v94, splat64(v52 as u64));
																				v440 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
																				v441 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v435) as u64 * 80)) as *const u64).read_unaligned();
																				v442 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v443 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v435) as u64 * 80)) as *const u64).read_unaligned();
																				v444 = v443.wrapping_add(v5);
																				v445 = (((v444 as u64)) as *const u32).read_unaligned();
																				v446 = (v445 as u64);
																				v447 = v441.wrapping_sub(v446);
																				v448 = bsl_w(v435, splat64(v447 as u64), v421);
																				v449 = orr_r(v420, v435);
																				(v452, v453) = (v449, v448);
																				break 'b73;
																			} else {
																				(v452, v453) = (v420, v421);
																				break 'b73;
																			}
																		}
																		v454 = bic_r(v422, v452);
																		v455 = (v432 == v38);
																		if v455 {
																			v457 = bsl_w(v454, splat64(v12 as u64), v453);
																			v228 = v457;
																			break 'b23;
																		} else {
																			v459 = bsl_w(v454, splat64(v12 as u64), v453);
																			v228 = v459;
																			break 'b23;
																		}
																	} else {
																		v228 = v421;
																		break 'b23;
																	}
																}
															} else {
																v228 = v389;
																break 'b23;
															}
														}
													} else {
														v228 = v357;
														break 'b23;
													}
												}
											} else {
												v228 = v325;
												break 'b23;
											}
										}
									} else {
										v228 = v293;
										break 'b23;
									}
								}
							} else {
								v228 = v261;
								break 'b23;
							}
						}
					} else {
						v228 = splat64(v220 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v229 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, v141, 136);
				v230 = cat_w(v229, R([vdupq_n_u32(0); 1]));
				v231 = add64(v228, v230);
				v232 = v92.wrapping_mul(v53);
				v233 = ceq_r(v93, splat(v38 as u32));
				v234 = v233;
				v235 = any(&v234);
				if v235 {
					v461 = v33.wrapping_add(v4);
					{ let a = [(v461 as u64); 16]; let xs = words1(splat(v38 as u32)); let ys = [0; 16]; let b = bits(&v234); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(912) as *mut u32).write_unaligned(v58);
			(st.add(928) as *mut R<2>).write_unaligned(v94);
			(st.add(1056) as *mut R<2>).write_unaligned(v146);
			(st.add(1184) as *mut R<1>).write_unaligned(v151);
			(st.add(1248) as *mut R<1>).write_unaligned(v156);
			(st.add(1312) as *mut R<1>).write_unaligned(v158);
			(st.add(1376) as *mut R<1>).write_unaligned(v172);
			(st.add(1440) as *mut R<2>).write_unaligned(v175);
			(st.add(1568) as *mut R<2>).write_unaligned(v231);
			(st.add(1696) as *mut u32).write_unaligned(v232);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(465, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v146: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v172: R<1>;
	let mut v175: R<2>;
	let mut v231: R<2>;
	let mut v232: u32;
	let mut v38: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v29: u32;
	let mut v55: u64;
	let mut v44: u32;
	let mut v53: u32;
	let mut v93: R<1>;
	let mut v28: u64;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v42: u32;
	let mut v30: u32;
	let mut v56: u32;
	let mut v33: u64;
	let mut v4: u64;
	let mut v54: u32;
	let mut v3: u64;
	let mut v2: u64;
	let mut v1: u64;
	let mut v0: u64;
	let mut v467: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: u64;
	let mut v491: R<1>;
	let mut v492: u64;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: u64;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v531: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v516: u32;
	let mut v517: R<1>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v522: u32;
	let mut v523: bool;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: u32;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v760: u64;
	let mut v761: u32;
	let mut v762: bool;
	let mut v566: u64;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v584: bool;
	let mut v586: R<2>;
	let mut v587: u64;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: u64;
	let mut v592: R<2>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v597: R<1>;
	let mut v598: u64;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: u64;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v620: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v664: R<1>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v669: bool;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v674: u64;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: u64;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<2>;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v691: R<1>;
	let mut v692: u64;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: u64;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v715: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v707: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: bool;
	let mut v727: R<2>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<2>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v739: R<1>;
	let mut v740: R<2>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<2>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	v38 = 0u32;
	v37 = 0u64;
	v39 = 0u32;
	v29 = 1u32;
	v55 = 72u64;
	v44 = 4294967295u32;
	v53 = 64u32;
	v93 = iota(cx.lid0);
	v28 = 4u64;
	v32 = (cx.tg as u64 + 0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v42 = 32u32;
	v30 = 2u32;
	v56 = 2147483648u32;
	v33 = (cx.tg as u64 + 8192);
	v4 = 1024u64;
	v54 = 256u32;
	v3 = 1u64;
	v2 = 0u64;
	v1 = 2u64;
	v0 = 32u64;
	v58 = (st.add(912) as *const u32).read_unaligned();
	v94 = (st.add(928) as *const R<2>).read_unaligned();
	v146 = (st.add(1056) as *const R<2>).read_unaligned();
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v158 = (st.add(1312) as *const R<1>).read_unaligned();
	v172 = (st.add(1376) as *const R<1>).read_unaligned();
	v175 = (st.add(1440) as *const R<2>).read_unaligned();
	v231 = (st.add(1568) as *const R<2>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	let h489 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	(v467, v468, v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (v38, splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32), splat(v39 as u32), splat(v39 as u32), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64));
	'l1: loop {
		'b6: {
			v479 = add_r(v158, splat(v467 as u32));
			v480 = R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((v467 as u32) % 32) as i32)))));
			v481 = and_r(v480, splat(v29 as u32));
			v482 = cne_r(v481, splat(v38 as u32));
			v483 = cgt_r(v479, splat(v38 as u32));
			v484 = and_r(v482, v483);
			v485 = v484;
			v486 = any(&v485);
			if v486 {
				'b7: {
					v488 = add64(v94, splat64(v55 as u64));
					v489 = h489;
					v490 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v485) as u64 * 80)) as *const u64).read_unaligned();
					v491 = sub_r(v479, splat(v29 as u32));
					v492 = (l64(v231)[first(&v485)] as u64);
					v493 = eq64(v231, splat64(v492 as u64));
					v494 = v493;
					v495 = bic_r(v485, v494);
					v496 = (l64(v146)[first(&v485)] as u64);
					v497 = eq64(v146, splat64(v496 as u64));
					v498 = v497;
					v499 = bic_r(v485, v498);
					v500 = orr_r(v495, v499);
					v501 = any(&v500);
					if v501 {
						v525 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v485, v231, v146, v490, v38, v491);
						v526 = bsl_w(v485, v525, v468);
						v531 = v526;
						break 'b7;
					} else {
						v528 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v485, v492, v496, v490, v38, v491);
						v529 = bsl_w(v485, v528, v468);
						v531 = v529;
						break 'b7;
					}
				}
				v532 = bsl_w(v485, v531, v469);
				v533 = lo::<1, 2>(v532);
				v534 = and_r(v533, splat(v29 as u32));
				v535 = ceq_r(v534, splat(v38 as u32));
				v536 = v535;
				v537 = and_r(v485, v536);
				v538 = bic_r(v485, v536);
				v539 = bsl_r(v537, v491, v470);
				v540 = and_r(v533, splat(v30 as u32));
				v541 = cne_r(v540, splat(v38 as u32));
				v542 = v541;
				v543 = and_r(v538, v542);
				v544 = bic_r(v538, v542);
				v545 = R(core::array::from_fn(|r| vshlq_u32(v533.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32)))));
				v546 = sub_r(v479, v545);
				v547 = bsl_r(v543, v546, v471);
				v548 = orr_r(splat(v56 as u32), v546);
				v549 = bsl_r(v544, v548, v547);
				v550 = bsl_r(v538, v549, v539);
				v551 = bsl_r(v485, v550, splat(v44 as u32));
				v552 = and_r(v551, splat(v56 as u32));
				v553 = cne_r(v552, splat(v38 as u32));
				v554 = v553;
				v555 = and_r(v485, v554);
				v556 = (!v56);
				v557 = and_r(v551, splat(v556 as u32));
				v558 = R(core::array::from_fn(|r| vshlq_u32(v557.0[r], vdupq_n_s32(-5))));
				v559 = add_r(v151, v558);
				v560 = clt_r(v559, splat(v232 as u32));
				v561 = and_r(v553, v560);
				v562 = v561;
				v563 = and_r(v485, v562);
				v564 = any(&v563);
				if v564 {
					'b14: {
						v566 = v33.wrapping_add(v4);
						v567 = { let b = bits(&v563); let x = (v29 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v566 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v568 = bsl_r(v563, v567, v472);
						v569 = clt_r(v568, splat(v54 as u32));
						v570 = v569;
						v571 = and_r(v563, v570);
						v572 = bic_r(v563, v570);
						v573 = any(&v571);
						if v573 {
							v576 = cat_w(v568, R([vdupq_n_u32(0); 1]));
							v577 = mul64(v576, splat64(v28 as u64));
							v578 = add64(splat64(v33 as u64), v577);
							v579 = mul_r(v93, splat(v42 as u32));
							v580 = add_r(v579, splat(v467 as u32));
							{ let i = words1(v568); stj_u32(v571, v580, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v584 = any(&v572);
					if v584 {
						'b21: {
							v586 = h489;
							v587 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v572) as u64 * 80)) as *const u64).read_unaligned();
							v588 = ceq_r(v557, splat(v38 as u32));
							v589 = v588;
							v590 = and_r(v572, v589);
							v591 = (v44 as u64);
							v592 = bsl_w(v590, splat64(v591 as u64), v473);
							v593 = bic_r(v572, v590);
							v594 = any(&v593);
							if v594 {
								'b22: {
									v597 = sub_r(v557, splat(v29 as u32));
									v598 = (l64(v231)[first(&v593)] as u64);
									v599 = eq64(v231, splat64(v598 as u64));
									v600 = v599;
									v601 = bic_r(v593, v600);
									v602 = (l64(v146)[first(&v593)] as u64);
									v603 = eq64(v146, splat64(v602 as u64));
									v604 = v603;
									v605 = bic_r(v593, v604);
									v606 = orr_r(v601, v605);
									v607 = any(&v606);
									if v607 {
										v614 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v593, v231, v146, v587, v38, v597);
										v615 = bsl_w(v593, v614, v474);
										v620 = v615;
										break 'b22;
									} else {
										v617 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v593, v598, v602, v587, v38, v597);
										v618 = bsl_w(v593, v617, v474);
										v620 = v618;
										break 'b22;
									}
								}
								v621 = bsl_w(v593, v620, v475);
								v622 = and_r(v621, splat64(v3 as u64));
								v623 = eq64(v622, splat64(v2 as u64));
								v624 = v623;
								v625 = and_r(v593, v624);
								v626 = cat_w(v597, R([vdupq_n_u32(0); 1]));
								v627 = bsl_w(v625, v626, v592);
								v628 = orr_r(v590, v625);
								v629 = bic_r(v593, v628);
								v630 = any(&v629);
								if v630 {
									v632 = shr64(v621, (v1 as u32) % 64);
									v633 = lo::<1, 2>(v632);
									v634 = sub_r(v633, splat(v29 as u32));
									v635 = cge_r(v634, v557);
									v636 = v635;
									v637 = and_r(v629, v636);
									v638 = bsl_w(v637, splat64(v591 as u64), v627);
									v639 = orr_r(v628, v637);
									v640 = bic_r(v629, v639);
									v641 = any(&v640);
									if v641 {
										v644 = sub_r(v557, v633);
										v645 = and_r(v621, splat64(v1 as u64));
										v646 = ne64(v645, splat64(v2 as u64));
										v647 = v646;
										v648 = and_r(v640, v647);
										v649 = cat_w(v644, R([vdupq_n_u32(0); 1]));
										v650 = bsl_w(v648, v649, v638);
										v651 = orr_r(v639, v648);
										v652 = bic_r(v640, v651);
										v653 = ceq_r(v644, splat(v38 as u32));
										v654 = v653;
										v655 = and_r(v652, v654);
										v656 = bsl_w(v655, splat64(v591 as u64), v650);
										v657 = orr_r(v651, v655);
										v658 = bic_r(v652, v657);
										v659 = v3.wrapping_shl(v0 as u32);
										v660 = orr_r(splat64(v659 as u64), v649);
										v661 = bsl_w(v658, v660, v656);
										(v610, v611, v612) = (v661, v620, v621);
										break 'b21;
									} else {
										(v610, v611, v612) = (v638, v620, v621);
										break 'b21;
									}
								} else {
									(v610, v611, v612) = (v627, v620, v621);
									break 'b21;
								}
							} else {
								(v610, v611, v612) = (v592, v474, v475);
								break 'b21;
							}
						}
						(v664, v665, v666, v667, v668) = (v572, v610, v476, v477, v478);
						'l23: loop {
							'b32: {
								v669 = any(&v664);
								if v669 {
									v674 = v3.wrapping_shl(v0 as u32);
									v675 = and_r(v665, splat64(v674 as u64));
									v676 = ne64(v675, splat64(v2 as u64));
									v677 = v676;
									v678 = and_r(v664, v677);
									v679 = any(&v678);
									if v679 {
										'b37: {
											v682 = lo::<1, 2>(v665);
											v683 = ceq_r(v682, splat(v38 as u32));
											v684 = v683;
											v685 = and_r(v678, v684);
											v686 = bsl_w(v685, splat64(v591 as u64), v666);
											v687 = bic_r(v678, v685);
											v688 = any(&v687);
											if v688 {
												'b38: {
													v691 = sub_r(v682, splat(v29 as u32));
													v692 = (l64(v231)[first(&v687)] as u64);
													v693 = eq64(v231, splat64(v692 as u64));
													v694 = v693;
													v695 = bic_r(v687, v694);
													v696 = (l64(v146)[first(&v687)] as u64);
													v697 = eq64(v146, splat64(v696 as u64));
													v698 = v697;
													v699 = bic_r(v687, v698);
													v700 = orr_r(v695, v699);
													v701 = any(&v700);
													if v701 {
														v709 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v687, v231, v146, v587, v38, v691);
														v710 = bsl_w(v687, v709, v667);
														v715 = v710;
														break 'b38;
													} else {
														v712 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v687, v692, v696, v587, v38, v691);
														v713 = bsl_w(v687, v712, v667);
														v715 = v713;
														break 'b38;
													}
												}
												v716 = bsl_w(v687, v715, v668);
												v717 = and_r(v716, splat64(v3 as u64));
												v718 = eq64(v717, splat64(v2 as u64));
												v719 = v718;
												v720 = and_r(v687, v719);
												v721 = cat_w(v691, R([vdupq_n_u32(0); 1]));
												v722 = bsl_w(v720, v721, v686);
												v723 = orr_r(v685, v720);
												v724 = bic_r(v687, v723);
												v725 = any(&v724);
												if v725 {
													v727 = shr64(v716, (v1 as u32) % 64);
													v728 = lo::<1, 2>(v727);
													v729 = sub_r(v728, splat(v29 as u32));
													v730 = cge_r(v729, v682);
													v731 = v730;
													v732 = and_r(v724, v731);
													v733 = bsl_w(v732, splat64(v591 as u64), v722);
													v734 = orr_r(v723, v732);
													v735 = bic_r(v724, v734);
													v736 = any(&v735);
													if v736 {
														v739 = sub_r(v682, v728);
														v740 = and_r(v716, splat64(v1 as u64));
														v741 = ne64(v740, splat64(v2 as u64));
														v742 = v741;
														v743 = and_r(v735, v742);
														v744 = cat_w(v739, R([vdupq_n_u32(0); 1]));
														v745 = bsl_w(v743, v744, v733);
														v746 = orr_r(v734, v743);
														v747 = bic_r(v735, v746);
														v748 = ceq_r(v739, splat(v38 as u32));
														v749 = v748;
														v750 = and_r(v747, v749);
														v751 = bsl_w(v750, splat64(v591 as u64), v745);
														v752 = orr_r(v746, v750);
														v753 = bic_r(v747, v752);
														v754 = orr_r(splat64(v674 as u64), v744);
														v755 = bsl_w(v753, v754, v751);
														(v704, v705, v706) = (v755, v715, v716);
														break 'b37;
													} else {
														(v704, v705, v706) = (v733, v715, v716);
														break 'b37;
													}
												} else {
													(v704, v705, v706) = (v722, v715, v716);
													break 'b37;
												}
											} else {
												(v704, v705, v706) = (v686, v667, v668);
												break 'b37;
											}
										}
										v707 = bsl_w(v678, v704, v665);
										(v664, v665, v666, v667, v668) = (v678, v707, v704, v705, v706);
										continue 'l23;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							v671 = lo::<1, 2>(v665);
							v672 = bsl_r(v572, v671, v551);
							(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515) = (v672, v531, v532, v550, v549, v568, v610, v611, v612, v666, v667, v668);
							break 'b6;
						}
					} else {
						(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515) = (v551, v531, v532, v550, v549, v568, v473, v474, v475, v476, v477, v478);
						break 'b6;
					}
				} else {
					(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515) = (v551, v531, v532, v550, v549, v472, v473, v474, v475, v476, v477, v478);
					break 'b6;
				}
			} else {
				(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515) = (splat(v44 as u32), v468, v469, v470, v471, v472, v473, v474, v475, v476, v477, v478);
				break 'b6;
			}
		}
		v516 = v467.wrapping_mul(v53);
		v517 = add_r(splat(v516 as u32), v93);
		v518 = cat_w(v517, R([vdupq_n_u32(0); 1]));
		v519 = mul64(v518, splat64(v28 as u64));
		v520 = add64(splat64(v32 as u64), v519);
		{ let v = v504; for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v516 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
		v522 = v467.wrapping_add(v29);
		v523 = (v522 < v42);
		if v523 {
			(v467, v468, v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (v522, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515);
			continue 'l1;
		} else {
			(st.add(912) as *mut u32).write_unaligned(v58);
			(st.add(928) as *mut R<2>).write_unaligned(v94);
			(st.add(1184) as *mut R<1>).write_unaligned(v151);
			(st.add(1248) as *mut R<1>).write_unaligned(v156);
			(st.add(1440) as *mut R<2>).write_unaligned(v175);
			(st.add(1696) as *mut u32).write_unaligned(v232);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(759, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v175: R<2>;
	let mut v232: u32;
	let mut v33: u64;
	let mut v4: u64;
	let mut v13: R<1>;
	let mut v54: u32;
	let mut v38: u32;
	let mut v93: R<1>;
	let mut v47: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v28: u64;
	let mut v42: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v40: u64;
	let mut v14: u64;
	let mut v41: u64;
	let mut v53: u32;
	let mut v32: u64;
	let mut v45: u64;
	let mut v12: u64;
	let mut v31: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v44: u32;
	let mut v11: u64;
	let mut v3: u64;
	let mut v2: u64;
	let mut v1: u64;
	let mut v0: u64;
	let mut v48: u64;
	let mut v10: u64;
	let mut v50: u64;
	let mut v9: u64;
	let mut v43: u64;
	let mut v8: u64;
	let mut v34: u64;
	let mut v7: u64;
	let mut v51: u64;
	let mut v6: u64;
	let mut v52: u64;
	let mut v5: u64;
	let mut v760: u64;
	let mut v761: u32;
	let mut v762: bool;
	let mut v766: u32;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v1276: u32;
	let mut v800: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<1>;
	let mut v813: R<2>;
	let mut v814: u64;
	let mut v815: u64;
	let mut v816: u32;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v847: R<2>;
	let mut v848: u64;
	let mut v849: R<2>;
	let mut v850: u64;
	let mut v851: u64;
	let mut v852: u32;
	let mut v853: u64;
	let mut v854: u64;
	let mut v855: R<2>;
	let mut v858: R<1>;
	let mut v859: R<2>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v863: R<2>;
	let mut v867: R<2>;
	let mut v865: bool;
	let mut v868: R<1>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: u64;
	let mut v875: R<1>;
	let mut v876: u32;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: u64;
	let mut v882: R<2>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v886: R<2>;
	let mut v887: u64;
	let mut v888: u64;
	let mut v889: u32;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v1110: R<1>;
	let mut v1111: u64;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: u64;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: bool;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: u64;
	let mut v899: R<2>;
	let mut v900: u64;
	let mut v901: u64;
	let mut v902: u32;
	let mut v903: u64;
	let mut v904: u64;
	let mut v905: R<2>;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v910: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1133: R<2>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1177: R<1>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v911: R<1>;
	let mut v912: bool;
	let mut v1134: R<2>;
	let mut v1135: R<2>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1143: bool;
	let mut v1182: bool;
	let mut v914: R<2>;
	let mut v916: bool;
	let mut v1145: R<2>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<2>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: bool;
	let mut v1188: u64;
	let mut v1189: R<2>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: bool;
	let mut v918: R<2>;
	let mut v919: u64;
	let mut v920: u64;
	let mut v921: u32;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v1157: R<1>;
	let mut v1158: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<2>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: u64;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: R<2>;
	let mut v1201: R<1>;
	let mut v1202: bool;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v930: u64;
	let mut v931: R<2>;
	let mut v932: u64;
	let mut v933: u64;
	let mut v934: u32;
	let mut v935: u64;
	let mut v936: u64;
	let mut v937: R<2>;
	let mut v938: R<1>;
	let mut v941: R<1>;
	let mut v942: R<2>;
	let mut v1205: R<1>;
	let mut v1206: u64;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1210: u64;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: bool;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1220: R<2>;
	let mut v1272: R<1>;
	let mut v1273: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1229: R<2>;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1221: R<2>;
	let mut v946: R<2>;
	let mut v948: bool;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1232: R<1>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: bool;
	let mut v950: R<2>;
	let mut v951: u64;
	let mut v952: u64;
	let mut v953: u32;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v1241: R<2>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<2>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1250: bool;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: u64;
	let mut v963: R<2>;
	let mut v964: u64;
	let mut v965: u64;
	let mut v966: u32;
	let mut v967: u64;
	let mut v968: u64;
	let mut v969: R<2>;
	let mut v970: R<1>;
	let mut v973: R<1>;
	let mut v974: R<2>;
	let mut v1253: R<1>;
	let mut v1254: R<2>;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1265: R<2>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v975: R<1>;
	let mut v976: bool;
	let mut v978: R<2>;
	let mut v980: bool;
	let mut v982: R<2>;
	let mut v983: u64;
	let mut v984: u64;
	let mut v985: u32;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: bool;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: u64;
	let mut v995: R<2>;
	let mut v996: u64;
	let mut v997: u64;
	let mut v998: u32;
	let mut v999: u64;
	let mut v1000: u64;
	let mut v1001: R<2>;
	let mut v1002: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<2>;
	let mut v1007: R<1>;
	let mut v1008: bool;
	let mut v1010: R<2>;
	let mut v1012: bool;
	let mut v1014: R<2>;
	let mut v1015: u64;
	let mut v1016: u64;
	let mut v1017: u32;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: u64;
	let mut v1027: R<2>;
	let mut v1028: u64;
	let mut v1029: u64;
	let mut v1030: u32;
	let mut v1031: u64;
	let mut v1032: u64;
	let mut v1033: R<2>;
	let mut v1034: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<2>;
	let mut v1039: R<1>;
	let mut v1040: bool;
	let mut v1042: R<2>;
	let mut v1044: bool;
	let mut v1046: R<2>;
	let mut v1047: u64;
	let mut v1048: u64;
	let mut v1049: u32;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: bool;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: u64;
	let mut v1059: R<2>;
	let mut v1060: u64;
	let mut v1061: u64;
	let mut v1062: u32;
	let mut v1063: u64;
	let mut v1064: u64;
	let mut v1065: R<2>;
	let mut v1066: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<2>;
	let mut v1071: R<1>;
	let mut v1072: bool;
	let mut v1074: R<2>;
	let mut v1076: bool;
	let mut v1078: R<2>;
	let mut v1079: u64;
	let mut v1080: u64;
	let mut v1081: u32;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: bool;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1090: u64;
	let mut v1091: R<2>;
	let mut v1092: u64;
	let mut v1093: u64;
	let mut v1094: u32;
	let mut v1095: u64;
	let mut v1096: u64;
	let mut v1097: R<2>;
	let mut v1098: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<2>;
	let mut v1103: R<1>;
	let mut v1104: bool;
	let mut v1106: R<2>;
	let mut v1108: R<2>;
	v33 = (cx.tg as u64 + 8192);
	v4 = 1024u64;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v54 = 256u32;
	v38 = 0u32;
	v93 = iota(cx.lid0);
	v47 = 0u64;
	v37 = 0u64;
	v39 = 0u32;
	v28 = 4u64;
	v42 = 32u32;
	v29 = 1u32;
	v30 = 2u32;
	v40 = 136u64;
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v41 = 8u64;
	v53 = 64u32;
	v32 = (cx.tg as u64 + 0);
	v45 = 124u64;
	v12 = 0u64;
	v31 = R([vdupq_n_u32(0); 1]);
	v55 = 72u64;
	v56 = 2147483648u32;
	v44 = 4294967295u32;
	v11 = 12u64;
	v3 = 1u64;
	v2 = 0u64;
	v1 = 2u64;
	v0 = 32u64;
	v48 = 16u64;
	v10 = 20u64;
	v50 = 24u64;
	v9 = 28u64;
	v43 = 32u64;
	v8 = 36u64;
	v34 = 40u64;
	v7 = 44u64;
	v51 = 48u64;
	v6 = 52u64;
	v52 = 56u64;
	v5 = 60u64;
	v58 = (st.add(912) as *const u32).read_unaligned();
	v94 = (st.add(928) as *const R<2>).read_unaligned();
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v175 = (st.add(1440) as *const R<2>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	let h813 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
	let h847 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
	let h897 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
	let h929 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
	let h961 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
	let h993 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
	let h1025 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
	let h1057 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
	let h1089 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
	let h873 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	'b3: {
		v760 = v33.wrapping_add(v4);
		v761 = (if true { AtomicU32::from_ptr((v760 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		v762 = (v761 < v54);
		if v762 {
			v766 = v761;
			break 'b3;
		} else {
			v766 = v54;
			break 'b3;
		}
	}
	(v768, v769, v770, v771, v772, v773, v774, v775, v776, v777, v778) = (v13, v93, splat64(v47 as u64), splat64(v47 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32));
	'l4: loop {
		'b9: {
			v779 = any(&v768);
			if v779 {
				v783 = clt_r(v769, splat(v766 as u32));
				v784 = v783;
				v785 = and_r(v768, v784);
				v786 = any(&v785);
				if v786 {
					v789 = cat_w(v769, R([vdupq_n_u32(0); 1]));
					v790 = mul64(v789, splat64(v28 as u64));
					v791 = add64(splat64(v33 as u64), v790);
					v792 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v785, v769), 4);
					v793 = R(core::array::from_fn(|r| vshlq_u32(v792.0[r], vdupq_n_s32(-5))));
					v794 = add_r(splat(v232 as u32), v793);
					(v797, v798, v799) = (v785, splat(v58 as u32), splat(v38 as u32));
					'l10: loop {
						'b15: {
							v800 = any(&v797);
							if v800 {
								v822 = sub_r(v798, v799);
								v823 = cgt_r(v822, splat(v29 as u32));
								v824 = v823;
								v825 = and_r(v797, v824);
								v826 = any(&v825);
								if v826 {
									v829 = add_r(v799, v798);
									v830 = R(core::array::from_fn(|r| vshlq_u32(v829.0[r], vdupq_n_s32(-1))));
									v831 = cat_w(v830, R([vdupq_n_u32(0); 1]));
									v832 = mul64(v831, splat64(v40 as u64));
									v833 = add64(splat64(v14 as u64), v832);
									v834 = add64(v833, splat64(v41 as u64));
									v835 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v825, v830), 136);
									v836 = R(core::array::from_fn(|r| vshlq_u32(v835.0[r], vdupq_n_s32(-5))));
									v837 = mul_r(splat(v30 as u32), v830);
									v838 = add_r(v836, v837);
									v839 = cle_r(v838, v794);
									v840 = v839;
									v841 = and_r(v825, v840);
									v842 = bic_r(v825, v840);
									v843 = bsl_r(v841, v830, v799);
									v844 = bsl_r(v842, v830, v798);
									(v797, v798, v799) = (v825, v844, v843);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v802 = cat_w(v799, R([vdupq_n_u32(0); 1]));
							v803 = mul64(v802, splat64(v40 as u64));
							v804 = add64(splat64(v14 as u64), v803);
							v805 = and_r(v792, splat(31));
							v806 = mul_r(v805, splat(v53 as u32));
							v807 = add_r(v806, v793);
							v808 = cat_w(v807, R([vdupq_n_u32(0); 1]));
							v809 = mul64(v808, splat64(v28 as u64));
							v810 = add64(splat64(v32 as u64), v809);
							v811 = add64(v804, splat64(v45 as u64));
							v812 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v785, v799), 136);
							v813 = h813;
							v814 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v785) as u64 * 80)) as *const u64).read_unaligned();
							v815 = v814.wrapping_add(v12);
							v816 = (((v815 as u64)) as *const u32).read_unaligned();
							v817 = ceq_r(splat(v816 as u32), v812);
							v818 = v817;
							v819 = and_r(v785, v818);
							v820 = any(&v819);
							if v820 {
								v847 = h847;
								v848 = (((cx.fp as u64 + 12032).wrapping_add(first(&v819) as u64 * 80)) as *const u64).read_unaligned();
								v849 = h813;
								v850 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v819) as u64 * 80)) as *const u64).read_unaligned();
								v851 = v850.wrapping_add(v28);
								v852 = (((v851 as u64)) as *const u32).read_unaligned();
								v853 = (v852 as u64);
								v854 = v848.wrapping_sub(v853);
								v855 = bsl_w(v819, splat64(v854 as u64), v770);
								(v858, v859) = (v819, v855);
								break 'b18;
							} else {
								(v858, v859) = (v31, v770);
								break 'b18;
							}
						}
						'b21: {
							v860 = bic_r(v785, v858);
							v861 = (v816 == v38);
							if v861 {
								v863 = bsl_w(v860, splat64(v12 as u64), v859);
								v867 = v863;
								break 'b21;
							} else {
								v865 = any(&v860);
								if v865 {
									'b31: {
										v886 = h813;
										v887 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v860) as u64 * 80)) as *const u64).read_unaligned();
										v888 = v887.wrapping_add(v41);
										v889 = (((v888 as u64)) as *const u32).read_unaligned();
										v890 = ceq_r(splat(v889 as u32), v812);
										v891 = v890;
										v892 = and_r(v860, v891);
										v893 = any(&v892);
										if v893 {
											v896 = add64(v94, splat64(v41 as u64));
											v897 = h897;
											v898 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v892) as u64 * 80)) as *const u64).read_unaligned();
											v899 = h813;
											v900 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v892) as u64 * 80)) as *const u64).read_unaligned();
											v901 = v900.wrapping_add(v11);
											v902 = (((v901 as u64)) as *const u32).read_unaligned();
											v903 = (v902 as u64);
											v904 = v898.wrapping_sub(v903);
											v905 = bsl_w(v892, splat64(v904 as u64), v859);
											v906 = orr_r(v858, v892);
											(v909, v910) = (v906, v905);
											break 'b31;
										} else {
											(v909, v910) = (v858, v859);
											break 'b31;
										}
									}
									v911 = bic_r(v860, v909);
									v912 = (v889 == v38);
									if v912 {
										v914 = bsl_w(v911, splat64(v12 as u64), v910);
										v867 = v914;
										break 'b21;
									} else {
										v916 = any(&v911);
										if v916 {
											'b53: {
												v918 = h813;
												v919 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v911) as u64 * 80)) as *const u64).read_unaligned();
												v920 = v919.wrapping_add(v48);
												v921 = (((v920 as u64)) as *const u32).read_unaligned();
												v922 = ceq_r(splat(v921 as u32), v812);
												v923 = v922;
												v924 = and_r(v911, v923);
												v925 = any(&v924);
												if v925 {
													v928 = add64(v94, splat64(v48 as u64));
													v929 = h929;
													v930 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v924) as u64 * 80)) as *const u64).read_unaligned();
													v931 = h813;
													v932 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v924) as u64 * 80)) as *const u64).read_unaligned();
													v933 = v932.wrapping_add(v10);
													v934 = (((v933 as u64)) as *const u32).read_unaligned();
													v935 = (v934 as u64);
													v936 = v930.wrapping_sub(v935);
													v937 = bsl_w(v924, splat64(v936 as u64), v910);
													v938 = orr_r(v909, v924);
													(v941, v942) = (v938, v937);
													break 'b53;
												} else {
													(v941, v942) = (v909, v910);
													break 'b53;
												}
											}
											v943 = bic_r(v911, v941);
											v944 = (v921 == v38);
											if v944 {
												v946 = bsl_w(v943, splat64(v12 as u64), v942);
												v867 = v946;
												break 'b21;
											} else {
												v948 = any(&v943);
												if v948 {
													'b68: {
														v950 = h813;
														v951 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v943) as u64 * 80)) as *const u64).read_unaligned();
														v952 = v951.wrapping_add(v50);
														v953 = (((v952 as u64)) as *const u32).read_unaligned();
														v954 = ceq_r(splat(v953 as u32), v812);
														v955 = v954;
														v956 = and_r(v943, v955);
														v957 = any(&v956);
														if v957 {
															v960 = add64(v94, splat64(v50 as u64));
															v961 = h961;
															v962 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v956) as u64 * 80)) as *const u64).read_unaligned();
															v963 = h813;
															v964 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v956) as u64 * 80)) as *const u64).read_unaligned();
															v965 = v964.wrapping_add(v9);
															v966 = (((v965 as u64)) as *const u32).read_unaligned();
															v967 = (v966 as u64);
															v968 = v962.wrapping_sub(v967);
															v969 = bsl_w(v956, splat64(v968 as u64), v942);
															v970 = orr_r(v941, v956);
															(v973, v974) = (v970, v969);
															break 'b68;
														} else {
															(v973, v974) = (v941, v942);
															break 'b68;
														}
													}
													v975 = bic_r(v943, v973);
													v976 = (v953 == v38);
													if v976 {
														v978 = bsl_w(v975, splat64(v12 as u64), v974);
														v867 = v978;
														break 'b21;
													} else {
														v980 = any(&v975);
														if v980 {
															'b75: {
																v982 = h813;
																v983 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v975) as u64 * 80)) as *const u64).read_unaligned();
																v984 = v983.wrapping_add(v43);
																v985 = (((v984 as u64)) as *const u32).read_unaligned();
																v986 = ceq_r(splat(v985 as u32), v812);
																v987 = v986;
																v988 = and_r(v975, v987);
																v989 = any(&v988);
																if v989 {
																	v992 = add64(v94, splat64(v43 as u64));
																	v993 = h993;
																	v994 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v988) as u64 * 80)) as *const u64).read_unaligned();
																	v995 = h813;
																	v996 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v988) as u64 * 80)) as *const u64).read_unaligned();
																	v997 = v996.wrapping_add(v8);
																	v998 = (((v997 as u64)) as *const u32).read_unaligned();
																	v999 = (v998 as u64);
																	v1000 = v994.wrapping_sub(v999);
																	v1001 = bsl_w(v988, splat64(v1000 as u64), v974);
																	v1002 = orr_r(v973, v988);
																	(v1005, v1006) = (v1002, v1001);
																	break 'b75;
																} else {
																	(v1005, v1006) = (v973, v974);
																	break 'b75;
																}
															}
															v1007 = bic_r(v975, v1005);
															v1008 = (v985 == v38);
															if v1008 {
																v1010 = bsl_w(v1007, splat64(v12 as u64), v1006);
																v867 = v1010;
																break 'b21;
															} else {
																v1012 = any(&v1007);
																if v1012 {
																	'b82: {
																		v1014 = h813;
																		v1015 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1007) as u64 * 80)) as *const u64).read_unaligned();
																		v1016 = v1015.wrapping_add(v34);
																		v1017 = (((v1016 as u64)) as *const u32).read_unaligned();
																		v1018 = ceq_r(splat(v1017 as u32), v812);
																		v1019 = v1018;
																		v1020 = and_r(v1007, v1019);
																		v1021 = any(&v1020);
																		if v1021 {
																			v1024 = add64(v94, splat64(v34 as u64));
																			v1025 = h1025;
																			v1026 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v1020) as u64 * 80)) as *const u64).read_unaligned();
																			v1027 = h813;
																			v1028 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1020) as u64 * 80)) as *const u64).read_unaligned();
																			v1029 = v1028.wrapping_add(v7);
																			v1030 = (((v1029 as u64)) as *const u32).read_unaligned();
																			v1031 = (v1030 as u64);
																			v1032 = v1026.wrapping_sub(v1031);
																			v1033 = bsl_w(v1020, splat64(v1032 as u64), v1006);
																			v1034 = orr_r(v1005, v1020);
																			(v1037, v1038) = (v1034, v1033);
																			break 'b82;
																		} else {
																			(v1037, v1038) = (v1005, v1006);
																			break 'b82;
																		}
																	}
																	v1039 = bic_r(v1007, v1037);
																	v1040 = (v1017 == v38);
																	if v1040 {
																		v1042 = bsl_w(v1039, splat64(v12 as u64), v1038);
																		v867 = v1042;
																		break 'b21;
																	} else {
																		v1044 = any(&v1039);
																		if v1044 {
																			'b89: {
																				v1046 = h813;
																				v1047 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1039) as u64 * 80)) as *const u64).read_unaligned();
																				v1048 = v1047.wrapping_add(v51);
																				v1049 = (((v1048 as u64)) as *const u32).read_unaligned();
																				v1050 = ceq_r(splat(v1049 as u32), v812);
																				v1051 = v1050;
																				v1052 = and_r(v1039, v1051);
																				v1053 = any(&v1052);
																				if v1053 {
																					v1056 = add64(v94, splat64(v51 as u64));
																					v1057 = h1057;
																					v1058 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v1052) as u64 * 80)) as *const u64).read_unaligned();
																					v1059 = h813;
																					v1060 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1052) as u64 * 80)) as *const u64).read_unaligned();
																					v1061 = v1060.wrapping_add(v6);
																					v1062 = (((v1061 as u64)) as *const u32).read_unaligned();
																					v1063 = (v1062 as u64);
																					v1064 = v1058.wrapping_sub(v1063);
																					v1065 = bsl_w(v1052, splat64(v1064 as u64), v1038);
																					v1066 = orr_r(v1037, v1052);
																					(v1069, v1070) = (v1066, v1065);
																					break 'b89;
																				} else {
																					(v1069, v1070) = (v1037, v1038);
																					break 'b89;
																				}
																			}
																			v1071 = bic_r(v1039, v1069);
																			v1072 = (v1049 == v38);
																			if v1072 {
																				v1074 = bsl_w(v1071, splat64(v12 as u64), v1070);
																				v867 = v1074;
																				break 'b21;
																			} else {
																				v1076 = any(&v1071);
																				if v1076 {
																					'b96: {
																						v1078 = h813;
																						v1079 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1071) as u64 * 80)) as *const u64).read_unaligned();
																						v1080 = v1079.wrapping_add(v52);
																						v1081 = (((v1080 as u64)) as *const u32).read_unaligned();
																						v1082 = ceq_r(splat(v1081 as u32), v812);
																						v1083 = v1082;
																						v1084 = and_r(v1071, v1083);
																						v1085 = any(&v1084);
																						if v1085 {
																							v1088 = add64(v94, splat64(v52 as u64));
																							v1089 = h1089;
																							v1090 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v1084) as u64 * 80)) as *const u64).read_unaligned();
																							v1091 = h813;
																							v1092 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1084) as u64 * 80)) as *const u64).read_unaligned();
																							v1093 = v1092.wrapping_add(v5);
																							v1094 = (((v1093 as u64)) as *const u32).read_unaligned();
																							v1095 = (v1094 as u64);
																							v1096 = v1090.wrapping_sub(v1095);
																							v1097 = bsl_w(v1084, splat64(v1096 as u64), v1070);
																							v1098 = orr_r(v1069, v1084);
																							(v1101, v1102) = (v1098, v1097);
																							break 'b96;
																						} else {
																							(v1101, v1102) = (v1069, v1070);
																							break 'b96;
																						}
																					}
																					v1103 = bic_r(v1071, v1101);
																					v1104 = (v1081 == v38);
																					if v1104 {
																						v1106 = bsl_w(v1103, splat64(v12 as u64), v1102);
																						v867 = v1106;
																						break 'b21;
																					} else {
																						v1108 = bsl_w(v1103, splat64(v12 as u64), v1102);
																						v867 = v1108;
																						break 'b21;
																					}
																				} else {
																					v867 = v1070;
																					break 'b21;
																				}
																			}
																		} else {
																			v867 = v1038;
																			break 'b21;
																		}
																	}
																} else {
																	v867 = v1006;
																	break 'b21;
																}
															}
														} else {
															v867 = v974;
															break 'b21;
														}
													}
												} else {
													v867 = v942;
													break 'b21;
												}
											}
										} else {
											v867 = v910;
											break 'b21;
										}
									}
								} else {
									v867 = v859;
									break 'b21;
								}
							}
						}
						'b30: {
							v868 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v785, v799), 136);
							v869 = cat_w(v868, R([vdupq_n_u32(0); 1]));
							v870 = add64(v867, v869);
							v871 = bsl_w(v785, v870, v771);
							v872 = add64(v94, splat64(v55 as u64));
							v873 = h873;
							v874 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v785) as u64 * 80)) as *const u64).read_unaligned();
							v875 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v785, v807), 4);
							v876 = (!v56);
							v877 = and_r(v875, splat(v876 as u32));
							v878 = ceq_r(v877, splat(v38 as u32));
							v879 = v878;
							v880 = and_r(v785, v879);
							v881 = (v44 as u64);
							v882 = bsl_w(v880, splat64(v881 as u64), v772);
							v883 = bic_r(v785, v880);
							v884 = any(&v883);
							if v884 {
								'b32: {
									v1110 = sub_r(v877, splat(v29 as u32));
									v1111 = (l64(v871)[first(&v883)] as u64);
									v1112 = eq64(v871, splat64(v1111 as u64));
									v1113 = v1112;
									v1114 = bic_r(v883, v1113);
									v1115 = (l64(v804)[first(&v883)] as u64);
									v1116 = eq64(v804, splat64(v1115 as u64));
									v1117 = v1116;
									v1118 = bic_r(v883, v1117);
									v1119 = orr_r(v1114, v1118);
									v1120 = any(&v1119);
									if v1120 {
										v1127 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v883, v871, v804, v874, v38, v1110);
										v1128 = bsl_w(v883, v1127, v773);
										v1133 = v1128;
										break 'b32;
									} else {
										v1130 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v883, v1111, v1115, v874, v38, v1110);
										v1131 = bsl_w(v883, v1130, v773);
										v1133 = v1131;
										break 'b32;
									}
								}
								v1134 = bsl_w(v883, v1133, v774);
								v1135 = and_r(v1134, splat64(v3 as u64));
								v1136 = eq64(v1135, splat64(v2 as u64));
								v1137 = v1136;
								v1138 = and_r(v883, v1137);
								v1139 = cat_w(v1110, R([vdupq_n_u32(0); 1]));
								v1140 = bsl_w(v1138, v1139, v882);
								v1141 = orr_r(v880, v1138);
								v1142 = bic_r(v883, v1141);
								v1143 = any(&v1142);
								if v1143 {
									v1145 = shr64(v1134, (v1 as u32) % 64);
									v1146 = lo::<1, 2>(v1145);
									v1147 = sub_r(v1146, splat(v29 as u32));
									v1148 = cge_r(v1147, v877);
									v1149 = v1148;
									v1150 = and_r(v1142, v1149);
									v1151 = bsl_w(v1150, splat64(v881 as u64), v1140);
									v1152 = orr_r(v1141, v1150);
									v1153 = bic_r(v1142, v1152);
									v1154 = any(&v1153);
									if v1154 {
										v1157 = sub_r(v877, v1146);
										v1158 = and_r(v1134, splat64(v1 as u64));
										v1159 = ne64(v1158, splat64(v2 as u64));
										v1160 = v1159;
										v1161 = and_r(v1153, v1160);
										v1162 = cat_w(v1157, R([vdupq_n_u32(0); 1]));
										v1163 = bsl_w(v1161, v1162, v1151);
										v1164 = orr_r(v1152, v1161);
										v1165 = bic_r(v1153, v1164);
										v1166 = ceq_r(v1157, splat(v38 as u32));
										v1167 = v1166;
										v1168 = and_r(v1165, v1167);
										v1169 = bsl_w(v1168, splat64(v881 as u64), v1163);
										v1170 = orr_r(v1164, v1168);
										v1171 = bic_r(v1165, v1170);
										v1172 = v3.wrapping_shl(v0 as u32);
										v1173 = orr_r(splat64(v1172 as u64), v1162);
										v1174 = bsl_w(v1171, v1173, v1169);
										(v1123, v1124, v1125) = (v1174, v1133, v1134);
										break 'b30;
									} else {
										(v1123, v1124, v1125) = (v1151, v1133, v1134);
										break 'b30;
									}
								} else {
									(v1123, v1124, v1125) = (v1140, v1133, v1134);
									break 'b30;
								}
							} else {
								(v1123, v1124, v1125) = (v882, v773, v774);
								break 'b30;
							}
						}
						(v1177, v1178, v1179, v1180, v1181) = (v785, v1123, v775, v776, v777);
						'l33: loop {
							'b46: {
								v1182 = any(&v1177);
								if v1182 {
									v1188 = v3.wrapping_shl(v0 as u32);
									v1189 = and_r(v1178, splat64(v1188 as u64));
									v1190 = ne64(v1189, splat64(v2 as u64));
									v1191 = v1190;
									v1192 = and_r(v1177, v1191);
									v1193 = any(&v1192);
									if v1193 {
										'b56: {
											v1196 = lo::<1, 2>(v1178);
											v1197 = ceq_r(v1196, splat(v38 as u32));
											v1198 = v1197;
											v1199 = and_r(v1192, v1198);
											v1200 = bsl_w(v1199, splat64(v881 as u64), v1179);
											v1201 = bic_r(v1192, v1199);
											v1202 = any(&v1201);
											if v1202 {
												'b59: {
													v1205 = sub_r(v1196, splat(v29 as u32));
													v1206 = (l64(v871)[first(&v1201)] as u64);
													v1207 = eq64(v871, splat64(v1206 as u64));
													v1208 = v1207;
													v1209 = bic_r(v1201, v1208);
													v1210 = (l64(v804)[first(&v1201)] as u64);
													v1211 = eq64(v804, splat64(v1210 as u64));
													v1212 = v1211;
													v1213 = bic_r(v1201, v1212);
													v1214 = orr_r(v1209, v1213);
													v1215 = any(&v1214);
													if v1215 {
														v1223 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1201, v871, v804, v874, v38, v1205);
														v1224 = bsl_w(v1201, v1223, v1180);
														v1229 = v1224;
														break 'b59;
													} else {
														v1226 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1201, v1206, v1210, v874, v38, v1205);
														v1227 = bsl_w(v1201, v1226, v1180);
														v1229 = v1227;
														break 'b59;
													}
												}
												v1230 = bsl_w(v1201, v1229, v1181);
												v1231 = and_r(v1230, splat64(v3 as u64));
												v1232 = eq64(v1231, splat64(v2 as u64));
												v1233 = v1232;
												v1234 = and_r(v1201, v1233);
												v1235 = cat_w(v1205, R([vdupq_n_u32(0); 1]));
												v1236 = bsl_w(v1234, v1235, v1200);
												v1237 = orr_r(v1199, v1234);
												v1238 = bic_r(v1201, v1237);
												v1239 = any(&v1238);
												if v1239 {
													v1241 = shr64(v1230, (v1 as u32) % 64);
													v1242 = lo::<1, 2>(v1241);
													v1243 = sub_r(v1242, splat(v29 as u32));
													v1244 = cge_r(v1243, v1196);
													v1245 = v1244;
													v1246 = and_r(v1238, v1245);
													v1247 = bsl_w(v1246, splat64(v881 as u64), v1236);
													v1248 = orr_r(v1237, v1246);
													v1249 = bic_r(v1238, v1248);
													v1250 = any(&v1249);
													if v1250 {
														v1253 = sub_r(v1196, v1242);
														v1254 = and_r(v1230, splat64(v1 as u64));
														v1255 = ne64(v1254, splat64(v2 as u64));
														v1256 = v1255;
														v1257 = and_r(v1249, v1256);
														v1258 = cat_w(v1253, R([vdupq_n_u32(0); 1]));
														v1259 = bsl_w(v1257, v1258, v1247);
														v1260 = orr_r(v1248, v1257);
														v1261 = bic_r(v1249, v1260);
														v1262 = ceq_r(v1253, splat(v38 as u32));
														v1263 = v1262;
														v1264 = and_r(v1261, v1263);
														v1265 = bsl_w(v1264, splat64(v881 as u64), v1259);
														v1266 = orr_r(v1260, v1264);
														v1267 = bic_r(v1261, v1266);
														v1268 = orr_r(splat64(v1188 as u64), v1258);
														v1269 = bsl_w(v1267, v1268, v1265);
														(v1218, v1219, v1220) = (v1269, v1229, v1230);
														break 'b56;
													} else {
														(v1218, v1219, v1220) = (v1247, v1229, v1230);
														break 'b56;
													}
												} else {
													(v1218, v1219, v1220) = (v1236, v1229, v1230);
													break 'b56;
												}
											} else {
												(v1218, v1219, v1220) = (v1200, v1180, v1181);
												break 'b56;
											}
										}
										v1221 = bsl_w(v1192, v1218, v1178);
										(v1177, v1178, v1179, v1180, v1181) = (v1192, v1221, v1218, v1219, v1220);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1184 = lo::<1, 2>(v1178);
							v1185 = bsl_r(v785, v1184, v778);
							{ let i = words1(v807); stj_u32(v785, v1185, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v786 {
								v1272 = add_r(v769, splat(v53 as u32));
								v1273 = bsl_r(v785, v1272, v769);
								(v768, v769, v770, v771, v772, v773, v774, v775, v776, v777, v778) = (v785, v1273, v867, v871, v1123, v1124, v1125, v1179, v1180, v1181, v1185);
								continue 'l4;
							} else {
								break 'b9;
							}
						}
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		(st.add(1184) as *mut R<1>).write_unaligned(v151);
		(st.add(1248) as *mut R<1>).write_unaligned(v156);
		(st.add(1696) as *mut u32).write_unaligned(v232);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(781, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v232: u32;
	let mut v38: u32;
	let mut v1276: u32;
	v38 = 0u32;
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	v1276 = v38;
	(st.add(1184) as *mut R<1>).write_unaligned(v151);
	(st.add(1248) as *mut R<1>).write_unaligned(v156);
	(st.add(1696) as *mut u32).write_unaligned(v232);
	(st.add(1712) as *mut u32).write_unaligned(v1276);
	return 4;
}

/// `label_parents`'s region 4 (Join(216)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v232: u32;
	let mut v1276: u32;
	let mut v38: u32;
	let mut v53: u32;
	let mut v93: R<1>;
	let mut v28: u64;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v44: u32;
	let mut v56: u32;
	let mut v42: u32;
	let mut v29: u32;
	let mut v49: u32;
	let mut v1278: u32;
	let mut v1279: u32;
	let mut v1280: R<1>;
	let mut v1281: R<2>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1284: R<1>;
	let mut v1285: R<1>;
	let mut v1286: R<1>;
	let mut v1287: R<1>;
	let mut v1288: R<1>;
	let mut v1289: R<1>;
	let mut v1290: R<1>;
	let mut v1291: bool;
	let mut v1293: u32;
	let mut v1294: R<1>;
	let mut v1295: R<1>;
	let mut v1296: R<1>;
	let mut v1297: R<1>;
	let mut v1298: u32;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: bool;
	let mut v1306: R<1>;
	let mut v1307: R<1>;
	let mut v1308: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1312: R<2>;
	let mut v1313: R<1>;
	let mut v1317: u32;
	let mut v1318: bool;
	let mut v1322: u32;
	let mut v1323: bool;
	v38 = 0u32;
	v53 = 64u32;
	v93 = iota(cx.lid0);
	v28 = 4u64;
	v32 = (cx.tg as u64 + 0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v44 = 4294967295u32;
	v56 = 2147483648u32;
	v42 = 32u32;
	v29 = 1u32;
	v49 = 3u32;
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	v1276 = (st.add(1712) as *const u32).read_unaligned();
	v1278 = v38;
	'l1: loop {
		'b6: {
			v1279 = v1278.wrapping_mul(v53);
			v1280 = add_r(splat(v1279 as u32), v93);
			v1281 = cat_w(v1280, R([vdupq_n_u32(0); 1]));
			v1282 = mul64(v1281, splat64(v28 as u64));
			v1283 = add64(splat64(v32 as u64), v1282);
			v1284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1279 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r))));
			v1285 = ceq_r(v1284, splat(v44 as u32));
			v1286 = and_r(v1284, splat(v56 as u32));
			v1287 = ceq_r(v1286, splat(v38 as u32));
			v1288 = orr_r(v1285, v1287);
			v1289 = v1288;
			v1290 = bic_r(v13, v1289);
			v1291 = any(&v1290);
			if v1291 {
				v1293 = (!v56);
				v1294 = and_r(v1284, splat(v1293 as u32));
				v1295 = R(core::array::from_fn(|r| vshlq_u32(v1294.0[r], vdupq_n_s32(-5))));
				v1296 = add_r(v151, v1295);
				v1297 = cge_r(v1296, splat(v232 as u32));
				v1298 = v232.wrapping_add(v53);
				v1299 = clt_r(v1296, splat(v1298 as u32));
				v1300 = and_r(v1297, v1299);
				v1301 = v1300;
				v1302 = and_r(v1290, v1301);
				v1303 = any(&v1302);
				if v1303 {
					v1306 = and_r(v1294, splat(31));
					v1307 = mul_r(v1306, splat(v53 as u32));
					v1308 = sub_r(v1296, splat(v232 as u32));
					v1309 = add_r(v1307, v1308);
					v1310 = cat_w(v1309, R([vdupq_n_u32(0); 1]));
					v1311 = mul64(v1310, splat64(v28 as u64));
					v1312 = add64(splat64(v32 as u64), v1311);
					v1313 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1302, v1309), 4);
					{ let v = bsl_r(v1302, v1313, v1284); for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1279 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v1317 = v1278.wrapping_add(v29);
		v1318 = (v1317 < v42);
		if v1318 {
			v1278 = v1317;
			continue 'l1;
		} else {
			(st.add(1184) as *mut R<1>).write_unaligned(v151);
			(st.add(1248) as *mut R<1>).write_unaligned(v156);
			(st.add(1696) as *mut u32).write_unaligned(v232);
			(st.add(1712) as *mut u32).write_unaligned(v1276);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1321, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v232: u32;
	let mut v1276: u32;
	let mut v29: u32;
	let mut v49: u32;
	let mut v13: R<1>;
	let mut v38: u32;
	let mut v91: R<1>;
	let mut v42: u32;
	let mut v28: u64;
	let mut v15: u64;
	let mut v53: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v1322: u32;
	let mut v1323: bool;
	let mut v1326: R<1>;
	let mut v1327: bool;
	let mut v1331: u32;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<2>;
	let mut v1335: R<2>;
	let mut v1336: R<2>;
	let mut v1337: u32;
	let mut v1338: R<1>;
	let mut v1339: R<2>;
	let mut v1340: R<2>;
	let mut v1341: R<2>;
	let mut v1342: R<1>;
	let mut v1347: u32;
	let mut v1350: bool;
	v29 = 1u32;
	v49 = 3u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v38 = 0u32;
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v42 = 32u32;
	v28 = 4u64;
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v53 = 64u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	v1276 = (st.add(1712) as *const u32).read_unaligned();
	v1322 = v1276.wrapping_add(v29);
	v1323 = (v1322 < v49);
	if v1323 {
		v1276 = v1322;
		(st.add(1184) as *mut R<1>).write_unaligned(v151);
		(st.add(1248) as *mut R<1>).write_unaligned(v156);
		(st.add(1696) as *mut u32).write_unaligned(v232);
		(st.add(1712) as *mut u32).write_unaligned(v1276);
		return 4;
	} else {
		v1326 = v156;
		v1327 = any(&v1326);
		if v1327 {
			if v1327 {
				v1331 = v38;
				'l7: loop {
					v1332 = mul_r(v91, splat(v42 as u32));
					v1333 = add_r(v1332, splat(v1331 as u32));
					v1334 = cat_w(v1333, R([vdupq_n_u32(0); 1]));
					v1335 = mul64(v1334, splat64(v28 as u64));
					v1336 = add64(splat64(v15 as u64), v1335);
					v1337 = v1331.wrapping_mul(v53);
					v1338 = add_r(splat(v1337 as u32), v93);
					v1339 = cat_w(v1338, R([vdupq_n_u32(0); 1]));
					v1340 = mul64(v1339, splat64(v28 as u64));
					v1341 = add64(splat64(v32 as u64), v1340);
					v1342 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1326, v1338), 4);
					{ let i = words1(v1333); stj_u32(v1326, v1342, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v1327 {
						v1347 = v1331.wrapping_add(v29);
						if v1327 {
							v1350 = (v1347 < v42);
							if v1350 {
								v1331 = v1347;
								continue 'l7;
							} else {
								return 4294967295;
							}
						} else {
							return 4294967295;
						}
					} else {
						return 4294967295;
					}
				}
			} else {
				return 4294967295;
			}
		} else {
			return 4294967295;
		}
	}
}

/// `label_parents`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_label_parents_f0(cx, st),
		1 => b0_label_parents_f1(cx, st),
		2 => b0_label_parents_f2(cx, st),
		3 => b0_label_parents_f3(cx, st),
		4 => b0_label_parents_f4(cx, st),
		5 => b0_label_parents_f5(cx, st),
		_ => 4294967295,
	}
}

/// The group `l.group`'s threads, 16 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn label_parents_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1153]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(16) as usize * 66752 + 65024;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	let states = frames.add(n.div_ceil(16) as usize * 65024 + 65024);
	for c in 0..n.div_ceil(16) as usize {
		let fp = frames.add(c * 65024);
		
		(states.add(c * 1728) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(16) as usize {
			let lid0 = (c * 16) as u32;
			let st = states.add(c * 1728);
			if (st as *const u32).read() == 4294967295 {
				continue;
			}
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 65024), tg, argv };
			let next = if lid0 + 16 <= n { b0_label_parents_f(cx, st) } else { b0_label_parents_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}

//! `parent_back` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<16>) -> [u64; 32] {
	let x = words16(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 32] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	regs16(core::array::from_fn(|j| if j < 32 { a[j] as u32 } else { (a[j - 32] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<8>, b: u64) -> *const u8 {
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
unsafe fn b1_clif_f16_get(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<8>) -> R<16> {
	let mut v0: u64;
	let mut v1: u32;
	let mut v2: u32;
	let mut v3: u64;
	let mut v4: u32;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v8: R<8>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: R<8>;
	let mut v13: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<8>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u32;
	let mut v46: R<8>;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: R<8>;
	let mut v53: bool;
	let mut v77: R<8>;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v78: bool;
	let mut v80: u64;
	let mut v87: u64;
	let mut v82: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<8>;
	let mut v89: R<8>;
	let mut v90: R<16>;
	let mut v91: R<16>;
	let mut v92: R<16>;
	let mut v93: R<16>;
	let mut v94: R<16>;
	let mut v95: R<16>;
	let mut v96: R<16>;
	let mut v97: R<16>;
	let mut v98: R<16>;
	let mut v99: R<16>;
	let mut v100: R<16>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: R<8>;
	let mut v122: u64;
	let mut v123: R<16>;
	let mut v124: R<16>;
	let mut v127: R<16>;
	let mut v139: R<16>;
	let mut v140: R<16>;
	let mut v141: R<8>;
	let mut v142: R<16>;
	let mut v130: R<16>;
	let mut v128: R<16>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: R<16>;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: R<16>;
	let mut v137: R<16>;
	let mut v167: R<16>;
	let mut v168: R<16>;
	let mut v169: R<8>;
	let mut v170: R<16>;
	let mut v145: R<16>;
	let mut v146: R<16>;
	let mut v147: R<8>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: bool;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: u64;
	let mut v181: R<16>;
	let mut v182: R<16>;
	let mut v185: R<8>;
	let mut v196: R<16>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v193: R<16>;
	let mut v194: R<16>;
	let mut v203: R<16>;
	let mut v204: R<16>;
	let mut v205: R<8>;
	let mut v206: R<16>;
	let mut v197: R<16>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v209: R<16>;
	let mut v222: R<16>;
	let mut v223: R<16>;
	let mut v224: R<8>;
	let mut v225: R<16>;
	let mut v210: R<16>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: u64;
	let mut v216: R<16>;
	let mut v217: R<16>;
	let mut v218: R<16>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: R<16>;
	let mut v233: R<16>;
	let mut v234: R<16>;
	let mut v235: R<16>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: bool;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: bool;
	let mut v240: R<8>;
	let mut v266: R<8>;
	let mut v267: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: R<8>;
	let mut v274: R<16>;
	let mut v275: R<16>;
	let mut v276: R<16>;
	let mut v277: R<16>;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v280: R<16>;
	let mut v281: R<16>;
	let mut v282: u64;
	let mut v283: R<16>;
	let mut v284: R<16>;
	let mut v285: u64;
	let mut v286: R<16>;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: R<16>;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v294: R<16>;
	let mut v295: R<16>;
	let mut v296: R<8>;
	let mut v297: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: R<16>;
	let mut v302: R<8>;
	let mut v303: R<16>;
	let mut v304: R<16>;
	let mut v305: R<16>;
	let mut v306: R<16>;
	let mut v307: R<16>;
	let mut v308: R<16>;
	let mut v309: R<16>;
	let mut v310: R<16>;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v241: u32;
	let mut v242: u64;
	let mut v243: u64;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v247: u32;
	let mut v248: u32;
	let mut v249: u32;
	let mut v250: R<8>;
	let mut v251: R<8>;
	let mut v252: R<8>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<16>;
	let mut v258: R<16>;
	let mut v317: R<8>;
	let mut v318: R<8>;
	let mut v321: R<16>;
	let mut v340: R<16>;
	let mut v341: R<16>;
	let mut v342: R<8>;
	let mut v343: R<16>;
	let mut v322: R<16>;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v325: R<8>;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v331: R<16>;
	let mut v332: R<16>;
	let mut v333: R<16>;
	let mut v334: R<16>;
	let mut v335: R<16>;
	let mut v336: bool;
	let mut v346: u64;
	let mut v353: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v350: u64;
	let mut v351: u64;
	let mut v354: R<16>;
	'b3: {
		v0 = 65535u64;
		v1 = 3u32;
		v2 = 255u32;
		v3 = 32u64;
		v4 = 1023u32;
		v5 = 1u64;
		v6 = 0u64;
		v7 = 10u32;
		v8 = k;
		v9 = a0;
		v10 = a1;
		v11 = a3;
		v12 = a4;
		v13 = 16u32;
		v14 = 4u32;
		v15 = 4u64;
		v16 = 0u32;
		v17 = 15u32;
		v18 = 1u32;
		v19 = 40u32;
		v20 = 0u32;
		v21 = 20u32;
		v22 = 1024u32;
		v23 = 8u32;
		v24 = 0u64;
		v25 = 2u32;
		v26 = 44u32;
		v27 = 60u32;
		v28 = 9259542123273814144u64;
		v29 = 72340172838076673u64;
		v30 = 31u32;
		v31 = v13.checked_div(v14).unwrap_or(0);
		v32 = (v31 as u64);
		v33 = v32.wrapping_mul(v15);
		v34 = v10.wrapping_add(v33);
		v35 = (((v34 as u64)) as *const u32).read_unaligned();
		v36 = v14.wrapping_mul(v11);
		v37 = v35.wrapping_shr(v36 as u32);
		v38 = (v37 & v17);
		v39 = v18.wrapping_add(v11);
		v40 = R(core::array::from_fn(|r| vshlq_u32(v12.0[r], vdupq_n_s32(-(((v7 as u32) % 32) as i32)))));
		v41 = v19.checked_div(v14).unwrap_or(0);
		v42 = (v41 as u64);
		v43 = v42.wrapping_mul(v15);
		v44 = v10.wrapping_add(v43);
		v45 = (((v44 as u64)) as *const u32).read_unaligned();
		v46 = mul_r(v40, splat(v45 as u32));
		v47 = v21.checked_div(v14).unwrap_or(0);
		v48 = (v47 as u64);
		v49 = v48.wrapping_mul(v15);
		v50 = v10.wrapping_add(v49);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		v52 = add_r(v46, splat(v51 as u32));
		v53 = (v39 == v20);
		if v53 {
			v77 = v52;
			break 'b3;
		} else {
			v56 = v14.checked_div(v14).unwrap_or(0);
			v57 = (v56 as u64);
			v58 = v57.wrapping_mul(v15);
			v59 = v10.wrapping_add(v58);
			v60 = (((v59 as u64)) as *const u32).read_unaligned();
			v61 = R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32((((v7 as u32) % 32) as i32)))));
			v62 = sub_r(splat(v60 as u32), v61);
			v63 = clt_r(v62, splat(v22 as u32));
			v64 = v63;
			v65 = bic_r(v8, v64);
			v66 = bsl_r(v65, splat(v22 as u32), v62);
			v67 = v14.wrapping_mul(v39);
			v68 = v21.wrapping_add(v67);
			v69 = v68.checked_div(v14).unwrap_or(0);
			v70 = (v69 as u64);
			v71 = v70.wrapping_mul(v15);
			v72 = v10.wrapping_add(v71);
			v73 = (((v72 as u64)) as *const u32).read_unaligned();
			v74 = mul_r(v66, splat(v73 as u32));
			v75 = add_r(v52, v74);
			v77 = v75;
			break 'b3;
		}
	}
	'b6: {
		v78 = (v38 >= v23);
		if v78 {
			v80 = (!v6);
			v87 = v80;
			break 'b6;
		} else {
			v82 = v38.wrapping_mul(v23);
			v83 = (v82 as u64);
			v84 = v5.wrapping_shl(v83 as u32);
			v85 = v84.wrapping_sub(v5);
			v87 = v85;
			break 'b6;
		}
	}
	'b11: {
		v88 = and_r(v12, splat(v4 as u32));
		v89 = mul_r(v88, splat(v38 as u32));
		v90 = cat_w(v77, R([vdupq_n_u32(0); 8]));
		v91 = cat_w(v89, R([vdupq_n_u32(0); 8]));
		v92 = add64(v90, v91);
		v93 = v92;
		v94 = v93;
		v95 = v94;
		v96 = add64(splat64(v9 as u64), v95);
		v97 = lda_u64(v96, v8);
		v98 = v97;
		v99 = v98;
		v100 = and_r(v99, splat64(v87 as u64));
		v101 = eq64(v100, splat64(v87 as u64));
		v102 = v101;
		v103 = and_r(v8, v102);
		v104 = bic_r(v8, v102);
		v105 = any(&v103);
		if v105 {
			'b12: {
				v107 = v11.wrapping_add(v18);
				v108 = v14.wrapping_mul(v107);
				v109 = v26.wrapping_add(v108);
				v110 = v109.checked_div(v14).unwrap_or(0);
				v111 = (v110 as u64);
				v112 = v111.wrapping_mul(v15);
				v113 = v10.wrapping_add(v112);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = v27.wrapping_add(v108);
				v116 = v115.checked_div(v14).unwrap_or(0);
				v117 = (v116 as u64);
				v118 = v117.wrapping_mul(v15);
				v119 = v10.wrapping_add(v118);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = mul_r(v40, splat(v14 as u32));
				v122 = (v120 as u64);
				v123 = cat_w(v121, R([vdupq_n_u32(0); 8]));
				v124 = add64(splat64(v122 as u64), v123);
				if v105 {
					v139 = v124;
					v140 = add64(splat64(v9 as u64), v139);
					v141 = ld_u32((0u64.wrapping_add((v122 as u64)).wrapping_add((v9 as u64))) as *const u8, ix_on(v103, v121), 1);
					v142 = cat_w(v141, R([vdupq_n_u32(0); 8]));
					v130 = v142;
					break 'b12;
				} else {
					v130 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v131 = v5.wrapping_shl(v3 as u32);
				v132 = v131.wrapping_sub(v5);
				v133 = and_r(v130, splat64(v132 as u64));
				v134 = lo::<8, 16>(v133);
				v135 = add_r(v121, splat(v14 as u32));
				v136 = cat_w(v135, R([vdupq_n_u32(0); 8]));
				v137 = add64(splat64(v122 as u64), v136);
				if v105 {
					v167 = v137;
					v168 = add64(splat64(v9 as u64), v167);
					v169 = ld_u32((0u64.wrapping_add((v122 as u64)).wrapping_add((v9 as u64))) as *const u8, ix_on(v103, v135), 1);
					v170 = cat_w(v169, R([vdupq_n_u32(0); 8]));
					v145 = v170;
					break 'b15;
				} else {
					v145 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b20: {
				v146 = and_r(v145, splat64(v132 as u64));
				v147 = lo::<8, 16>(v146);
				v148 = v14.checked_div(v14).unwrap_or(0);
				v149 = (v148 as u64);
				v150 = v149.wrapping_mul(v15);
				v151 = v10.wrapping_add(v150);
				v152 = (((v151 as u64)) as *const u32).read_unaligned();
				v153 = v152.wrapping_add(v2);
				v154 = v153.wrapping_shr(v23 as u32);
				v155 = sub_r(splat(v154 as u32), v121);
				v156 = clt_r(splat(v14 as u32), v155);
				v157 = v156;
				v158 = bic_r(v103, v157);
				v159 = bsl_r(v158, v155, splat(v14 as u32));
				v160 = R(core::array::from_fn(|r| vshlq_u32(v12.0[r], vdupq_n_s32(-(((v23 as u32) % 32) as i32)))));
				v161 = and_r(v160, splat(v1 as u32));
				v162 = ceq_r(v161, splat(v20 as u32));
				v163 = v162;
				v164 = bic_r(v103, v163);
				v165 = any(&v164);
				if v165 {
					'b23: {
						v173 = sub_r(v161, splat(v18 as u32));
						v174 = mul_r(splat(v25 as u32), v173);
						v175 = add_r(v134, v174);
						v176 = clt_r(v175, v147);
						v177 = v176;
						v178 = bic_r(v164, v177);
						v179 = bsl_r(v178, v147, v175);
						v180 = (v114 as u64);
						v181 = cat_w(v179, R([vdupq_n_u32(0); 8]));
						v182 = add64(splat64(v180 as u64), v181);
						if v165 {
							if v165 {
								v203 = v182;
								v204 = add64(splat64(v9 as u64), v203);
								v205 = ld_u16((0u64.wrapping_add((v180 as u64)).wrapping_add((v9 as u64))) as *const u8, ix_on(v164, v179), 1);
								v206 = cat_w(v205, R([vdupq_n_u32(0); 8]));
								v196 = v206;
								break 'b23;
							} else {
								v196 = splat64(v24 as u64);
								break 'b23;
							}
						} else {
							v196 = splat64(v24 as u64);
							break 'b23;
						}
					}
					v197 = and_r(v196, splat64(v0 as u64));
					v198 = lo::<8, 16>(v197);
					v199 = bsl_r(v164, v198, splat(v20 as u32));
					v185 = v199;
					break 'b20;
				} else {
					v185 = splat(v20 as u32);
					break 'b20;
				}
			}
			'b28: {
				v186 = mul_r(splat(v25 as u32), v161);
				v187 = add_r(v134, v186);
				v188 = clt_r(v187, v147);
				v189 = v188;
				v190 = bic_r(v103, v189);
				v191 = bsl_r(v190, v147, v187);
				v192 = (v114 as u64);
				v193 = cat_w(v191, R([vdupq_n_u32(0); 8]));
				v194 = add64(splat64(v192 as u64), v193);
				if v105 {
					if v105 {
						v222 = v194;
						v223 = add64(splat64(v9 as u64), v222);
						v224 = ld_u16((0u64.wrapping_add((v192 as u64)).wrapping_add((v9 as u64))) as *const u8, ix_on(v103, v191), 1);
						v225 = cat_w(v224, R([vdupq_n_u32(0); 8]));
						v209 = v225;
						break 'b28;
					} else {
						v209 = splat64(v24 as u64);
						break 'b28;
					}
				} else {
					v209 = splat64(v24 as u64);
					break 'b28;
				}
			}
			v210 = and_r(v209, splat64(v0 as u64));
			v211 = lo::<8, 16>(v210);
			v212 = mul_r(splat(v25 as u32), v159);
			v213 = add_r(v134, v212);
			v214 = and_r(v12, splat(v2 as u32));
			v215 = (v28 as u64);
			v216 = cat_w(v214, R([vdupq_n_u32(0); 8]));
			v217 = mul64(v216, splat64(v29 as u64));
			v218 = v217;
			(v228, v229, v230, v231, v232, v233, v234, v235, v236, v237) = (v103, v185, splat(v16 as u32), splat(v16 as u32), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat(v16 as u32), v185);
			'l29: loop {
				'b34: {
					v238 = any(&v228);
					if v238 {
						v260 = clt_r(v229, v211);
						v261 = v260;
						v262 = and_r(v228, v261);
						v263 = any(&v262);
						if v263 {
							v266 = add_r(v213, v229);
							v267 = clt_r(v266, v147);
							v268 = v267;
							v269 = and_r(v262, v268);
							v270 = bic_r(v262, v268);
							v271 = bsl_r(v269, v266, v230);
							v272 = bsl_r(v270, v147, v271);
							v273 = bsl_r(v262, v272, v231);
							v274 = cat_w(v273, R([vdupq_n_u32(0); 8]));
							v275 = add64(splat64(v192 as u64), v274);
							v276 = v275;
							v277 = add64(splat64(v9 as u64), v276);
							v278 = ld_u64((0u64.wrapping_add((v192 as u64)).wrapping_add((v9 as u64))) as *const u8, ix_on(v262, v273), 1);
							v279 = bsl_w(v262, v278, v232);
							v280 = bsl_w(v262, v279, v233);
							v281 = bsl_w(v262, v280, v234);
							v282 = (v215 as u64);
							v283 = orr_r(v281, splat64(v282 as u64));
							v284 = v218;
							v285 = (!v282);
							v286 = and_r(v284, splat64(v285 as u64));
							v287 = sub64(v283, v286);
							v288 = mvn_r(v281);
							v289 = and_r(v288, v284);
							v290 = eor_r(v281, v284);
							v291 = mvn_r(v290);
							v292 = mvn_r(v287);
							v293 = and_r(v291, v292);
							v294 = orr_r(v289, v293);
							v295 = and_r(splat64(v282 as u64), v294);
							v296 = sub_r(v211, v229);
							v297 = cge_r(v296, splat(v23 as u32));
							v298 = v297;
							v299 = and_r(v262, v298);
							v300 = bic_r(v262, v298);
							v301 = bsl_w(v299, v295, v235);
							v302 = mul_r(splat(v23 as u32), v296);
							v303 = cat_w(v302, R([vdupq_n_u32(0); 8]));
							v304 = shlv64(splat64(v5 as u64), and_r(lo::<8, 16>(v303), splat(63)));
							v305 = sub64(v304, splat64(v5 as u64));
							v306 = and_r(v295, v305);
							v307 = bsl_w(v300, v306, v301);
							v308 = v307;
							v309 = v308;
							v310 = { let w0 = l64(v309); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v311 = lo::<8, 16>(v310);
							v312 = bsl_r(v262, v311, v236);
							v313 = add_r(v237, v312);
							v314 = bsl_r(v262, v313, v237);
							if v263 {
								v317 = add_r(v229, splat(v23 as u32));
								v318 = bsl_r(v262, v317, v229);
								(v228, v229, v230, v231, v232, v233, v234, v235, v236, v237) = (v262, v318, v272, v273, v279, v280, v281, v307, v312, v314);
								continue 'l29;
							} else {
								v240 = v314;
								break 'b34;
							}
						} else {
							v240 = v237;
							break 'b34;
						}
					} else {
						v240 = v237;
						break 'b34;
					}
				}
				'b41: {
					v241 = v13.checked_div(v14).unwrap_or(0);
					v242 = (v241 as u64);
					v243 = v242.wrapping_mul(v15);
					v244 = v10.wrapping_add(v243);
					v245 = (((v244 as u64)) as *const u32).read_unaligned();
					v246 = v108.wrapping_add(v13);
					v247 = (v246 & v30);
					v248 = v245.wrapping_shr(v247 as u32);
					v249 = (v248 & v17);
					v250 = sub_r(v159, splat(v18 as u32));
					v251 = mul_r(splat(v25 as u32), v250);
					v252 = add_r(v134, v251);
					v253 = clt_r(v252, v147);
					v254 = v253;
					v255 = bic_r(v103, v254);
					v256 = bsl_r(v255, v147, v252);
					v257 = cat_w(v256, R([vdupq_n_u32(0); 8]));
					v258 = add64(splat64(v192 as u64), v257);
					if v105 {
						if v105 {
							v340 = v258;
							v341 = add64(splat64(v9 as u64), v340);
							v342 = ld_u16((0u64.wrapping_add((v192 as u64)).wrapping_add((v9 as u64))) as *const u8, ix_on(v103, v256), 1);
							v343 = cat_w(v342, R([vdupq_n_u32(0); 8]));
							v321 = v343;
							break 'b41;
						} else {
							v321 = splat64(v24 as u64);
							break 'b41;
						}
					} else {
						v321 = splat64(v24 as u64);
						break 'b41;
					}
				}
				'b44: {
					v322 = and_r(v321, splat64(v0 as u64));
					v323 = lo::<8, 16>(v322);
					v324 = add_r(v213, v323);
					v325 = mul_r(v240, splat(v249 as u32));
					v326 = add_r(v324, v325);
					v327 = clt_r(v326, v147);
					v328 = v327;
					v329 = bic_r(v103, v328);
					v330 = bsl_r(v329, v147, v326);
					v331 = cat_w(v330, R([vdupq_n_u32(0); 8]));
					v332 = add64(splat64(v192 as u64), v331);
					v333 = v332;
					v334 = add64(splat64(v9 as u64), v333);
					v335 = ld_u64((0u64.wrapping_add((v192 as u64)).wrapping_add((v9 as u64))) as *const u8, ix_on(v103, v330), 1);
					v336 = (v249 >= v23);
					if v336 {
						v346 = (!v6);
						v353 = v346;
						break 'b44;
					} else {
						v348 = v249.wrapping_mul(v23);
						v349 = (v348 as u64);
						v350 = v5.wrapping_shl(v349 as u32);
						v351 = v350.wrapping_sub(v5);
						v353 = v351;
						break 'b44;
					}
				}
				v354 = and_r(v335, splat64(v353 as u64));
				v127 = v354;
				break 'b11;
			}
		} else {
			v127 = splat64(v24 as u64);
			break 'b11;
		}
	}
	v128 = bsl_w(v104, v100, v127);
	return v128;
}

/// `parent_back`'s chunk of some lanes.
unsafe fn b0_parent_back_p(cx: Cx, k: R<8>) {
	let mut v0: u32;
	let mut v1: u32;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: bool;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<8>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: R<8>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: bool;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: bool;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: bool;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v95: R<8>;
	let mut v93: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v113: R<8>;
	let mut v117: bool;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: bool;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v128: R<16>;
	let mut v129: R<16>;
	let mut v130: R<16>;
	let mut v119: u64;
	let mut v120: R<8>;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: R<8>;
	let mut v148: R<8>;
	let mut v149: bool;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: bool;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v169: u32;
	let mut v170: bool;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: bool;
	let mut v154: bool;
	let mut v175: u64;
	let mut v176: R<8>;
	let mut v179: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: R<8>;
	let mut v184: bool;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: bool;
	let mut v191: R<16>;
	let mut v192: R<16>;
	let mut v193: R<16>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: u64;
	let mut v198: R<8>;
	let mut v199: bool;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v325: u64;
	let mut v326: R<8>;
	let mut v327: bool;
	let mut v330: R<8>;
	let mut v202: R<8>;
	let mut v203: R<16>;
	let mut v204: R<16>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: bool;
	let mut v247: R<8>;
	let mut v248: R<16>;
	let mut v249: R<16>;
	let mut v250: R<16>;
	let mut v336: R<8>;
	let mut v337: R<16>;
	let mut v338: R<16>;
	let mut v339: R<8>;
	let mut v340: R<8>;
	let mut v341: R<8>;
	let mut v342: R<16>;
	let mut v343: R<16>;
	let mut v344: R<8>;
	let mut v345: R<8>;
	let mut v346: bool;
	let mut v349: R<16>;
	let mut v331: R<8>;
	let mut v332: R<8>;
	let mut v333: R<8>;
	let mut v334: bool;
	let mut v215: R<16>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: R<16>;
	let mut v222: R<8>;
	let mut v223: R<8>;
	let mut v224: bool;
	let mut v251: bool;
	let mut v366: R<16>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v370: R<8>;
	let mut v371: R<8>;
	let mut v372: R<16>;
	let mut v373: R<8>;
	let mut v374: R<8>;
	let mut v375: bool;
	let mut v350: R<16>;
	let mut v351: R<16>;
	let mut v352: u64;
	let mut v353: R<16>;
	let mut v354: R<8>;
	let mut v355: R<8>;
	let mut v356: R<8>;
	let mut v357: R<8>;
	let mut v358: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<16>;
	let mut v362: R<16>;
	let mut v363: R<16>;
	let mut v364: R<8>;
	let mut v398: R<8>;
	let mut v399: R<16>;
	let mut v400: R<16>;
	let mut v401: R<16>;
	let mut v402: R<8>;
	let mut v403: R<8>;
	let mut v404: R<8>;
	let mut v405: R<8>;
	let mut v227: R<8>;
	let mut v228: R<16>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: R<16>;
	let mut v233: R<16>;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v239: R<16>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: u64;
	let mut v243: R<16>;
	let mut v244: R<16>;
	let mut v256: u64;
	let mut v257: R<16>;
	let mut v258: R<8>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: bool;
	let mut v378: R<8>;
	let mut v379: R<16>;
	let mut v380: R<8>;
	let mut v381: R<8>;
	let mut v382: R<8>;
	let mut v383: R<16>;
	let mut v384: R<16>;
	let mut v385: R<8>;
	let mut v386: R<8>;
	let mut v387: R<8>;
	let mut v388: R<8>;
	let mut v389: R<8>;
	let mut v390: R<16>;
	let mut v391: R<8>;
	let mut v392: R<8>;
	let mut v393: u64;
	let mut v394: R<16>;
	let mut v395: R<16>;
	let mut v408: R<8>;
	let mut v409: R<8>;
	let mut v410: R<8>;
	let mut v411: R<8>;
	let mut v412: bool;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: R<8>;
	let mut v268: R<16>;
	let mut v269: R<8>;
	let mut v270: bool;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v416: R<8>;
	let mut v417: R<8>;
	let mut v418: R<8>;
	let mut v419: R<8>;
	let mut v420: R<8>;
	let mut v421: R<16>;
	let mut v422: R<16>;
	let mut v423: R<8>;
	let mut v273: R<8>;
	let mut v274: R<16>;
	let mut v275: R<16>;
	let mut v276: R<16>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v280: R<16>;
	let mut v281: R<16>;
	let mut v282: R<8>;
	let mut v283: R<8>;
	let mut v284: bool;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v424: bool;
	let mut v291: R<16>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v297: R<16>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: bool;
	let mut v289: R<16>;
	let mut v435: R<8>;
	let mut v436: bool;
	let mut v426: R<8>;
	let mut v303: R<8>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<16>;
	let mut v309: R<16>;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: R<16>;
	let mut v316: R<8>;
	let mut v317: R<8>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v442: R<8>;
	let mut v443: R<8>;
	let mut v446: R<8>;
	let mut v427: R<8>;
	let mut v428: R<8>;
	let mut v429: R<8>;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v433: bool;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v449: bool;
	let mut v566: u32;
	let mut v567: R<8>;
	let mut v568: R<8>;
	let mut v569: R<8>;
	let mut v570: R<8>;
	let mut v571: u64;
	let mut v572: R<8>;
	let mut v573: bool;
	let mut v576: R<8>;
	let mut v451: u32;
	let mut v452: R<8>;
	let mut v453: R<8>;
	let mut v454: R<16>;
	let mut v455: R<16>;
	let mut v456: R<16>;
	let mut v457: R<8>;
	let mut v458: R<8>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v467: R<8>;
	let mut v468: R<8>;
	let mut v469: bool;
	let mut v582: R<8>;
	let mut v583: R<16>;
	let mut v584: R<16>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: R<16>;
	let mut v589: R<16>;
	let mut v590: R<8>;
	let mut v591: R<8>;
	let mut v592: bool;
	let mut v627: R<8>;
	let mut v628: R<16>;
	let mut v629: R<16>;
	let mut v630: R<16>;
	let mut v577: R<16>;
	let mut v578: R<16>;
	let mut v579: R<16>;
	let mut v580: R<8>;
	let mut v472: R<16>;
	let mut v473: R<16>;
	let mut v474: R<16>;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v479: R<8>;
	let mut v595: R<16>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: R<16>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: bool;
	let mut v631: bool;
	let mut v480: R<8>;
	let mut v481: R<8>;
	let mut v482: R<8>;
	let mut v483: bool;
	let mut v607: R<8>;
	let mut v608: R<16>;
	let mut v609: R<8>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: R<16>;
	let mut v613: R<16>;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: R<8>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v619: R<16>;
	let mut v620: R<8>;
	let mut v621: R<8>;
	let mut v622: u64;
	let mut v623: R<16>;
	let mut v624: R<16>;
	let mut v636: u64;
	let mut v637: R<16>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: bool;
	let mut v485: R<8>;
	let mut v486: R<8>;
	let mut v487: R<8>;
	let mut v488: u64;
	let mut v489: R<16>;
	let mut v490: R<8>;
	let mut v491: bool;
	let mut v494: R<8>;
	let mut v495: R<16>;
	let mut v496: R<16>;
	let mut v497: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: R<8>;
	let mut v647: R<8>;
	let mut v648: R<16>;
	let mut v649: R<8>;
	let mut v650: bool;
	let mut v633: R<8>;
	let mut v634: R<8>;
	let mut v502: R<8>;
	let mut v503: R<16>;
	let mut v504: R<16>;
	let mut v505: R<16>;
	let mut v506: R<8>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v509: R<16>;
	let mut v510: R<16>;
	let mut v511: R<8>;
	let mut v512: R<8>;
	let mut v513: bool;
	let mut v516: R<16>;
	let mut v517: R<16>;
	let mut v498: R<8>;
	let mut v499: R<8>;
	let mut v500: bool;
	let mut v653: R<8>;
	let mut v654: R<16>;
	let mut v655: R<16>;
	let mut v656: R<16>;
	let mut v657: R<8>;
	let mut v658: R<8>;
	let mut v659: R<8>;
	let mut v660: R<16>;
	let mut v661: R<16>;
	let mut v662: R<8>;
	let mut v663: R<8>;
	let mut v664: bool;
	let mut v667: R<16>;
	let mut v668: R<16>;
	let mut v530: R<16>;
	let mut v531: R<8>;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v534: R<8>;
	let mut v535: R<8>;
	let mut v536: R<16>;
	let mut v537: R<8>;
	let mut v538: R<8>;
	let mut v539: bool;
	let mut v518: u64;
	let mut v519: R<16>;
	let mut v520: R<8>;
	let mut v521: R<8>;
	let mut v522: R<8>;
	let mut v523: R<8>;
	let mut v524: R<8>;
	let mut v525: R<8>;
	let mut v526: R<8>;
	let mut v527: R<8>;
	let mut v528: R<8>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v671: R<16>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v676: R<8>;
	let mut v677: R<16>;
	let mut v678: R<8>;
	let mut v679: R<8>;
	let mut v680: bool;
	let mut v669: R<16>;
	let mut v542: R<8>;
	let mut v543: R<16>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v547: R<16>;
	let mut v548: R<16>;
	let mut v549: R<8>;
	let mut v550: R<8>;
	let mut v551: R<8>;
	let mut v552: R<8>;
	let mut v553: R<8>;
	let mut v554: R<16>;
	let mut v555: R<8>;
	let mut v556: R<8>;
	let mut v557: u64;
	let mut v558: R<16>;
	let mut v559: R<16>;
	let mut v683: R<8>;
	let mut v684: R<16>;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v688: R<16>;
	let mut v689: R<16>;
	let mut v690: R<8>;
	let mut v691: R<8>;
	let mut v692: R<8>;
	let mut v693: R<8>;
	let mut v694: R<8>;
	let mut v695: R<16>;
	let mut v696: R<8>;
	let mut v697: R<8>;
	let mut v698: R<16>;
	let mut v699: R<16>;
	'b5: {
		v0 = 5u32;
		v1 = 10u32;
		v2 = 32u64;
		v3 = 2u64;
		v4 = 0u64;
		v5 = 1u64;
		v6 = 384u64;
		v7 = false;
		v8 = 0u64;
		v9 = 128u64;
		v10 = k;
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as u64);
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v19 = 4u64;
		v20 = 1u32;
		v21 = 2u32;
		v22 = R([vdupq_n_u32(0); 8]);
		v23 = 0u32;
		v24 = 1023u32;
		v25 = 1024u32;
		v26 = 0u32;
		v27 = 256u32;
		v28 = true;
		v29 = 65536u32;
		v30 = false;
		v31 = 4294967295u32;
		v32 = 0u64;
		v33 = 2147483648u32;
		v34 = 31u32;
		v35 = 7u32;
		v36 = 4294967294u32;
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		v38 = (v17 != 0);
		if v38 {
			v40 = (if (v26 as usize) < 3 { cx.l.group[(v26 as usize)] } else { 0 }) as u32;
			v41 = (v18 as u64);
			v42 = v41.wrapping_mul(v19);
			v43 = v17.wrapping_add(v42);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = (v40 >= v44);
			if v45 {
				return;
			} else {
				v49 = (if (v20 as usize) < 3 { cx.l.group[(v20 as usize)] } else { 0 }) as u32;
				v50 = v18.wrapping_add(v20);
				v51 = (v50 as u64);
				v52 = v51.wrapping_mul(v19);
				v53 = v17.wrapping_add(v52);
				v54 = (((v53 as u64)) as *const u32).read_unaligned();
				v55 = (v49 >= v54);
				if v55 {
					return;
				} else {
					v58 = (if (v21 as usize) < 3 { cx.l.group[(v21 as usize)] } else { 0 }) as u32;
					v59 = v18.wrapping_add(v21);
					v60 = (v59 as u64);
					v61 = v60.wrapping_mul(v19);
					v62 = v17.wrapping_add(v61);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					v64 = (v58 >= v63);
					if v64 {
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
	v68 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v69 = iota(cx.lid0);
	v70 = and_r(v69, splat(v34 as u32));
	v71 = v37.wrapping_add(v24);
	v72 = v71.checked_div(v25).unwrap_or(0);
	v73 = v72.wrapping_add(v20);
	v74 = v15.wrapping_add(v9);
	v75 = v73.wrapping_add(v27);
	v76 = v75.wrapping_sub(v20);
	v77 = v76.checked_div(v27).unwrap_or(0);
	(v79, v80, v81, v82, v83) = (v10, splat(v23 as u32), splat(v23 as u32), v22, splat(v23 as u32));
	'l8: loop {
		'b13: {
			v84 = v74.wrapping_add(v8);
			v85 = (if any(&v79) { AtomicU32::from_ptr((v84 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			v86 = bsl_r(v79, splat(v85 as u32), v80);
			v87 = clt_r(v86, splat(v77 as u32));
			v88 = (words8(v87)[first(&v79)] != 0);
			if v88 {
				v90 = { let b = bits(&v79); let x = (v20 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v84 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v91 = bsl_r(v79, v90, v81);
				v95 = v91;
				break 'b13;
			} else {
				v93 = bsl_r(v79, splat(v77 as u32), v81);
				v95 = v93;
				break 'b13;
			}
		}
		'b17: {
			v96 = cge_r(v95, splat(v77 as u32));
			v97 = v96;
			v98 = and_r(v79, v97);
			v99 = orr_r(v82, v98);
			v100 = bic_r(v79, v99);
			v101 = any(&v100);
			if v101 {
				v103 = mul_r(v95, splat(v27 as u32));
				v104 = add_r(v103, splat(v27 as u32));
				v105 = clt_r(v104, splat(v73 as u32));
				v106 = v105;
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v109 = bsl_r(v107, v104, v83);
				v110 = bsl_r(v108, splat(v73 as u32), v109);
				(v115, v116) = (v100, v103);
				'l16: loop {
					'b24: {
						v117 = any(&v115);
						if v117 {
							v122 = clt_r(v116, v110);
							v123 = v122;
							v124 = and_r(v115, v123);
							v125 = any(&v124);
							if v125 {
								v128 = cat_w(v116, R([vdupq_n_u32(0); 8]));
								v129 = mul64(v128, splat64(v19 as u64));
								v130 = add64(splat64(v14 as u64), v129);
								{ let i = words8(v116); stj_u32(v124, splat(v26 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v125 {
									v134 = add_r(v116, splat(v20 as u32));
									v135 = bsl_r(v124, v134, v116);
									(v115, v116) = (v124, v135);
									continue 'l16;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					v119 = v74.wrapping_add(v9);
					{ let b = bits(&v100); let x = (v20 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v119 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					v113 = v110;
					break 'b17;
				}
			} else {
				v113 = v83;
				break 'b17;
			}
		}
		if v101 {
			(v79, v80, v81, v82, v83) = (v100, v86, v95, v99, v113);
			continue 'l8;
		} else {
			(v140, v141, v142, v143, v144) = (v10, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), v22, splat(v26 as u32));
			'l25: loop {
				'b30: {
					v145 = v74.wrapping_add(v9);
					v146 = (if any(&v140) { AtomicU32::from_ptr((v145 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					v147 = bsl_r(v140, splat(v146 as u32), v141);
					v148 = cge_r(v147, splat(v77 as u32));
					v149 = (words8(v148)[first(&v140)] != 0);
					if v149 {
						v156 = bsl_r(v140, splat(if v28 { u32::MAX } else { 0 }), v142);
						v157 = orr_r(v143, v140);
						(v160, v161) = (v157, v156);
						break 'b30;
					} else {
						(v160, v161) = (v143, v142);
						break 'b30;
					}
				}
				'b35: {
					v162 = bic_r(v140, v160);
					v163 = any(&v162);
					if v163 {
						v165 = add_r(v144, splat(v20 as u32));
						v166 = bsl_r(v162, v165, v144);
						if v163 {
							v169 = (words8(v166)[first(&v162)] as u32);
							v170 = (v169 < v29);
							if v170 {
								(v140, v141, v142, v143, v144) = (v162, v147, v161, v160, v166);
								continue 'l25;
							} else {
								break 'b35;
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				'b40: {
					v151 = bic_r(v10, v160);
					v152 = bsl_r(v151, splat(if v7 { u32::MAX } else { 0 }), v161);
					v153 = (words8(v152)[first(&v10)] != 0);
					v154 = (!v153);
					if v154 {
						v175 = v15.wrapping_add(v6);
						{ let b = bits(&v10); let x = (v20 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v175 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v179 = sub_r(v68, v69);
				if v154 {
					v181 = clt_r(v68, splat(v37 as u32));
					v182 = v181;
					v183 = and_r(v10, v182);
					v184 = any(&v183);
					if v184 {
						'b54: {
							v191 = cat_w(v68, R([vdupq_n_u32(0); 8]));
							v192 = mul64(v191, splat64(v19 as u64));
							v193 = add64(splat64(v13 as u64), v192);
							v194 = ceq_r(v68, splat(v26 as u32));
							v195 = v194;
							v196 = and_r(v183, v195);
							v197 = (v31 as u64);
							v198 = bic_r(v183, v196);
							v199 = any(&v198);
							if v199 {
								v202 = sub_r(v68, splat(v20 as u32));
								v203 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v198, v11, v12, v11, v26, v202);
								v204 = and_r(v203, splat64(v5 as u64));
								v205 = eq64(v204, splat64(v4 as u64));
								v206 = v205;
								v207 = and_r(v198, v206);
								v208 = cat_w(v202, R([vdupq_n_u32(0); 8]));
								v209 = bsl_w(v207, v208, splat64(v197 as u64));
								v210 = orr_r(v196, v207);
								v211 = bic_r(v198, v210);
								v212 = any(&v211);
								if v212 {
									v215 = shr64(v203, (v3 as u32) % 64);
									v216 = lo::<8, 16>(v215);
									v217 = sub_r(v216, splat(v20 as u32));
									v218 = cge_r(v217, v68);
									v219 = v218;
									v220 = and_r(v211, v219);
									v221 = bsl_w(v220, splat64(v197 as u64), v209);
									v222 = orr_r(v210, v220);
									v223 = bic_r(v211, v222);
									v224 = any(&v223);
									if v224 {
										v227 = sub_r(v68, v216);
										v228 = and_r(v203, splat64(v3 as u64));
										v229 = ne64(v228, splat64(v4 as u64));
										v230 = v229;
										v231 = and_r(v223, v230);
										v232 = cat_w(v227, R([vdupq_n_u32(0); 8]));
										v233 = bsl_w(v231, v232, v221);
										v234 = orr_r(v222, v231);
										v235 = bic_r(v223, v234);
										v236 = ceq_r(v227, splat(v26 as u32));
										v237 = v236;
										v238 = and_r(v235, v237);
										v239 = bsl_w(v238, splat64(v197 as u64), v233);
										v240 = orr_r(v234, v238);
										v241 = bic_r(v235, v240);
										v242 = v5.wrapping_shl(v2 as u32);
										v243 = orr_r(splat64(v242 as u64), v232);
										v244 = bsl_w(v241, v243, v239);
										(v247, v248, v249, v250) = (v183, v244, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									} else {
										(v247, v248, v249, v250) = (v183, v221, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									}
								} else {
									(v247, v248, v249, v250) = (v183, v209, splat64(v32 as u64), splat64(v32 as u64));
									break 'b54;
								}
							} else {
								(v247, v248, v249, v250) = (v183, splat64(v197 as u64), splat64(v32 as u64), splat64(v32 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v251 = any(&v247);
								if v251 {
									v256 = v5.wrapping_shl(v2 as u32);
									v257 = and_r(v248, splat64(v256 as u64));
									v258 = ne64(v257, splat64(v4 as u64));
									v259 = v258;
									v260 = and_r(v247, v259);
									v261 = any(&v260);
									if v261 {
										'b77: {
											v264 = lo::<8, 16>(v248);
											v265 = ceq_r(v264, splat(v26 as u32));
											v266 = v265;
											v267 = and_r(v260, v266);
											v268 = bsl_w(v267, splat64(v197 as u64), v249);
											v269 = bic_r(v260, v267);
											v270 = any(&v269);
											if v270 {
												v273 = sub_r(v264, splat(v20 as u32));
												v274 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v269, v11, v12, v11, v26, v273);
												v275 = bsl_w(v269, v274, v250);
												v276 = and_r(v275, splat64(v5 as u64));
												v277 = eq64(v276, splat64(v4 as u64));
												v278 = v277;
												v279 = and_r(v269, v278);
												v280 = cat_w(v273, R([vdupq_n_u32(0); 8]));
												v281 = bsl_w(v279, v280, v268);
												v282 = orr_r(v267, v279);
												v283 = bic_r(v269, v282);
												v284 = any(&v283);
												if v284 {
													v291 = shr64(v275, (v3 as u32) % 64);
													v292 = lo::<8, 16>(v291);
													v293 = sub_r(v292, splat(v20 as u32));
													v294 = cge_r(v293, v264);
													v295 = v294;
													v296 = and_r(v283, v295);
													v297 = bsl_w(v296, splat64(v197 as u64), v281);
													v298 = orr_r(v282, v296);
													v299 = bic_r(v283, v298);
													v300 = any(&v299);
													if v300 {
														v303 = sub_r(v264, v292);
														v304 = and_r(v275, splat64(v3 as u64));
														v305 = ne64(v304, splat64(v4 as u64));
														v306 = v305;
														v307 = and_r(v299, v306);
														v308 = cat_w(v303, R([vdupq_n_u32(0); 8]));
														v309 = bsl_w(v307, v308, v297);
														v310 = orr_r(v298, v307);
														v311 = bic_r(v299, v310);
														v312 = ceq_r(v303, splat(v26 as u32));
														v313 = v312;
														v314 = and_r(v311, v313);
														v315 = bsl_w(v314, splat64(v197 as u64), v309);
														v316 = orr_r(v310, v314);
														v317 = bic_r(v311, v316);
														v318 = orr_r(splat64(v256 as u64), v308);
														v319 = bsl_w(v317, v318, v315);
														(v287, v288) = (v319, v275);
														break 'b77;
													} else {
														(v287, v288) = (v297, v275);
														break 'b77;
													}
												} else {
													(v287, v288) = (v281, v275);
													break 'b77;
												}
											} else {
												(v287, v288) = (v268, v250);
												break 'b77;
											}
										}
										v289 = bsl_w(v260, v287, v248);
										(v247, v248, v249, v250) = (v260, v289, v287, v288);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							v253 = lo::<8, 16>(v248);
							{ let a = { let i = words8(v68); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v13 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v253); let ys = [0; 32]; let b = bits(&v183); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v186 = clt_r(v68, splat(v37 as u32));
						v187 = v186;
						v188 = and_r(v10, v187);
						v189 = any(&v188);
						if v189 {
							'b57: {
								v322 = ceq_r(v68, splat(v26 as u32));
								v323 = v322;
								v324 = and_r(v188, v323);
								v325 = (v31 as u64);
								v326 = bic_r(v188, v324);
								v327 = any(&v326);
								if v327 {
									v336 = sub_r(v68, splat(v20 as u32));
									v337 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v326, v11, v12, v11, v26, v336);
									v338 = and_r(v337, splat64(v5 as u64));
									v339 = eq64(v338, splat64(v4 as u64));
									v340 = v339;
									v341 = and_r(v326, v340);
									v342 = cat_w(v336, R([vdupq_n_u32(0); 8]));
									v343 = bsl_w(v341, v342, splat64(v325 as u64));
									v344 = orr_r(v324, v341);
									v345 = bic_r(v326, v344);
									v346 = any(&v345);
									if v346 {
										v366 = shr64(v337, (v3 as u32) % 64);
										v367 = lo::<8, 16>(v366);
										v368 = sub_r(v367, splat(v20 as u32));
										v369 = cge_r(v368, v68);
										v370 = v369;
										v371 = and_r(v345, v370);
										v372 = bsl_w(v371, splat64(v325 as u64), v343);
										v373 = orr_r(v344, v371);
										v374 = bic_r(v345, v373);
										v375 = any(&v374);
										if v375 {
											v378 = sub_r(v68, v367);
											v379 = and_r(v337, splat64(v3 as u64));
											v380 = ne64(v379, splat64(v4 as u64));
											v381 = v380;
											v382 = and_r(v374, v381);
											v383 = cat_w(v378, R([vdupq_n_u32(0); 8]));
											v384 = bsl_w(v382, v383, v372);
											v385 = orr_r(v373, v382);
											v386 = bic_r(v374, v385);
											v387 = ceq_r(v378, splat(v26 as u32));
											v388 = v387;
											v389 = and_r(v386, v388);
											v390 = bsl_w(v389, splat64(v325 as u64), v384);
											v391 = orr_r(v385, v389);
											v392 = bic_r(v386, v391);
											v393 = v5.wrapping_shl(v2 as u32);
											v394 = orr_r(splat64(v393 as u64), v383);
											v395 = bsl_w(v392, v394, v390);
											v349 = v395;
											break 'b57;
										} else {
											v349 = v372;
											break 'b57;
										}
									} else {
										v349 = v343;
										break 'b57;
									}
								} else {
									v349 = splat64(v325 as u64);
									break 'b57;
								}
							}
							v350 = v349;
							v351 = v350;
							v352 = v5.wrapping_shl(v2 as u32);
							v353 = and_r(v351, splat64(v352 as u64));
							v354 = ne64(v353, splat64(v4 as u64));
							v355 = v354;
							v356 = bic_r(v188, v355);
							v357 = lo::<8, 16>(v351);
							v358 = orr_r(splat(v33 as u32), v357);
							v359 = bsl_r(v356, v357, v358);
							v360 = bsl_r(v188, v359, splat(v31 as u32));
							v361 = cat_w(v68, R([vdupq_n_u32(0); 8]));
							v362 = mul64(v361, splat64(v19 as u64));
							v363 = add64(splat64(v13 as u64), v362);
							{ let a = { let i = words8(v68); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v13 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v360); let ys = [0; 32]; let b = bits(&v188); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v330 = v360;
							break 'b51;
						} else {
							v330 = splat(v31 as u32);
							break 'b51;
						}
					}
					'b66: {
						v331 = ceq_r(v70, splat(v34 as u32));
						v332 = v331;
						v333 = and_r(v10, v332);
						v334 = any(&v333);
						if v334 {
							v398 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((v1 as u32) % 32) as i32)))));
							v399 = cat_w(v398, R([vdupq_n_u32(0); 8]));
							v400 = mul64(v399, splat64(v19 as u64));
							v401 = add64(splat64(v14 as u64), v400);
							v402 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((v0 as u32) % 32) as i32)))));
							v403 = and_r(v402, splat(v34 as u32));
							v404 = R(core::array::from_fn(|r| vshlq_u32(splat(v20 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v403.0[r], vdupq_n_u32(31))))));
							{ let a = { let i = words8(v398); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v14 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v404); let ys = [0; 32]; let b = bits(&v333); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v408 = cge_r(v68, splat(v37 as u32));
					v409 = v408;
					v410 = and_r(v10, v409);
					v411 = bic_r(v10, v410);
					v412 = any(&v411);
					if v412 {
						(v416, v417, v418, v419, v420, v421, v422, v423) = (v411, splat(v26 as u32), v330, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), splat64(v32 as u64), splat64(v32 as u64), splat(v23 as u32));
						'l74: loop {
							'b84: {
								v424 = any(&v416);
								if v424 {
									'b85: {
										v435 = clt_r(v417, splat(v35 as u32));
										v436 = (words8(v435)[first(&v416)] != 0);
										if v436 {
											v439 = and_r(v418, splat(v33 as u32));
											v440 = cne_r(v439, splat(v26 as u32));
											v441 = clt_r(v418, splat(v36 as u32));
											v442 = and_r(v440, v441);
											v443 = bsl_r(v416, v442, splat(if v436 { u32::MAX } else { 0 }));
											v446 = v443;
											break 'b85;
										} else {
											v446 = splat(if v436 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v447 = v446;
									v448 = and_r(v416, v447);
									v449 = any(&v448);
									if v449 {
										'b98: {
											v451 = v33.wrapping_sub(v20);
											v452 = and_r(v418, splat(v451 as u32));
											v453 = R(core::array::from_fn(|r| vshlq_u32(v452.0[r], vdupq_n_s32(-(((v1 as u32) % 32) as i32)))));
											v454 = cat_w(v453, R([vdupq_n_u32(0); 8]));
											v455 = mul64(v454, splat64(v19 as u64));
											v456 = add64(splat64(v14 as u64), v455);
											v457 = { let a = { let i = words8(v453); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v14 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v448); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v458 = bsl_r(v448, v457, v419);
											v459 = cge_r(v452, v179);
											v460 = R(core::array::from_fn(|r| vshlq_u32(v452.0[r], vdupq_n_s32(-(((v0 as u32) % 32) as i32)))));
											v461 = and_r(v460, splat(v34 as u32));
											v462 = R(core::array::from_fn(|r| vshlq_u32(v458.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v461.0[r], vdupq_n_u32(31)))))));
											v463 = and_r(v462, splat(v20 as u32));
											v464 = cne_r(v463, splat(v26 as u32));
											v465 = orr_r(v459, v464);
											v466 = bsl_r(v448, v465, v420);
											v467 = v466;
											v468 = and_r(v448, v467);
											v469 = any(&v468);
											if v469 {
												v472 = cat_w(v452, R([vdupq_n_u32(0); 8]));
												v473 = mul64(v472, splat64(v19 as u64));
												v474 = add64(splat64(v13 as u64), v473);
												v475 = { let a = { let i = words8(v452); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v13 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v468); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v476 = bsl_r(v468, v475, splat(v36 as u32));
												v479 = v476;
												break 'b98;
											} else {
												v479 = splat(v36 as u32);
												break 'b98;
											}
										}
										'b110: {
											v480 = ceq_r(v479, splat(v36 as u32));
											v481 = v480;
											v482 = and_r(v448, v481);
											v483 = any(&v482);
											if v483 {
												'b115: {
													v485 = ceq_r(v452, splat(v26 as u32));
													v486 = v485;
													v487 = and_r(v482, v486);
													v488 = (v31 as u64);
													v489 = bsl_w(v487, splat64(v488 as u64), v421);
													v490 = bic_r(v482, v487);
													v491 = any(&v490);
													if v491 {
														v502 = sub_r(v452, splat(v20 as u32));
														v503 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v490, v11, v12, v11, v26, v502);
														v504 = bsl_w(v490, v503, v422);
														v505 = and_r(v504, splat64(v5 as u64));
														v506 = eq64(v505, splat64(v4 as u64));
														v507 = v506;
														v508 = and_r(v490, v507);
														v509 = cat_w(v502, R([vdupq_n_u32(0); 8]));
														v510 = bsl_w(v508, v509, v489);
														v511 = orr_r(v487, v508);
														v512 = bic_r(v490, v511);
														v513 = any(&v512);
														if v513 {
															v530 = shr64(v504, (v3 as u32) % 64);
															v531 = lo::<8, 16>(v530);
															v532 = sub_r(v531, splat(v20 as u32));
															v533 = cge_r(v532, v452);
															v534 = v533;
															v535 = and_r(v512, v534);
															v536 = bsl_w(v535, splat64(v488 as u64), v510);
															v537 = orr_r(v511, v535);
															v538 = bic_r(v512, v537);
															v539 = any(&v538);
															if v539 {
																v542 = sub_r(v452, v531);
																v543 = and_r(v504, splat64(v3 as u64));
																v544 = ne64(v543, splat64(v4 as u64));
																v545 = v544;
																v546 = and_r(v538, v545);
																v547 = cat_w(v542, R([vdupq_n_u32(0); 8]));
																v548 = bsl_w(v546, v547, v536);
																v549 = orr_r(v537, v546);
																v550 = bic_r(v538, v549);
																v551 = ceq_r(v542, splat(v26 as u32));
																v552 = v551;
																v553 = and_r(v550, v552);
																v554 = bsl_w(v553, splat64(v488 as u64), v548);
																v555 = orr_r(v549, v553);
																v556 = bic_r(v550, v555);
																v557 = v5.wrapping_shl(v2 as u32);
																v558 = orr_r(splat64(v557 as u64), v547);
																v559 = bsl_w(v556, v558, v554);
																(v516, v517) = (v559, v504);
																break 'b115;
															} else {
																(v516, v517) = (v536, v504);
																break 'b115;
															}
														} else {
															(v516, v517) = (v510, v504);
															break 'b115;
														}
													} else {
														(v516, v517) = (v489, v422);
														break 'b115;
													}
												}
												v518 = v5.wrapping_shl(v2 as u32);
												v519 = and_r(v516, splat64(v518 as u64));
												v520 = ne64(v519, splat64(v4 as u64));
												v521 = v520;
												v522 = and_r(v482, v521);
												v523 = bic_r(v482, v521);
												v524 = lo::<8, 16>(v516);
												v525 = orr_r(splat(v33 as u32), v524);
												v526 = bsl_r(v522, v525, v423);
												v527 = bsl_r(v523, v524, v526);
												v528 = bsl_r(v482, v527, v479);
												(v494, v495, v496, v497) = (v528, v516, v517, v527);
												break 'b110;
											} else {
												(v494, v495, v496, v497) = (v479, v421, v422, v423);
												break 'b110;
											}
										}
										v498 = bsl_r(v448, v494, v418);
										v499 = bic_r(v448, v410);
										v500 = any(&v499);
										if v500 {
											v562 = add_r(v417, splat(v20 as u32));
											v563 = bsl_r(v499, v562, v417);
											(v416, v417, v418, v419, v420, v421, v422, v423) = (v499, v563, v498, v458, v466, v495, v496, v497);
											continue 'l74;
										} else {
											v426 = v498;
											break 'b84;
										}
									} else {
										v426 = v418;
										break 'b84;
									}
								} else {
									v426 = v418;
									break 'b84;
								}
							}
							'b92: {
								v427 = and_r(v426, splat(v33 as u32));
								v428 = cne_r(v427, splat(v26 as u32));
								v429 = clt_r(v426, splat(v36 as u32));
								v430 = and_r(v428, v429);
								v431 = v430;
								v432 = and_r(v411, v431);
								v433 = any(&v432);
								if v433 {
									'b97: {
										v566 = v33.wrapping_sub(v20);
										v567 = and_r(v426, splat(v566 as u32));
										v568 = ceq_r(v567, splat(v26 as u32));
										v569 = v568;
										v570 = and_r(v432, v569);
										v571 = (v31 as u64);
										v572 = bic_r(v432, v570);
										v573 = any(&v572);
										if v573 {
											v582 = sub_r(v567, splat(v20 as u32));
											v583 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v572, v11, v12, v11, v26, v582);
											v584 = and_r(v583, splat64(v5 as u64));
											v585 = eq64(v584, splat64(v4 as u64));
											v586 = v585;
											v587 = and_r(v572, v586);
											v588 = cat_w(v582, R([vdupq_n_u32(0); 8]));
											v589 = bsl_w(v587, v588, splat64(v571 as u64));
											v590 = orr_r(v570, v587);
											v591 = bic_r(v572, v590);
											v592 = any(&v591);
											if v592 {
												v595 = shr64(v583, (v3 as u32) % 64);
												v596 = lo::<8, 16>(v595);
												v597 = sub_r(v596, splat(v20 as u32));
												v598 = cge_r(v597, v567);
												v599 = v598;
												v600 = and_r(v591, v599);
												v601 = bsl_w(v600, splat64(v571 as u64), v589);
												v602 = orr_r(v590, v600);
												v603 = bic_r(v591, v602);
												v604 = any(&v603);
												if v604 {
													v607 = sub_r(v567, v596);
													v608 = and_r(v583, splat64(v3 as u64));
													v609 = ne64(v608, splat64(v4 as u64));
													v610 = v609;
													v611 = and_r(v603, v610);
													v612 = cat_w(v607, R([vdupq_n_u32(0); 8]));
													v613 = bsl_w(v611, v612, v601);
													v614 = orr_r(v602, v611);
													v615 = bic_r(v603, v614);
													v616 = ceq_r(v607, splat(v26 as u32));
													v617 = v616;
													v618 = and_r(v615, v617);
													v619 = bsl_w(v618, splat64(v571 as u64), v613);
													v620 = orr_r(v614, v618);
													v621 = bic_r(v615, v620);
													v622 = v5.wrapping_shl(v2 as u32);
													v623 = orr_r(splat64(v622 as u64), v612);
													v624 = bsl_w(v621, v623, v619);
													(v627, v628, v629, v630) = (v432, v624, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												} else {
													(v627, v628, v629, v630) = (v432, v601, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												}
											} else {
												(v627, v628, v629, v630) = (v432, v589, splat64(v32 as u64), splat64(v32 as u64));
												break 'b97;
											}
										} else {
											(v627, v628, v629, v630) = (v432, splat64(v571 as u64), splat64(v32 as u64), splat64(v32 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v631 = any(&v627);
											if v631 {
												v636 = v5.wrapping_shl(v2 as u32);
												v637 = and_r(v628, splat64(v636 as u64));
												v638 = ne64(v637, splat64(v4 as u64));
												v639 = v638;
												v640 = and_r(v627, v639);
												v641 = any(&v640);
												if v641 {
													'b120: {
														v644 = lo::<8, 16>(v628);
														v645 = ceq_r(v644, splat(v26 as u32));
														v646 = v645;
														v647 = and_r(v640, v646);
														v648 = bsl_w(v647, splat64(v571 as u64), v629);
														v649 = bic_r(v640, v647);
														v650 = any(&v649);
														if v650 {
															v653 = sub_r(v644, splat(v20 as u32));
															v654 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v649, v11, v12, v11, v26, v653);
															v655 = bsl_w(v649, v654, v630);
															v656 = and_r(v655, splat64(v5 as u64));
															v657 = eq64(v656, splat64(v4 as u64));
															v658 = v657;
															v659 = and_r(v649, v658);
															v660 = cat_w(v653, R([vdupq_n_u32(0); 8]));
															v661 = bsl_w(v659, v660, v648);
															v662 = orr_r(v647, v659);
															v663 = bic_r(v649, v662);
															v664 = any(&v663);
															if v664 {
																v671 = shr64(v655, (v3 as u32) % 64);
																v672 = lo::<8, 16>(v671);
																v673 = sub_r(v672, splat(v20 as u32));
																v674 = cge_r(v673, v644);
																v675 = v674;
																v676 = and_r(v663, v675);
																v677 = bsl_w(v676, splat64(v571 as u64), v661);
																v678 = orr_r(v662, v676);
																v679 = bic_r(v663, v678);
																v680 = any(&v679);
																if v680 {
																	v683 = sub_r(v644, v672);
																	v684 = and_r(v655, splat64(v3 as u64));
																	v685 = ne64(v684, splat64(v4 as u64));
																	v686 = v685;
																	v687 = and_r(v679, v686);
																	v688 = cat_w(v683, R([vdupq_n_u32(0); 8]));
																	v689 = bsl_w(v687, v688, v677);
																	v690 = orr_r(v678, v687);
																	v691 = bic_r(v679, v690);
																	v692 = ceq_r(v683, splat(v26 as u32));
																	v693 = v692;
																	v694 = and_r(v691, v693);
																	v695 = bsl_w(v694, splat64(v571 as u64), v689);
																	v696 = orr_r(v690, v694);
																	v697 = bic_r(v691, v696);
																	v698 = orr_r(splat64(v636 as u64), v688);
																	v699 = bsl_w(v697, v698, v695);
																	(v667, v668) = (v699, v655);
																	break 'b120;
																} else {
																	(v667, v668) = (v677, v655);
																	break 'b120;
																}
															} else {
																(v667, v668) = (v661, v655);
																break 'b120;
															}
														} else {
															(v667, v668) = (v648, v630);
															break 'b120;
														}
													}
													v669 = bsl_w(v640, v667, v628);
													(v627, v628, v629, v630) = (v640, v669, v667, v668);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v633 = lo::<8, 16>(v628);
										v634 = bsl_r(v432, v633, v426);
										v576 = v634;
										break 'b92;
									}
								} else {
									v576 = v426;
									break 'b92;
								}
							}
							v577 = cat_w(v68, R([vdupq_n_u32(0); 8]));
							v578 = mul64(v577, splat64(v19 as u64));
							v579 = add64(splat64(v13 as u64), v578);
							{ let a = { let i = words8(v68); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v13 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v576); let ys = [0; 32]; let b = bits(&v411); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `parent_back`'s chunk of every lane.
unsafe fn b0_parent_back_f(cx: Cx) {
	let mut v0: u32;
	let mut v1: u32;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: bool;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<8>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: R<8>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: bool;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: bool;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: bool;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v95: R<8>;
	let mut v93: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v113: R<8>;
	let mut v117: bool;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: bool;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v128: R<16>;
	let mut v129: R<16>;
	let mut v130: R<16>;
	let mut v119: u64;
	let mut v120: R<8>;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: R<8>;
	let mut v148: R<8>;
	let mut v149: bool;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: bool;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v169: u32;
	let mut v170: bool;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: bool;
	let mut v154: bool;
	let mut v175: u64;
	let mut v176: R<8>;
	let mut v179: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: bool;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: bool;
	let mut v189: R<16>;
	let mut v190: R<16>;
	let mut v191: R<16>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: u64;
	let mut v196: R<8>;
	let mut v197: bool;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: R<8>;
	let mut v323: u64;
	let mut v324: R<8>;
	let mut v325: bool;
	let mut v328: R<8>;
	let mut v200: R<8>;
	let mut v201: R<16>;
	let mut v202: R<16>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<16>;
	let mut v207: R<16>;
	let mut v208: R<8>;
	let mut v209: R<8>;
	let mut v210: bool;
	let mut v245: R<8>;
	let mut v246: R<16>;
	let mut v247: R<16>;
	let mut v248: R<16>;
	let mut v333: R<8>;
	let mut v334: R<16>;
	let mut v335: R<16>;
	let mut v336: R<8>;
	let mut v337: R<8>;
	let mut v338: R<8>;
	let mut v339: R<16>;
	let mut v340: R<16>;
	let mut v341: R<8>;
	let mut v342: R<8>;
	let mut v343: bool;
	let mut v346: R<16>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v331: bool;
	let mut v213: R<16>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v222: bool;
	let mut v249: bool;
	let mut v363: R<16>;
	let mut v364: R<8>;
	let mut v365: R<8>;
	let mut v366: R<8>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: R<16>;
	let mut v370: R<8>;
	let mut v371: R<8>;
	let mut v372: bool;
	let mut v347: R<16>;
	let mut v348: R<16>;
	let mut v349: u64;
	let mut v350: R<16>;
	let mut v351: R<8>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v354: R<8>;
	let mut v355: R<8>;
	let mut v356: R<8>;
	let mut v357: R<8>;
	let mut v358: R<16>;
	let mut v359: R<16>;
	let mut v360: R<16>;
	let mut v361: R<8>;
	let mut v395: R<8>;
	let mut v396: R<16>;
	let mut v397: R<16>;
	let mut v398: R<16>;
	let mut v399: R<8>;
	let mut v400: R<8>;
	let mut v401: R<8>;
	let mut v402: R<8>;
	let mut v225: R<8>;
	let mut v226: R<16>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<16>;
	let mut v231: R<16>;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v237: R<16>;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: u64;
	let mut v241: R<16>;
	let mut v242: R<16>;
	let mut v254: u64;
	let mut v255: R<16>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: bool;
	let mut v375: R<8>;
	let mut v376: R<16>;
	let mut v377: R<8>;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: R<16>;
	let mut v381: R<16>;
	let mut v382: R<8>;
	let mut v383: R<8>;
	let mut v384: R<8>;
	let mut v385: R<8>;
	let mut v386: R<8>;
	let mut v387: R<16>;
	let mut v388: R<8>;
	let mut v389: R<8>;
	let mut v390: u64;
	let mut v391: R<16>;
	let mut v392: R<16>;
	let mut v405: R<8>;
	let mut v406: R<8>;
	let mut v407: R<8>;
	let mut v408: bool;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v266: R<16>;
	let mut v267: R<8>;
	let mut v268: bool;
	let mut v251: R<8>;
	let mut v252: R<8>;
	let mut v412: R<8>;
	let mut v413: R<8>;
	let mut v414: R<8>;
	let mut v415: R<8>;
	let mut v416: R<8>;
	let mut v417: R<16>;
	let mut v418: R<16>;
	let mut v419: R<8>;
	let mut v271: R<8>;
	let mut v272: R<16>;
	let mut v273: R<16>;
	let mut v274: R<16>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v280: R<8>;
	let mut v281: R<8>;
	let mut v282: bool;
	let mut v285: R<16>;
	let mut v286: R<16>;
	let mut v420: bool;
	let mut v289: R<16>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: R<16>;
	let mut v296: R<8>;
	let mut v297: R<8>;
	let mut v298: bool;
	let mut v287: R<16>;
	let mut v431: R<8>;
	let mut v432: bool;
	let mut v422: R<8>;
	let mut v301: R<8>;
	let mut v302: R<16>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: R<8>;
	let mut v306: R<16>;
	let mut v307: R<16>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v313: R<16>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: R<16>;
	let mut v317: R<16>;
	let mut v435: R<8>;
	let mut v436: R<8>;
	let mut v437: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v442: R<8>;
	let mut v423: R<8>;
	let mut v424: R<8>;
	let mut v425: R<8>;
	let mut v426: R<8>;
	let mut v427: R<8>;
	let mut v428: R<8>;
	let mut v429: bool;
	let mut v443: R<8>;
	let mut v444: R<8>;
	let mut v445: bool;
	let mut v562: u32;
	let mut v563: R<8>;
	let mut v564: R<8>;
	let mut v565: R<8>;
	let mut v566: R<8>;
	let mut v567: u64;
	let mut v568: R<8>;
	let mut v569: bool;
	let mut v572: R<8>;
	let mut v447: u32;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: R<16>;
	let mut v451: R<16>;
	let mut v452: R<16>;
	let mut v453: R<8>;
	let mut v454: R<8>;
	let mut v455: R<8>;
	let mut v456: R<8>;
	let mut v457: R<8>;
	let mut v458: R<8>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: bool;
	let mut v578: R<8>;
	let mut v579: R<16>;
	let mut v580: R<16>;
	let mut v581: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<16>;
	let mut v585: R<16>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: bool;
	let mut v623: R<8>;
	let mut v624: R<16>;
	let mut v625: R<16>;
	let mut v626: R<16>;
	let mut v573: R<16>;
	let mut v574: R<16>;
	let mut v575: R<16>;
	let mut v576: R<8>;
	let mut v468: R<16>;
	let mut v469: R<16>;
	let mut v470: R<16>;
	let mut v471: R<8>;
	let mut v472: R<8>;
	let mut v475: R<8>;
	let mut v591: R<16>;
	let mut v592: R<8>;
	let mut v593: R<8>;
	let mut v594: R<8>;
	let mut v595: R<8>;
	let mut v596: R<8>;
	let mut v597: R<16>;
	let mut v598: R<8>;
	let mut v599: R<8>;
	let mut v600: bool;
	let mut v627: bool;
	let mut v476: R<8>;
	let mut v477: R<8>;
	let mut v478: R<8>;
	let mut v479: bool;
	let mut v603: R<8>;
	let mut v604: R<16>;
	let mut v605: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: R<16>;
	let mut v609: R<16>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v614: R<8>;
	let mut v615: R<16>;
	let mut v616: R<8>;
	let mut v617: R<8>;
	let mut v618: u64;
	let mut v619: R<16>;
	let mut v620: R<16>;
	let mut v632: u64;
	let mut v633: R<16>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v636: R<8>;
	let mut v637: bool;
	let mut v481: R<8>;
	let mut v482: R<8>;
	let mut v483: R<8>;
	let mut v484: u64;
	let mut v485: R<16>;
	let mut v486: R<8>;
	let mut v487: bool;
	let mut v490: R<8>;
	let mut v491: R<16>;
	let mut v492: R<16>;
	let mut v493: R<8>;
	let mut v640: R<8>;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: R<16>;
	let mut v645: R<8>;
	let mut v646: bool;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v498: R<8>;
	let mut v499: R<16>;
	let mut v500: R<16>;
	let mut v501: R<16>;
	let mut v502: R<8>;
	let mut v503: R<8>;
	let mut v504: R<8>;
	let mut v505: R<16>;
	let mut v506: R<16>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v509: bool;
	let mut v512: R<16>;
	let mut v513: R<16>;
	let mut v494: R<8>;
	let mut v495: R<8>;
	let mut v496: bool;
	let mut v649: R<8>;
	let mut v650: R<16>;
	let mut v651: R<16>;
	let mut v652: R<16>;
	let mut v653: R<8>;
	let mut v654: R<8>;
	let mut v655: R<8>;
	let mut v656: R<16>;
	let mut v657: R<16>;
	let mut v658: R<8>;
	let mut v659: R<8>;
	let mut v660: bool;
	let mut v663: R<16>;
	let mut v664: R<16>;
	let mut v526: R<16>;
	let mut v527: R<8>;
	let mut v528: R<8>;
	let mut v529: R<8>;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v532: R<16>;
	let mut v533: R<8>;
	let mut v534: R<8>;
	let mut v535: bool;
	let mut v514: u64;
	let mut v515: R<16>;
	let mut v516: R<8>;
	let mut v517: R<8>;
	let mut v518: R<8>;
	let mut v519: R<8>;
	let mut v520: R<8>;
	let mut v521: R<8>;
	let mut v522: R<8>;
	let mut v523: R<8>;
	let mut v524: R<8>;
	let mut v558: R<8>;
	let mut v559: R<8>;
	let mut v667: R<16>;
	let mut v668: R<8>;
	let mut v669: R<8>;
	let mut v670: R<8>;
	let mut v671: R<8>;
	let mut v672: R<8>;
	let mut v673: R<16>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v676: bool;
	let mut v665: R<16>;
	let mut v538: R<8>;
	let mut v539: R<16>;
	let mut v540: R<8>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: R<16>;
	let mut v544: R<16>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v548: R<8>;
	let mut v549: R<8>;
	let mut v550: R<16>;
	let mut v551: R<8>;
	let mut v552: R<8>;
	let mut v553: u64;
	let mut v554: R<16>;
	let mut v555: R<16>;
	let mut v679: R<8>;
	let mut v680: R<16>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v684: R<16>;
	let mut v685: R<16>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v691: R<16>;
	let mut v692: R<8>;
	let mut v693: R<8>;
	let mut v694: R<16>;
	let mut v695: R<16>;
	'b5: {
		v0 = 5u32;
		v1 = 10u32;
		v2 = 32u64;
		v3 = 2u64;
		v4 = 0u64;
		v5 = 1u64;
		v6 = 384u64;
		v7 = false;
		v8 = 0u64;
		v9 = 128u64;
		v10 = R([vdupq_n_u32(u32::MAX); 8]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as u64);
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v19 = 4u64;
		v20 = 1u32;
		v21 = 2u32;
		v22 = R([vdupq_n_u32(0); 8]);
		v23 = 0u32;
		v24 = 1023u32;
		v25 = 1024u32;
		v26 = 0u32;
		v27 = 256u32;
		v28 = true;
		v29 = 65536u32;
		v30 = false;
		v31 = 4294967295u32;
		v32 = 0u64;
		v33 = 2147483648u32;
		v34 = 31u32;
		v35 = 7u32;
		v36 = 4294967294u32;
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		v38 = (v17 != 0);
		if v38 {
			v40 = (if (v26 as usize) < 3 { cx.l.group[(v26 as usize)] } else { 0 }) as u32;
			v41 = (v18 as u64);
			v42 = v41.wrapping_mul(v19);
			v43 = v17.wrapping_add(v42);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = (v40 >= v44);
			if v45 {
				return;
			} else {
				v49 = (if (v20 as usize) < 3 { cx.l.group[(v20 as usize)] } else { 0 }) as u32;
				v50 = v18.wrapping_add(v20);
				v51 = (v50 as u64);
				v52 = v51.wrapping_mul(v19);
				v53 = v17.wrapping_add(v52);
				v54 = (((v53 as u64)) as *const u32).read_unaligned();
				v55 = (v49 >= v54);
				if v55 {
					return;
				} else {
					v58 = (if (v21 as usize) < 3 { cx.l.group[(v21 as usize)] } else { 0 }) as u32;
					v59 = v18.wrapping_add(v21);
					v60 = (v59 as u64);
					v61 = v60.wrapping_mul(v19);
					v62 = v17.wrapping_add(v61);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					v64 = (v58 >= v63);
					if v64 {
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
	v68 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v69 = iota(cx.lid0);
	v70 = and_r(v69, splat(v34 as u32));
	v71 = v37.wrapping_add(v24);
	v72 = v71.checked_div(v25).unwrap_or(0);
	v73 = v72.wrapping_add(v20);
	v74 = v15.wrapping_add(v9);
	v75 = v73.wrapping_add(v27);
	v76 = v75.wrapping_sub(v20);
	v77 = v76.checked_div(v27).unwrap_or(0);
	(v79, v80, v81, v82, v83) = (v10, splat(v23 as u32), splat(v23 as u32), v22, splat(v23 as u32));
	'l8: loop {
		'b13: {
			v84 = v74.wrapping_add(v8);
			v85 = (if any(&v79) { AtomicU32::from_ptr((v84 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			v86 = bsl_r(v79, splat(v85 as u32), v80);
			v87 = clt_r(v86, splat(v77 as u32));
			v88 = (words8(v87)[first(&v79)] != 0);
			if v88 {
				v90 = { let b = bits(&v79); let x = (v20 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v84 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v91 = bsl_r(v79, v90, v81);
				v95 = v91;
				break 'b13;
			} else {
				v93 = bsl_r(v79, splat(v77 as u32), v81);
				v95 = v93;
				break 'b13;
			}
		}
		'b17: {
			v96 = cge_r(v95, splat(v77 as u32));
			v97 = v96;
			v98 = and_r(v79, v97);
			v99 = orr_r(v82, v98);
			v100 = bic_r(v79, v99);
			v101 = any(&v100);
			if v101 {
				v103 = mul_r(v95, splat(v27 as u32));
				v104 = add_r(v103, splat(v27 as u32));
				v105 = clt_r(v104, splat(v73 as u32));
				v106 = v105;
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v109 = bsl_r(v107, v104, v83);
				v110 = bsl_r(v108, splat(v73 as u32), v109);
				(v115, v116) = (v100, v103);
				'l16: loop {
					'b24: {
						v117 = any(&v115);
						if v117 {
							v122 = clt_r(v116, v110);
							v123 = v122;
							v124 = and_r(v115, v123);
							v125 = any(&v124);
							if v125 {
								v128 = cat_w(v116, R([vdupq_n_u32(0); 8]));
								v129 = mul64(v128, splat64(v19 as u64));
								v130 = add64(splat64(v14 as u64), v129);
								{ let i = words8(v116); stj_u32(v124, splat(v26 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v125 {
									v134 = add_r(v116, splat(v20 as u32));
									v135 = bsl_r(v124, v134, v116);
									(v115, v116) = (v124, v135);
									continue 'l16;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					v119 = v74.wrapping_add(v9);
					{ let b = bits(&v100); let x = (v20 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v119 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					v113 = v110;
					break 'b17;
				}
			} else {
				v113 = v83;
				break 'b17;
			}
		}
		if v101 {
			(v79, v80, v81, v82, v83) = (v100, v86, v95, v99, v113);
			continue 'l8;
		} else {
			(v140, v141, v142, v143, v144) = (v10, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), v22, splat(v26 as u32));
			'l25: loop {
				'b30: {
					v145 = v74.wrapping_add(v9);
					v146 = (if any(&v140) { AtomicU32::from_ptr((v145 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					v147 = bsl_r(v140, splat(v146 as u32), v141);
					v148 = cge_r(v147, splat(v77 as u32));
					v149 = (words8(v148)[first(&v140)] != 0);
					if v149 {
						v156 = bsl_r(v140, splat(if v28 { u32::MAX } else { 0 }), v142);
						v157 = orr_r(v143, v140);
						(v160, v161) = (v157, v156);
						break 'b30;
					} else {
						(v160, v161) = (v143, v142);
						break 'b30;
					}
				}
				'b35: {
					v162 = bic_r(v140, v160);
					v163 = any(&v162);
					if v163 {
						v165 = add_r(v144, splat(v20 as u32));
						v166 = bsl_r(v162, v165, v144);
						if v163 {
							v169 = (words8(v166)[first(&v162)] as u32);
							v170 = (v169 < v29);
							if v170 {
								(v140, v141, v142, v143, v144) = (v162, v147, v161, v160, v166);
								continue 'l25;
							} else {
								break 'b35;
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				'b40: {
					v151 = bic_r(v10, v160);
					v152 = bsl_r(v151, splat(if v7 { u32::MAX } else { 0 }), v161);
					v153 = (words8(v152)[first(&v10)] != 0);
					v154 = (!v153);
					if v154 {
						v175 = v15.wrapping_add(v6);
						{ let b = bits(&v10); let x = (v20 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v175 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v179 = sub_r(v68, v69);
				if v154 {
					v181 = clt_r(v68, splat(v37 as u32));
					v182 = v181;
					v183 = any(&v182);
					if v183 {
						'b54: {
							v189 = cat_w(v68, R([vdupq_n_u32(0); 8]));
							v190 = mul64(v189, splat64(v19 as u64));
							v191 = add64(splat64(v13 as u64), v190);
							v192 = ceq_r(v68, splat(v26 as u32));
							v193 = v192;
							v194 = and_r(v182, v193);
							v195 = (v31 as u64);
							v196 = bic_r(v182, v194);
							v197 = any(&v196);
							if v197 {
								v200 = sub_r(v68, splat(v20 as u32));
								v201 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v196, v11, v12, v11, v26, v200);
								v202 = and_r(v201, splat64(v5 as u64));
								v203 = eq64(v202, splat64(v4 as u64));
								v204 = v203;
								v205 = and_r(v196, v204);
								v206 = cat_w(v200, R([vdupq_n_u32(0); 8]));
								v207 = bsl_w(v205, v206, splat64(v195 as u64));
								v208 = orr_r(v194, v205);
								v209 = bic_r(v196, v208);
								v210 = any(&v209);
								if v210 {
									v213 = shr64(v201, (v3 as u32) % 64);
									v214 = lo::<8, 16>(v213);
									v215 = sub_r(v214, splat(v20 as u32));
									v216 = cge_r(v215, v68);
									v217 = v216;
									v218 = and_r(v209, v217);
									v219 = bsl_w(v218, splat64(v195 as u64), v207);
									v220 = orr_r(v208, v218);
									v221 = bic_r(v209, v220);
									v222 = any(&v221);
									if v222 {
										v225 = sub_r(v68, v214);
										v226 = and_r(v201, splat64(v3 as u64));
										v227 = ne64(v226, splat64(v4 as u64));
										v228 = v227;
										v229 = and_r(v221, v228);
										v230 = cat_w(v225, R([vdupq_n_u32(0); 8]));
										v231 = bsl_w(v229, v230, v219);
										v232 = orr_r(v220, v229);
										v233 = bic_r(v221, v232);
										v234 = ceq_r(v225, splat(v26 as u32));
										v235 = v234;
										v236 = and_r(v233, v235);
										v237 = bsl_w(v236, splat64(v195 as u64), v231);
										v238 = orr_r(v232, v236);
										v239 = bic_r(v233, v238);
										v240 = v5.wrapping_shl(v2 as u32);
										v241 = orr_r(splat64(v240 as u64), v230);
										v242 = bsl_w(v239, v241, v237);
										(v245, v246, v247, v248) = (v182, v242, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									} else {
										(v245, v246, v247, v248) = (v182, v219, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									}
								} else {
									(v245, v246, v247, v248) = (v182, v207, splat64(v32 as u64), splat64(v32 as u64));
									break 'b54;
								}
							} else {
								(v245, v246, v247, v248) = (v182, splat64(v195 as u64), splat64(v32 as u64), splat64(v32 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v249 = any(&v245);
								if v249 {
									v254 = v5.wrapping_shl(v2 as u32);
									v255 = and_r(v246, splat64(v254 as u64));
									v256 = ne64(v255, splat64(v4 as u64));
									v257 = v256;
									v258 = and_r(v245, v257);
									v259 = any(&v258);
									if v259 {
										'b77: {
											v262 = lo::<8, 16>(v246);
											v263 = ceq_r(v262, splat(v26 as u32));
											v264 = v263;
											v265 = and_r(v258, v264);
											v266 = bsl_w(v265, splat64(v195 as u64), v247);
											v267 = bic_r(v258, v265);
											v268 = any(&v267);
											if v268 {
												v271 = sub_r(v262, splat(v20 as u32));
												v272 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v267, v11, v12, v11, v26, v271);
												v273 = bsl_w(v267, v272, v248);
												v274 = and_r(v273, splat64(v5 as u64));
												v275 = eq64(v274, splat64(v4 as u64));
												v276 = v275;
												v277 = and_r(v267, v276);
												v278 = cat_w(v271, R([vdupq_n_u32(0); 8]));
												v279 = bsl_w(v277, v278, v266);
												v280 = orr_r(v265, v277);
												v281 = bic_r(v267, v280);
												v282 = any(&v281);
												if v282 {
													v289 = shr64(v273, (v3 as u32) % 64);
													v290 = lo::<8, 16>(v289);
													v291 = sub_r(v290, splat(v20 as u32));
													v292 = cge_r(v291, v262);
													v293 = v292;
													v294 = and_r(v281, v293);
													v295 = bsl_w(v294, splat64(v195 as u64), v279);
													v296 = orr_r(v280, v294);
													v297 = bic_r(v281, v296);
													v298 = any(&v297);
													if v298 {
														v301 = sub_r(v262, v290);
														v302 = and_r(v273, splat64(v3 as u64));
														v303 = ne64(v302, splat64(v4 as u64));
														v304 = v303;
														v305 = and_r(v297, v304);
														v306 = cat_w(v301, R([vdupq_n_u32(0); 8]));
														v307 = bsl_w(v305, v306, v295);
														v308 = orr_r(v296, v305);
														v309 = bic_r(v297, v308);
														v310 = ceq_r(v301, splat(v26 as u32));
														v311 = v310;
														v312 = and_r(v309, v311);
														v313 = bsl_w(v312, splat64(v195 as u64), v307);
														v314 = orr_r(v308, v312);
														v315 = bic_r(v309, v314);
														v316 = orr_r(splat64(v254 as u64), v306);
														v317 = bsl_w(v315, v316, v313);
														(v285, v286) = (v317, v273);
														break 'b77;
													} else {
														(v285, v286) = (v295, v273);
														break 'b77;
													}
												} else {
													(v285, v286) = (v279, v273);
													break 'b77;
												}
											} else {
												(v285, v286) = (v266, v248);
												break 'b77;
											}
										}
										v287 = bsl_w(v258, v285, v246);
										(v245, v246, v247, v248) = (v258, v287, v285, v286);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							v251 = lo::<8, 16>(v246);
							{ let a = { let i = words8(v68); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v13 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v251); let ys = [0; 32]; let b = bits(&v182); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v185 = clt_r(v68, splat(v37 as u32));
						v186 = v185;
						v187 = any(&v186);
						if v187 {
							'b57: {
								v320 = ceq_r(v68, splat(v26 as u32));
								v321 = v320;
								v322 = and_r(v186, v321);
								v323 = (v31 as u64);
								v324 = bic_r(v186, v322);
								v325 = any(&v324);
								if v325 {
									v333 = sub_r(v68, splat(v20 as u32));
									v334 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v324, v11, v12, v11, v26, v333);
									v335 = and_r(v334, splat64(v5 as u64));
									v336 = eq64(v335, splat64(v4 as u64));
									v337 = v336;
									v338 = and_r(v324, v337);
									v339 = cat_w(v333, R([vdupq_n_u32(0); 8]));
									v340 = bsl_w(v338, v339, splat64(v323 as u64));
									v341 = orr_r(v322, v338);
									v342 = bic_r(v324, v341);
									v343 = any(&v342);
									if v343 {
										v363 = shr64(v334, (v3 as u32) % 64);
										v364 = lo::<8, 16>(v363);
										v365 = sub_r(v364, splat(v20 as u32));
										v366 = cge_r(v365, v68);
										v367 = v366;
										v368 = and_r(v342, v367);
										v369 = bsl_w(v368, splat64(v323 as u64), v340);
										v370 = orr_r(v341, v368);
										v371 = bic_r(v342, v370);
										v372 = any(&v371);
										if v372 {
											v375 = sub_r(v68, v364);
											v376 = and_r(v334, splat64(v3 as u64));
											v377 = ne64(v376, splat64(v4 as u64));
											v378 = v377;
											v379 = and_r(v371, v378);
											v380 = cat_w(v375, R([vdupq_n_u32(0); 8]));
											v381 = bsl_w(v379, v380, v369);
											v382 = orr_r(v370, v379);
											v383 = bic_r(v371, v382);
											v384 = ceq_r(v375, splat(v26 as u32));
											v385 = v384;
											v386 = and_r(v383, v385);
											v387 = bsl_w(v386, splat64(v323 as u64), v381);
											v388 = orr_r(v382, v386);
											v389 = bic_r(v383, v388);
											v390 = v5.wrapping_shl(v2 as u32);
											v391 = orr_r(splat64(v390 as u64), v380);
											v392 = bsl_w(v389, v391, v387);
											v346 = v392;
											break 'b57;
										} else {
											v346 = v369;
											break 'b57;
										}
									} else {
										v346 = v340;
										break 'b57;
									}
								} else {
									v346 = splat64(v323 as u64);
									break 'b57;
								}
							}
							v347 = v346;
							v348 = v347;
							v349 = v5.wrapping_shl(v2 as u32);
							v350 = and_r(v348, splat64(v349 as u64));
							v351 = ne64(v350, splat64(v4 as u64));
							v352 = v351;
							v353 = bic_r(v186, v352);
							v354 = lo::<8, 16>(v348);
							v355 = orr_r(splat(v33 as u32), v354);
							v356 = bsl_r(v353, v354, v355);
							v357 = bsl_r(v186, v356, splat(v31 as u32));
							v358 = cat_w(v68, R([vdupq_n_u32(0); 8]));
							v359 = mul64(v358, splat64(v19 as u64));
							v360 = add64(splat64(v13 as u64), v359);
							{ let a = { let i = words8(v68); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v13 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v357); let ys = [0; 32]; let b = bits(&v186); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v328 = v357;
							break 'b51;
						} else {
							v328 = splat(v31 as u32);
							break 'b51;
						}
					}
					'b66: {
						v329 = ceq_r(v70, splat(v34 as u32));
						v330 = v329;
						v331 = any(&v330);
						if v331 {
							v395 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((v1 as u32) % 32) as i32)))));
							v396 = cat_w(v395, R([vdupq_n_u32(0); 8]));
							v397 = mul64(v396, splat64(v19 as u64));
							v398 = add64(splat64(v14 as u64), v397);
							v399 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((v0 as u32) % 32) as i32)))));
							v400 = and_r(v399, splat(v34 as u32));
							v401 = R(core::array::from_fn(|r| vshlq_u32(splat(v20 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v400.0[r], vdupq_n_u32(31))))));
							{ let a = { let i = words8(v395); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v14 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v401); let ys = [0; 32]; let b = bits(&v330); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v405 = cge_r(v68, splat(v37 as u32));
					v406 = v405;
					v407 = bic_r(v10, v406);
					v408 = any(&v407);
					if v408 {
						(v412, v413, v414, v415, v416, v417, v418, v419) = (v407, splat(v26 as u32), v328, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), splat64(v32 as u64), splat64(v32 as u64), splat(v23 as u32));
						'l74: loop {
							'b84: {
								v420 = any(&v412);
								if v420 {
									'b85: {
										v431 = clt_r(v413, splat(v35 as u32));
										v432 = (words8(v431)[first(&v412)] != 0);
										if v432 {
											v435 = and_r(v414, splat(v33 as u32));
											v436 = cne_r(v435, splat(v26 as u32));
											v437 = clt_r(v414, splat(v36 as u32));
											v438 = and_r(v436, v437);
											v439 = bsl_r(v412, v438, splat(if v432 { u32::MAX } else { 0 }));
											v442 = v439;
											break 'b85;
										} else {
											v442 = splat(if v432 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v443 = v442;
									v444 = and_r(v412, v443);
									v445 = any(&v444);
									if v445 {
										'b98: {
											v447 = v33.wrapping_sub(v20);
											v448 = and_r(v414, splat(v447 as u32));
											v449 = R(core::array::from_fn(|r| vshlq_u32(v448.0[r], vdupq_n_s32(-(((v1 as u32) % 32) as i32)))));
											v450 = cat_w(v449, R([vdupq_n_u32(0); 8]));
											v451 = mul64(v450, splat64(v19 as u64));
											v452 = add64(splat64(v14 as u64), v451);
											v453 = { let a = { let i = words8(v449); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v14 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v444); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v454 = bsl_r(v444, v453, v415);
											v455 = cge_r(v448, v179);
											v456 = R(core::array::from_fn(|r| vshlq_u32(v448.0[r], vdupq_n_s32(-(((v0 as u32) % 32) as i32)))));
											v457 = and_r(v456, splat(v34 as u32));
											v458 = R(core::array::from_fn(|r| vshlq_u32(v454.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v457.0[r], vdupq_n_u32(31)))))));
											v459 = and_r(v458, splat(v20 as u32));
											v460 = cne_r(v459, splat(v26 as u32));
											v461 = orr_r(v455, v460);
											v462 = bsl_r(v444, v461, v416);
											v463 = v462;
											v464 = and_r(v444, v463);
											v465 = any(&v464);
											if v465 {
												v468 = cat_w(v448, R([vdupq_n_u32(0); 8]));
												v469 = mul64(v468, splat64(v19 as u64));
												v470 = add64(splat64(v13 as u64), v469);
												v471 = { let a = { let i = words8(v448); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v13 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v464); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v472 = bsl_r(v464, v471, splat(v36 as u32));
												v475 = v472;
												break 'b98;
											} else {
												v475 = splat(v36 as u32);
												break 'b98;
											}
										}
										'b110: {
											v476 = ceq_r(v475, splat(v36 as u32));
											v477 = v476;
											v478 = and_r(v444, v477);
											v479 = any(&v478);
											if v479 {
												'b115: {
													v481 = ceq_r(v448, splat(v26 as u32));
													v482 = v481;
													v483 = and_r(v478, v482);
													v484 = (v31 as u64);
													v485 = bsl_w(v483, splat64(v484 as u64), v417);
													v486 = bic_r(v478, v483);
													v487 = any(&v486);
													if v487 {
														v498 = sub_r(v448, splat(v20 as u32));
														v499 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v486, v11, v12, v11, v26, v498);
														v500 = bsl_w(v486, v499, v418);
														v501 = and_r(v500, splat64(v5 as u64));
														v502 = eq64(v501, splat64(v4 as u64));
														v503 = v502;
														v504 = and_r(v486, v503);
														v505 = cat_w(v498, R([vdupq_n_u32(0); 8]));
														v506 = bsl_w(v504, v505, v485);
														v507 = orr_r(v483, v504);
														v508 = bic_r(v486, v507);
														v509 = any(&v508);
														if v509 {
															v526 = shr64(v500, (v3 as u32) % 64);
															v527 = lo::<8, 16>(v526);
															v528 = sub_r(v527, splat(v20 as u32));
															v529 = cge_r(v528, v448);
															v530 = v529;
															v531 = and_r(v508, v530);
															v532 = bsl_w(v531, splat64(v484 as u64), v506);
															v533 = orr_r(v507, v531);
															v534 = bic_r(v508, v533);
															v535 = any(&v534);
															if v535 {
																v538 = sub_r(v448, v527);
																v539 = and_r(v500, splat64(v3 as u64));
																v540 = ne64(v539, splat64(v4 as u64));
																v541 = v540;
																v542 = and_r(v534, v541);
																v543 = cat_w(v538, R([vdupq_n_u32(0); 8]));
																v544 = bsl_w(v542, v543, v532);
																v545 = orr_r(v533, v542);
																v546 = bic_r(v534, v545);
																v547 = ceq_r(v538, splat(v26 as u32));
																v548 = v547;
																v549 = and_r(v546, v548);
																v550 = bsl_w(v549, splat64(v484 as u64), v544);
																v551 = orr_r(v545, v549);
																v552 = bic_r(v546, v551);
																v553 = v5.wrapping_shl(v2 as u32);
																v554 = orr_r(splat64(v553 as u64), v543);
																v555 = bsl_w(v552, v554, v550);
																(v512, v513) = (v555, v500);
																break 'b115;
															} else {
																(v512, v513) = (v532, v500);
																break 'b115;
															}
														} else {
															(v512, v513) = (v506, v500);
															break 'b115;
														}
													} else {
														(v512, v513) = (v485, v418);
														break 'b115;
													}
												}
												v514 = v5.wrapping_shl(v2 as u32);
												v515 = and_r(v512, splat64(v514 as u64));
												v516 = ne64(v515, splat64(v4 as u64));
												v517 = v516;
												v518 = and_r(v478, v517);
												v519 = bic_r(v478, v517);
												v520 = lo::<8, 16>(v512);
												v521 = orr_r(splat(v33 as u32), v520);
												v522 = bsl_r(v518, v521, v419);
												v523 = bsl_r(v519, v520, v522);
												v524 = bsl_r(v478, v523, v475);
												(v490, v491, v492, v493) = (v524, v512, v513, v523);
												break 'b110;
											} else {
												(v490, v491, v492, v493) = (v475, v417, v418, v419);
												break 'b110;
											}
										}
										v494 = bsl_r(v444, v490, v414);
										v495 = bic_r(v444, v406);
										v496 = any(&v495);
										if v496 {
											v558 = add_r(v413, splat(v20 as u32));
											v559 = bsl_r(v495, v558, v413);
											(v412, v413, v414, v415, v416, v417, v418, v419) = (v495, v559, v494, v454, v462, v491, v492, v493);
											continue 'l74;
										} else {
											v422 = v494;
											break 'b84;
										}
									} else {
										v422 = v414;
										break 'b84;
									}
								} else {
									v422 = v414;
									break 'b84;
								}
							}
							'b92: {
								v423 = and_r(v422, splat(v33 as u32));
								v424 = cne_r(v423, splat(v26 as u32));
								v425 = clt_r(v422, splat(v36 as u32));
								v426 = and_r(v424, v425);
								v427 = v426;
								v428 = and_r(v407, v427);
								v429 = any(&v428);
								if v429 {
									'b97: {
										v562 = v33.wrapping_sub(v20);
										v563 = and_r(v422, splat(v562 as u32));
										v564 = ceq_r(v563, splat(v26 as u32));
										v565 = v564;
										v566 = and_r(v428, v565);
										v567 = (v31 as u64);
										v568 = bic_r(v428, v566);
										v569 = any(&v568);
										if v569 {
											v578 = sub_r(v563, splat(v20 as u32));
											v579 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v568, v11, v12, v11, v26, v578);
											v580 = and_r(v579, splat64(v5 as u64));
											v581 = eq64(v580, splat64(v4 as u64));
											v582 = v581;
											v583 = and_r(v568, v582);
											v584 = cat_w(v578, R([vdupq_n_u32(0); 8]));
											v585 = bsl_w(v583, v584, splat64(v567 as u64));
											v586 = orr_r(v566, v583);
											v587 = bic_r(v568, v586);
											v588 = any(&v587);
											if v588 {
												v591 = shr64(v579, (v3 as u32) % 64);
												v592 = lo::<8, 16>(v591);
												v593 = sub_r(v592, splat(v20 as u32));
												v594 = cge_r(v593, v563);
												v595 = v594;
												v596 = and_r(v587, v595);
												v597 = bsl_w(v596, splat64(v567 as u64), v585);
												v598 = orr_r(v586, v596);
												v599 = bic_r(v587, v598);
												v600 = any(&v599);
												if v600 {
													v603 = sub_r(v563, v592);
													v604 = and_r(v579, splat64(v3 as u64));
													v605 = ne64(v604, splat64(v4 as u64));
													v606 = v605;
													v607 = and_r(v599, v606);
													v608 = cat_w(v603, R([vdupq_n_u32(0); 8]));
													v609 = bsl_w(v607, v608, v597);
													v610 = orr_r(v598, v607);
													v611 = bic_r(v599, v610);
													v612 = ceq_r(v603, splat(v26 as u32));
													v613 = v612;
													v614 = and_r(v611, v613);
													v615 = bsl_w(v614, splat64(v567 as u64), v609);
													v616 = orr_r(v610, v614);
													v617 = bic_r(v611, v616);
													v618 = v5.wrapping_shl(v2 as u32);
													v619 = orr_r(splat64(v618 as u64), v608);
													v620 = bsl_w(v617, v619, v615);
													(v623, v624, v625, v626) = (v428, v620, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												} else {
													(v623, v624, v625, v626) = (v428, v597, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												}
											} else {
												(v623, v624, v625, v626) = (v428, v585, splat64(v32 as u64), splat64(v32 as u64));
												break 'b97;
											}
										} else {
											(v623, v624, v625, v626) = (v428, splat64(v567 as u64), splat64(v32 as u64), splat64(v32 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v627 = any(&v623);
											if v627 {
												v632 = v5.wrapping_shl(v2 as u32);
												v633 = and_r(v624, splat64(v632 as u64));
												v634 = ne64(v633, splat64(v4 as u64));
												v635 = v634;
												v636 = and_r(v623, v635);
												v637 = any(&v636);
												if v637 {
													'b120: {
														v640 = lo::<8, 16>(v624);
														v641 = ceq_r(v640, splat(v26 as u32));
														v642 = v641;
														v643 = and_r(v636, v642);
														v644 = bsl_w(v643, splat64(v567 as u64), v625);
														v645 = bic_r(v636, v643);
														v646 = any(&v645);
														if v646 {
															v649 = sub_r(v640, splat(v20 as u32));
															v650 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v645, v11, v12, v11, v26, v649);
															v651 = bsl_w(v645, v650, v626);
															v652 = and_r(v651, splat64(v5 as u64));
															v653 = eq64(v652, splat64(v4 as u64));
															v654 = v653;
															v655 = and_r(v645, v654);
															v656 = cat_w(v649, R([vdupq_n_u32(0); 8]));
															v657 = bsl_w(v655, v656, v644);
															v658 = orr_r(v643, v655);
															v659 = bic_r(v645, v658);
															v660 = any(&v659);
															if v660 {
																v667 = shr64(v651, (v3 as u32) % 64);
																v668 = lo::<8, 16>(v667);
																v669 = sub_r(v668, splat(v20 as u32));
																v670 = cge_r(v669, v640);
																v671 = v670;
																v672 = and_r(v659, v671);
																v673 = bsl_w(v672, splat64(v567 as u64), v657);
																v674 = orr_r(v658, v672);
																v675 = bic_r(v659, v674);
																v676 = any(&v675);
																if v676 {
																	v679 = sub_r(v640, v668);
																	v680 = and_r(v651, splat64(v3 as u64));
																	v681 = ne64(v680, splat64(v4 as u64));
																	v682 = v681;
																	v683 = and_r(v675, v682);
																	v684 = cat_w(v679, R([vdupq_n_u32(0); 8]));
																	v685 = bsl_w(v683, v684, v673);
																	v686 = orr_r(v674, v683);
																	v687 = bic_r(v675, v686);
																	v688 = ceq_r(v679, splat(v26 as u32));
																	v689 = v688;
																	v690 = and_r(v687, v689);
																	v691 = bsl_w(v690, splat64(v567 as u64), v685);
																	v692 = orr_r(v686, v690);
																	v693 = bic_r(v687, v692);
																	v694 = orr_r(splat64(v632 as u64), v684);
																	v695 = bsl_w(v693, v694, v691);
																	(v663, v664) = (v695, v651);
																	break 'b120;
																} else {
																	(v663, v664) = (v673, v651);
																	break 'b120;
																}
															} else {
																(v663, v664) = (v657, v651);
																break 'b120;
															}
														} else {
															(v663, v664) = (v644, v626);
															break 'b120;
														}
													}
													v665 = bsl_w(v636, v663, v624);
													(v623, v624, v625, v626) = (v636, v665, v663, v664);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v629 = lo::<8, 16>(v624);
										v630 = bsl_r(v428, v629, v422);
										v572 = v630;
										break 'b92;
									}
								} else {
									v572 = v422;
									break 'b92;
								}
							}
							v573 = cat_w(v68, R([vdupq_n_u32(0); 8]));
							v574 = mul64(v573, splat64(v19 as u64));
							v575 = add64(splat64(v13 as u64), v574);
							{ let a = { let i = words8(v68); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v13 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v572); let ys = [0; 32]; let b = bits(&v407); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_back_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 0 + 32768;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_parent_back_f(cx);
		} else {
			b0_parent_back_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

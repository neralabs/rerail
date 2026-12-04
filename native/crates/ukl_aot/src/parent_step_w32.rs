//! `parent_step` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `parent_step`'s chunk of some lanes.
unsafe fn b0_parent_step_p(cx: Cx, k: R<8>) {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v35: bool;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: R<8>;
	let mut v58: u64;
	let mut v59: R<8>;
	let mut v60: bool;
	let mut v63: R<8>;
	let mut v64: R<16>;
	let mut v65: R<16>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<16>;
	let mut v70: R<16>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: bool;
	let mut v76: R<16>;
	let mut v90: R<16>;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: bool;
	let mut v77: R<16>;
	let mut v78: R<16>;
	let mut v79: R<16>;
	let mut v80: u64;
	let mut v81: R<16>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v102: R<8>;
	let mut v103: R<16>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<16>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v114: R<16>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: u64;
	let mut v118: R<16>;
	let mut v119: R<16>;
	'b5: {
		v0 = 2u64;
		v1 = 32u64;
		v2 = 0u64;
		v3 = 1u64;
		v4 = k;
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = 4u64;
		v12 = 1u32;
		v13 = 2u32;
		v14 = 0u32;
		v15 = 4294967295u32;
		v16 = 2147483648u32;
		v17 = (((v8 as u64)) as *const u32).read_unaligned();
		v18 = (v9 != 0);
		if v18 {
			v20 = (if (v14 as usize) < 3 { cx.l.group[(v14 as usize)] } else { 0 }) as u32;
			v21 = (v10 as u64);
			v22 = v21.wrapping_mul(v11);
			v23 = v9.wrapping_add(v22);
			v24 = (((v23 as u64)) as *const u32).read_unaligned();
			v25 = (v20 >= v24);
			if v25 {
				return;
			} else {
				v29 = (if (v12 as usize) < 3 { cx.l.group[(v12 as usize)] } else { 0 }) as u32;
				v30 = v10.wrapping_add(v12);
				v31 = (v30 as u64);
				v32 = v31.wrapping_mul(v11);
				v33 = v9.wrapping_add(v32);
				v34 = (((v33 as u64)) as *const u32).read_unaligned();
				v35 = (v29 >= v34);
				if v35 {
					return;
				} else {
					v38 = (if (v13 as usize) < 3 { cx.l.group[(v13 as usize)] } else { 0 }) as u32;
					v39 = v10.wrapping_add(v13);
					v40 = (v39 as u64);
					v41 = v40.wrapping_mul(v11);
					v42 = v9.wrapping_add(v41);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v38 >= v43);
					if v44 {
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
	v48 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v49 = cge_r(v48, splat(v17 as u32));
	v50 = v49;
	v51 = and_r(v4, v50);
	v52 = bic_r(v4, v51);
	v53 = any(&v52);
	if v53 {
		'b16: {
			v55 = ceq_r(v48, splat(v14 as u32));
			v56 = v55;
			v57 = and_r(v52, v56);
			v58 = (v15 as u64);
			v59 = bic_r(v52, v57);
			v60 = any(&v59);
			if v60 {
				v63 = sub_r(v48, splat(v12 as u32));
				v64 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v59, v5, v6, v5, v14, v63);
				v65 = and_r(v64, splat64(v3 as u64));
				v66 = eq64(v65, splat64(v2 as u64));
				v67 = v66;
				v68 = and_r(v59, v67);
				v69 = cat_w(v63, R([vdupq_n_u32(0); 8]));
				v70 = bsl_w(v68, v69, splat64(v58 as u64));
				v71 = orr_r(v57, v68);
				v72 = bic_r(v59, v71);
				v73 = any(&v72);
				if v73 {
					v90 = shr64(v64, (v0 as u32) % 64);
					v91 = lo::<8, 16>(v90);
					v92 = sub_r(v91, splat(v12 as u32));
					v93 = cge_r(v92, v48);
					v94 = v93;
					v95 = and_r(v72, v94);
					v96 = bsl_w(v95, splat64(v58 as u64), v70);
					v97 = orr_r(v71, v95);
					v98 = bic_r(v72, v97);
					v99 = any(&v98);
					if v99 {
						v102 = sub_r(v48, v91);
						v103 = and_r(v64, splat64(v0 as u64));
						v104 = ne64(v103, splat64(v2 as u64));
						v105 = v104;
						v106 = and_r(v98, v105);
						v107 = cat_w(v102, R([vdupq_n_u32(0); 8]));
						v108 = bsl_w(v106, v107, v96);
						v109 = orr_r(v97, v106);
						v110 = bic_r(v98, v109);
						v111 = ceq_r(v102, splat(v14 as u32));
						v112 = v111;
						v113 = and_r(v110, v112);
						v114 = bsl_w(v113, splat64(v58 as u64), v108);
						v115 = orr_r(v109, v113);
						v116 = bic_r(v110, v115);
						v117 = v3.wrapping_shl(v1 as u32);
						v118 = orr_r(splat64(v117 as u64), v107);
						v119 = bsl_w(v116, v118, v114);
						v76 = v119;
						break 'b16;
					} else {
						v76 = v96;
						break 'b16;
					}
				} else {
					v76 = v70;
					break 'b16;
				}
			} else {
				v76 = splat64(v58 as u64);
				break 'b16;
			}
		}
		v77 = cat_w(v48, R([vdupq_n_u32(0); 8]));
		v78 = mul64(v77, splat64(v11 as u64));
		v79 = add64(splat64(v7 as u64), v78);
		v80 = v3.wrapping_shl(v1 as u32);
		v81 = and_r(v76, splat64(v80 as u64));
		v82 = ne64(v81, splat64(v2 as u64));
		v83 = v82;
		v84 = bic_r(v52, v83);
		v85 = lo::<8, 16>(v76);
		v86 = orr_r(splat(v16 as u32), v85);
		v87 = bsl_r(v84, v85, v86);
		{ let i = words8(v48); stj_u32(v52, v87, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `parent_step`'s chunk of every lane.
unsafe fn b0_parent_step_f(cx: Cx) {
	let mut v0: u64;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v35: bool;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: u64;
	let mut v58: R<8>;
	let mut v59: bool;
	let mut v62: R<8>;
	let mut v63: R<16>;
	let mut v64: R<16>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<16>;
	let mut v69: R<16>;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: bool;
	let mut v75: R<16>;
	let mut v89: R<16>;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<16>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v76: R<16>;
	let mut v77: R<16>;
	let mut v78: R<16>;
	let mut v79: u64;
	let mut v80: R<16>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v101: R<8>;
	let mut v102: R<16>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<16>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: u64;
	let mut v117: R<16>;
	let mut v118: R<16>;
	'b5: {
		v0 = 2u64;
		v1 = 32u64;
		v2 = 0u64;
		v3 = 1u64;
		v4 = R([vdupq_n_u32(u32::MAX); 8]);
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = 4u64;
		v12 = 1u32;
		v13 = 2u32;
		v14 = 0u32;
		v15 = 4294967295u32;
		v16 = 2147483648u32;
		v17 = (((v8 as u64)) as *const u32).read_unaligned();
		v18 = (v9 != 0);
		if v18 {
			v20 = (if (v14 as usize) < 3 { cx.l.group[(v14 as usize)] } else { 0 }) as u32;
			v21 = (v10 as u64);
			v22 = v21.wrapping_mul(v11);
			v23 = v9.wrapping_add(v22);
			v24 = (((v23 as u64)) as *const u32).read_unaligned();
			v25 = (v20 >= v24);
			if v25 {
				return;
			} else {
				v29 = (if (v12 as usize) < 3 { cx.l.group[(v12 as usize)] } else { 0 }) as u32;
				v30 = v10.wrapping_add(v12);
				v31 = (v30 as u64);
				v32 = v31.wrapping_mul(v11);
				v33 = v9.wrapping_add(v32);
				v34 = (((v33 as u64)) as *const u32).read_unaligned();
				v35 = (v29 >= v34);
				if v35 {
					return;
				} else {
					v38 = (if (v13 as usize) < 3 { cx.l.group[(v13 as usize)] } else { 0 }) as u32;
					v39 = v10.wrapping_add(v13);
					v40 = (v39 as u64);
					v41 = v40.wrapping_mul(v11);
					v42 = v9.wrapping_add(v41);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v38 >= v43);
					if v44 {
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
	v48 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v49 = cge_r(v48, splat(v17 as u32));
	v50 = v49;
	v51 = bic_r(v4, v50);
	v52 = any(&v51);
	if v52 {
		'b16: {
			v54 = ceq_r(v48, splat(v14 as u32));
			v55 = v54;
			v56 = and_r(v51, v55);
			v57 = (v15 as u64);
			v58 = bic_r(v51, v56);
			v59 = any(&v58);
			if v59 {
				v62 = sub_r(v48, splat(v12 as u32));
				v63 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v58, v5, v6, v5, v14, v62);
				v64 = and_r(v63, splat64(v3 as u64));
				v65 = eq64(v64, splat64(v2 as u64));
				v66 = v65;
				v67 = and_r(v58, v66);
				v68 = cat_w(v62, R([vdupq_n_u32(0); 8]));
				v69 = bsl_w(v67, v68, splat64(v57 as u64));
				v70 = orr_r(v56, v67);
				v71 = bic_r(v58, v70);
				v72 = any(&v71);
				if v72 {
					v89 = shr64(v63, (v0 as u32) % 64);
					v90 = lo::<8, 16>(v89);
					v91 = sub_r(v90, splat(v12 as u32));
					v92 = cge_r(v91, v48);
					v93 = v92;
					v94 = and_r(v71, v93);
					v95 = bsl_w(v94, splat64(v57 as u64), v69);
					v96 = orr_r(v70, v94);
					v97 = bic_r(v71, v96);
					v98 = any(&v97);
					if v98 {
						v101 = sub_r(v48, v90);
						v102 = and_r(v63, splat64(v0 as u64));
						v103 = ne64(v102, splat64(v2 as u64));
						v104 = v103;
						v105 = and_r(v97, v104);
						v106 = cat_w(v101, R([vdupq_n_u32(0); 8]));
						v107 = bsl_w(v105, v106, v95);
						v108 = orr_r(v96, v105);
						v109 = bic_r(v97, v108);
						v110 = ceq_r(v101, splat(v14 as u32));
						v111 = v110;
						v112 = and_r(v109, v111);
						v113 = bsl_w(v112, splat64(v57 as u64), v107);
						v114 = orr_r(v108, v112);
						v115 = bic_r(v109, v114);
						v116 = v3.wrapping_shl(v1 as u32);
						v117 = orr_r(splat64(v116 as u64), v106);
						v118 = bsl_w(v115, v117, v113);
						v75 = v118;
						break 'b16;
					} else {
						v75 = v95;
						break 'b16;
					}
				} else {
					v75 = v69;
					break 'b16;
				}
			} else {
				v75 = splat64(v57 as u64);
				break 'b16;
			}
		}
		v76 = cat_w(v48, R([vdupq_n_u32(0); 8]));
		v77 = mul64(v76, splat64(v11 as u64));
		v78 = add64(splat64(v7 as u64), v77);
		v79 = v3.wrapping_shl(v1 as u32);
		v80 = and_r(v75, splat64(v79 as u64));
		v81 = ne64(v80, splat64(v2 as u64));
		v82 = v81;
		v83 = bic_r(v51, v82);
		v84 = lo::<8, 16>(v75);
		v85 = orr_r(splat(v16 as u32), v84);
		v86 = bsl_r(v83, v84, v85);
		{ let i = words8(v48); stj_u32(v51, v86, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_step_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 0 + 25088;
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
			b0_parent_step_f(cx);
		} else {
			b0_parent_step_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

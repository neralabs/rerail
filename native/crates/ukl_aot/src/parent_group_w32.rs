//! `parent_group` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `parent_group`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p0(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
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
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: bool;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: bool;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u32;
	let mut v47: bool;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: u64;
	let mut v63: R<8>;
	let mut v64: bool;
	let mut v67: R<8>;
	let mut v79: R<8>;
	let mut v80: R<16>;
	let mut v81: R<16>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<16>;
	let mut v86: R<16>;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v89: bool;
	let mut v92: R<16>;
	let mut v68: R<16>;
	let mut v69: R<16>;
	let mut v70: R<16>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: bool;
	let mut v103: R<16>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: R<16>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: bool;
	let mut v93: u64;
	let mut v94: R<16>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v115: R<8>;
	let mut v116: R<16>;
	let mut v117: R<8>;
	let mut v118: R<8>;
	let mut v119: R<8>;
	let mut v120: R<16>;
	let mut v121: R<16>;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v126: R<8>;
	let mut v127: R<16>;
	let mut v128: R<8>;
	let mut v129: R<8>;
	let mut v130: u64;
	let mut v131: R<16>;
	let mut v132: R<16>;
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
		v14 = (cx.tg as u64 + 0);
		v15 = 4294967295u32;
		v16 = 0u32;
		v17 = 0u64;
		v18 = 2147483648u32;
		v19 = 7u32;
		v20 = (((v8 as u64)) as *const u32).read_unaligned();
		v21 = (v9 != 0);
		if v21 {
			v23 = (if (v16 as usize) < 3 { cx.l.group[(v16 as usize)] } else { 0 }) as u32;
			v24 = (v10 as u64);
			v25 = v24.wrapping_mul(v11);
			v26 = v9.wrapping_add(v25);
			v27 = (((v26 as u64)) as *const u32).read_unaligned();
			v28 = (v23 >= v27);
			if v28 {
				return 4294967295;
			} else {
				v32 = (if (v12 as usize) < 3 { cx.l.group[(v12 as usize)] } else { 0 }) as u32;
				v33 = v10.wrapping_add(v12);
				v34 = (v33 as u64);
				v35 = v34.wrapping_mul(v11);
				v36 = v9.wrapping_add(v35);
				v37 = (((v36 as u64)) as *const u32).read_unaligned();
				v38 = (v32 >= v37);
				if v38 {
					return 4294967295;
				} else {
					v41 = (if (v13 as usize) < 3 { cx.l.group[(v13 as usize)] } else { 0 }) as u32;
					v42 = v10.wrapping_add(v13);
					v43 = (v42 as u64);
					v44 = v43.wrapping_mul(v11);
					v45 = v9.wrapping_add(v44);
					v46 = (((v45 as u64)) as *const u32).read_unaligned();
					v47 = (v41 >= v46);
					if v47 {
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
	'b14: {
		v51 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v52 = iota(cx.lid0);
		v53 = sub_r(v51, v52);
		v54 = clt_r(v51, splat(v20 as u32));
		v55 = v54;
		v56 = and_r(v4, v55);
		v57 = any(&v56);
		if v57 {
			'b17: {
				v59 = ceq_r(v51, splat(v16 as u32));
				v60 = v59;
				v61 = and_r(v56, v60);
				v62 = (v15 as u64);
				v63 = bic_r(v56, v61);
				v64 = any(&v63);
				if v64 {
					v79 = sub_r(v51, splat(v12 as u32));
					v80 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v63, v5, v6, v5, v16, v79);
					v81 = and_r(v80, splat64(v3 as u64));
					v82 = eq64(v81, splat64(v2 as u64));
					v83 = v82;
					v84 = and_r(v63, v83);
					v85 = cat_w(v79, R([vdupq_n_u32(0); 8]));
					v86 = bsl_w(v84, v85, splat64(v62 as u64));
					v87 = orr_r(v61, v84);
					v88 = bic_r(v63, v87);
					v89 = any(&v88);
					if v89 {
						v103 = shr64(v80, (v0 as u32) % 64);
						v104 = lo::<8, 16>(v103);
						v105 = sub_r(v104, splat(v12 as u32));
						v106 = cge_r(v105, v51);
						v107 = v106;
						v108 = and_r(v88, v107);
						v109 = bsl_w(v108, splat64(v62 as u64), v86);
						v110 = orr_r(v87, v108);
						v111 = bic_r(v88, v110);
						v112 = any(&v111);
						if v112 {
							v115 = sub_r(v51, v104);
							v116 = and_r(v80, splat64(v0 as u64));
							v117 = ne64(v116, splat64(v2 as u64));
							v118 = v117;
							v119 = and_r(v111, v118);
							v120 = cat_w(v115, R([vdupq_n_u32(0); 8]));
							v121 = bsl_w(v119, v120, v109);
							v122 = orr_r(v110, v119);
							v123 = bic_r(v111, v122);
							v124 = ceq_r(v115, splat(v16 as u32));
							v125 = v124;
							v126 = and_r(v123, v125);
							v127 = bsl_w(v126, splat64(v62 as u64), v121);
							v128 = orr_r(v122, v126);
							v129 = bic_r(v123, v128);
							v130 = v3.wrapping_shl(v1 as u32);
							v131 = orr_r(splat64(v130 as u64), v120);
							v132 = bsl_w(v129, v131, v127);
							v92 = v132;
							break 'b17;
						} else {
							v92 = v109;
							break 'b17;
						}
					} else {
						v92 = v86;
						break 'b17;
					}
				} else {
					v92 = splat64(v62 as u64);
					break 'b17;
				}
			}
			v93 = v3.wrapping_shl(v1 as u32);
			v94 = and_r(v92, splat64(v93 as u64));
			v95 = ne64(v94, splat64(v2 as u64));
			v96 = v95;
			v97 = bic_r(v56, v96);
			v98 = lo::<8, 16>(v92);
			v99 = orr_r(splat(v18 as u32), v98);
			v100 = bsl_r(v97, v98, v99);
			v101 = bsl_r(v56, v100, splat(v15 as u32));
			v67 = v101;
			break 'b14;
		} else {
			v67 = splat(v15 as u32);
			break 'b14;
		}
	}
	v68 = cat_w(v52, R([vdupq_n_u32(0); 8]));
	v69 = mul64(v68, splat64(v11 as u64));
	v70 = add64(splat64(v14 as u64), v69);
	stj_u32(v4, v67, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((cx.lid0 as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
	(st.add(16) as *mut R<8>).write_unaligned(v4);
	(st.add(144) as *mut u32).write_unaligned(v20);
	(st.add(160) as *mut R<8>).write_unaligned(v53);
	(st.add(288) as *mut R<8>).write_unaligned(v67);
	return 1;
}

/// `parent_group`'s region 1 (Split(72, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p1(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let mut v4: R<8>;
	let mut v20: u32;
	let mut v53: R<8>;
	let mut v67: R<8>;
	let mut v16: u32;
	let mut v51: R<8>;
	let mut v19: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v12: u32;
	let mut v11: u64;
	let mut v14: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v3: u64;
	let mut v2: u64;
	let mut v17: u64;
	let mut v7: u64;
	let mut v0: u64;
	let mut v1: u64;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: bool;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: bool;
	let mut v151: R<8>;
	let mut v152: bool;
	let mut v142: R<8>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v159: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: R<8>;
	let mut v147: R<8>;
	let mut v148: R<8>;
	let mut v149: bool;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: u32;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v169: bool;
	let mut v185: u32;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: u64;
	let mut v191: R<8>;
	let mut v192: bool;
	let mut v195: R<8>;
	let mut v171: R<8>;
	let mut v172: R<16>;
	let mut v173: R<16>;
	let mut v174: R<16>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v178: bool;
	let mut v201: R<8>;
	let mut v202: R<16>;
	let mut v203: R<16>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<8>;
	let mut v210: R<8>;
	let mut v211: bool;
	let mut v246: R<8>;
	let mut v247: R<16>;
	let mut v248: R<16>;
	let mut v249: R<16>;
	let mut v196: R<16>;
	let mut v197: R<16>;
	let mut v198: R<16>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v214: R<16>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<16>;
	let mut v221: R<8>;
	let mut v222: R<8>;
	let mut v223: bool;
	let mut v250: bool;
	let mut v226: R<8>;
	let mut v227: R<16>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<16>;
	let mut v232: R<16>;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: R<16>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: u64;
	let mut v242: R<16>;
	let mut v243: R<16>;
	let mut v255: u64;
	let mut v256: R<16>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<8>;
	let mut v260: bool;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: R<16>;
	let mut v268: R<8>;
	let mut v269: bool;
	let mut v252: R<8>;
	let mut v253: R<8>;
	let mut v272: R<8>;
	let mut v273: R<16>;
	let mut v274: R<16>;
	let mut v275: R<16>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<16>;
	let mut v280: R<16>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v283: bool;
	let mut v286: R<16>;
	let mut v287: R<16>;
	let mut v290: R<16>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: R<16>;
	let mut v297: R<8>;
	let mut v298: R<8>;
	let mut v299: bool;
	let mut v288: R<16>;
	let mut v302: R<8>;
	let mut v303: R<16>;
	let mut v304: R<8>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<16>;
	let mut v308: R<16>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v313: R<8>;
	let mut v314: R<16>;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v317: R<16>;
	let mut v318: R<16>;
	v16 = 0u32;
	v51 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v19 = 7u32;
	v15 = 4294967295u32;
	v18 = 2147483648u32;
	v12 = 1u32;
	v11 = 4u64;
	v14 = (cx.tg as u64 + 0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v3 = 1u64;
	v2 = 0u64;
	v17 = 0u64;
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v0 = 2u64;
	v1 = 32u64;
	v4 = (st.add(16) as *const R<8>).read_unaligned();
	v20 = (st.add(144) as *const u32).read_unaligned();
	v53 = (st.add(160) as *const R<8>).read_unaligned();
	v67 = (st.add(288) as *const R<8>).read_unaligned();
	v73 = cge_r(v51, splat(v20 as u32));
	v74 = v73;
	v75 = and_r(v4, v74);
	v76 = bic_r(v4, v75);
	v77 = any(&v76);
	if v77 {
		(v137, v138, v139) = (v76, splat(v16 as u32), v67);
		'l3: loop {
			'b8: {
				v140 = any(&v137);
				if v140 {
					'b9: {
						v151 = clt_r(v138, splat(v19 as u32));
						v152 = (words8(v151)[first(&v137)] != 0);
						if v152 {
							v155 = cne_r(v139, splat(v15 as u32));
							v156 = bsl_r(v137, v155, splat(if v152 { u32::MAX } else { 0 }));
							v159 = v156;
							break 'b9;
						} else {
							v159 = splat(if v152 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v160 = and_r(v139, splat(v18 as u32));
					v161 = cne_r(v160, splat(v16 as u32));
					v162 = and_r(v159, v161);
					v163 = v18.wrapping_sub(v12);
					v164 = and_r(v139, splat(v163 as u32));
					v165 = cge_r(v164, v53);
					v166 = and_r(v162, v165);
					v167 = v166;
					v168 = and_r(v137, v167);
					v169 = any(&v168);
					if v169 {
						v171 = sub_r(v164, v53);
						v172 = cat_w(v171, R([vdupq_n_u32(0); 8]));
						v173 = mul64(v172, splat64(v11 as u64));
						v174 = add64(splat64(v14 as u64), v173);
						v175 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v168, v171), 4);
						v176 = bsl_r(v168, v175, v139);
						v177 = bic_r(v168, v75);
						v178 = any(&v177);
						if v178 {
							v181 = add_r(v138, splat(v12 as u32));
							v182 = bsl_r(v177, v181, v138);
							(v137, v138, v139) = (v177, v182, v176);
							continue 'l3;
						} else {
							v142 = v176;
							break 'b8;
						}
					} else {
						v142 = v139;
						break 'b8;
					}
				} else {
					v142 = v139;
					break 'b8;
				}
			}
			'b16: {
				v143 = cne_r(v142, splat(v15 as u32));
				v144 = and_r(v142, splat(v18 as u32));
				v145 = cne_r(v144, splat(v16 as u32));
				v146 = and_r(v143, v145);
				v147 = v146;
				v148 = and_r(v76, v147);
				v149 = any(&v148);
				if v149 {
					'b21: {
						v185 = v18.wrapping_sub(v12);
						v186 = and_r(v142, splat(v185 as u32));
						v187 = ceq_r(v186, splat(v16 as u32));
						v188 = v187;
						v189 = and_r(v148, v188);
						v190 = (v15 as u64);
						v191 = bic_r(v148, v189);
						v192 = any(&v191);
						if v192 {
							v201 = sub_r(v186, splat(v12 as u32));
							v202 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v191, v5, v6, v5, v16, v201);
							v203 = and_r(v202, splat64(v3 as u64));
							v204 = eq64(v203, splat64(v2 as u64));
							v205 = v204;
							v206 = and_r(v191, v205);
							v207 = cat_w(v201, R([vdupq_n_u32(0); 8]));
							v208 = bsl_w(v206, v207, splat64(v190 as u64));
							v209 = orr_r(v189, v206);
							v210 = bic_r(v191, v209);
							v211 = any(&v210);
							if v211 {
								v214 = shr64(v202, (v0 as u32) % 64);
								v215 = lo::<8, 16>(v214);
								v216 = sub_r(v215, splat(v12 as u32));
								v217 = cge_r(v216, v186);
								v218 = v217;
								v219 = and_r(v210, v218);
								v220 = bsl_w(v219, splat64(v190 as u64), v208);
								v221 = orr_r(v209, v219);
								v222 = bic_r(v210, v221);
								v223 = any(&v222);
								if v223 {
									v226 = sub_r(v186, v215);
									v227 = and_r(v202, splat64(v0 as u64));
									v228 = ne64(v227, splat64(v2 as u64));
									v229 = v228;
									v230 = and_r(v222, v229);
									v231 = cat_w(v226, R([vdupq_n_u32(0); 8]));
									v232 = bsl_w(v230, v231, v220);
									v233 = orr_r(v221, v230);
									v234 = bic_r(v222, v233);
									v235 = ceq_r(v226, splat(v16 as u32));
									v236 = v235;
									v237 = and_r(v234, v236);
									v238 = bsl_w(v237, splat64(v190 as u64), v232);
									v239 = orr_r(v233, v237);
									v240 = bic_r(v234, v239);
									v241 = v3.wrapping_shl(v1 as u32);
									v242 = orr_r(splat64(v241 as u64), v231);
									v243 = bsl_w(v240, v242, v238);
									(v246, v247, v248, v249) = (v148, v243, splat64(v17 as u64), splat64(v17 as u64));
									break 'b21;
								} else {
									(v246, v247, v248, v249) = (v148, v220, splat64(v17 as u64), splat64(v17 as u64));
									break 'b21;
								}
							} else {
								(v246, v247, v248, v249) = (v148, v208, splat64(v17 as u64), splat64(v17 as u64));
								break 'b21;
							}
						} else {
							(v246, v247, v248, v249) = (v148, splat64(v190 as u64), splat64(v17 as u64), splat64(v17 as u64));
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v250 = any(&v246);
							if v250 {
								v255 = v3.wrapping_shl(v1 as u32);
								v256 = and_r(v247, splat64(v255 as u64));
								v257 = ne64(v256, splat64(v2 as u64));
								v258 = v257;
								v259 = and_r(v246, v258);
								v260 = any(&v259);
								if v260 {
									'b33: {
										v263 = lo::<8, 16>(v247);
										v264 = ceq_r(v263, splat(v16 as u32));
										v265 = v264;
										v266 = and_r(v259, v265);
										v267 = bsl_w(v266, splat64(v190 as u64), v248);
										v268 = bic_r(v259, v266);
										v269 = any(&v268);
										if v269 {
											v272 = sub_r(v263, splat(v12 as u32));
											v273 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v268, v5, v6, v5, v16, v272);
											v274 = bsl_w(v268, v273, v249);
											v275 = and_r(v274, splat64(v3 as u64));
											v276 = eq64(v275, splat64(v2 as u64));
											v277 = v276;
											v278 = and_r(v268, v277);
											v279 = cat_w(v272, R([vdupq_n_u32(0); 8]));
											v280 = bsl_w(v278, v279, v267);
											v281 = orr_r(v266, v278);
											v282 = bic_r(v268, v281);
											v283 = any(&v282);
											if v283 {
												v290 = shr64(v274, (v0 as u32) % 64);
												v291 = lo::<8, 16>(v290);
												v292 = sub_r(v291, splat(v12 as u32));
												v293 = cge_r(v292, v263);
												v294 = v293;
												v295 = and_r(v282, v294);
												v296 = bsl_w(v295, splat64(v190 as u64), v280);
												v297 = orr_r(v281, v295);
												v298 = bic_r(v282, v297);
												v299 = any(&v298);
												if v299 {
													v302 = sub_r(v263, v291);
													v303 = and_r(v274, splat64(v0 as u64));
													v304 = ne64(v303, splat64(v2 as u64));
													v305 = v304;
													v306 = and_r(v298, v305);
													v307 = cat_w(v302, R([vdupq_n_u32(0); 8]));
													v308 = bsl_w(v306, v307, v296);
													v309 = orr_r(v297, v306);
													v310 = bic_r(v298, v309);
													v311 = ceq_r(v302, splat(v16 as u32));
													v312 = v311;
													v313 = and_r(v310, v312);
													v314 = bsl_w(v313, splat64(v190 as u64), v308);
													v315 = orr_r(v309, v313);
													v316 = bic_r(v310, v315);
													v317 = orr_r(splat64(v255 as u64), v307);
													v318 = bsl_w(v316, v317, v314);
													(v286, v287) = (v318, v274);
													break 'b33;
												} else {
													(v286, v287) = (v296, v274);
													break 'b33;
												}
											} else {
												(v286, v287) = (v280, v274);
												break 'b33;
											}
										} else {
											(v286, v287) = (v267, v249);
											break 'b33;
										}
									}
									v288 = bsl_w(v259, v286, v247);
									(v246, v247, v248, v249) = (v259, v288, v286, v287);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v252 = lo::<8, 16>(v247);
						v253 = bsl_r(v148, v252, v142);
						v195 = v253;
						break 'b16;
					}
				} else {
					v195 = v142;
					break 'b16;
				}
			}
			v196 = cat_w(v51, R([vdupq_n_u32(0); 8]));
			v197 = mul64(v196, splat64(v11 as u64));
			v198 = add64(splat64(v7 as u64), v197);
			{ let i = words8(v51); stj_u32(v76, v195, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `parent_group`'s chunk of some lanes: its next region.
unsafe fn b0_parent_group_p(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_parent_group_p0(cx, k, st),
		1 => b0_parent_group_p1(cx, k, st),
		_ => 4294967295,
	}
}

/// `parent_group`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_f0(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: bool;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: bool;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u32;
	let mut v47: bool;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: u64;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v66: R<8>;
	let mut v77: R<8>;
	let mut v78: R<16>;
	let mut v79: R<16>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<16>;
	let mut v84: R<16>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: bool;
	let mut v90: R<16>;
	let mut v67: R<16>;
	let mut v68: R<16>;
	let mut v69: R<16>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: bool;
	let mut v101: R<16>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v110: bool;
	let mut v91: u64;
	let mut v92: R<16>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v113: R<8>;
	let mut v114: R<16>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: R<8>;
	let mut v118: R<16>;
	let mut v119: R<16>;
	let mut v120: R<8>;
	let mut v121: R<8>;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: R<16>;
	let mut v126: R<8>;
	let mut v127: R<8>;
	let mut v128: u64;
	let mut v129: R<16>;
	let mut v130: R<16>;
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
		v14 = (cx.tg as u64 + 0);
		v15 = 4294967295u32;
		v16 = 0u32;
		v17 = 0u64;
		v18 = 2147483648u32;
		v19 = 7u32;
		v20 = (((v8 as u64)) as *const u32).read_unaligned();
		v21 = (v9 != 0);
		if v21 {
			v23 = (if (v16 as usize) < 3 { cx.l.group[(v16 as usize)] } else { 0 }) as u32;
			v24 = (v10 as u64);
			v25 = v24.wrapping_mul(v11);
			v26 = v9.wrapping_add(v25);
			v27 = (((v26 as u64)) as *const u32).read_unaligned();
			v28 = (v23 >= v27);
			if v28 {
				return 4294967295;
			} else {
				v32 = (if (v12 as usize) < 3 { cx.l.group[(v12 as usize)] } else { 0 }) as u32;
				v33 = v10.wrapping_add(v12);
				v34 = (v33 as u64);
				v35 = v34.wrapping_mul(v11);
				v36 = v9.wrapping_add(v35);
				v37 = (((v36 as u64)) as *const u32).read_unaligned();
				v38 = (v32 >= v37);
				if v38 {
					return 4294967295;
				} else {
					v41 = (if (v13 as usize) < 3 { cx.l.group[(v13 as usize)] } else { 0 }) as u32;
					v42 = v10.wrapping_add(v13);
					v43 = (v42 as u64);
					v44 = v43.wrapping_mul(v11);
					v45 = v9.wrapping_add(v44);
					v46 = (((v45 as u64)) as *const u32).read_unaligned();
					v47 = (v41 >= v46);
					if v47 {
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
	'b14: {
		v51 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v52 = iota(cx.lid0);
		v53 = sub_r(v51, v52);
		v54 = clt_r(v51, splat(v20 as u32));
		v55 = v54;
		v56 = any(&v55);
		if v56 {
			'b17: {
				v58 = ceq_r(v51, splat(v16 as u32));
				v59 = v58;
				v60 = and_r(v55, v59);
				v61 = (v15 as u64);
				v62 = bic_r(v55, v60);
				v63 = any(&v62);
				if v63 {
					v77 = sub_r(v51, splat(v12 as u32));
					v78 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v62, v5, v6, v5, v16, v77);
					v79 = and_r(v78, splat64(v3 as u64));
					v80 = eq64(v79, splat64(v2 as u64));
					v81 = v80;
					v82 = and_r(v62, v81);
					v83 = cat_w(v77, R([vdupq_n_u32(0); 8]));
					v84 = bsl_w(v82, v83, splat64(v61 as u64));
					v85 = orr_r(v60, v82);
					v86 = bic_r(v62, v85);
					v87 = any(&v86);
					if v87 {
						v101 = shr64(v78, (v0 as u32) % 64);
						v102 = lo::<8, 16>(v101);
						v103 = sub_r(v102, splat(v12 as u32));
						v104 = cge_r(v103, v51);
						v105 = v104;
						v106 = and_r(v86, v105);
						v107 = bsl_w(v106, splat64(v61 as u64), v84);
						v108 = orr_r(v85, v106);
						v109 = bic_r(v86, v108);
						v110 = any(&v109);
						if v110 {
							v113 = sub_r(v51, v102);
							v114 = and_r(v78, splat64(v0 as u64));
							v115 = ne64(v114, splat64(v2 as u64));
							v116 = v115;
							v117 = and_r(v109, v116);
							v118 = cat_w(v113, R([vdupq_n_u32(0); 8]));
							v119 = bsl_w(v117, v118, v107);
							v120 = orr_r(v108, v117);
							v121 = bic_r(v109, v120);
							v122 = ceq_r(v113, splat(v16 as u32));
							v123 = v122;
							v124 = and_r(v121, v123);
							v125 = bsl_w(v124, splat64(v61 as u64), v119);
							v126 = orr_r(v120, v124);
							v127 = bic_r(v121, v126);
							v128 = v3.wrapping_shl(v1 as u32);
							v129 = orr_r(splat64(v128 as u64), v118);
							v130 = bsl_w(v127, v129, v125);
							v90 = v130;
							break 'b17;
						} else {
							v90 = v107;
							break 'b17;
						}
					} else {
						v90 = v84;
						break 'b17;
					}
				} else {
					v90 = splat64(v61 as u64);
					break 'b17;
				}
			}
			v91 = v3.wrapping_shl(v1 as u32);
			v92 = and_r(v90, splat64(v91 as u64));
			v93 = ne64(v92, splat64(v2 as u64));
			v94 = v93;
			v95 = bic_r(v55, v94);
			v96 = lo::<8, 16>(v90);
			v97 = orr_r(splat(v18 as u32), v96);
			v98 = bsl_r(v95, v96, v97);
			v99 = bsl_r(v55, v98, splat(v15 as u32));
			v66 = v99;
			break 'b14;
		} else {
			v66 = splat(v15 as u32);
			break 'b14;
		}
	}
	v67 = cat_w(v52, R([vdupq_n_u32(0); 8]));
	v68 = mul64(v67, splat64(v11 as u64));
	v69 = add64(splat64(v14 as u64), v68);
	{ let v = v66; for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v14 as u64)).wrapping_add((cx.lid0 as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
	(st.add(416) as *mut u32).write_unaligned(v20);
	(st.add(432) as *mut R<8>).write_unaligned(v53);
	(st.add(560) as *mut R<8>).write_unaligned(v66);
	return 1;
}

/// `parent_group`'s region 1 (Split(71, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_f1(cx: Cx, st: *mut u8) -> u32 {
	let mut v20: u32;
	let mut v53: R<8>;
	let mut v66: R<8>;
	let mut v16: u32;
	let mut v51: R<8>;
	let mut v4: R<8>;
	let mut v19: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v12: u32;
	let mut v11: u64;
	let mut v14: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v3: u64;
	let mut v2: u64;
	let mut v17: u64;
	let mut v7: u64;
	let mut v0: u64;
	let mut v1: u64;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: bool;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: R<8>;
	let mut v138: bool;
	let mut v149: R<8>;
	let mut v150: bool;
	let mut v140: R<8>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v157: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: R<8>;
	let mut v146: R<8>;
	let mut v147: bool;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v160: R<8>;
	let mut v161: u32;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v167: bool;
	let mut v183: u32;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: u64;
	let mut v189: R<8>;
	let mut v190: bool;
	let mut v193: R<8>;
	let mut v169: R<8>;
	let mut v170: R<16>;
	let mut v171: R<16>;
	let mut v172: R<16>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: bool;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v201: R<16>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<16>;
	let mut v206: R<16>;
	let mut v207: R<8>;
	let mut v208: R<8>;
	let mut v209: bool;
	let mut v244: R<8>;
	let mut v245: R<16>;
	let mut v246: R<16>;
	let mut v247: R<16>;
	let mut v194: R<16>;
	let mut v195: R<16>;
	let mut v196: R<16>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v212: R<16>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<16>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: bool;
	let mut v248: bool;
	let mut v224: R<8>;
	let mut v225: R<16>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<16>;
	let mut v230: R<16>;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v236: R<16>;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v239: u64;
	let mut v240: R<16>;
	let mut v241: R<16>;
	let mut v253: u64;
	let mut v254: R<16>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: bool;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: R<16>;
	let mut v266: R<8>;
	let mut v267: bool;
	let mut v250: R<8>;
	let mut v251: R<8>;
	let mut v270: R<8>;
	let mut v271: R<16>;
	let mut v272: R<16>;
	let mut v273: R<16>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: R<16>;
	let mut v278: R<16>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v281: bool;
	let mut v284: R<16>;
	let mut v285: R<16>;
	let mut v288: R<16>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<16>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v297: bool;
	let mut v286: R<16>;
	let mut v300: R<8>;
	let mut v301: R<16>;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: R<16>;
	let mut v306: R<16>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: R<16>;
	let mut v316: R<16>;
	v16 = 0u32;
	v51 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v4 = R([vdupq_n_u32(u32::MAX); 8]);
	v19 = 7u32;
	v15 = 4294967295u32;
	v18 = 2147483648u32;
	v12 = 1u32;
	v11 = 4u64;
	v14 = (cx.tg as u64 + 0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v3 = 1u64;
	v2 = 0u64;
	v17 = 0u64;
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v0 = 2u64;
	v1 = 32u64;
	v20 = (st.add(416) as *const u32).read_unaligned();
	v53 = (st.add(432) as *const R<8>).read_unaligned();
	v66 = (st.add(560) as *const R<8>).read_unaligned();
	v72 = cge_r(v51, splat(v20 as u32));
	v73 = v72;
	v74 = bic_r(v4, v73);
	v75 = any(&v74);
	if v75 {
		(v135, v136, v137) = (v74, splat(v16 as u32), v66);
		'l3: loop {
			'b8: {
				v138 = any(&v135);
				if v138 {
					'b9: {
						v149 = clt_r(v136, splat(v19 as u32));
						v150 = (words8(v149)[first(&v135)] != 0);
						if v150 {
							v153 = cne_r(v137, splat(v15 as u32));
							v154 = bsl_r(v135, v153, splat(if v150 { u32::MAX } else { 0 }));
							v157 = v154;
							break 'b9;
						} else {
							v157 = splat(if v150 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v158 = and_r(v137, splat(v18 as u32));
					v159 = cne_r(v158, splat(v16 as u32));
					v160 = and_r(v157, v159);
					v161 = v18.wrapping_sub(v12);
					v162 = and_r(v137, splat(v161 as u32));
					v163 = cge_r(v162, v53);
					v164 = and_r(v160, v163);
					v165 = v164;
					v166 = and_r(v135, v165);
					v167 = any(&v166);
					if v167 {
						v169 = sub_r(v162, v53);
						v170 = cat_w(v169, R([vdupq_n_u32(0); 8]));
						v171 = mul64(v170, splat64(v11 as u64));
						v172 = add64(splat64(v14 as u64), v171);
						v173 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v166, v169), 4);
						v174 = bsl_r(v166, v173, v137);
						v175 = bic_r(v166, v73);
						v176 = any(&v175);
						if v176 {
							v179 = add_r(v136, splat(v12 as u32));
							v180 = bsl_r(v175, v179, v136);
							(v135, v136, v137) = (v175, v180, v174);
							continue 'l3;
						} else {
							v140 = v174;
							break 'b8;
						}
					} else {
						v140 = v137;
						break 'b8;
					}
				} else {
					v140 = v137;
					break 'b8;
				}
			}
			'b16: {
				v141 = cne_r(v140, splat(v15 as u32));
				v142 = and_r(v140, splat(v18 as u32));
				v143 = cne_r(v142, splat(v16 as u32));
				v144 = and_r(v141, v143);
				v145 = v144;
				v146 = and_r(v74, v145);
				v147 = any(&v146);
				if v147 {
					'b21: {
						v183 = v18.wrapping_sub(v12);
						v184 = and_r(v140, splat(v183 as u32));
						v185 = ceq_r(v184, splat(v16 as u32));
						v186 = v185;
						v187 = and_r(v146, v186);
						v188 = (v15 as u64);
						v189 = bic_r(v146, v187);
						v190 = any(&v189);
						if v190 {
							v199 = sub_r(v184, splat(v12 as u32));
							v200 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v189, v5, v6, v5, v16, v199);
							v201 = and_r(v200, splat64(v3 as u64));
							v202 = eq64(v201, splat64(v2 as u64));
							v203 = v202;
							v204 = and_r(v189, v203);
							v205 = cat_w(v199, R([vdupq_n_u32(0); 8]));
							v206 = bsl_w(v204, v205, splat64(v188 as u64));
							v207 = orr_r(v187, v204);
							v208 = bic_r(v189, v207);
							v209 = any(&v208);
							if v209 {
								v212 = shr64(v200, (v0 as u32) % 64);
								v213 = lo::<8, 16>(v212);
								v214 = sub_r(v213, splat(v12 as u32));
								v215 = cge_r(v214, v184);
								v216 = v215;
								v217 = and_r(v208, v216);
								v218 = bsl_w(v217, splat64(v188 as u64), v206);
								v219 = orr_r(v207, v217);
								v220 = bic_r(v208, v219);
								v221 = any(&v220);
								if v221 {
									v224 = sub_r(v184, v213);
									v225 = and_r(v200, splat64(v0 as u64));
									v226 = ne64(v225, splat64(v2 as u64));
									v227 = v226;
									v228 = and_r(v220, v227);
									v229 = cat_w(v224, R([vdupq_n_u32(0); 8]));
									v230 = bsl_w(v228, v229, v218);
									v231 = orr_r(v219, v228);
									v232 = bic_r(v220, v231);
									v233 = ceq_r(v224, splat(v16 as u32));
									v234 = v233;
									v235 = and_r(v232, v234);
									v236 = bsl_w(v235, splat64(v188 as u64), v230);
									v237 = orr_r(v231, v235);
									v238 = bic_r(v232, v237);
									v239 = v3.wrapping_shl(v1 as u32);
									v240 = orr_r(splat64(v239 as u64), v229);
									v241 = bsl_w(v238, v240, v236);
									(v244, v245, v246, v247) = (v146, v241, splat64(v17 as u64), splat64(v17 as u64));
									break 'b21;
								} else {
									(v244, v245, v246, v247) = (v146, v218, splat64(v17 as u64), splat64(v17 as u64));
									break 'b21;
								}
							} else {
								(v244, v245, v246, v247) = (v146, v206, splat64(v17 as u64), splat64(v17 as u64));
								break 'b21;
							}
						} else {
							(v244, v245, v246, v247) = (v146, splat64(v188 as u64), splat64(v17 as u64), splat64(v17 as u64));
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v248 = any(&v244);
							if v248 {
								v253 = v3.wrapping_shl(v1 as u32);
								v254 = and_r(v245, splat64(v253 as u64));
								v255 = ne64(v254, splat64(v2 as u64));
								v256 = v255;
								v257 = and_r(v244, v256);
								v258 = any(&v257);
								if v258 {
									'b33: {
										v261 = lo::<8, 16>(v245);
										v262 = ceq_r(v261, splat(v16 as u32));
										v263 = v262;
										v264 = and_r(v257, v263);
										v265 = bsl_w(v264, splat64(v188 as u64), v246);
										v266 = bic_r(v257, v264);
										v267 = any(&v266);
										if v267 {
											v270 = sub_r(v261, splat(v12 as u32));
											v271 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v266, v5, v6, v5, v16, v270);
											v272 = bsl_w(v266, v271, v247);
											v273 = and_r(v272, splat64(v3 as u64));
											v274 = eq64(v273, splat64(v2 as u64));
											v275 = v274;
											v276 = and_r(v266, v275);
											v277 = cat_w(v270, R([vdupq_n_u32(0); 8]));
											v278 = bsl_w(v276, v277, v265);
											v279 = orr_r(v264, v276);
											v280 = bic_r(v266, v279);
											v281 = any(&v280);
											if v281 {
												v288 = shr64(v272, (v0 as u32) % 64);
												v289 = lo::<8, 16>(v288);
												v290 = sub_r(v289, splat(v12 as u32));
												v291 = cge_r(v290, v261);
												v292 = v291;
												v293 = and_r(v280, v292);
												v294 = bsl_w(v293, splat64(v188 as u64), v278);
												v295 = orr_r(v279, v293);
												v296 = bic_r(v280, v295);
												v297 = any(&v296);
												if v297 {
													v300 = sub_r(v261, v289);
													v301 = and_r(v272, splat64(v0 as u64));
													v302 = ne64(v301, splat64(v2 as u64));
													v303 = v302;
													v304 = and_r(v296, v303);
													v305 = cat_w(v300, R([vdupq_n_u32(0); 8]));
													v306 = bsl_w(v304, v305, v294);
													v307 = orr_r(v295, v304);
													v308 = bic_r(v296, v307);
													v309 = ceq_r(v300, splat(v16 as u32));
													v310 = v309;
													v311 = and_r(v308, v310);
													v312 = bsl_w(v311, splat64(v188 as u64), v306);
													v313 = orr_r(v307, v311);
													v314 = bic_r(v308, v313);
													v315 = orr_r(splat64(v253 as u64), v305);
													v316 = bsl_w(v314, v315, v312);
													(v284, v285) = (v316, v272);
													break 'b33;
												} else {
													(v284, v285) = (v294, v272);
													break 'b33;
												}
											} else {
												(v284, v285) = (v278, v272);
												break 'b33;
											}
										} else {
											(v284, v285) = (v265, v247);
											break 'b33;
										}
									}
									v286 = bsl_w(v257, v284, v245);
									(v244, v245, v246, v247) = (v257, v286, v284, v285);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v250 = lo::<8, 16>(v245);
						v251 = bsl_r(v146, v250, v140);
						v193 = v251;
						break 'b16;
					}
				} else {
					v193 = v140;
					break 'b16;
				}
			}
			v194 = cat_w(v51, R([vdupq_n_u32(0); 8]));
			v195 = mul64(v194, splat64(v11 as u64));
			v196 = add64(splat64(v7 as u64), v195);
			{ let i = words8(v51); stj_u32(v74, v193, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `parent_group`'s chunk of every lane: its next region.
unsafe fn b0_parent_group_f(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_parent_group_f0(cx, st),
		1 => b0_parent_group_f1(cx, st),
		_ => 4294967295,
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_group_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 128]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 28848 + 28160;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	let states = frames.add(n.div_ceil(32) as usize * 28160 + 28160);
	for c in 0..n.div_ceil(32) as usize {
		let fp = frames.add(c * 28160);
		
		(states.add(c * 688) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(32) as usize {
			let lid0 = (c * 32) as u32;
			let st = states.add(c * 688);
			if (st as *const u32).read() == 4294967295 {
				continue;
			}
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 28160), tg, argv };
			let next = if lid0 + 32 <= n { b0_parent_group_f(cx, st) } else { b0_parent_group_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}

//! `exits_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `exits_lanes`'s chunk of some lanes.
unsafe fn b0_exits_lanes_p(cx: Cx, k: R<8>) {
	let mut v0: u8;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: R<8>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: R<8>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: i32;
	let mut v29: i32;
	let mut v30: i32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: bool;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: u32;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: bool;
	let mut v73: R<16>;
	let mut v74: R<16>;
	let mut v75: R<16>;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: R<16>;
	let mut v79: R<16>;
	let mut v80: R<16>;
	let mut v109: bool;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v106: R<16>;
	let mut v107: R<16>;
	let mut v124: R<8>;
	let mut v125: R<16>;
	let mut v126: R<8>;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: u32;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: bool;
	let mut v127: bool;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v133: R<8>;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: bool;
	let mut v129: R<8>;
	let mut v118: u32;
	let mut v119: bool;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v130: R<8>;
	let mut v131: R<8>;
	let mut v147: R<8>;
	let mut v148: R<16>;
	let mut v149: R<8>;
	let mut v143: R<16>;
	let mut v144: R<16>;
	let mut v150: bool;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v158: bool;
	let mut v152: R<8>;
	let mut v161: bool;
	let mut v153: bool;
	let mut v164: R<16>;
	let mut v165: R<16>;
	let mut v166: R<16>;
	let mut v167: R<8>;
	let mut v178: R<16>;
	let mut v179: R<16>;
	let mut v180: R<8>;
	let mut v171: R<8>;
	let mut v172: R<8>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v186: R<16>;
	let mut v187: R<16>;
	let mut v188: R<16>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v193: R<16>;
	let mut v194: R<16>;
	let mut v196: R<16>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: bool;
	let mut v174: R<16>;
	let mut v175: R<16>;
	let mut v205: R<16>;
	let mut v206: R<16>;
	let mut v208: R<16>;
	let mut v210: R<16>;
	let mut v212: R<16>;
	let mut v214: R<16>;
	let mut v217: R<16>;
	let mut v221: R<8>;
	let mut v222: R<8>;
	let mut v223: bool;
	let mut v225: R<16>;
	let mut v226: R<8>;
	let mut v227: R<16>;
	let mut v229: R<16>;
	let mut v231: R<16>;
	let mut v233: R<16>;
	let mut v235: R<16>;
	let mut v238: R<16>;
	let mut v242: R<16>;
	let mut v243: R<16>;
	let mut v246: R<8>;
	let mut v247: R<16>;
	let mut v248: R<16>;
	let mut v249: R<16>;
	let mut v250: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: R<16>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v267: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: bool;
	let mut v280: R<16>;
	let mut v281: R<16>;
	let mut v283: R<8>;
	let mut v284: R<16>;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: bool;
	let mut v295: u32;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: u32;
	let mut v301: u32;
	let mut v302: u32;
	let mut v305: R<8>;
	let mut v332: bool;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v306: R<8>;
	let mut v307: R<16>;
	let mut v308: R<16>;
	let mut v309: R<16>;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v317: R<8>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v318: u32;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u64;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: bool;
	let mut v340: R<8>;
	let mut v341: R<8>;
	let mut v338: bool;
	let mut v342: R<8>;
	let mut v343: bool;
	let mut v345: u32;
	let mut v346: u64;
	let mut v347: u64;
	let mut v348: u64;
	let mut v349: u32;
	let mut v350: bool;
	let mut v366: R<8>;
	let mut v367: R<8>;
	let mut v353: R<8>;
	let mut v354: R<8>;
	let mut v370: u32;
	let mut v371: bool;
	let mut v357: u32;
	let mut v358: u32;
	let mut v360: u32;
	let mut v361: i32;
	let mut v362: R<8>;
	let mut v363: R<8>;
	'b5: {
		v0 = 7u8;
		v1 = 7u64;
		v2 = 128u64;
		v3 = 0u64;
		v4 = 977u64;
		v5 = k;
		v6 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as u64);
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v14 = 4u64;
		v15 = 1u32;
		v16 = 2u32;
		v17 = R([vdupq_n_u32(0); 8]);
		v18 = 0u32;
		v19 = 4u32;
		v20 = 0u32;
		v21 = 4294967295u32;
		v22 = 16u32;
		v23 = 100u32;
		v24 = 3u32;
		v25 = 5u32;
		v26 = 64u32;
		v27 = 10u32;
		v28 = (-2i64 as i32);
		v29 = 0i32;
		v30 = (-1i64 as i32);
		v31 = (((v11 as u64)) as *const u32).read_unaligned();
		v32 = v11.wrapping_add(v14);
		v33 = (((v32 as u64)) as *const u32).read_unaligned();
		v34 = (v12 != 0);
		if v34 {
			v36 = (if (v20 as usize) < 3 { cx.l.group[(v20 as usize)] } else { 0 }) as u32;
			v37 = (v13 as u64);
			v38 = v37.wrapping_mul(v14);
			v39 = v12.wrapping_add(v38);
			v40 = (((v39 as u64)) as *const u32).read_unaligned();
			v41 = (v36 >= v40);
			if v41 {
				return;
			} else {
				v45 = (if (v15 as usize) < 3 { cx.l.group[(v15 as usize)] } else { 0 }) as u32;
				v46 = v13.wrapping_add(v15);
				v47 = (v46 as u64);
				v48 = v47.wrapping_mul(v14);
				v49 = v12.wrapping_add(v48);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				v51 = (v45 >= v50);
				if v51 {
					return;
				} else {
					v54 = (if (v16 as usize) < 3 { cx.l.group[(v16 as usize)] } else { 0 }) as u32;
					v55 = v13.wrapping_add(v16);
					v56 = (v55 as u64);
					v57 = v56.wrapping_mul(v14);
					v58 = v12.wrapping_add(v57);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v60 = (v54 >= v59);
					if v60 {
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
	v65 = iota(cx.lid0);
	v66 = (if (v20 as usize) < 3 { cx.l.group[(v20 as usize)] } else { 0 }) as u32;
	v67 = cge_r(v64, splat(v31 as u32));
	v68 = v67;
	v69 = and_r(v5, v68);
	v70 = bic_r(v5, v69);
	v71 = any(&v70);
	if v71 {
		'b16: {
			v73 = cat_w(v64, R([vdupq_n_u32(0); 8]));
			v74 = mul64(v73, splat64(v14 as u64));
			v75 = add64(splat64(v6 as u64), v74);
			v76 = ld_u32((0u64.wrapping_add((v6 as u64))) as *const u8, ix_on(v70, v64), 4);
			v77 = mul_r(splat(v19 as u32), v64);
			v78 = cat_w(v77, R([vdupq_n_u32(0); 8]));
			v79 = mul64(v78, splat64(v14 as u64));
			v80 = add64(splat64(v10 as u64), v79);
			if v71 {
				v109 = (v20 < v33);
				if v109 {
					(v83, v84, v85, v86) = (v70, splat(v20 as u32), splat(v18 as u32), v17);
					'l17: loop {
						v87 = (words8(v84)[first(&v83)] as u32);
						v88 = (v87 as u64);
						v89 = v88.wrapping_mul(v14);
						v90 = v7.wrapping_add(v89);
						v91 = (((base_on(&v83, (v90 as u64)) as u64)) as *const u32).read_unaligned();
						v92 = ceq_r(splat(v91 as u32), v76);
						v93 = v92;
						v94 = and_r(v83, v93);
						v95 = (words8(v84)[first(&v94)] as u32);
						v96 = bsl_r(v94, splat(v95 as u32), v85);
						v97 = orr_r(v86, v94);
						v98 = bic_r(v83, v97);
						v99 = any(&v98);
						if v99 {
							v114 = add_r(v84, splat(v15 as u32));
							v115 = bsl_r(v98, v114, v84);
							if v99 {
								v118 = (words8(v115)[first(&v98)] as u32);
								v119 = (v118 < v33);
								if v119 {
									(v83, v84, v85, v86) = (v98, v115, v96, v97);
									continue 'l17;
								} else {
									(v101, v102) = (v97, v96);
									break 'b16;
								}
							} else {
								(v101, v102) = (v97, v96);
								break 'b16;
							}
						} else {
							(v101, v102) = (v97, v96);
							break 'b16;
						}
					}
				} else {
					(v101, v102) = (v17, splat(v18 as u32));
					break 'b16;
				}
			} else {
				(v101, v102) = (v17, splat(v18 as u32));
				break 'b16;
			}
		}
		v103 = bic_r(v70, v101);
		v104 = bsl_r(v103, splat(v21 as u32), v102);
		{ let i = words8(v77); stj_u32(v70, v104, |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v106 = cat_w(v76, R([vdupq_n_u32(0); 8]));
		v107 = mul64(v106, splat64(v4 as u64));
		(v124, v125, v126) = (v70, v107, splat(v20 as u32));
		'l18: loop {
			'b27: {
				v127 = any(&v124);
				if v127 {
					v133 = ge64(v125, splat64(v2 as u64));
					v134 = v133;
					v135 = and_r(v124, v134);
					v136 = any(&v135);
					if v136 {
						v139 = add_r(v126, splat(v15 as u32));
						v140 = bsl_r(v135, v139, v126);
						if v136 {
							v143 = shr64(v125, (v1 as u32) % 64);
							v144 = bsl_w(v135, v143, v125);
							(v124, v125, v126) = (v135, v144, v140);
							continue 'l18;
						} else {
							v129 = v140;
							break 'b27;
						}
					} else {
						v129 = v126;
						break 'b27;
					}
				} else {
					v129 = v126;
					break 'b27;
				}
			}
			v130 = add_r(v129, splat(v15 as u32));
			v131 = mul_r(splat(v22 as u32), v64);
			(v147, v148, v149) = (v70, v107, v131);
			'l32: loop {
				'b37: {
					v150 = any(&v147);
					if v150 {
						v155 = ge64(v148, splat64(v2 as u64));
						v156 = v155;
						v157 = and_r(v147, v156);
						v158 = any(&v157);
						if v158 {
							'b42: {
								v161 = (v9 != v3);
								if v161 {
									v164 = cat_w(v149, R([vdupq_n_u32(0); 8]));
									v165 = add64(splat64(v9 as u64), v164);
									v166 = orr_r(v148, splat64(v2 as u64));
									v167 = and_r(lo::<8, 16>(v166), splat(0xff));
									{ let i = words8(v149); stj_u8(v157, v167, |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b42;
								} else {
									break 'b42;
								}
							}
							v171 = add_r(v149, splat(v15 as u32));
							v172 = bsl_r(v157, v171, v149);
							if v158 {
								v174 = shr64(v148, (v1 as u32) % 64);
								v175 = bsl_w(v157, v174, v148);
								(v147, v148, v149) = (v157, v175, v172);
								continue 'l32;
							} else {
								v152 = v172;
								break 'b37;
							}
						} else {
							v152 = v149;
							break 'b37;
						}
					} else {
						v152 = v149;
						break 'b37;
					}
				}
				'b43: {
					v153 = (v9 != v3);
					if v153 {
						v178 = cat_w(v152, R([vdupq_n_u32(0); 8]));
						v179 = add64(splat64(v9 as u64), v178);
						v180 = and_r(lo::<8, 16>(v148), splat(0xff));
						{ let i = words8(v152); stj_u8(v70, v180, |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b43;
					} else {
						break 'b43;
					}
				}
				'b48: {
					v184 = add_r(v152, splat(v15 as u32));
					v185 = add_r(v77, splat(v15 as u32));
					v186 = cat_w(v185, R([vdupq_n_u32(0); 8]));
					v187 = mul64(v186, splat64(v14 as u64));
					v188 = add64(splat64(v10 as u64), v187);
					v189 = mul_r(v130, splat(v23 as u32));
					v190 = sub_r(v184, v131);
					v191 = add_r(v189, v190);
					{ let i = words8(v185); stj_u32(v70, v191, |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v193 = r64(core::array::from_fn(|j| cx.fp as u64 + 6144 + j as u64 * 20));
					v194 = r64(core::array::from_fn(|j| cx.fp as u64 + 9484 + j as u64 * 20));
					{ let i = words8(iota(0)); stj_u32(v70, splat(v15 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v196 = r64(core::array::from_fn(|j| cx.fp as u64 + 9488 + j as u64 * 20));
					{ let i = words8(iota(0)); stj_u32(v70, v76, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v198 = { let w0 = words8(v76); let w1 = words8(splat(v24 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
					v199 = ceq_r(v198, splat(v20 as u32));
					v200 = v199;
					v201 = and_r(v70, v200);
					v202 = any(&v201);
					if v202 {
						{ let i = words8(iota(0)); stj_u32(v201, splat(v20 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
						v205 = r64(core::array::from_fn(|j| cx.fp as u64 + 9472 + j as u64 * 20));
						v206 = r64(core::array::from_fn(|j| cx.fp as u64 + 12288 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v201, splat(v20 as u32), |j| (((cx.fp as u64 + 12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v208 = r64(core::array::from_fn(|j| cx.fp as u64 + 12292 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v201, splat(v20 as u32), |j| (((cx.fp as u64 + 12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v210 = r64(core::array::from_fn(|j| cx.fp as u64 + 12296 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v201, splat(v20 as u32), |j| (((cx.fp as u64 + 12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v212 = r64(core::array::from_fn(|j| cx.fp as u64 + 12800 + j as u64 * 12));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12800).wrapping_add(i[j] as u64 * 12)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12288).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v201); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						v214 = r64(core::array::from_fn(|j| cx.fp as u64 + 10240 + j as u64 * 12));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10240).wrapping_add(i[j] as u64 * 12)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12800).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v201); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 9472).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10240).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v201); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						v217 = r64(core::array::from_fn(|j| cx.fp as u64 + 10752 + j as u64 * 20));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10752).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 9472).wrapping_add(i[j] as u64 * 20)) }; let b = bits(&v201); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 20); } } }
						v221 = v201;
						break 'b48;
					} else {
						v221 = v17;
						break 'b48;
					}
				}
				'b51: {
					v222 = bic_r(v70, v221);
					v223 = any(&v222);
					if v223 {
						v225 = r64(core::array::from_fn(|j| cx.fp as u64 + 9472 + j as u64 * 20));
						v226 = add_r(v76, splat(v25 as u32));
						v227 = r64(core::array::from_fn(|j| cx.fp as u64 + 12288 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v222, v76, |j| (((cx.fp as u64 + 12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v229 = r64(core::array::from_fn(|j| cx.fp as u64 + 12292 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v222, v226, |j| (((cx.fp as u64 + 12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v231 = r64(core::array::from_fn(|j| cx.fp as u64 + 12296 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v222, splat(v20 as u32), |j| (((cx.fp as u64 + 12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v233 = r64(core::array::from_fn(|j| cx.fp as u64 + 12800 + j as u64 * 12));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12800).wrapping_add(i[j] as u64 * 12)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12288).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v222); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						v235 = r64(core::array::from_fn(|j| cx.fp as u64 + 10240 + j as u64 * 12));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10240).wrapping_add(i[j] as u64 * 12)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12800).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v222); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 9472).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10240).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v222); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						v238 = r64(core::array::from_fn(|j| cx.fp as u64 + 10752 + j as u64 * 20));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10752).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 9472).wrapping_add(i[j] as u64 * 20)) }; let b = bits(&v222); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 20); } } }
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v242 = r64(core::array::from_fn(|j| cx.fp as u64 + 10752 + j as u64 * 20));
					v243 = r64(core::array::from_fn(|j| cx.fp as u64 + 6912 + j as u64 * 20));
					{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 6912).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10752).wrapping_add(i[j] as u64 * 20)) }; let b = bits(&v70); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 20); } } }
					{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 6144).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 6912).wrapping_add(i[j] as u64 * 20)) }; let b = bits(&v70); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 20); } } }
					v246 = add_r(v77, splat(v16 as u32));
					v247 = cat_w(v246, R([vdupq_n_u32(0); 8]));
					v248 = mul64(v247, splat64(v14 as u64));
					v249 = add64(splat64(v10 as u64), v248);
					v250 = r64(core::array::from_fn(|j| cx.fp as u64 + 6156 + j as u64 * 20));
					v251 = ld_u32(((cx.fp as u64 + 6156)) as *const u8, iota(0), 20);
					v252 = r64(core::array::from_fn(|j| cx.fp as u64 + 6148 + j as u64 * 20));
					v253 = ld_u32(((cx.fp as u64 + 6148)) as *const u8, iota(0), 20);
					v254 = ld_u32(((cx.fp as u64 + 6144)) as *const u8, iota(0), 20);
					v255 = sub_r(v253, v254);
					v256 = mul_r(splat(v16 as u32), v255);
					v257 = add_r(v251, v256);
					v258 = r64(core::array::from_fn(|j| cx.fp as u64 + 6152 + j as u64 * 20));
					v259 = ld_u32(((cx.fp as u64 + 6152)) as *const u8, iota(0), 20);
					v260 = mul_r(splat(v22 as u32), v259);
					v261 = add_r(v257, v260);
					v262 = r64(core::array::from_fn(|j| cx.fp as u64 + 6160 + j as u64 * 20));
					v263 = ld_u32(((cx.fp as u64 + 6160)) as *const u8, iota(0), 20);
					v264 = mul_r(splat(v26 as u32), v263);
					v265 = add_r(v261, v264);
					{ let i = words8(v246); stj_u32(v70, v265, |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v267 = sub_r(v64, v65);
					v268 = mul_r(splat(v22 as u32), v267);
					v269 = add_r(v268, splat(v27 as u32));
					if v153 {
						v271 = ceq_r(v65, splat(v20 as u32));
						v272 = bsl_r(v70, v271, splat(if v153 { u32::MAX } else { 0 }));
						v275 = v272;
						break 'b54;
					} else {
						v275 = splat(if v153 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v276 = v275;
					v277 = and_r(v70, v276);
					v278 = any(&v277);
					if v278 {
						v280 = cat_w(v269, R([vdupq_n_u32(0); 8]));
						v281 = add64(splat64(v9 as u64), v280);
						{ let i = words8(v269); stj_u8(v277, splat(v0 as u32), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v283 = add_r(v269, splat(v15 as u32));
						v284 = cat_w(v283, R([vdupq_n_u32(0); 8]));
						v285 = add64(splat64(v9 as u64), v284);
						v286 = and_r(v76, splat(0xff));
						{ let i = words8(v283); stj_u8(v277, v286, |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v290 = ceq_r(v65, splat(v20 as u32));
					v291 = v290;
					v292 = and_r(v70, v291);
					v293 = any(&v292);
					if v293 {
						'b65: {
							v295 = v16.wrapping_mul(v33);
							v296 = v295.wrapping_mul(v66);
							v297 = (v296 as u64);
							v298 = v297.wrapping_mul(v14);
							v299 = v8.wrapping_add(v298);
							v300 = v25.wrapping_mul(v66);
							v301 = v300.wrapping_add(v24);
							v302 = v301.checked_rem(v33).unwrap_or(0);
							if v293 {
								v332 = (v20 < v33);
								if v332 {
									(v314, v315, v316, v317) = (v292, splat(v20 as u32), splat(v29 as u32), v17);
									'l66: loop {
										'b69: {
											v318 = (words8(v315)[first(&v314)] as u32);
											v319 = v16.wrapping_mul(v318);
											v320 = (v319 as u64);
											v321 = v320.wrapping_mul(v14);
											v322 = v299.wrapping_add(v321);
											v323 = (((base_on(&v314, (v322 as u64)) as u64)) as *const u32).read_unaligned();
											v324 = (v323 != v302);
											if v324 {
												(v340, v341) = (v317, v316);
												break 'b69;
											} else {
												v338 = any(&v314);
												if v338 {
													v345 = v319.wrapping_add(v15);
													v346 = (v345 as u64);
													v347 = v346.wrapping_mul(v14);
													v348 = v299.wrapping_add(v347);
													v349 = (((v348 as u64)) as *const u32).read_unaligned();
													v350 = (v349 == v20);
													if v350 {
														v353 = bsl_r(v314, splat(v30 as u32), v316);
														v354 = orr_r(v317, v314);
														(v340, v341) = (v354, v353);
														break 'b69;
													} else {
														if v338 {
															v357 = (((v348 as u64)) as *const u32).read_unaligned();
															v358 = v357.wrapping_sub(v15);
															(((v348 as u64)) as *mut u32).write_unaligned(v358);
															v360 = (((v348 as u64)) as *const u32).read_unaligned();
															v361 = (v360 as i32);
															v362 = bsl_r(v314, splat(v361 as u32), v316);
															v363 = orr_r(v317, v314);
															(v340, v341) = (v363, v362);
															break 'b69;
														} else {
															(v340, v341) = (v317, v316);
															break 'b69;
														}
													}
												} else {
													(v340, v341) = (v317, v316);
													break 'b69;
												}
											}
										}
										v342 = bic_r(v314, v340);
										v343 = any(&v342);
										if v343 {
											v366 = add_r(v315, splat(v15 as u32));
											v367 = bsl_r(v342, v366, v315);
											if v343 {
												v370 = (words8(v367)[first(&v342)] as u32);
												v371 = (v370 < v33);
												if v371 {
													(v314, v315, v316, v317) = (v342, v367, v341, v340);
													continue 'l66;
												} else {
													(v326, v327) = (v340, v341);
													break 'b65;
												}
											} else {
												(v326, v327) = (v340, v341);
												break 'b65;
											}
										} else {
											(v326, v327) = (v340, v341);
											break 'b65;
										}
									}
								} else {
									(v326, v327) = (v17, splat(v29 as u32));
									break 'b65;
								}
							} else {
								(v326, v327) = (v17, splat(v29 as u32));
								break 'b65;
							}
						}
						v328 = bic_r(v292, v326);
						v329 = bsl_r(v328, splat(v30 as u32), v327);
						v330 = bsl_r(v292, v329, splat(v28 as u32));
						v305 = v330;
						break 'b62;
					} else {
						v305 = splat(v28 as u32);
						break 'b62;
					}
				}
				v306 = add_r(v77, splat(v24 as u32));
				v307 = cat_w(v306, R([vdupq_n_u32(0); 8]));
				v308 = mul64(v307, splat64(v14 as u64));
				v309 = add64(splat64(v10 as u64), v308);
				v310 = v305;
				v311 = add_r(v310, splat(v19 as u32));
				{ let i = words8(v306); stj_u32(v70, v311, |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			}
		}
	} else {
		return;
	}
}

/// `exits_lanes`'s chunk of every lane.
unsafe fn b0_exits_lanes_f(cx: Cx) {
	let mut v0: u8;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: R<8>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: R<8>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: i32;
	let mut v29: i32;
	let mut v30: i32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: bool;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: u32;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: bool;
	let mut v72: R<16>;
	let mut v73: R<16>;
	let mut v74: R<16>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: R<16>;
	let mut v78: R<16>;
	let mut v79: R<16>;
	let mut v108: bool;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v105: R<16>;
	let mut v106: R<16>;
	let mut v123: R<8>;
	let mut v124: R<16>;
	let mut v125: R<8>;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: u32;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v126: bool;
	let mut v113: R<8>;
	let mut v114: R<8>;
	let mut v132: R<8>;
	let mut v133: R<8>;
	let mut v134: R<8>;
	let mut v135: bool;
	let mut v128: R<8>;
	let mut v117: u32;
	let mut v118: bool;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v148: R<8>;
	let mut v142: R<16>;
	let mut v143: R<16>;
	let mut v149: bool;
	let mut v154: R<8>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: bool;
	let mut v151: R<8>;
	let mut v160: bool;
	let mut v152: bool;
	let mut v163: R<16>;
	let mut v164: R<16>;
	let mut v165: R<16>;
	let mut v166: R<8>;
	let mut v177: R<16>;
	let mut v178: R<16>;
	let mut v179: R<8>;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v185: R<16>;
	let mut v186: R<16>;
	let mut v187: R<16>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v192: R<16>;
	let mut v193: R<16>;
	let mut v195: R<16>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v201: bool;
	let mut v173: R<16>;
	let mut v174: R<16>;
	let mut v204: R<16>;
	let mut v205: R<16>;
	let mut v207: R<16>;
	let mut v209: R<16>;
	let mut v211: R<16>;
	let mut v213: R<16>;
	let mut v216: R<16>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v222: bool;
	let mut v224: R<16>;
	let mut v225: R<8>;
	let mut v226: R<16>;
	let mut v228: R<16>;
	let mut v230: R<16>;
	let mut v232: R<16>;
	let mut v234: R<16>;
	let mut v237: R<16>;
	let mut v241: R<16>;
	let mut v242: R<16>;
	let mut v245: R<8>;
	let mut v246: R<16>;
	let mut v247: R<16>;
	let mut v248: R<16>;
	let mut v249: R<16>;
	let mut v250: R<8>;
	let mut v251: R<16>;
	let mut v252: R<8>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<16>;
	let mut v258: R<8>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: R<16>;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v266: R<8>;
	let mut v267: R<8>;
	let mut v268: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: bool;
	let mut v279: R<16>;
	let mut v280: R<16>;
	let mut v282: R<8>;
	let mut v283: R<16>;
	let mut v284: R<16>;
	let mut v285: R<8>;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: bool;
	let mut v294: u32;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u64;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u32;
	let mut v301: u32;
	let mut v304: R<8>;
	let mut v331: bool;
	let mut v325: R<8>;
	let mut v326: R<8>;
	let mut v305: R<8>;
	let mut v306: R<16>;
	let mut v307: R<16>;
	let mut v308: R<16>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v327: R<8>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v317: u32;
	let mut v318: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: bool;
	let mut v339: R<8>;
	let mut v340: R<8>;
	let mut v337: bool;
	let mut v341: R<8>;
	let mut v342: bool;
	let mut v344: u32;
	let mut v345: u64;
	let mut v346: u64;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: bool;
	let mut v365: R<8>;
	let mut v366: R<8>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v369: u32;
	let mut v370: bool;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v360: i32;
	let mut v361: R<8>;
	let mut v362: R<8>;
	'b5: {
		v0 = 7u8;
		v1 = 7u64;
		v2 = 128u64;
		v3 = 0u64;
		v4 = 977u64;
		v5 = R([vdupq_n_u32(u32::MAX); 8]);
		v6 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as u64);
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v14 = 4u64;
		v15 = 1u32;
		v16 = 2u32;
		v17 = R([vdupq_n_u32(0); 8]);
		v18 = 0u32;
		v19 = 4u32;
		v20 = 0u32;
		v21 = 4294967295u32;
		v22 = 16u32;
		v23 = 100u32;
		v24 = 3u32;
		v25 = 5u32;
		v26 = 64u32;
		v27 = 10u32;
		v28 = (-2i64 as i32);
		v29 = 0i32;
		v30 = (-1i64 as i32);
		v31 = (((v11 as u64)) as *const u32).read_unaligned();
		v32 = v11.wrapping_add(v14);
		v33 = (((v32 as u64)) as *const u32).read_unaligned();
		v34 = (v12 != 0);
		if v34 {
			v36 = (if (v20 as usize) < 3 { cx.l.group[(v20 as usize)] } else { 0 }) as u32;
			v37 = (v13 as u64);
			v38 = v37.wrapping_mul(v14);
			v39 = v12.wrapping_add(v38);
			v40 = (((v39 as u64)) as *const u32).read_unaligned();
			v41 = (v36 >= v40);
			if v41 {
				return;
			} else {
				v45 = (if (v15 as usize) < 3 { cx.l.group[(v15 as usize)] } else { 0 }) as u32;
				v46 = v13.wrapping_add(v15);
				v47 = (v46 as u64);
				v48 = v47.wrapping_mul(v14);
				v49 = v12.wrapping_add(v48);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				v51 = (v45 >= v50);
				if v51 {
					return;
				} else {
					v54 = (if (v16 as usize) < 3 { cx.l.group[(v16 as usize)] } else { 0 }) as u32;
					v55 = v13.wrapping_add(v16);
					v56 = (v55 as u64);
					v57 = v56.wrapping_mul(v14);
					v58 = v12.wrapping_add(v57);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v60 = (v54 >= v59);
					if v60 {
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
	v65 = iota(cx.lid0);
	v66 = (if (v20 as usize) < 3 { cx.l.group[(v20 as usize)] } else { 0 }) as u32;
	v67 = cge_r(v64, splat(v31 as u32));
	v68 = v67;
	v69 = bic_r(v5, v68);
	v70 = any(&v69);
	if v70 {
		'b16: {
			v72 = cat_w(v64, R([vdupq_n_u32(0); 8]));
			v73 = mul64(v72, splat64(v14 as u64));
			v74 = add64(splat64(v6 as u64), v73);
			v75 = ld_u32((0u64.wrapping_add((v6 as u64))) as *const u8, ix_on(v69, v64), 4);
			v76 = mul_r(splat(v19 as u32), v64);
			v77 = cat_w(v76, R([vdupq_n_u32(0); 8]));
			v78 = mul64(v77, splat64(v14 as u64));
			v79 = add64(splat64(v10 as u64), v78);
			if v70 {
				v108 = (v20 < v33);
				if v108 {
					(v82, v83, v84, v85) = (v69, splat(v20 as u32), splat(v18 as u32), v17);
					'l17: loop {
						v86 = (words8(v83)[first(&v82)] as u32);
						v87 = (v86 as u64);
						v88 = v87.wrapping_mul(v14);
						v89 = v7.wrapping_add(v88);
						v90 = (((base_on(&v82, (v89 as u64)) as u64)) as *const u32).read_unaligned();
						v91 = ceq_r(splat(v90 as u32), v75);
						v92 = v91;
						v93 = and_r(v82, v92);
						v94 = (words8(v83)[first(&v93)] as u32);
						v95 = bsl_r(v93, splat(v94 as u32), v84);
						v96 = orr_r(v85, v93);
						v97 = bic_r(v82, v96);
						v98 = any(&v97);
						if v98 {
							v113 = add_r(v83, splat(v15 as u32));
							v114 = bsl_r(v97, v113, v83);
							if v98 {
								v117 = (words8(v114)[first(&v97)] as u32);
								v118 = (v117 < v33);
								if v118 {
									(v82, v83, v84, v85) = (v97, v114, v95, v96);
									continue 'l17;
								} else {
									(v100, v101) = (v96, v95);
									break 'b16;
								}
							} else {
								(v100, v101) = (v96, v95);
								break 'b16;
							}
						} else {
							(v100, v101) = (v96, v95);
							break 'b16;
						}
					}
				} else {
					(v100, v101) = (v17, splat(v18 as u32));
					break 'b16;
				}
			} else {
				(v100, v101) = (v17, splat(v18 as u32));
				break 'b16;
			}
		}
		v102 = bic_r(v69, v100);
		v103 = bsl_r(v102, splat(v21 as u32), v101);
		{ let i = words8(v76); stj_u32(v69, v103, |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v105 = cat_w(v75, R([vdupq_n_u32(0); 8]));
		v106 = mul64(v105, splat64(v4 as u64));
		(v123, v124, v125) = (v69, v106, splat(v20 as u32));
		'l18: loop {
			'b27: {
				v126 = any(&v123);
				if v126 {
					v132 = ge64(v124, splat64(v2 as u64));
					v133 = v132;
					v134 = and_r(v123, v133);
					v135 = any(&v134);
					if v135 {
						v138 = add_r(v125, splat(v15 as u32));
						v139 = bsl_r(v134, v138, v125);
						if v135 {
							v142 = shr64(v124, (v1 as u32) % 64);
							v143 = bsl_w(v134, v142, v124);
							(v123, v124, v125) = (v134, v143, v139);
							continue 'l18;
						} else {
							v128 = v139;
							break 'b27;
						}
					} else {
						v128 = v125;
						break 'b27;
					}
				} else {
					v128 = v125;
					break 'b27;
				}
			}
			v129 = add_r(v128, splat(v15 as u32));
			v130 = mul_r(splat(v22 as u32), v64);
			(v146, v147, v148) = (v69, v106, v130);
			'l32: loop {
				'b37: {
					v149 = any(&v146);
					if v149 {
						v154 = ge64(v147, splat64(v2 as u64));
						v155 = v154;
						v156 = and_r(v146, v155);
						v157 = any(&v156);
						if v157 {
							'b42: {
								v160 = (v9 != v3);
								if v160 {
									v163 = cat_w(v148, R([vdupq_n_u32(0); 8]));
									v164 = add64(splat64(v9 as u64), v163);
									v165 = orr_r(v147, splat64(v2 as u64));
									v166 = and_r(lo::<8, 16>(v165), splat(0xff));
									{ let i = words8(v148); stj_u8(v156, v166, |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b42;
								} else {
									break 'b42;
								}
							}
							v170 = add_r(v148, splat(v15 as u32));
							v171 = bsl_r(v156, v170, v148);
							if v157 {
								v173 = shr64(v147, (v1 as u32) % 64);
								v174 = bsl_w(v156, v173, v147);
								(v146, v147, v148) = (v156, v174, v171);
								continue 'l32;
							} else {
								v151 = v171;
								break 'b37;
							}
						} else {
							v151 = v148;
							break 'b37;
						}
					} else {
						v151 = v148;
						break 'b37;
					}
				}
				'b43: {
					v152 = (v9 != v3);
					if v152 {
						v177 = cat_w(v151, R([vdupq_n_u32(0); 8]));
						v178 = add64(splat64(v9 as u64), v177);
						v179 = and_r(lo::<8, 16>(v147), splat(0xff));
						{ let i = words8(v151); stj_u8(v69, v179, |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b43;
					} else {
						break 'b43;
					}
				}
				'b48: {
					v183 = add_r(v151, splat(v15 as u32));
					v184 = add_r(v76, splat(v15 as u32));
					v185 = cat_w(v184, R([vdupq_n_u32(0); 8]));
					v186 = mul64(v185, splat64(v14 as u64));
					v187 = add64(splat64(v10 as u64), v186);
					v188 = mul_r(v129, splat(v23 as u32));
					v189 = sub_r(v183, v130);
					v190 = add_r(v188, v189);
					{ let i = words8(v184); stj_u32(v69, v190, |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v192 = r64(core::array::from_fn(|j| cx.fp as u64 + 6144 + j as u64 * 20));
					v193 = r64(core::array::from_fn(|j| cx.fp as u64 + 9484 + j as u64 * 20));
					{ let i = words8(iota(0)); stj_u32(v69, splat(v15 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v195 = r64(core::array::from_fn(|j| cx.fp as u64 + 9488 + j as u64 * 20));
					{ let i = words8(iota(0)); stj_u32(v69, v75, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
					v197 = { let w0 = words8(v75); let w1 = words8(splat(v24 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
					v198 = ceq_r(v197, splat(v20 as u32));
					v199 = v198;
					v200 = and_r(v69, v199);
					v201 = any(&v200);
					if v201 {
						{ let i = words8(iota(0)); stj_u32(v200, splat(v20 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 20)) as *mut u8); }
						v204 = r64(core::array::from_fn(|j| cx.fp as u64 + 9472 + j as u64 * 20));
						v205 = r64(core::array::from_fn(|j| cx.fp as u64 + 12288 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v200, splat(v20 as u32), |j| (((cx.fp as u64 + 12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v207 = r64(core::array::from_fn(|j| cx.fp as u64 + 12292 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v200, splat(v20 as u32), |j| (((cx.fp as u64 + 12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v209 = r64(core::array::from_fn(|j| cx.fp as u64 + 12296 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v200, splat(v20 as u32), |j| (((cx.fp as u64 + 12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v211 = r64(core::array::from_fn(|j| cx.fp as u64 + 12800 + j as u64 * 12));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12800).wrapping_add(i[j] as u64 * 12)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12288).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v200); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						v213 = r64(core::array::from_fn(|j| cx.fp as u64 + 10240 + j as u64 * 12));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10240).wrapping_add(i[j] as u64 * 12)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12800).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v200); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 9472).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10240).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v200); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						v216 = r64(core::array::from_fn(|j| cx.fp as u64 + 10752 + j as u64 * 20));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10752).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 9472).wrapping_add(i[j] as u64 * 20)) }; let b = bits(&v200); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 20); } } }
						v220 = v200;
						break 'b48;
					} else {
						v220 = v17;
						break 'b48;
					}
				}
				'b51: {
					v221 = bic_r(v69, v220);
					v222 = any(&v221);
					if v222 {
						v224 = r64(core::array::from_fn(|j| cx.fp as u64 + 9472 + j as u64 * 20));
						v225 = add_r(v75, splat(v25 as u32));
						v226 = r64(core::array::from_fn(|j| cx.fp as u64 + 12288 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v221, v75, |j| (((cx.fp as u64 + 12288)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v228 = r64(core::array::from_fn(|j| cx.fp as u64 + 12292 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v221, v225, |j| (((cx.fp as u64 + 12292)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v230 = r64(core::array::from_fn(|j| cx.fp as u64 + 12296 + j as u64 * 12));
						{ let i = words8(iota(0)); stj_u32(v221, splat(v20 as u32), |j| (((cx.fp as u64 + 12296)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
						v232 = r64(core::array::from_fn(|j| cx.fp as u64 + 12800 + j as u64 * 12));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12800).wrapping_add(i[j] as u64 * 12)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12288).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v221); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						v234 = r64(core::array::from_fn(|j| cx.fp as u64 + 10240 + j as u64 * 12));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10240).wrapping_add(i[j] as u64 * 12)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 12800).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v221); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 9472).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10240).wrapping_add(i[j] as u64 * 12)) }; let b = bits(&v221); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 12); } } }
						v237 = r64(core::array::from_fn(|j| cx.fp as u64 + 10752 + j as u64 * 20));
						{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10752).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 9472).wrapping_add(i[j] as u64 * 20)) }; let b = bits(&v221); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 20); } } }
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v241 = r64(core::array::from_fn(|j| cx.fp as u64 + 10752 + j as u64 * 20));
					v242 = r64(core::array::from_fn(|j| cx.fp as u64 + 6912 + j as u64 * 20));
					{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 6912).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 10752).wrapping_add(i[j] as u64 * 20)) }; let b = bits(&v69); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 20); } } }
					{ let t = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 6144).wrapping_add(i[j] as u64 * 20)) }; let f = { let i = words8(iota(0)); core::array::from_fn::<u64, 32, _>(|j| (cx.fp as u64 + 6912).wrapping_add(i[j] as u64 * 20)) }; let b = bits(&v69); for j in 0..32 { if b >> j & 1 != 0 { core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, 20); } } }
					v245 = add_r(v76, splat(v16 as u32));
					v246 = cat_w(v245, R([vdupq_n_u32(0); 8]));
					v247 = mul64(v246, splat64(v14 as u64));
					v248 = add64(splat64(v10 as u64), v247);
					v249 = r64(core::array::from_fn(|j| cx.fp as u64 + 6156 + j as u64 * 20));
					v250 = ld_u32(((cx.fp as u64 + 6156)) as *const u8, iota(0), 20);
					v251 = r64(core::array::from_fn(|j| cx.fp as u64 + 6148 + j as u64 * 20));
					v252 = ld_u32(((cx.fp as u64 + 6148)) as *const u8, iota(0), 20);
					v253 = ld_u32(((cx.fp as u64 + 6144)) as *const u8, iota(0), 20);
					v254 = sub_r(v252, v253);
					v255 = mul_r(splat(v16 as u32), v254);
					v256 = add_r(v250, v255);
					v257 = r64(core::array::from_fn(|j| cx.fp as u64 + 6152 + j as u64 * 20));
					v258 = ld_u32(((cx.fp as u64 + 6152)) as *const u8, iota(0), 20);
					v259 = mul_r(splat(v22 as u32), v258);
					v260 = add_r(v256, v259);
					v261 = r64(core::array::from_fn(|j| cx.fp as u64 + 6160 + j as u64 * 20));
					v262 = ld_u32(((cx.fp as u64 + 6160)) as *const u8, iota(0), 20);
					v263 = mul_r(splat(v26 as u32), v262);
					v264 = add_r(v260, v263);
					{ let i = words8(v245); stj_u32(v69, v264, |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v266 = sub_r(v64, v65);
					v267 = mul_r(splat(v22 as u32), v266);
					v268 = add_r(v267, splat(v27 as u32));
					if v152 {
						v270 = ceq_r(v65, splat(v20 as u32));
						v271 = bsl_r(v69, v270, splat(if v152 { u32::MAX } else { 0 }));
						v274 = v271;
						break 'b54;
					} else {
						v274 = splat(if v152 { u32::MAX } else { 0 });
						break 'b54;
					}
				}
				'b57: {
					v275 = v274;
					v276 = and_r(v69, v275);
					v277 = any(&v276);
					if v277 {
						v279 = cat_w(v268, R([vdupq_n_u32(0); 8]));
						v280 = add64(splat64(v9 as u64), v279);
						{ let i = words8(v268); stj_u8(v276, splat(v0 as u32), |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v282 = add_r(v268, splat(v15 as u32));
						v283 = cat_w(v282, R([vdupq_n_u32(0); 8]));
						v284 = add64(splat64(v9 as u64), v283);
						v285 = and_r(v75, splat(0xff));
						{ let i = words8(v282); stj_u8(v276, v285, |j| ((0u64.wrapping_add((v9 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b62: {
					v289 = ceq_r(v65, splat(v20 as u32));
					v290 = v289;
					v291 = and_r(v69, v290);
					v292 = any(&v291);
					if v292 {
						'b65: {
							v294 = v16.wrapping_mul(v33);
							v295 = v294.wrapping_mul(v66);
							v296 = (v295 as u64);
							v297 = v296.wrapping_mul(v14);
							v298 = v8.wrapping_add(v297);
							v299 = v25.wrapping_mul(v66);
							v300 = v299.wrapping_add(v24);
							v301 = v300.checked_rem(v33).unwrap_or(0);
							if v292 {
								v331 = (v20 < v33);
								if v331 {
									(v313, v314, v315, v316) = (v291, splat(v20 as u32), splat(v29 as u32), v17);
									'l66: loop {
										'b69: {
											v317 = (words8(v314)[first(&v313)] as u32);
											v318 = v16.wrapping_mul(v317);
											v319 = (v318 as u64);
											v320 = v319.wrapping_mul(v14);
											v321 = v298.wrapping_add(v320);
											v322 = (((base_on(&v313, (v321 as u64)) as u64)) as *const u32).read_unaligned();
											v323 = (v322 != v301);
											if v323 {
												(v339, v340) = (v316, v315);
												break 'b69;
											} else {
												v337 = any(&v313);
												if v337 {
													v344 = v318.wrapping_add(v15);
													v345 = (v344 as u64);
													v346 = v345.wrapping_mul(v14);
													v347 = v298.wrapping_add(v346);
													v348 = (((v347 as u64)) as *const u32).read_unaligned();
													v349 = (v348 == v20);
													if v349 {
														v352 = bsl_r(v313, splat(v30 as u32), v315);
														v353 = orr_r(v316, v313);
														(v339, v340) = (v353, v352);
														break 'b69;
													} else {
														if v337 {
															v356 = (((v347 as u64)) as *const u32).read_unaligned();
															v357 = v356.wrapping_sub(v15);
															(((v347 as u64)) as *mut u32).write_unaligned(v357);
															v359 = (((v347 as u64)) as *const u32).read_unaligned();
															v360 = (v359 as i32);
															v361 = bsl_r(v313, splat(v360 as u32), v315);
															v362 = orr_r(v316, v313);
															(v339, v340) = (v362, v361);
															break 'b69;
														} else {
															(v339, v340) = (v316, v315);
															break 'b69;
														}
													}
												} else {
													(v339, v340) = (v316, v315);
													break 'b69;
												}
											}
										}
										v341 = bic_r(v313, v339);
										v342 = any(&v341);
										if v342 {
											v365 = add_r(v314, splat(v15 as u32));
											v366 = bsl_r(v341, v365, v314);
											if v342 {
												v369 = (words8(v366)[first(&v341)] as u32);
												v370 = (v369 < v33);
												if v370 {
													(v313, v314, v315, v316) = (v341, v366, v340, v339);
													continue 'l66;
												} else {
													(v325, v326) = (v339, v340);
													break 'b65;
												}
											} else {
												(v325, v326) = (v339, v340);
												break 'b65;
											}
										} else {
											(v325, v326) = (v339, v340);
											break 'b65;
										}
									}
								} else {
									(v325, v326) = (v17, splat(v29 as u32));
									break 'b65;
								}
							} else {
								(v325, v326) = (v17, splat(v29 as u32));
								break 'b65;
							}
						}
						v327 = bic_r(v291, v325);
						v328 = bsl_r(v327, splat(v30 as u32), v326);
						v329 = bsl_r(v291, v328, splat(v28 as u32));
						v304 = v329;
						break 'b62;
					} else {
						v304 = splat(v28 as u32);
						break 'b62;
					}
				}
				v305 = add_r(v76, splat(v24 as u32));
				v306 = cat_w(v305, R([vdupq_n_u32(0); 8]));
				v307 = mul64(v306, splat64(v14 as u64));
				v308 = add64(splat64(v10 as u64), v307);
				v309 = v304;
				v310 = add_r(v309, splat(v19 as u32));
				{ let i = words8(v305); stj_u32(v69, v310, |j| ((0u64.wrapping_add((v10 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
			}
		}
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
pub unsafe fn exits_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 0 + 13312;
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
			b0_exits_lanes_f(cx);
		} else {
			b0_exits_lanes_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

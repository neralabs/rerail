//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03b6fd1c8bebefd4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u16, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: i32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(splat(((a1 as u32)) as u32), a2);
		v14 = R([{ let r = 0usize; vshlq_u32(v13.0[r], vdupq_n_s32(-5)) }]);
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = (a1 as i32);
		v22 = { let (_a, _b) = (splat(v17 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(splat(v17 as u32), v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v30.0[r]) }]);
			v38 = v23;
			v40 = R([{ let r = 0usize; vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))) }]);
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v11 as u32);
			break 'b3;
		}
	}
	'b6: {
		v52 = any(&v31);
		if v52 {
			v57 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v31.0[r]) }]);
			v58 = v23;
			v60 = R([{ let r = 0usize; vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))) }]);
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v70.0[r], v31.0[r]) }]);
			v75 = v26;
			v76 = R([{ let r = 0usize; vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))) }]);
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, R([{ let r = 0usize; vshlq_u32(and_r(v76, bsl_r(v79, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))) }])), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08a50ebf2ea22709(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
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
	let mut v20: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v82: R<1>;
	let mut v72: u32;
	let mut v77: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v91: u32;
	let mut v94: R<1>;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v115: u16;
	let mut v117: u16;
	let mut v118: u32;
	let mut v120: u32;
	let mut v124: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: bool;
	let mut v171: u32;
	let mut v180: u32;
	let mut v181: u32;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v164: u32;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: u16;
	let mut v204: i32;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v298: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<1>;
	let mut v330: R<1>;
	let mut v334: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v344: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v371: u32;
	let mut v372: u32;
	let mut v374: u32;
	let mut v358: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v427: u32;
	let mut v388: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v431: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v404: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v416: R<1>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v423: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v443: u64;
	let mut v447: R<1>;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 1]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v38 = 0u32;
		v45 = (((v3 as u64)) as *const u32).read_unaligned();
		v47 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v52 = (v19 != 0);
		if v52 {
			v54 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v58 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v54 >= v58)) {
				return;
			} else {
				v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v68 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v63 >= v68)) {
					return;
				} else {
					v72 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v77 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v72 >= v77)) {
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
	'b12: {
		v82 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v52 {
			v87 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v89 = v87.wrapping_mul(v88);
			v93 = v89;
			break 'b12;
		} else {
			v91 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v93 = v91;
			break 'b12;
		}
	}
	v94 = iota(cx.lid0);
	v95 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v95 >= v45)) {
		return;
	} else {
		v99 = (v95 as u64);
		v100 = v99.wrapping_mul(28u64);
		v101 = v5.wrapping_add(v100);
		v103 = (((v101.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v103 != 0u32)) {
			return;
		} else {
			v108 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v108 == 0u32)) {
				return;
			} else {
				v112 = v4.wrapping_add(v100);
				v113 = (((v101 as u64)) as *const u32).read_unaligned();
				v115 = (v113.wrapping_sub(1u32) as u16);
				v117 = (((v112.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v118 = (v117 as u32);
				v120 = v47.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v124 = v6.wrapping_add((((v95.wrapping_mul(v47) as u64)).wrapping_mul(2u64)));
				v128 = v7.wrapping_add((((v95.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
				v130 = v8.wrapping_add(v99.wrapping_mul(4u64));
				v134 = v9.wrapping_add((((v95.wrapping_mul(v120) as u64)).wrapping_mul(16u64)));
				v136 = (v95.wrapping_mul(v49) as u64);
				v137 = v10.wrapping_add(v136);
				v139 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = v11.wrapping_add((((v139 as u64)).wrapping_mul(40u64)));
				v144 = v13.wrapping_add(v136.wrapping_mul(8u64));
				v149 = v18.wrapping_add((((v118.wrapping_mul(v47).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v151 = { let mut _a = [0u32; 8]; vst1q_u32(_a.as_mut_ptr(), R([{ let r = 0usize; vshlq_u32(v82.0[r], vdupq_n_s32(-3)) }]).0[0]); splat(_a[0]) };
				v152 = v93.checked_div(8u32).unwrap_or(0);
				v154 = v47.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v155 = (words1(v151)[first(&v2) & 7] as u32);
				if ((v155 < v154)) {
					v158 = v155;
					'l21: loop {
						'b27: {
							'b26: {
								v160 = (((v115 as u32)) != 0u32);
								if v160 {
									v171 = (((v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v171.wrapping_shr(((v158 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										(v180, v181) = (0u32, 0u32);
										break 'b26;
									}
								} else {
									(v180, v181) = (0u32, 0u32);
									break 'b26;
								}
							}
							'l26: loop {
								'b32: {
									v183 = v158.wrapping_mul(32u32).wrapping_add(v180);
									v184 = add_r(splat(v183 as u32), v94);
									v185 = clt_r(v184, splat(v47 as u32));
									v186 = v185;
									v187 = bic_r(v2, v186);
									v190 = add64(splat64(v124 as u64), mul64(cat_w(v184, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
									v191 = ld_i16(base_on(&v186, 0u64.wrapping_add((v124 as u64))), ix_on(v186, v184), 2);
									v194 = and_r(bsl_r(v187, splat(0u32 as u32), v191), splat(0xffff));
									if v160 {
										v196 = v194;
										v200 = v196;
										break 'b32;
									} else {
										'b37: {
											v198 = any(&v186);
											if v198 {
												v210 = mul_r(splat(2u32 as u32), v184);
												v214 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v210.0[r], v186.0[r]) }]);
												v215 = v214;
												v216 = and_r(v215, splat((2147483647i64 as i32) as u32));
												v217 = add_r(v210, splat(1u32 as u32));
												v221 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v217.0[r], v186.0[r]) }]);
												v222 = v221;
												v226 = bsl_r(v186, ceq_r(orr_r(v216, and_r(v222, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v185);
												v229 = v226;
												break 'b37;
											} else {
												v229 = v185;
												break 'b37;
											}
										}
										v230 = v229;
										v231 = bic_r(v2, v230);
										v234 = bsl_r(v231, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
										v200 = v234;
										break 'b32;
									}
								}
								'b40: {
									v201 = and_r(v200, splat(0xffff));
									v202 = v201;
									v203 = ((-1i64 as i32) as u16);
									v204 = (v203 as i32);
									v207 = and_r(v185, cne_r(v202, splat(v204 as u32)));
									v208 = any(&v207);
									if v208 {
										v238 = add64(splat64(v144 as u64), mul64(cat_w(v201, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
										v239 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v207, v201), 8);
										v241 = ld_u32((0u64.wrapping_add((v144 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v207, v201), 8);
										v242 = ceq_r(v239, splat((-1i64 as i32) as u32));
										v245 = orr_r(v242, ceq_r(v241, splat((-1i64 as i32) as u32)));
										v246 = and_r(v207, v245);
										v247 = bic_r(v207, v245);
										v248 = bsl_r(v246, splat(v203 as u32), v201);
										v249 = any(&v247);
										if v249 {
											'b47: {
												v266 = add64(splat64(v142 as u64), mul64(cat_w(v248, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
												v268 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v247, v248), 40);
												v269 = and_r(v268, splat(65535u32 as u32));
												v270 = R([{ let r = 0usize; vshlq_u32(v268.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]);
												v272 = mul64(cat_w(v269, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
												v274 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v269.0[r], v247.0[r]) }]);
												v276 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v269.0[r], v247.0[r]) }]);
												v279 = add64(splat64(v14 as u64), mul64(cat_w(v276, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v281 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v269.0[r], v247.0[r]) }]);
												v282 = mul_r(v281, v184);
												v283 = R([{ let r = 0usize; vshlq_u32(v282.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
												v284 = and_r(v282, splat(31u32 as u32));
												v288 = lda_u32(add64(v279, mul64(cat_w(v283, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v247);
												v289 = R([{ let r = 0usize; vshlq_u32(v288.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v284.0[r], vdupq_n_u32(31))))) }]);
												v292 = cgt_r(add_r(v284, v281), splat(32u32 as u32));
												v293 = and_r(v247, v292);
												v298 = lda_u32(add64(v279, mul64(cat_w(add_r(v283, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v293);
												v302 = bsl_r(v293, orr_r(v289, R([{ let r = 0usize; vshlq_u32(v298.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v284).0[r], vdupq_n_u32(31)))) }])), v289);
												v305 = and_r(v302, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v281.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)));
												v307 = ceq_r(v274, splat(1u32 as u32));
												v308 = bic_r(v247, v307);
												v310 = and_r(cge_r(v305, v270), splat(1));
												v311 = any(&v308);
												if v311 {
													'b49: {
														v315 = ceq_r(v274, splat(2u32 as u32));
														v316 = and_r(v308, v315);
														v317 = bic_r(v308, v315);
														v318 = any(&v316);
														if v318 {
															v330 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v316, v248), 40);
															v334 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v330, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v336 = and_r(v305, splat(0xffff));
															v337 = clt_r(v336, splat(512u32 as u32));
															v338 = v337;
															v339 = and_r(v316, v338);
															v344 = lda_u32(add64(v334, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v336.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v339);
															v351 = and_r(ceq_r(and_r(v337, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v344.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v336, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
															v354 = v351;
															break 'b49;
														} else {
															v354 = splat(v38 as u32);
															break 'b49;
														}
													}
													v358 = bsl_r(v308, bsl_r(v317, and_r(cne_r(v305, v270), splat(1)), v354), v310);
													v321 = v358;
													break 'b47;
												} else {
													v321 = v310;
													break 'b47;
												}
											}
											v323 = cne_r(v321, R([vdupq_n_u32(0); 1]));
											v324 = bic_r(v247, v323);
											v327 = bsl_r(v247, and_r(bsl_r(v324, v239, v241), splat(0xffff)), v248);
											v252 = v327;
											break 'b40;
										} else {
											v252 = v248;
											break 'b40;
										}
									} else {
										v252 = v201;
										break 'b40;
									}
								}
								'b48: {
									v253 = v252;
									v255 = and_r(v185, cne_r(v253, v202));
									v256 = cne_r(v253, splat(v204 as u32));
									v257 = and_r(v255, v256);
									v261 = and_r(v185, cne_r(v253, v194));
									v262 = any(&v261);
									if v262 {
										stj_u16(v261, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v252.0[r])))) }]), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(((((v183 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
										break 'b48;
									} else {
										break 'b48;
									}
								}
								'b54: {
									v365 = and_r(v185, v256);
									v366 = bits(&v365) as u32;
									v367 = (v181 | v366);
									v368 = v257;
									v369 = bits(&v368) as u32;
									v371 = (((v369 as i32)) as u32);
									v372 = (v371.count_ones() as u32);
									v374 = (((v372 as u16)) as u32);
									if ((v374 != 0u32)) {
										'b55: {
											v378 = ceq_r(v94, splat(0u32 as u32));
											v379 = any(&v378);
											if v379 {
												v382 = { let b = bits(&v378); let x = (v374 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v383 = (words1(v382)[first(&v378) & 7] as u32);
												v384 = bsl_r(v378, splat(v383 as u32), splat(0u32 as u32));
												v387 = v384;
												break 'b55;
											} else {
												v387 = splat(0u32 as u32);
												break 'b55;
											}
										}
										v388 = { let mut _a = [0u32; 8]; vst1q_u32(_a.as_mut_ptr(), v387.0[0]); splat(_a[0]) };
										v394 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v371 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v94, splat(0xffff)).0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
										v395 = any(&v368);
										if v395 {
											v399 = ld_u8((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v368, v252), 1);
											v400 = v399;
											v401 = add_r(v388, v394);
											v404 = add64(splat64(v134 as u64), mul64(cat_w(v401, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
											{ let i = words1(v401); stj_u32(v368, v184, |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words1(v401); stj_u16(v368, v252, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words1(v401); stj_u16(v368, v400, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v410 = add64(v404, splat64(8u64 as u64));
											v411 = add64(v410, splat64(0u64 as u64));
											v412 = mul_r(splat(2u32 as u32), v184);
											v416 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v412.0[r], v368.0[r]) }]);
											{ let i = words1(v401); stj_u32(v368, v416, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v418 = add64(v410, splat64(4u64 as u64));
											v419 = add_r(v412, splat(1u32 as u32));
											v423 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v419.0[r], v368.0[r]) }]);
											{ let i = words1(v401); stj_u32(v368, v423, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											break 'b54;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								}
								v427 = v180.wrapping_add(8u32);
								if ((v427 < 32u32)) {
									(v180, v181) = (v427, v367);
									continue 'l26;
								} else {
									'b62: {
										v431 = (v367 == 0u32);
										if v431 {
											v433 = ceq_r(v94, splat(0u32 as u32));
											v436 = v433;
											break 'b62;
										} else {
											v436 = splat(if v431 { u32::MAX } else { 0 });
											break 'b62;
										}
									}
									v437 = v436;
									v438 = any(&v437);
									if v438 {
										v443 = v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
										{ let b = bits(&v437); let xs = words1(splat(((!1u32.wrapping_shl(((v158 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v443 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
										break 'b27;
									} else {
										break 'b27;
									}
								}
							}
						}
						v164 = v158.wrapping_add(v152);
						if ((v164 < v154)) {
							v158 = v164;
							continue 'l21;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e3028ec07bab6da(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v79: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v93: u32;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v97: u32;
	let mut v102: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u32;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: bool;
	let mut v147: u32;
	let mut v143: u32;
	let mut v145: u32;
	let mut v148: u16;
	let mut v149: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: u16;
	let mut v161: u16;
	let mut v162: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v172: u64;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v195: u32;
	let mut v198: u64;
	let mut v199: i32;
	let mut v200: bool;
	let mut v207: R<1>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v220: u64;
	let mut v223: u16;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: u32;
	let mut v239: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v229: i32;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v582: u32;
	let mut v263: R<1>;
	let mut v261: R<1>;
	let mut v255: bool;
	let mut v588: u32;
	let mut v264: f32;
	let mut v265: i16;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v532: u32;
	let mut v590: u32;
	let mut v593: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v538: u32;
	let mut v542: R<1>;
	let mut v600: u32;
	let mut v598: u32;
	let mut v594: u32;
	let mut v323: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v572: u16;
	let mut v601: u32;
	let mut v603: bool;
	let mut v294: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v364: bool;
	let mut v553: R<2>;
	let mut v556: u32;
	let mut v557: R<1>;
	let mut v550: u32;
	let mut v611: bool;
	let mut v606: u32;
	let mut v608: u32;
	let mut v609: bool;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v564: bool;
	let mut v612: bool;
	let mut v329: u32;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v386: R<1>;
	let mut v624: u64;
	let mut v407: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v459: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v479: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v635: u32;
	let mut v397: u32;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v429: R<1>;
	let mut v432: R<2>;
	let mut v433: R<1>;
	let mut v436: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v638: i16;
	let mut v639: u32;
	let mut v640: u32;
	let mut v657: u32;
	let mut v658: u32;
	let mut v414: u32;
	let mut v439: u32;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v642: i32;
	let mut v647: R<1>;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v659: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v942: u64;
	let mut v441: u64;
	let mut v442: R<2>;
	let mut v444: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v888: bool;
	let mut v948: u32;
	let mut v946: u32;
	let mut v449: u32;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v690: R<2>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v696: R<2>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v708: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<2>;
	let mut v718: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v670: u32;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: u32;
	let mut v675: u32;
	let mut v676: u32;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v763: u32;
	let mut v764: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v770: R<2>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v776: R<1>;
	let mut v777: R<2>;
	let mut v778: R<1>;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v902: R<1>;
	let mut v903: R<2>;
	let mut v891: u32;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v959: R<1>;
	let mut v961: R<1>;
	let mut v963: R<1>;
	let mut v965: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v744: bool;
	let mut v795: R<2>;
	let mut v790: u32;
	let mut v791: u32;
	let mut v792: bool;
	let mut v911: R<1>;
	let mut v916: bool;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v750: R<2>;
	let mut v751: R<1>;
	let mut v752: R<2>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v804: bool;
	let mut v876: i16;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: bool;
	let mut v807: R<2>;
	let mut v924: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v931: R<1>;
	let mut v819: R<2>;
	let mut v824: bool;
	let mut v832: R<1>;
	let mut v835: R<2>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: u32;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v849: R<2>;
	let mut v850: R<1>;
	let mut v853: R<2>;
	let mut v858: R<2>;
	let mut v860: R<1>;
	let mut v863: R<2>;
	let mut v864: R<1>;
	let mut v868: R<1>;
	'b5: {
		v10 = k;
		v11 = (*cx.argv.add(0) as u64);
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v40 = R([vdupq_n_u32(0); 1]);
		v41 = (cx.tg as u64).wrapping_add(32);
		v62 = (((v11 as u64)) as *const u32).read_unaligned();
		v64 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v11.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v11.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v76 = (((v11.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0)) {
			v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v83 = (((v32.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v79 >= v83)) {
				return;
			} else {
				v88 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v93 = (((v32.wrapping_add((((v33.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v88 >= v93)) {
					return;
				} else {
					v97 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v102 = (((v32.wrapping_add((((v33.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v97 >= v102)) {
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
	v107 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v108 = iota(cx.lid0);
	v109 = and_r(v108, splat(0xffff));
	if ((v107 >= v62)) {
		return;
	} else {
		'b16: {
			v113 = (v107 as u64);
			v114 = v113.wrapping_mul(28u64);
			v115 = v12.wrapping_add(v114);
			v116 = v15.wrapping_add(v114);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v119 = (((v117 as u16)) as u32);
			if ((v119 != 0u32)) {
				v123 = (((v116.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v123 != 0u32)) {
					v129 = ceq_r(v109, splat(0u32 as u32));
					v130 = and_r(v10, v129);
					v131 = any(&v130);
					if v131 {
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b21: {
			v134 = (v119 == 0u32);
			if v134 {
				v147 = 1u32;
				break 'b21;
			} else {
				v143 = (((v116.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v143 as u16)) as u32);
				v147 = v145;
				break 'b21;
			}
		}
		v148 = (v147 as u16);
		v149 = (v148 as u32);
		if ((v149 == 0u32)) {
			v154 = ceq_r(v109, splat(0u32 as u32));
			v155 = and_r(v10, v154);
			v156 = any(&v155);
			if v156 {
				(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v159 = (((v115.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v161 = (((v115.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v162 = v107.wrapping_mul(v72);
				v166 = v16.wrapping_add((((v162.wrapping_mul(v68) as u64)).wrapping_mul(32u64)));
				v167 = (v162 as u64);
				v169 = v18.wrapping_add(v167.wrapping_mul(4u64));
				v171 = v23.wrapping_add(v167.wrapping_mul(8u64));
				v172 = v24.wrapping_add(v167);
				v176 = v25.wrapping_add((((v107.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v177 = v167.wrapping_mul(2u64);
				v178 = v26.wrapping_add(v177);
				v179 = v27.wrapping_add(v177);
				v180 = v109;
				v182 = ceq_r(v180, splat(0u32 as u32));
				v183 = and_r(v10, v182);
				v184 = any(&v183);
				if v184 {
					'b31: {
						if v134 {
							(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v207 = { let b = bits(&v183); let x = (v149 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					(((v41.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v207)[last(&v183)] as u32));
					v210 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v183, 8);
					{ let i = words1(iota(0)); stj_u32(v183, v207, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v213 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v183, splat(v149 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v220 = v22.wrapping_add((((v64.wrapping_add(v107).wrapping_mul(v66).wrapping_add(v119) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v183) & 7] as *const u8, (v220 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v195 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v198 = v19.wrapping_add((((v195 as u64)).wrapping_mul(40u64)));
				v199 = (v148 as i32);
				v200 = ((0i64 as i32) < v199);
				if v200 {
					(v223, v224, v225, v226, v227, v228) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v229 = (v223 as i32);
							v232 = and_r(add_r(splat(v229 as u32), v109), splat(0xffff));
							v233 = v232;
							v235 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v233.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r])) }]);
							v236 = and_r(v10, v235);
							v237 = any(&v236);
							if v237 {
								'b45: {
									if v134 {
										v263 = splat(1u32 as u32);
										break 'b45;
									} else {
										v261 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v169 as u64))) as *const u32, v232.0[r], v236.0[r]) }]);
										v263 = v261;
										break 'b45;
									}
								}
								'b61: {
									v264 = f32::from_bits(2139095040u32 as u32);
									v265 = ((-1i64 as i32) as i16);
									v266 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v236, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v236, 8);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v270 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v272 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v274 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v236, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v236, 8);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v280 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v283 = cne_r(v263, splat(0u32 as u32));
									v284 = and_r(v236, v283);
									v285 = any(&v284);
									if v285 {
										'b69: {
											if v285 {
												v323 = (v159 as u32);
												if ((0u32 < v323)) {
													(v294, v295, v296) = (0u32, splat(v264.to_bits()), splat((-1i64 as i32) as u32));
													'l79: loop {
														v301 = add64(splat64(v166 as u64), mul64(sx64(mul_r(v233, splat(((v159 as i32)) as u32))), splat64(32u64 as u64)));
														v304 = add64(v301, splat64((((v294 as u64)).wrapping_mul(32u64)) as u64));
														v306 = lda_i16(add64(v304, splat64(6u64 as u64)), v284);
														v309 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v310 = and_r(v284, v309);
														v311 = bic_r(v284, v310);
														v312 = lda_u32(v304, v311);
														v314 = R([{ let r = 0usize; vfcmpltq_f32_bits(v312.0[r], v295.0[r]) }]);
														v315 = and_r(v311, v314);
														v316 = bsl_r(v315, v312, v295);
														v318 = bsl_r(v315, splat(((v294 as i32)) as u32), v296);
														if v285 {
															v329 = v294.wrapping_add(1u32);
															if v285 {
																if ((v329 < v323)) {
																	(v294, v295, v296) = (v329, v316, v318);
																	continue 'l79;
																} else {
																	(v320, v321) = (v318, v316);
																	break 'b69;
																}
															} else {
																(v320, v321) = (v318, v316);
																break 'b69;
															}
														} else {
															(v320, v321) = (v318, v316);
															break 'b69;
														}
													}
												} else {
													(v320, v321) = (splat((-1i64 as i32) as u32), splat(v264.to_bits()));
													break 'b69;
												}
											} else {
												(v320, v321) = (splat((-1i64 as i32) as u32), splat(v264.to_bits()));
												break 'b69;
											}
										}
										if v285 {
											v338 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v320.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v339 = and_r(v284, v338);
											v340 = any(&v339);
											if v340 {
												v347 = add64(splat64(v166 as u64), mul64(sx64(mul_r(v233, splat(((v159 as i32)) as u32))), splat64(32u64 as u64)));
												v351 = add64(v347, mul64(cat_w(v320, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v353 = lda_i16(add64(v351, splat64(4u64 as u64)), v339);
												v354 = bsl_r(v339, v353, splat(v265 as i32 as u32));
												v356 = lda_i16(add64(v351, splat64(6u64 as u64)), v339);
												v357 = bsl_r(v339, v356, splat(v265 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v351, splat64(8u64 as u64))), &v339, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v351, splat64(20u64 as u64))), &v339, 12);
												(v289, v290, v291, v292) = (v320, v354, v321, v357);
												break 'b61;
											} else {
												(v289, v290, v291, v292) = (v320, splat(v265 as i32 as u32), v321, splat(v265 as i32 as u32));
												break 'b61;
											}
										} else {
											(v289, v290, v291, v292) = (v320, splat(v265 as i32 as u32), v321, splat(v265 as i32 as u32));
											break 'b61;
										}
									} else {
										(v289, v290, v291, v292) = (splat((-1i64 as i32) as u32), splat(v265 as i32 as u32), splat(v264.to_bits()), splat(v265 as i32 as u32));
										break 'b61;
									}
								}
								if v237 {
									'b92: {
										v364 = (v76 != 0u32);
										if v364 {
											v368 = bsl_r(v236, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v289.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v364 { u32::MAX } else { 0 }));
											v371 = v368;
											break 'b92;
										} else {
											v371 = splat(if v364 { u32::MAX } else { 0 });
											break 'b92;
										}
									}
									'b109: {
										v372 = v371;
										v373 = and_r(v236, v372);
										v377 = lda_u32(add64(splat64(v14 as u64), mul64(sx64(v290), splat64(4u64 as u64))), v373);
										v380 = and_r(v371, ceq_r(v377, splat(2u32 as u32)));
										v381 = and_r(v236, v380);
										v382 = any(&v381);
										if v382 {
											'b113: {
												if v382 {
													if ((0u32 < v70)) {
														(v388, v389, v390, v391) = (v381, 0u32, splat(0u32 as u32), v40);
														'l118: loop {
															v397 = (((base_on(&v388, (v13.wrapping_add((((v107.wrapping_mul(v70).wrapping_add(v389) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v400 = ceq_r(splat(v397 as u32), v289);
															v401 = and_r(v388, v400);
															v402 = bsl_r(v401, splat(v389 as u32), v390);
															v403 = orr_r(v391, v401);
															v404 = bic_r(v388, v403);
															v405 = any(&v404);
															if v405 {
																v414 = v389.wrapping_add(1u32);
																if v405 {
																	if ((v414 < v70)) {
																		(v388, v389, v390, v391) = (v404, v414, v402, v403);
																		continue 'l118;
																	} else {
																		v407 = v402;
																		break 'b113;
																	}
																} else {
																	v407 = v402;
																	break 'b113;
																}
															} else {
																v407 = v402;
																break 'b113;
															}
														}
													} else {
														v407 = splat(0u32 as u32);
														break 'b113;
													}
												} else {
													v407 = splat(0u32 as u32);
													break 'b113;
												}
											}
											if v382 {
												v423 = { let b = bits(&v381); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v424 = bsl_r(v381, v423, splat(4294967295u32 as u32));
												v429 = mul_r(add_r(mul_r(add_r(splat(v162 as u32), v232), splat(v70 as u32)), v407), splat(16u32 as u32));
												v432 = add64(splat64(v17 as u64), mul64(cat_w(v429, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v433 = mul_r(v424, splat(16u32 as u32));
												v436 = add64(splat64(v20 as u64), mul64(cat_w(v433, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v382 {
													v439 = 0u32;
													'l138: loop {
														v441 = ((v439 as u64)).wrapping_mul(4u64);
														v442 = add64(v436, splat64(v441 as u64));
														v444 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64)).wrapping_add((v441 as u64))) as *const u32, v429.0[r], v381.0[r]) }]);
														{ let i = words1(v433); stj_u32(v381, v444, |j| ((0u64.wrapping_add((v20 as u64)).wrapping_add((v441 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v382 {
															v449 = v439.wrapping_add(1u32);
															if v382 {
																if ((v449 < 16u32)) {
																	v439 = v449;
																	continue 'l138;
																} else {
																	v386 = v424;
																	break 'b109;
																}
															} else {
																v386 = v424;
																break 'b109;
															}
														} else {
															v386 = v424;
															break 'b109;
														}
													}
												} else {
													v386 = v424;
													break 'b109;
												}
											} else {
												v386 = splat(4294967295u32 as u32);
												break 'b109;
											}
										} else {
											v386 = splat(4294967295u32 as u32);
											break 'b109;
										}
									}
									if v237 {
										v459 = add64(splat64(v198 as u64), mul64(cat_w(v232, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										{ let i = words1(v232); stj_u32(v236, v291, |j| ((0u64.wrapping_add((v198 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v232); stj_u16(v236, v290, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v232); stj_u16(v236, v292, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v198 as u64)).wrapping_add(8u64), v232, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v236, 12);
										cpy(at(0u64.wrapping_add((v198 as u64)).wrapping_add(20u64), v232, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v236, 12);
										{ let i = words1(v232); stj_u32(v236, v263, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v232); stj_u32(v236, v386, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v473 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v236, 4);
										{ let i = words1(iota(0)); stj_u16(v236, splat(v265 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v476 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words1(iota(0)); stj_u16(v236, splat(v265 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v479 = add_r(splat(v195 as u32), v232);
										cpy(at(0u64.wrapping_add((v21 as u64)), v479, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v236, 4);
										v485 = ceq_r(v290, splat((-1i64 as i32) as u32));
										v486 = v485;
										v487 = bic_r(v236, v486);
										v488 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v489 = ceq_r(v488, splat((0i64 as i32) as u32));
										v490 = v489;
										v491 = bic_r(v487, v490);
										v492 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v494 = orr_r(v489, ceq_r(v492, splat((0i64 as i32) as u32)));
										v495 = v494;
										v496 = and_r(v487, v495);
										v497 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v498 = ceq_r(v497, splat((0i64 as i32) as u32));
										v499 = v498;
										v500 = bic_r(v496, v499);
										v501 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v505 = orr_r(v485, and_r(v494, orr_r(v498, ceq_r(v501, splat((0i64 as i32) as u32)))));
										v506 = bsl_r(v236, v505, splat(if false { u32::MAX } else { 0 }));
										if ((v229 == (0i64 as i32))) {
											v510 = bsl_r(v236, v263, v224);
											v511 = bsl_r(v236, v505, v225);
											v513 = ceq_r(v506, R([vdupq_n_u32(0); 1]));
											v514 = and_r(v236, v513);
											v515 = any(&v514);
											if v515 {
												v518 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v519 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v520 = { let (_a, _b) = (v518, v519); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
												v522 = bsl_r(v514, v520, v226);
												v523 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v524 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v526 = bsl_r(v514, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(v524.0[r])) }]), v227);
												(v250, v251, v252, v253, v254) = (v506, v510, v511, v522, v526);
												break 'b42;
											} else {
												(v250, v251, v252, v253, v254) = (v506, v510, v511, v226, v227);
												break 'b42;
											}
										} else {
											(v250, v251, v252, v253, v254) = (v506, v224, v225, v226, v227);
											break 'b42;
										}
									} else {
										(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
										break 'b42;
									}
								} else {
									(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
									break 'b42;
								}
							} else {
								(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
								break 'b42;
							}
						}
						'b55: {
							v255 = any(&v10);
							if v255 {
								if ((v74 != 0u32)) {
									'b74: {
										v534 = v250;
										v535 = and_r(v10, v534);
										v536 = bits(&v535) as u32;
										v537 = (v536.count_ones() as u32);
										v538 = bits(&v535) as u32;
										v542 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v538 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
										if v237 {
											'b84: {
												v545 = and_r(v236, v534);
												v546 = bic_r(v236, v534);
												v547 = any(&v545);
												if v547 {
													v553 = add64(splat64(v172 as u64), cat_w(v232, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v232); stj_u8(v545, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v556 = v228.wrapping_add(0u32);
													v557 = add_r(splat(v556 as u32), v542);
													{ let i = words1(v557); stj_u16(v545, v232, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b84;
												} else {
													break 'b84;
												}
											}
											v564 = any(&v546);
											if v564 {
												{ let i = words1(v232); stj_u8(v546, splat(0u8 as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									v550 = v228.wrapping_add(v537);
									v532 = v550;
									break 'b55;
								} else {
									v532 = v228;
									break 'b55;
								}
							} else {
								v532 = v228;
								break 'b55;
							}
						}
						if v255 {
							v572 = (v229.wrapping_add((8i64 as i32)) as u16);
							if v255 {
								if ((((v572 as i32)) < v199)) {
									(v223, v224, v225, v226, v227, v228) = (v572, v251, v252, v253, v254, v532);
									continue 'l34;
								} else {
									(v239, v240, v241, v242, v243) = (v532, v252, v251, v253, v254);
									break 'b35;
								}
							} else {
								(v239, v240, v241, v242, v243) = (v532, v252, v251, v253, v254);
								break 'b35;
							}
						} else {
							(v239, v240, v241, v242, v243) = (v532, v252, v251, v253, v254);
							break 'b35;
						}
					}
				} else {
					(v239, v240, v241, v242, v243) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v74 == 0u32)) {
				return;
			} else {
				'b48: {
					v582 = v149.wrapping_sub(v239);
					if ((v582 == 0u32)) {
						v588 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v582 > v239)) {
								v590 = v582.wrapping_sub(v239);
								v593 = v590;
								break 'b58;
							} else {
								v593 = 0u32;
								break 'b58;
							}
						}
						v594 = v149.wrapping_add(v593);
						v588 = v594;
						break 'b48;
					}
				}
				'b66: {
					if v134 {
						v600 = 0u32;
						break 'b66;
					} else {
						v598 = (((v116.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v600 = v598;
						break 'b66;
					}
				}
				'b87: {
					v601 = v600.wrapping_add(v149);
					v603 = (v588 > ((v161 as u32)));
					if v603 {
						v611 = v603;
						break 'b87;
					} else {
						v606 = v601.wrapping_add(v588);
						v608 = (((v115.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v609 = (v606 > v608);
						v611 = v609;
						break 'b87;
					}
				}
				v612 = v611;
				if v612 {
					if v184 {
						(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b110: {
						if v184 {
							v624 = v176.wrapping_add(0u64);
							(((v176.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v624 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b110;
						} else {
							break 'b110;
						}
					}
					'b125: {
						if ((v582 > 0u32)) {
							'b133: {
								if v200 {
									(v638, v639, v640) = ((0i64 as i16), 0u32, 0u32);
									'l132: loop {
										'b150: {
											v642 = (((v638 as u16)) as i32);
											v647 = and_r(R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v642 as u32), v109), splat(0xffff)).0[r])))) }]), splat(0xffff));
											v648 = cat_w(v647, R([vdupq_n_u32(0); 1]));
											v650 = add64(splat64(v171 as u64), mul64(v648, splat64(8u64 as u64)));
											v651 = v647;
											v653 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v651.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r])) }]);
											v654 = and_r(v10, v653);
											v655 = any(&v654);
											if v655 {
												if ((v642 == (0i64 as i32))) {
													'b169: {
														v683 = bsl_r(v654, v240, splat(if true { u32::MAX } else { 0 }));
														v684 = v683;
														v685 = and_r(v654, v684);
														v686 = bic_r(v654, v684);
														v687 = any(&v685);
														if v687 {
															{ let i = words1(v647); stj_u32(v685, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v647); stj_u32(v685, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b169;
														} else {
															break 'b169;
														}
													}
													v735 = bsl_r(v686, v241, splat((0i64 as i32) as u32));
													v736 = bsl_r(v686, v242, splat(0u32 as u32));
													v737 = bsl_r(v686, v243, splat(if false { u32::MAX } else { 0 }));
													(v666, v667, v668, v669) = (v736, v683, v737, v735);
													break 'b150;
												} else {
													'b170: {
														v690 = add64(splat64(v198 as u64), mul64(v648, splat64(40u64 as u64)));
														v692 = ld_i16((0u64.wrapping_add((v198 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v654, v647), 40);
														v693 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v198 as u64)).wrapping_add(8u64), v647, 40), &v654, 12);
														v696 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v198 as u64)).wrapping_add(20u64), v647, 40), &v654, 12);
														v700 = ceq_r(v692, splat((-1i64 as i32) as u32));
														v701 = v700;
														v702 = bic_r(v654, v701);
														v703 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v704 = ceq_r(v703, splat((0i64 as i32) as u32));
														v705 = v704;
														v706 = bic_r(v702, v705);
														v707 = fla((fp as u64).wrapping_add(33028), 12);
														v708 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v710 = orr_r(v704, ceq_r(v708, splat((0i64 as i32) as u32)));
														v711 = v710;
														v712 = and_r(v702, v711);
														v713 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v714 = ceq_r(v713, splat((0i64 as i32) as u32));
														v715 = v714;
														v716 = bic_r(v712, v715);
														v717 = fla((fp as u64).wrapping_add(33540), 12);
														v718 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v723 = bsl_r(v654, orr_r(v700, and_r(v710, orr_r(v714, ceq_r(v718, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v724 = v723;
														v725 = and_r(v654, v724);
														v726 = bic_r(v654, v724);
														v727 = any(&v725);
														if v727 {
															{ let i = words1(v647); stj_u32(v725, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v647); stj_u32(v725, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b170;
														} else {
															break 'b170;
														}
													}
													v744 = any(&v726);
													if v744 {
														v747 = ld_u32((0u64.wrapping_add((v198 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v726, v647), 40);
														v749 = bsl_r(v726, v747, splat((0i64 as i32) as u32));
														v750 = fla((fp as u64).wrapping_add(33032), 12);
														v751 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v752 = fla((fp as u64).wrapping_add(33544), 12);
														v753 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v754 = { let (_a, _b) = (v751, v753); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
														v756 = bsl_r(v726, v754, splat(0u32 as u32));
														v757 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v758 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v760 = bsl_r(v726, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v757.0[r]), vreinterpretq_s32_u32(v758.0[r])) }]), splat(if false { u32::MAX } else { 0 }));
														(v666, v667, v668, v669) = (v756, v723, v760, v749);
														break 'b150;
													} else {
														(v666, v667, v668, v669) = (splat(0u32 as u32), v723, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b150;
													}
												}
											} else {
												(v666, v667, v668, v669) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b150;
											}
										}
										'b173: {
											v670 = { let v = words1(v666); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v672 = ceq_r(v667, R([vdupq_n_u32(0); 1]));
											v673 = and_r(v10, v672);
											v674 = bits(&v673) as u32;
											v675 = (v674.count_ones() as u32);
											v676 = bits(&v673) as u32;
											v680 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v676 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
											v681 = any(&v673);
											if v681 {
												'b179: {
													v763 = v639.wrapping_add(0u32);
													v764 = add_r(splat(v763 as u32), v680);
													v766 = clt_r(v764, splat(v239 as u32));
													v767 = and_r(v673, v766);
													v768 = bic_r(v673, v766);
													v770 = mul64(cat_w(v764, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v772 = ld_u16(base_on(&v767, 0u64.wrapping_add((v31 as u64))), ix_on(v767, v764), 2);
													v773 = v772;
													v776 = bsl_r(v768, add_r(splat(v149 as u32), sub_r(v764, splat(v239 as u32))), v773);
													v777 = add64(splat64(v178 as u64), v770);
													v778 = and_r(v776, splat(0xffff));
													{ let i = words1(v764); stj_u16(v673, v778, |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v764); stj_u16(v673, v647, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v782 = add_r(splat(1u32 as u32), v764);
													v784 = clt_r(v782, splat(255u32 as u32));
													v785 = and_r(v673, v784);
													v786 = bic_r(v673, v784);
													v787 = any(&v785);
													if v787 {
														v795 = add64(splat64(v172 as u64), cat_w(v776, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v776); stj_u8(v785, and_r(v782, splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v782); stj_u16(v785, v778, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b179;
													} else {
														break 'b179;
													}
												}
												'b190: {
													v804 = any(&v786);
													if v804 {
														v807 = add64(splat64(v172 as u64), cat_w(v776, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v776); stj_u8(v786, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												'b197: {
													v813 = ceq_r(v668, R([vdupq_n_u32(0); 1]));
													v814 = and_r(v673, v813);
													v815 = bic_r(v673, v813);
													v816 = any(&v814);
													if v816 {
														{ let i = words1(v647); stj_u32(v814, v651, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v819 = add64(v650, splat64(4u64 as u64));
														{ let i = words1(v647); stj_u32(v814, v776, |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b197;
													} else {
														break 'b197;
													}
												}
												'b200: {
													v824 = any(&v815);
													if v824 {
														{ let i = words1(v647); stj_u32(v815, v776, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v647); stj_u32(v815, v651, |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b200;
													} else {
														break 'b200;
													}
												}
												v832 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v673, v647), 8);
												v835 = add64(splat64(v169 as u64), mul64(sx64(v832), splat64(4u64 as u64)));
												v836 = v669;
												v838 = ceq_r(v836, splat(0u32 as u32));
												v839 = bic_r(v673, v838);
												v840 = ((-1i64 as i32) as u32);
												v841 = R([{ let r = 0usize; vclzq_u32(v836.0[r]) }]);
												v844 = bsl_r(v839, sub_r(splat(31u32 as u32), v841), splat(v840 as u32));
												sta_u32(v835, v673, add_r(v836, R([{ let r = 0usize; vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v844.0[r], vdupq_n_u32(31)))) }])));
												v849 = add64(v650, splat64(4u64 as u64));
												v850 = ld_u32((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v673, v647), 8);
												v853 = add64(splat64(v169 as u64), mul64(sx64(v850), splat64(4u64 as u64)));
												sta_u32(v853, v673, add_r(v836, R([{ let r = 0usize; vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v844.0[r], vdupq_n_u32(31)))) }])));
												v858 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v673, 4);
												v860 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v673, v647), 8);
												{ let i = words1(iota(0)); stj_u16(v673, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v860.0[r])))) }]), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v863 = fla((fp as u64).wrapping_add(35586), 4);
												v864 = ld_u32((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v673, v647), 8);
												{ let i = words1(iota(0)); stj_u16(v673, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v864.0[r])))) }]), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v868 = add_r(splat(v195 as u32), v647);
												cpy(at(0u64.wrapping_add((v21 as u64)), v868, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v673, 4);
												break 'b173;
											} else {
												break 'b173;
											}
										}
										v790 = v640.wrapping_add(v670);
										v791 = v639.wrapping_add(v675);
										v792 = any(&v10);
										if v792 {
											v876 = (((v642.wrapping_add((8i64 as i32)) as u16)) as i16);
											if v792 {
												if ((((((v876 as u16)) as i32)) < v199)) {
													(v638, v639, v640) = (v876, v791, v790);
													continue 'l132;
												} else {
													(v657, v658) = (v791, v790);
													break 'b133;
												}
											} else {
												(v657, v658) = (v791, v790);
												break 'b133;
											}
										} else {
											(v657, v658) = (v791, v790);
											break 'b133;
										}
									}
								} else {
									(v657, v658) = (0u32, 0u32);
									break 'b133;
								}
							}
							v659 = add_r(splat(v657 as u32), v180);
							(v886, v887) = (v10, v659);
							'l141: loop {
								'b164: {
									v888 = any(&v886);
									if v888 {
										v894 = clt_r(v887, splat(v239 as u32));
										v895 = and_r(v886, v894);
										v896 = any(&v895);
										if v896 {
											v902 = ld_u16((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v895, v887), 2);
											v903 = cat_w(v902, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v902); stj_u8(v895, splat(0u8 as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words1(v902); stj_u32(v895, splat(0u32 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v896 {
												v911 = add_r(v887, splat(8u32 as u32));
												(v886, v887) = (v895, v911);
												continue 'l141;
											} else {
												break 'b164;
											}
										} else {
											break 'b164;
										}
									} else {
										break 'b164;
									}
								}
								v891 = 255u32.min(v588.checked_div(2u32).unwrap_or(0));
								(v914, v915) = (v10, v659);
								'l176: loop {
									v916 = any(&v914);
									if v916 {
										v919 = clt_r(v915, splat(v891 as u32));
										v920 = and_r(v914, v919);
										v921 = any(&v920);
										if v921 {
											v924 = add_r(v915, splat(1u32 as u32));
											{ let i = words1(v924); stj_u16(v920, splat(0u16 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v921 {
												v931 = add_r(v915, splat(8u32 as u32));
												(v914, v915) = (v920, v931);
												continue 'l176;
											} else {
												v635 = v658;
												break 'b125;
											}
										} else {
											v635 = v658;
											break 'b125;
										}
									} else {
										v635 = v658;
										break 'b125;
									}
								}
							}
						} else {
							v635 = 0u32;
							break 'b125;
						}
					}
					if v184 {
						'b153: {
							(((v116.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v149);
							(((v116.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v588);
							(((v116.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v635);
							(((v116.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v195);
							v942 = v116.wrapping_add(12u64);
							if v134 {
								v948 = 0u32;
								break 'b153;
							} else {
								v946 = (((v942 as u64)) as *const u32).read_unaligned();
								v948 = v946;
								break 'b153;
							}
						}
						(((v942 as u64)) as *mut u32).write_unaligned(v948.wrapping_add(v149));
						(((v116 as u64)) as *mut u32).write_unaligned(v119.wrapping_add(1u32));
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v582);
						if ((v588 > 0u32)) {
							{ let b = bits(&v183); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words1(splat(v588 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words1(splat(v149 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words1(splat(v582 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							return;
						} else {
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

/// `clearBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i186c44aac222c74a(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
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
	let mut v11: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v91: u32;
	let mut v98: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v151: u32;
	let mut v155: u16;
	let mut v156: u32;
	let mut v157: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v173: u64;
	let mut v180: u64;
	let mut v183: u64;
	let mut v184: u32;
	let mut v188: bool;
	let mut v161: bool;
	let mut v193: u64;
	let mut v251: u32;
	let mut v196: u32;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v205: u32;
	let mut v218: u32;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v235: u32;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v1 as u64)) as *const u32).read_unaligned();
		v28 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v10 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v64 = iota(cx.lid0);
		v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v71 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v72 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v73 = v71.wrapping_mul(v72);
			v77 = v73;
			break 'b12;
		} else {
			v75 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v77 = v75;
			break 'b12;
		}
	}
	v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v78 >= v26)) {
		return;
	} else {
		v82 = (v78 as u64);
		v83 = v82.wrapping_mul(28u64);
		v84 = v3.wrapping_add(v83);
		v86 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v86 != 0u32)) {
			return;
		} else {
			v91 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v91 == 0u32)) {
				return;
			} else {
				if ((v63 >= v32)) {
					return;
				} else {
					'b23: {
						v98 = (v65 == 0u32);
						if v98 {
							v100 = (v63 == 0u32);
							v103 = v100;
							break 'b23;
						} else {
							v103 = v98;
							break 'b23;
						}
					}
					'b26: {
						if v103 {
							v105 = ceq_r(v64, splat(0u32 as u32));
							v108 = v105;
							break 'b26;
						} else {
							v108 = splat(if v103 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b29: {
						v109 = v108;
						v110 = and_r(v0, v109);
						v111 = any(&v110);
						if v111 {
							(((v9.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v120 = (((v5.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
					if ((v120 == 0u32)) {
						return;
					} else {
						v126 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v127 = (fp as u64).wrapping_add(13312);
						core::ptr::write_bytes((v127 as u64) as *mut u8, 0, 12);
						core::ptr::write_bytes((v127 as u64) as *mut u8, 0, 8);
						(((v127 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v131 = (fp as u64).wrapping_add(13316);
						(((v131 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v133 = (fp as u64).wrapping_add(13320);
						(((v133 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v135 = v78.wrapping_mul(v30);
						v139 = v6.wrapping_add((((v135.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v140 = (v135 as u64);
						v142 = v7.wrapping_add(v140.wrapping_mul(12u64));
						v146 = v8.wrapping_add((((v135.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v148 = v4.wrapping_add(v140.wrapping_mul(2u64));
						if ((v65 < v120)) {
							v151 = v65;
							'l34: loop {
								'b37: {
									v155 = (((v148.wrapping_add((((v151 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
									v156 = (v155 as u32);
									v157 = (v63 == 0u32);
									if v157 {
										v163 = ceq_r(v64, splat(0u32 as u32));
										v166 = v163;
										break 'b37;
									} else {
										v166 = splat(if v157 { u32::MAX } else { 0 });
										break 'b37;
									}
								}
								'b40: {
									v167 = v166;
									v168 = and_r(v0, v167);
									v169 = any(&v168);
									if v169 {
										v173 = v142.wrapping_add((((v155 as u64)).wrapping_mul(12u64)));
										core::ptr::copy((v127 as u64) as *const u8, (v173 as u64) as *mut u8, 12);
										break 'b40;
									} else {
										break 'b40;
									}
								}
								'b43: {
									v180 = v146.wrapping_add((((v156.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
									v183 = v180.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
									v184 = (((v183 as u64)) as *const u32).read_unaligned();
									if ((v184 == 0u32)) {
										break 'b43;
									} else {
										v188 = any(&v0);
										if v188 {
											'b54: {
												v193 = v139.wrapping_add((((v156.wrapping_mul(v126) as u64)).wrapping_mul(12u64)));
												if v188 {
													if ((v184 != 0u32)) {
														v196 = v184;
														'l57: loop {
															'b63: {
																v199 = (((v196 & 0u32.wrapping_sub(v196))).leading_zeros() as u32);
																v200 = 31u32.wrapping_sub(v199);
																v202 = (v196 & v196.wrapping_sub(1u32));
																v205 = v63.wrapping_mul(32u32).wrapping_add(v200).wrapping_mul(32u32);
																if v188 {
																	v218 = 0u32;
																	'l62: loop {
																		'b68: {
																			v220 = add_r(splat(v205.wrapping_add(v218) as u32), v64);
																			v222 = clt_r(v220, splat(v126 as u32));
																			v223 = and_r(v0, v222);
																			v224 = any(&v223);
																			if v224 {
																				cpy(at(0u64.wrapping_add((v193 as u64)), v220, 12), [(v127 as u64); 8], &v223, 12);
																				break 'b68;
																			} else {
																				break 'b68;
																			}
																		}
																		if v188 {
																			v235 = v218.wrapping_add(8u32);
																			if v188 {
																				if ((v235 < 32u32)) {
																					v218 = v235;
																					continue 'l62;
																				} else {
																					break 'b63;
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																} else {
																	break 'b63;
																}
															}
															if v188 {
																if ((v202 != 0u32)) {
																	v196 = v202;
																	continue 'l57;
																} else {
																	break 'b54;
																}
															} else {
																break 'b54;
															}
														}
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											}
											v208 = ceq_r(v64, splat(0u32 as u32));
											v209 = and_r(v0, v208);
											v210 = any(&v209);
											if v210 {
												(((v183 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b43;
											} else {
												break 'b43;
											}
										} else {
											break 'b43;
										}
									}
								}
								v161 = any(&v0);
								if v161 {
									v251 = v151.wrapping_add(v77);
									if v161 {
										if ((v251 < v120)) {
											v151 = v251;
											continue 'l34;
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							}
						} else {
							return;
						}
					}
				}
			}
		}
	}
}

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1938056889c8acc1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<1>;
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
	let mut v20: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v55: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v79: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: i32;
	let mut v122: f32;
	let mut v123: u64;
	let mut v124: i32;
	let mut v126: f32;
	let mut v127: f32;
	let mut v128: u32;
	let mut v132: u64;
	let mut v135: u32;
	let mut v140: u64;
	let mut v143: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: i32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: u8;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u8;
	let mut v184: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v193: i16;
	let mut v197: u32;
	let mut v199: u16;
	let mut v202: u8;
	let mut v205: u8;
	let mut v206: u64;
	let mut v207: i16;
	let mut v208: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u32;
	let mut v259: u32;
	let mut v230: u32;
	let mut v231: u32;
	let mut v427: u64;
	let mut v428: u64;
	let mut v430: u64;
	let mut v433: u32;
	let mut v435: u64;
	let mut v437: u64;
	let mut v439: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: i32;
	let mut v218: u32;
	let mut v263: u64;
	let mut v268: u32;
	let mut v270: u32;
	let mut v232: u32;
	let mut v233: u32;
	let mut v234: u32;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u64;
	let mut v243: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v253: u64;
	let mut v443: u64;
	let mut v444: i16;
	let mut v461: bool;
	let mut v462: u32;
	let mut v274: u32;
	let mut v276: i32;
	let mut v288: i32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v284: u8;
	let mut v449: u64;
	let mut v452: u64;
	let mut v454: i16;
	let mut v455: u32;
	let mut v456: u64;
	let mut v457: u32;
	let mut v290: u64;
	let mut v292: u64;
	let mut v294: u32;
	let mut v300: u64;
	let mut v307: u64;
	let mut v464: u32;
	let mut v465: i16;
	let mut v467: u32;
	let mut v470: u64;
	let mut v471: u64;
	let mut v473: u64;
	let mut v474: u32;
	let mut v516: u64;
	let mut v517: u64;
	let mut v522: u64;
	let mut v527: u32;
	let mut v529: u32;
	let mut v530: u32;
	let mut v531: u32;
	let mut v532: u64;
	let mut v533: i32;
	let mut v535: f32;
	let mut v536: u64;
	let mut v537: i32;
	let mut v539: f32;
	let mut v540: f32;
	let mut v541: u32;
	let mut v544: u64;
	let mut v550: u64;
	let mut v556: u64;
	let mut v311: i16;
	let mut v328: bool;
	let mut v329: u32;
	let mut v479: u64;
	let mut v480: i16;
	let mut v316: u64;
	let mut v319: u64;
	let mut v321: i16;
	let mut v322: u32;
	let mut v323: u64;
	let mut v324: u32;
	let mut v485: u64;
	let mut v486: i16;
	let mut v331: u32;
	let mut v332: i16;
	let mut v334: u32;
	let mut v337: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v383: u64;
	let mut v384: u64;
	let mut v389: u64;
	let mut v394: u32;
	let mut v396: u32;
	let mut v397: u32;
	let mut v398: u32;
	let mut v399: u64;
	let mut v400: i32;
	let mut v402: f32;
	let mut v403: u64;
	let mut v404: i32;
	let mut v406: f32;
	let mut v407: f32;
	let mut v408: u32;
	let mut v411: u64;
	let mut v417: u64;
	let mut v420: u64;
	let mut v491: u64;
	let mut v492: i32;
	let mut v493: u64;
	let mut v494: i32;
	let mut v346: u64;
	let mut v347: i16;
	let mut v499: u64;
	let mut v500: i32;
	let mut v501: u64;
	let mut v502: i32;
	let mut v352: u64;
	let mut v353: i16;
	let mut v507: u64;
	let mut v508: i32;
	let mut v509: u64;
	let mut v510: i32;
	let mut v358: u64;
	let mut v359: i32;
	let mut v360: u64;
	let mut v361: i32;
	let mut v366: u64;
	let mut v367: i32;
	let mut v368: u64;
	let mut v369: i32;
	let mut v374: u64;
	let mut v375: i32;
	let mut v376: u64;
	let mut v377: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v26 = (cx.tg as u64).wrapping_add(0);
		v27 = (cx.tg as u64).wrapping_add(128);
		v28 = (cx.tg as u64).wrapping_add(256);
		v29 = (cx.tg as u64).wrapping_add(288);
		v44 = (((v7 as u64)) as *const u32).read_unaligned();
		v46 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v51 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v55 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v51 >= v55)) {
				return;
			} else {
				v60 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v65 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v60 >= v65)) {
					return;
				} else {
					v69 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v74 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v69 >= v74)) {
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
	v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v79 >= v44)) {
		return;
	} else {
		v83 = (fp as u64).wrapping_add(14080);
		v84 = (v79 as u64);
		v86 = v15.wrapping_add(v84.wrapping_mul(32u64));
		core::ptr::copy((v86 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
		v88 = (fp as u64).wrapping_add(14108);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		if ((((v89 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v98 = v15.wrapping_add((((v79.checked_div(v46).unwrap_or(0).wrapping_mul(v46) as u64)).wrapping_mul(32u64)));
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v101 = (((v98.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v103 = (((v98.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v83 as u64)) as *const u32).read_unaligned();
			v105 = v104.wrapping_sub(v99);
			v106 = (fp as u64).wrapping_add(14088);
			v107 = (((v106 as u64)) as *const u32).read_unaligned();
			v108 = v107.wrapping_sub(v101);
			v109 = (fp as u64).wrapping_add(14096);
			v110 = (((v109 as u64)) as *const u32).read_unaligned();
			v111 = v110.wrapping_sub(v103);
			v112 = (fp as u64).wrapping_add(14084);
			v113 = (((v112 as u64)) as *const u32).read_unaligned();
			if ((v113 == 0u32)) {
				v116 = (fp as u64).wrapping_add(17152);
				v118 = v10.wrapping_add(v84.wrapping_mul(12u64));
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 12);
				v120 = (((v116 as u64)) as *const i32).read_unaligned();
				v122 = (((v120 as f32)) * f32::from_bits(813694976u32));
				v123 = (fp as u64).wrapping_add(17156);
				v124 = (((v123 as u64)) as *const i32).read_unaligned();
				v126 = (((v124 as f32)) * f32::from_bits(813694976u32));
				v127 = (v122 + v126);
				v128 = (((v106 as u64)) as *const u32).read_unaligned();
				v132 = v17.wrapping_add((((v128.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v132 as u64)) as *mut f32).write_unaligned(((v122 / v127)));
				v135 = (((v106 as u64)) as *const u32).read_unaligned();
				v140 = v17.wrapping_add((((v135.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v140 as u64)) as *mut f32).write_unaligned(((v126 / v127)));
				v143 = v86.wrapping_add(24u64);
				(((v143 as u64)) as *mut i32).write_unaligned(((((v108 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v149 = (fp as u64).wrapping_add(17152);
				v151 = v9.wrapping_add(v84.wrapping_mul(28u64));
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 28);
				v156 = v11.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(8u64)));
				v157 = (((v149 as u64)) as *const u32).read_unaligned();
				v158 = v26.wrapping_add(0u64);
				v160 = (((v156.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v158 as u64)) as *mut u32).write_unaligned(v160);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v169, v170, v171, v172, v173) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b27: {
						v174 = v169.wrapping_sub(1u32);
						v175 = (v174 as u64);
						v176 = v175.wrapping_mul(4u64);
						v178 = (((v26.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
						v180 = (((v28.wrapping_add(v175) as u64)) as *const u8).read_unaligned();
						v181 = (v180 as u32);
						v182 = v29.wrapping_add(v175);
						v183 = (((v182 as u64)) as *const u8).read_unaligned();
						v184 = (v183 as u32);
						if ((v184 == 0u32)) {
							'b24: {
								v187 = (fp as u64).wrapping_add(21248);
								v188 = (v178 as u64);
								v190 = v12.wrapping_add(v188.wrapping_mul(40u64));
								core::ptr::copy((v190 as u64) as *const u8, (v187 as u64) as *mut u8, 40);
								v192 = (fp as u64).wrapping_add(21252);
								v193 = (((v192 as u64)) as *const i16).read_unaligned();
								v197 = (((v8.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v199 = (((v197 & 65535u32)) as u16);
								v202 = (((v197.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v205 = (((v197.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v206 = (fp as u64).wrapping_add(21254);
								v207 = (((v206 as u64)) as *const i16).read_unaligned();
								v208 = (v207 as u32);
								if ((((v205 as u32)) == 2u32)) {
									v221 = v111.wrapping_add(v170);
									v222 = (((v109 as u64)) as *const u32).read_unaligned();
									v224 = v222.wrapping_add(v170).wrapping_mul(16u32);
									v225 = (fp as u64).wrapping_add(21284);
									v226 = (((v225 as u64)) as *const u32).read_unaligned();
									v227 = v226.wrapping_mul(16u32);
									v259 = 0u32;
									'l23: loop {
										v263 = v18.wrapping_add((((v224.wrapping_add(v259) as u64)).wrapping_mul(4u64)));
										v268 = (((v13.wrapping_add((((v227.wrapping_add(v259) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										(((v263 as u64)) as *mut u32).write_unaligned(v268);
										v270 = v259.wrapping_add(1u32);
										if ((v270 < 16u32)) {
											v259 = v270;
											continue 'l23;
										} else {
											v274 = v170.wrapping_add(1u32);
											(v230, v231) = (v221, v274);
											break 'b24;
										}
									}
								} else {
									(v230, v231) = (v208, v170);
									break 'b24;
								}
							}
							'b37: {
								v232 = v171.wrapping_add(1u32);
								v233 = (((v83 as u64)) as *const u32).read_unaligned();
								v234 = v233.wrapping_add(v171);
								v237 = (((v105.wrapping_add(v171) as i32)) as u32);
								v238 = (fp as u64).wrapping_add(24576);
								core::ptr::write_bytes((v238 as u64) as *mut u8, 0, 16);
								(((v238 as u64)) as *mut u16).write_unaligned(v199);
								v241 = (fp as u64).wrapping_add(24578);
								(((v241 as u64)) as *mut u8).write_unaligned(v202);
								v243 = (fp as u64).wrapping_add(24579);
								(((v243 as u64)) as *mut u8).write_unaligned(v205);
								v245 = (fp as u64).wrapping_add(24580);
								(((v245 as u64)) as *mut u32).write_unaligned(v230);
								v247 = (fp as u64).wrapping_add(24584);
								(((v247 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v249 = (fp as u64).wrapping_add(24588);
								(((v249 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v253 = v16.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v238 as u64) as *const u8, (v253 as u64) as *mut u8, 16);
								(((v27.wrapping_add(v176) as u64)) as *mut u32).write_unaligned(v234);
								if ((v169 == 1u32)) {
									v276 = (v237 as i32);
									v288 = v276;
									break 'b37;
								} else {
									v279 = (v174.wrapping_sub(1u32) as u64);
									v282 = (((v27.wrapping_add(v279.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									v284 = (((v29.wrapping_add(v279) as u64)) as *const u8).read_unaligned();
									if ((((v284 as u32)) == 1u32)) {
										v300 = v16.wrapping_add((((v282 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										(((v300 as u64)) as *mut i32).write_unaligned(((v237 as i32)));
										v288 = v172;
										break 'b37;
									} else {
										v307 = v16.wrapping_add((((v282 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										(((v307 as u64)) as *mut i32).write_unaligned(((v237 as i32)));
										v288 = v172;
										break 'b37;
									}
								}
							}
							'b50: {
								(((v182 as u64)) as *mut u8).write_unaligned(1u8);
								v290 = (fp as u64).wrapping_add(25344);
								v292 = v14.wrapping_add(v188.wrapping_mul(4u64));
								core::ptr::copy((v292 as u64) as *const u8, (v290 as u64) as *mut u8, 4);
								v294 = v181.wrapping_add(1u32);
								if ((v294 < v157)) {
									v311 = (((v290 as u64)) as *const i16).read_unaligned();
									if ((((v311 as i32)) >= (0i64 as i32))) {
										v316 = (fp as u64).wrapping_add(26112);
										v319 = v156.wrapping_add((((v294 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v319 as u64) as *const u8, (v316 as u64) as *mut u8, 8);
										v321 = (((v290 as u64)) as *const i16).read_unaligned();
										v322 = (v321 as u32);
										v323 = (fp as u64).wrapping_add(26116);
										v324 = (((v323 as u64)) as *const u32).read_unaligned();
										if ((v322 < v324)) {
											v331 = (((v316 as u64)) as *const u32).read_unaligned();
											v332 = (((v290 as u64)) as *const i16).read_unaligned();
											v334 = v331.wrapping_add(((v332 as u32)));
											v337 = v12.wrapping_add((((v334 as u64)).wrapping_mul(40u64)));
											v338 = (fp as u64).wrapping_add(28160);
											core::ptr::copy((v337 as u64) as *const u8, (v338 as u64) as *mut u8, 40);
											v340 = (fp as u64).wrapping_add(28192);
											v341 = (((v340 as u64)) as *const u32).read_unaligned();
											if ((v341 == 0u32)) {
												(v328, v329) = (false, v334);
												break 'b50;
											} else {
												v346 = (fp as u64).wrapping_add(28164);
												v347 = (((v346 as u64)) as *const i16).read_unaligned();
												if ((((v347 as i32)) < (0i64 as i32))) {
													(v328, v329) = (false, v334);
													break 'b50;
												} else {
													v352 = (fp as u64).wrapping_add(28166);
													v353 = (((v352 as u64)) as *const i16).read_unaligned();
													if ((((v353 as i32)) < (0i64 as i32))) {
														(v328, v329) = (false, v334);
														break 'b50;
													} else {
														v358 = (fp as u64).wrapping_add(28176);
														v359 = (((v358 as u64)) as *const i32).read_unaligned();
														v360 = (fp as u64).wrapping_add(28188);
														v361 = (((v360 as u64)) as *const i32).read_unaligned();
														if ((v359.wrapping_add(v361) == (0i64 as i32))) {
															(v328, v329) = (false, v334);
															break 'b50;
														} else {
															v366 = (fp as u64).wrapping_add(28168);
															v367 = (((v366 as u64)) as *const i32).read_unaligned();
															v368 = (fp as u64).wrapping_add(28180);
															v369 = (((v368 as u64)) as *const i32).read_unaligned();
															if ((v367.wrapping_add(v369) == (0i64 as i32))) {
																(v328, v329) = (false, v334);
																break 'b50;
															} else {
																v374 = (fp as u64).wrapping_add(28172);
																v375 = (((v374 as u64)) as *const i32).read_unaligned();
																v376 = (fp as u64).wrapping_add(28184);
																v377 = (((v376 as u64)) as *const i32).read_unaligned();
																if ((v375.wrapping_add(v377) == (0i64 as i32))) {
																	(v328, v329) = (false, v334);
																	break 'b50;
																} else {
																	(v328, v329) = (true, v334);
																	break 'b50;
																}
															}
														}
													}
												}
											}
										} else {
											(v328, v329) = (false, 0u32);
											break 'b50;
										}
									} else {
										(v328, v329) = (false, 0u32);
										break 'b50;
									}
								} else {
									(v328, v329) = (false, 0u32);
									break 'b50;
								}
							}
							if v328 {
								v383 = (v169 as u64);
								v384 = v383.wrapping_mul(4u64);
								(((v26.wrapping_add(v384) as u64)) as *mut u32).write_unaligned(v329);
								(((v27.wrapping_add(v384) as u64)) as *mut u32).write_unaligned(0u32);
								v389 = v28.wrapping_add(v383);
								(((v389 as u64)) as *mut u8).write_unaligned(((v294 as u8)));
								(((v29.wrapping_add(v383) as u64)) as *mut u8).write_unaligned(0u8);
								v394 = v169.wrapping_add(1u32);
								(v214, v215, v216, v217, v218) = (v394, v231, v232, v288, v173);
								break 'b27;
							} else {
								v396 = v173.wrapping_add(1u32);
								v397 = (((v106 as u64)) as *const u32).read_unaligned();
								v398 = v397.wrapping_add(v173);
								v399 = (fp as u64).wrapping_add(21256);
								v400 = (((v399 as u64)) as *const i32).read_unaligned();
								v402 = (((v400 as f32)) * f32::from_bits(813694976u32));
								v403 = (fp as u64).wrapping_add(21260);
								v404 = (((v403 as u64)) as *const i32).read_unaligned();
								v406 = (((v404 as f32)) * f32::from_bits(813694976u32));
								v407 = (v402 + v406);
								v408 = v398.wrapping_mul(2u32);
								v411 = v17.wrapping_add((((v408 as u64)).wrapping_mul(4u64)));
								(((v411 as u64)) as *mut f32).write_unaligned(((v402 / v407)));
								v417 = v17.wrapping_add((((v408.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v417 as u64)) as *mut f32).write_unaligned(((v406 / v407)));
								v420 = v253.wrapping_add(8u64);
								(((v420 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v214, v215, v216, v217, v218) = (v169, v231, v232, v288, v396);
								break 'b27;
							}
						} else {
							if ((v184 == 1u32)) {
								'b34: {
									v427 = (fp as u64).wrapping_add(21248);
									v428 = (v178 as u64);
									v430 = v12.wrapping_add(v428.wrapping_mul(40u64));
									core::ptr::copy((v430 as u64) as *const u8, (v427 as u64) as *mut u8, 40);
									v433 = (((v27.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
									(((v182 as u64)) as *mut u8).write_unaligned(2u8);
									v435 = (fp as u64).wrapping_add(24576);
									v437 = v14.wrapping_add(v428.wrapping_mul(4u64));
									core::ptr::copy((v437 as u64) as *const u8, (v435 as u64) as *mut u8, 4);
									v439 = v181.wrapping_add(1u32);
									if ((v439 < v157)) {
										v443 = (fp as u64).wrapping_add(24578);
										v444 = (((v443 as u64)) as *const i16).read_unaligned();
										if ((((v444 as i32)) >= (0i64 as i32))) {
											v449 = (fp as u64).wrapping_add(25344);
											v452 = v156.wrapping_add((((v439 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v452 as u64) as *const u8, (v449 as u64) as *mut u8, 8);
											v454 = (((v443 as u64)) as *const i16).read_unaligned();
											v455 = (v454 as u32);
											v456 = (fp as u64).wrapping_add(25348);
											v457 = (((v456 as u64)) as *const u32).read_unaligned();
											if ((v455 < v457)) {
												v464 = (((v449 as u64)) as *const u32).read_unaligned();
												v465 = (((v443 as u64)) as *const i16).read_unaligned();
												v467 = v464.wrapping_add(((v465 as u32)));
												v470 = v12.wrapping_add((((v467 as u64)).wrapping_mul(40u64)));
												v471 = (fp as u64).wrapping_add(28160);
												core::ptr::copy((v470 as u64) as *const u8, (v471 as u64) as *mut u8, 40);
												v473 = (fp as u64).wrapping_add(28192);
												v474 = (((v473 as u64)) as *const u32).read_unaligned();
												if ((v474 == 0u32)) {
													(v461, v462) = (false, v467);
													break 'b34;
												} else {
													v479 = (fp as u64).wrapping_add(28164);
													v480 = (((v479 as u64)) as *const i16).read_unaligned();
													if ((((v480 as i32)) < (0i64 as i32))) {
														(v461, v462) = (false, v467);
														break 'b34;
													} else {
														v485 = (fp as u64).wrapping_add(28166);
														v486 = (((v485 as u64)) as *const i16).read_unaligned();
														if ((((v486 as i32)) < (0i64 as i32))) {
															(v461, v462) = (false, v467);
															break 'b34;
														} else {
															v491 = (fp as u64).wrapping_add(28176);
															v492 = (((v491 as u64)) as *const i32).read_unaligned();
															v493 = (fp as u64).wrapping_add(28188);
															v494 = (((v493 as u64)) as *const i32).read_unaligned();
															if ((v492.wrapping_add(v494) == (0i64 as i32))) {
																(v461, v462) = (false, v467);
																break 'b34;
															} else {
																v499 = (fp as u64).wrapping_add(28168);
																v500 = (((v499 as u64)) as *const i32).read_unaligned();
																v501 = (fp as u64).wrapping_add(28180);
																v502 = (((v501 as u64)) as *const i32).read_unaligned();
																if ((v500.wrapping_add(v502) == (0i64 as i32))) {
																	(v461, v462) = (false, v467);
																	break 'b34;
																} else {
																	v507 = (fp as u64).wrapping_add(28172);
																	v508 = (((v507 as u64)) as *const i32).read_unaligned();
																	v509 = (fp as u64).wrapping_add(28184);
																	v510 = (((v509 as u64)) as *const i32).read_unaligned();
																	if ((v508.wrapping_add(v510) == (0i64 as i32))) {
																		(v461, v462) = (false, v467);
																		break 'b34;
																	} else {
																		(v461, v462) = (true, v467);
																		break 'b34;
																	}
																}
															}
														}
													}
												}
											} else {
												(v461, v462) = (false, 0u32);
												break 'b34;
											}
										} else {
											(v461, v462) = (false, 0u32);
											break 'b34;
										}
									} else {
										(v461, v462) = (false, 0u32);
										break 'b34;
									}
								}
								if v461 {
									v516 = (v169 as u64);
									v517 = v516.wrapping_mul(4u64);
									(((v26.wrapping_add(v517) as u64)) as *mut u32).write_unaligned(v462);
									(((v27.wrapping_add(v517) as u64)) as *mut u32).write_unaligned(0u32);
									v522 = v28.wrapping_add(v516);
									(((v522 as u64)) as *mut u8).write_unaligned(((v439 as u8)));
									(((v29.wrapping_add(v516) as u64)) as *mut u8).write_unaligned(0u8);
									v527 = v169.wrapping_add(1u32);
									(v214, v215, v216, v217, v218) = (v527, v170, v171, v172, v173);
									break 'b27;
								} else {
									v529 = v173.wrapping_add(1u32);
									v530 = (((v106 as u64)) as *const u32).read_unaligned();
									v531 = v530.wrapping_add(v173);
									v532 = (fp as u64).wrapping_add(21268);
									v533 = (((v532 as u64)) as *const i32).read_unaligned();
									v535 = (((v533 as f32)) * f32::from_bits(813694976u32));
									v536 = (fp as u64).wrapping_add(21272);
									v537 = (((v536 as u64)) as *const i32).read_unaligned();
									v539 = (((v537 as f32)) * f32::from_bits(813694976u32));
									v540 = (v535 + v539);
									v541 = v531.wrapping_mul(2u32);
									v544 = v17.wrapping_add((((v541 as u64)).wrapping_mul(4u64)));
									(((v544 as u64)) as *mut f32).write_unaligned(((v535 / v540)));
									v550 = v17.wrapping_add((((v541.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v550 as u64)) as *mut f32).write_unaligned(((v539 / v540)));
									v556 = v16.wrapping_add((((v433 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v556 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v214, v215, v216, v217, v218) = (v169, v170, v171, v172, v529);
									break 'b27;
								}
							} else {
								(v214, v215, v216, v217, v218) = (v174, v170, v171, v172, v173);
								break 'b27;
							}
						}
					}
					if ((v214 > 0u32)) {
						(v169, v170, v171, v172, v173) = (v214, v215, v216, v217, v218);
						continue 'l16;
					} else {
						(((v86.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v217);
						return;
					}
				}
			}
		}
	}
}


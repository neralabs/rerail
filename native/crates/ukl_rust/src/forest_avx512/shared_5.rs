//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3b987c0502bb3d1(cx: Cx, k: R<1>) {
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
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v80: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: i32;
	let mut v123: f32;
	let mut v124: u64;
	let mut v125: i32;
	let mut v127: f32;
	let mut v128: f32;
	let mut v129: u32;
	let mut v133: u64;
	let mut v136: u32;
	let mut v141: u64;
	let mut v144: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: i32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: u8;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u8;
	let mut v185: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: i16;
	let mut v201: u32;
	let mut v203: u16;
	let mut v206: u8;
	let mut v209: u8;
	let mut v210: u64;
	let mut v211: i16;
	let mut v212: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v263: u32;
	let mut v234: u32;
	let mut v235: u32;
	let mut v442: u64;
	let mut v443: u64;
	let mut v445: u64;
	let mut v448: u32;
	let mut v450: u64;
	let mut v452: u64;
	let mut v454: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: i32;
	let mut v222: u32;
	let mut v267: u64;
	let mut v272: u32;
	let mut v274: bool;
	let mut v236: u32;
	let mut v237: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v251: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v458: u64;
	let mut v459: i16;
	let mut v476: bool;
	let mut v477: u32;
	let mut v223: bool;
	let mut v278: u32;
	let mut v286: i32;
	let mut v298: i32;
	let mut v289: u64;
	let mut v292: u32;
	let mut v294: u8;
	let mut v464: u64;
	let mut v467: u64;
	let mut v469: i16;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: u32;
	let mut v276: u32;
	let mut v300: u64;
	let mut v302: u64;
	let mut v304: u32;
	let mut v310: u64;
	let mut v317: u64;
	let mut v479: u32;
	let mut v480: i16;
	let mut v482: u32;
	let mut v485: u64;
	let mut v486: u64;
	let mut v488: u64;
	let mut v489: u32;
	let mut v531: u64;
	let mut v532: u64;
	let mut v537: u64;
	let mut v542: u32;
	let mut v544: u32;
	let mut v545: u32;
	let mut v546: u32;
	let mut v547: u64;
	let mut v548: i32;
	let mut v550: f32;
	let mut v551: u64;
	let mut v552: i32;
	let mut v554: f32;
	let mut v555: f32;
	let mut v556: u32;
	let mut v559: u64;
	let mut v565: u64;
	let mut v571: u64;
	let mut v321: i16;
	let mut v338: bool;
	let mut v339: u32;
	let mut v494: u64;
	let mut v495: i16;
	let mut v326: u64;
	let mut v329: u64;
	let mut v331: i16;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v500: u64;
	let mut v501: i16;
	let mut v341: u32;
	let mut v342: i16;
	let mut v344: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v351: u32;
	let mut v398: u64;
	let mut v399: u64;
	let mut v404: u64;
	let mut v409: u32;
	let mut v411: u32;
	let mut v412: u32;
	let mut v413: u32;
	let mut v414: u64;
	let mut v415: i32;
	let mut v417: f32;
	let mut v418: u64;
	let mut v419: i32;
	let mut v421: f32;
	let mut v422: f32;
	let mut v423: u32;
	let mut v426: u64;
	let mut v432: u64;
	let mut v435: u64;
	let mut v506: u64;
	let mut v507: i32;
	let mut v508: u64;
	let mut v509: i32;
	let mut v356: u64;
	let mut v357: i16;
	let mut v514: u64;
	let mut v515: i32;
	let mut v516: u64;
	let mut v517: i32;
	let mut v362: u64;
	let mut v363: i16;
	let mut v522: u64;
	let mut v523: i32;
	let mut v524: u64;
	let mut v525: i32;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: i32;
	let mut v372: u64;
	let mut v373: i32;
	let mut v380: u64;
	let mut v381: i32;
	let mut v382: u64;
	let mut v383: i32;
	let mut v389: u64;
	let mut v390: i32;
	let mut v391: u64;
	let mut v392: i32;
	'b5: {
		v6 = k;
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
		v44 = false;
		v45 = (((v7 as u64)) as *const u32).read_unaligned();
		v47 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v52 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v56 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 >= v56)) {
				return;
			} else {
				v61 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v66 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v61 >= v66)) {
					return;
				} else {
					v70 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v75 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v70 >= v75)) {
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
	v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v80 >= v45)) {
		return;
	} else {
		v84 = (fp as u64).wrapping_add(14080);
		v85 = (v80 as u64);
		v87 = v15.wrapping_add(v85.wrapping_mul(32u64));
		core::ptr::copy((v87 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
		v89 = (fp as u64).wrapping_add(14108);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		if ((((v90 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v99 = v15.wrapping_add((((v80.checked_div(v47).unwrap_or(0).wrapping_mul(v47) as u64)).wrapping_mul(32u64)));
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			v102 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v84 as u64)) as *const u32).read_unaligned();
			v106 = v105.wrapping_sub(v100);
			v107 = (fp as u64).wrapping_add(14088);
			v108 = (((v107 as u64)) as *const u32).read_unaligned();
			v109 = v108.wrapping_sub(v102);
			v110 = (fp as u64).wrapping_add(14096);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v112 = v111.wrapping_sub(v104);
			v113 = (fp as u64).wrapping_add(14084);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			if ((v114 == 0u32)) {
				v117 = (fp as u64).wrapping_add(17152);
				v119 = v10.wrapping_add(v85.wrapping_mul(12u64));
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 12);
				v121 = (((v117 as u64)) as *const i32).read_unaligned();
				v123 = (((v121 as f32)) * f32::from_bits(813694976u32));
				v124 = (fp as u64).wrapping_add(17156);
				v125 = (((v124 as u64)) as *const i32).read_unaligned();
				v127 = (((v125 as f32)) * f32::from_bits(813694976u32));
				v128 = (v123 + v127);
				v129 = (((v107 as u64)) as *const u32).read_unaligned();
				v133 = v17.wrapping_add((((v129.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v133 as u64)) as *mut f32).write_unaligned(((v123 / v128)));
				v136 = (((v107 as u64)) as *const u32).read_unaligned();
				v141 = v17.wrapping_add((((v136.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v141 as u64)) as *mut f32).write_unaligned(((v127 / v128)));
				v144 = v87.wrapping_add(24u64);
				(((v144 as u64)) as *mut i32).write_unaligned(((((v109 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v150 = (fp as u64).wrapping_add(17152);
				v152 = v9.wrapping_add(v85.wrapping_mul(28u64));
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 28);
				v157 = v11.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(8u64)));
				v158 = (((v150 as u64)) as *const u32).read_unaligned();
				v159 = v26.wrapping_add(0u64);
				v161 = (((v157.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v159 as u64)) as *mut u32).write_unaligned(v161);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v170, v171, v172, v173, v174) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b27: {
						v175 = v170.wrapping_sub(1u32);
						v176 = (v175 as u64);
						v177 = v176.wrapping_mul(4u64);
						v179 = (((v26.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
						v181 = (((v28.wrapping_add(v176) as u64)) as *const u8).read_unaligned();
						v182 = (v181 as u32);
						v183 = v29.wrapping_add(v176);
						v184 = (((v183 as u64)) as *const u8).read_unaligned();
						v185 = (v184 as u32);
						if ((v185 == 0u32)) {
							'b24: {
								v191 = (fp as u64).wrapping_add(21248);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (fp as u64).wrapping_add(21252);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (fp as u64).wrapping_add(21254);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									v225 = v112.wrapping_add(v171);
									v226 = (((v110 as u64)) as *const u32).read_unaligned();
									v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
									v229 = (fp as u64).wrapping_add(21284);
									v230 = (((v229 as u64)) as *const u32).read_unaligned();
									v231 = v230.wrapping_mul(16u32);
									v263 = 0u32;
									'l23: loop {
										'b39: {
											v267 = v18.wrapping_add((((v228.wrapping_add(v263) as u64)).wrapping_mul(4u64)));
											v272 = (((v13.wrapping_add((((v231.wrapping_add(v263) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v267 as u64)) as *mut u32).write_unaligned(v272);
											v274 = any(&v6);
											if v274 {
												v278 = v263.wrapping_add(1u32);
												if v274 {
													if ((v278 < 16u32)) {
														v263 = v278;
														continue 'l23;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										}
										v276 = v171.wrapping_add(1u32);
										(v234, v235) = (v225, v276);
										break 'b24;
									}
								} else {
									(v234, v235) = (v212, v171);
									break 'b24;
								}
							}
							'b40: {
								v236 = v172.wrapping_add(1u32);
								v237 = (((v84 as u64)) as *const u32).read_unaligned();
								v238 = v237.wrapping_add(v172);
								v241 = (((v106.wrapping_add(v172) as i32)) as u32);
								v242 = (fp as u64).wrapping_add(24576);
								core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 16);
								(((v242 as u64)) as *mut u16).write_unaligned(v203);
								v245 = (fp as u64).wrapping_add(24578);
								(((v245 as u64)) as *mut u8).write_unaligned(v206);
								v247 = (fp as u64).wrapping_add(24579);
								(((v247 as u64)) as *mut u8).write_unaligned(v209);
								v249 = (fp as u64).wrapping_add(24580);
								(((v249 as u64)) as *mut u32).write_unaligned(v234);
								v251 = (fp as u64).wrapping_add(24584);
								(((v251 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v253 = (fp as u64).wrapping_add(24588);
								(((v253 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v257 = v16.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v242 as u64) as *const u8, (v257 as u64) as *mut u8, 16);
								(((v27.wrapping_add(v177) as u64)) as *mut u32).write_unaligned(v238);
								if ((v170 == 1u32)) {
									v286 = (v241 as i32);
									v298 = v286;
									break 'b40;
								} else {
									v289 = (v175.wrapping_sub(1u32) as u64);
									v292 = (((v27.wrapping_add(v289.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									v294 = (((v29.wrapping_add(v289) as u64)) as *const u8).read_unaligned();
									if ((((v294 as u32)) == 1u32)) {
										v310 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										(((v310 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									} else {
										v317 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										(((v317 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									}
								}
							}
							'b58: {
								(((v183 as u64)) as *mut u8).write_unaligned(1u8);
								v300 = (fp as u64).wrapping_add(25344);
								v302 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v302 as u64) as *const u8, (v300 as u64) as *mut u8, 4);
								v304 = v182.wrapping_add(1u32);
								if ((v304 < v158)) {
									v321 = (((v300 as u64)) as *const i16).read_unaligned();
									if ((((v321 as i32)) >= (0i64 as i32))) {
										v326 = (fp as u64).wrapping_add(26112);
										v329 = v157.wrapping_add((((v304 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v329 as u64) as *const u8, (v326 as u64) as *mut u8, 8);
										v331 = (((v300 as u64)) as *const i16).read_unaligned();
										v332 = (v331 as u32);
										v333 = (fp as u64).wrapping_add(26116);
										v334 = (((v333 as u64)) as *const u32).read_unaligned();
										if ((v332 < v334)) {
											v341 = (((v326 as u64)) as *const u32).read_unaligned();
											v342 = (((v300 as u64)) as *const i16).read_unaligned();
											v344 = v341.wrapping_add(((v342 as u32)));
											v347 = v12.wrapping_add((((v344 as u64)).wrapping_mul(40u64)));
											v348 = (fp as u64).wrapping_add(28160);
											core::ptr::copy((v347 as u64) as *const u8, (v348 as u64) as *mut u8, 40);
											v350 = (fp as u64).wrapping_add(28192);
											v351 = (((v350 as u64)) as *const u32).read_unaligned();
											if ((v351 == 0u32)) {
												(v338, v339) = (false, v344);
												break 'b58;
											} else {
												v356 = (fp as u64).wrapping_add(28164);
												v357 = (((v356 as u64)) as *const i16).read_unaligned();
												if ((((v357 as i32)) < (0i64 as i32))) {
													(v338, v339) = (false, v344);
													break 'b58;
												} else {
													v362 = (fp as u64).wrapping_add(28166);
													v363 = (((v362 as u64)) as *const i16).read_unaligned();
													if ((((v363 as i32)) < (0i64 as i32))) {
														(v338, v339) = (false, v344);
														break 'b58;
													} else {
														v368 = any(&v6);
														if v368 {
															v370 = (fp as u64).wrapping_add(28176);
															v371 = (((v370 as u64)) as *const i32).read_unaligned();
															v372 = (fp as u64).wrapping_add(28188);
															v373 = (((v372 as u64)) as *const i32).read_unaligned();
															if ((v371.wrapping_add(v373) == (0i64 as i32))) {
																(v338, v339) = (false, v344);
																break 'b58;
															} else {
																if v368 {
																	v380 = (fp as u64).wrapping_add(28168);
																	v381 = (((v380 as u64)) as *const i32).read_unaligned();
																	v382 = (fp as u64).wrapping_add(28180);
																	v383 = (((v382 as u64)) as *const i32).read_unaligned();
																	if ((v381.wrapping_add(v383) == (0i64 as i32))) {
																		(v338, v339) = (false, v344);
																		break 'b58;
																	} else {
																		v389 = (fp as u64).wrapping_add(28172);
																		v390 = (((v389 as u64)) as *const i32).read_unaligned();
																		v391 = (fp as u64).wrapping_add(28184);
																		v392 = (((v391 as u64)) as *const i32).read_unaligned();
																		if ((v390.wrapping_add(v392) == (0i64 as i32))) {
																			(v338, v339) = (false, v344);
																			break 'b58;
																		} else {
																			(v338, v339) = (true, v344);
																			break 'b58;
																		}
																	}
																} else {
																	(v338, v339) = (v44, v344);
																	break 'b58;
																}
															}
														} else {
															(v338, v339) = (v44, v344);
															break 'b58;
														}
													}
												}
											}
										} else {
											(v338, v339) = (false, 0u32);
											break 'b58;
										}
									} else {
										(v338, v339) = (false, 0u32);
										break 'b58;
									}
								} else {
									(v338, v339) = (false, 0u32);
									break 'b58;
								}
							}
							if v338 {
								v398 = (v170 as u64);
								v399 = v398.wrapping_mul(4u64);
								(((v26.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(v339);
								(((v27.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(0u32);
								v404 = v28.wrapping_add(v398);
								(((v404 as u64)) as *mut u8).write_unaligned(((v304 as u8)));
								(((v29.wrapping_add(v398) as u64)) as *mut u8).write_unaligned(0u8);
								v409 = v170.wrapping_add(1u32);
								(v218, v219, v220, v221, v222) = (v409, v235, v236, v298, v174);
								break 'b27;
							} else {
								v411 = v174.wrapping_add(1u32);
								v412 = (((v107 as u64)) as *const u32).read_unaligned();
								v413 = v412.wrapping_add(v174);
								v414 = (fp as u64).wrapping_add(21256);
								v415 = (((v414 as u64)) as *const i32).read_unaligned();
								v417 = (((v415 as f32)) * f32::from_bits(813694976u32));
								v418 = (fp as u64).wrapping_add(21260);
								v419 = (((v418 as u64)) as *const i32).read_unaligned();
								v421 = (((v419 as f32)) * f32::from_bits(813694976u32));
								v422 = (v417 + v421);
								v423 = v413.wrapping_mul(2u32);
								v426 = v17.wrapping_add((((v423 as u64)).wrapping_mul(4u64)));
								(((v426 as u64)) as *mut f32).write_unaligned(((v417 / v422)));
								v432 = v17.wrapping_add((((v423.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v432 as u64)) as *mut f32).write_unaligned(((v421 / v422)));
								v435 = v257.wrapping_add(8u64);
								(((v435 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v218, v219, v220, v221, v222) = (v170, v235, v236, v298, v411);
								break 'b27;
							}
						} else {
							if ((v185 == 1u32)) {
								'b34: {
									v442 = (fp as u64).wrapping_add(21248);
									v443 = (v179 as u64);
									v445 = v12.wrapping_add(v443.wrapping_mul(40u64));
									core::ptr::copy((v445 as u64) as *const u8, (v442 as u64) as *mut u8, 40);
									v448 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v450 = (fp as u64).wrapping_add(24576);
									v452 = v14.wrapping_add(v443.wrapping_mul(4u64));
									core::ptr::copy((v452 as u64) as *const u8, (v450 as u64) as *mut u8, 4);
									v454 = v182.wrapping_add(1u32);
									if ((v454 < v158)) {
										v458 = (fp as u64).wrapping_add(24578);
										v459 = (((v458 as u64)) as *const i16).read_unaligned();
										if ((((v459 as i32)) >= (0i64 as i32))) {
											v464 = (fp as u64).wrapping_add(25344);
											v467 = v157.wrapping_add((((v454 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v467 as u64) as *const u8, (v464 as u64) as *mut u8, 8);
											v469 = (((v458 as u64)) as *const i16).read_unaligned();
											v470 = (v469 as u32);
											v471 = (fp as u64).wrapping_add(25348);
											v472 = (((v471 as u64)) as *const u32).read_unaligned();
											if ((v470 < v472)) {
												v479 = (((v464 as u64)) as *const u32).read_unaligned();
												v480 = (((v458 as u64)) as *const i16).read_unaligned();
												v482 = v479.wrapping_add(((v480 as u32)));
												v485 = v12.wrapping_add((((v482 as u64)).wrapping_mul(40u64)));
												v486 = (fp as u64).wrapping_add(28160);
												core::ptr::copy((v485 as u64) as *const u8, (v486 as u64) as *mut u8, 40);
												v488 = (fp as u64).wrapping_add(28192);
												v489 = (((v488 as u64)) as *const u32).read_unaligned();
												if ((v489 == 0u32)) {
													(v476, v477) = (false, v482);
													break 'b34;
												} else {
													v494 = (fp as u64).wrapping_add(28164);
													v495 = (((v494 as u64)) as *const i16).read_unaligned();
													if ((((v495 as i32)) < (0i64 as i32))) {
														(v476, v477) = (false, v482);
														break 'b34;
													} else {
														v500 = (fp as u64).wrapping_add(28166);
														v501 = (((v500 as u64)) as *const i16).read_unaligned();
														if ((((v501 as i32)) < (0i64 as i32))) {
															(v476, v477) = (false, v482);
															break 'b34;
														} else {
															v506 = (fp as u64).wrapping_add(28176);
															v507 = (((v506 as u64)) as *const i32).read_unaligned();
															v508 = (fp as u64).wrapping_add(28188);
															v509 = (((v508 as u64)) as *const i32).read_unaligned();
															if ((v507.wrapping_add(v509) == (0i64 as i32))) {
																(v476, v477) = (false, v482);
																break 'b34;
															} else {
																v514 = (fp as u64).wrapping_add(28168);
																v515 = (((v514 as u64)) as *const i32).read_unaligned();
																v516 = (fp as u64).wrapping_add(28180);
																v517 = (((v516 as u64)) as *const i32).read_unaligned();
																if ((v515.wrapping_add(v517) == (0i64 as i32))) {
																	(v476, v477) = (false, v482);
																	break 'b34;
																} else {
																	v522 = (fp as u64).wrapping_add(28172);
																	v523 = (((v522 as u64)) as *const i32).read_unaligned();
																	v524 = (fp as u64).wrapping_add(28184);
																	v525 = (((v524 as u64)) as *const i32).read_unaligned();
																	if ((v523.wrapping_add(v525) == (0i64 as i32))) {
																		(v476, v477) = (false, v482);
																		break 'b34;
																	} else {
																		(v476, v477) = (true, v482);
																		break 'b34;
																	}
																}
															}
														}
													}
												}
											} else {
												(v476, v477) = (false, 0u32);
												break 'b34;
											}
										} else {
											(v476, v477) = (false, 0u32);
											break 'b34;
										}
									} else {
										(v476, v477) = (false, 0u32);
										break 'b34;
									}
								}
								if v476 {
									v531 = (v170 as u64);
									v532 = v531.wrapping_mul(4u64);
									(((v26.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(v477);
									(((v27.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(0u32);
									v537 = v28.wrapping_add(v531);
									(((v537 as u64)) as *mut u8).write_unaligned(((v454 as u8)));
									(((v29.wrapping_add(v531) as u64)) as *mut u8).write_unaligned(0u8);
									v542 = v170.wrapping_add(1u32);
									(v218, v219, v220, v221, v222) = (v542, v171, v172, v173, v174);
									break 'b27;
								} else {
									v544 = v174.wrapping_add(1u32);
									v545 = (((v107 as u64)) as *const u32).read_unaligned();
									v546 = v545.wrapping_add(v174);
									v547 = (fp as u64).wrapping_add(21268);
									v548 = (((v547 as u64)) as *const i32).read_unaligned();
									v550 = (((v548 as f32)) * f32::from_bits(813694976u32));
									v551 = (fp as u64).wrapping_add(21272);
									v552 = (((v551 as u64)) as *const i32).read_unaligned();
									v554 = (((v552 as f32)) * f32::from_bits(813694976u32));
									v555 = (v550 + v554);
									v556 = v546.wrapping_mul(2u32);
									v559 = v17.wrapping_add((((v556 as u64)).wrapping_mul(4u64)));
									(((v559 as u64)) as *mut f32).write_unaligned(((v550 / v555)));
									v565 = v17.wrapping_add((((v556.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v565 as u64)) as *mut f32).write_unaligned(((v554 / v555)));
									v571 = v16.wrapping_add((((v448 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v571 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v218, v219, v220, v221, v222) = (v170, v171, v172, v173, v544);
									break 'b27;
								}
							} else {
								(v218, v219, v220, v221, v222) = (v175, v171, v172, v173, v174);
								break 'b27;
							}
						}
					}
					'b49: {
						v223 = any(&v6);
						if v223 {
							if ((v218 > 0u32)) {
								(v170, v171, v172, v173, v174) = (v218, v219, v220, v221, v222);
								continue 'l16;
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					(((v87.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v221);
					return;
				}
			}
		}
	}
}

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id45709f67da45e71(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u32;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v96: u32;
	let mut v101: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: bool;
	let mut v145: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u16;
	let mut v147: u32;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: u16;
	let mut v158: u16;
	let mut v159: u32;
	let mut v163: u64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v191: u32;
	let mut v194: u64;
	let mut v195: i32;
	let mut v196: bool;
	let mut v203: R<1>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v216: u64;
	let mut v219: u16;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: u32;
	let mut v234: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v225: i32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v569: u32;
	let mut v258: R<1>;
	let mut v256: R<1>;
	let mut v575: u32;
	let mut v259: f32;
	let mut v260: i16;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v530: R<1>;
	let mut v531: u32;
	let mut v532: u32;
	let mut v533: u32;
	let mut v537: R<1>;
	let mut v524: u32;
	let mut v577: u32;
	let mut v580: u32;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v526: u16;
	let mut v587: u32;
	let mut v585: u32;
	let mut v581: u32;
	let mut v318: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v548: R<2>;
	let mut v551: u32;
	let mut v552: R<1>;
	let mut v545: u32;
	let mut v588: u32;
	let mut v590: bool;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v359: bool;
	let mut v559: bool;
	let mut v598: bool;
	let mut v593: u32;
	let mut v595: u32;
	let mut v596: bool;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v599: bool;
	let mut v324: u32;
	let mut v342: R<2>;
	let mut v346: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v381: R<1>;
	let mut v611: u64;
	let mut v402: R<1>;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v454: R<2>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v474: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v622: u32;
	let mut v392: u32;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v431: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v625: i16;
	let mut v626: u32;
	let mut v627: u32;
	let mut v643: u32;
	let mut v644: u32;
	let mut v409: u32;
	let mut v434: u32;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v629: i32;
	let mut v634: R<1>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v645: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v922: u64;
	let mut v436: u64;
	let mut v437: R<2>;
	let mut v439: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v868: bool;
	let mut v928: u32;
	let mut v926: u32;
	let mut v444: u32;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v675: R<2>;
	let mut v677: R<1>;
	let mut v678: R<2>;
	let mut v681: R<2>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<2>;
	let mut v693: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v703: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v656: u32;
	let mut v658: R<1>;
	let mut v659: u32;
	let mut v660: u32;
	let mut v661: u32;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v748: u32;
	let mut v749: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v755: R<2>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<2>;
	let mut v763: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v882: R<1>;
	let mut v883: R<2>;
	let mut v871: u32;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v943: R<1>;
	let mut v945: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v729: bool;
	let mut v785: R<2>;
	let mut v775: u32;
	let mut v776: u32;
	let mut v779: i16;
	let mut v891: R<1>;
	let mut v896: bool;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v736: R<1>;
	let mut v737: R<2>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v794: bool;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v797: R<2>;
	let mut v904: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v911: R<1>;
	let mut v809: R<2>;
	let mut v814: bool;
	let mut v822: R<1>;
	let mut v825: R<2>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: u32;
	let mut v831: R<1>;
	let mut v834: R<1>;
	let mut v839: R<2>;
	let mut v840: R<1>;
	let mut v843: R<2>;
	let mut v848: R<2>;
	let mut v850: R<1>;
	let mut v853: R<2>;
	let mut v854: R<1>;
	let mut v858: R<1>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as u64);
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v38 = R([vdupq_n_u32(0); 1]);
		v39 = (cx.tg as u64).wrapping_add(32);
		v61 = (((v9 as u64)) as *const u32).read_unaligned();
		v63 = (((v9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v9.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v9.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v9.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v9.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v75 = (((v9.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v30 != 0)) {
			v78 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v82 = (((v30.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v78 >= v82)) {
				return;
			} else {
				v87 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v92 = (((v30.wrapping_add((((v31.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v87 >= v92)) {
					return;
				} else {
					v96 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v101 = (((v30.wrapping_add((((v31.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v96 >= v101)) {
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
	v106 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v107 = iota(cx.lid0);
	v108 = and_r(v107, splat(0xffff));
	if ((v106 >= v61)) {
		return;
	} else {
		'b16: {
			v112 = (v106 as u64);
			v113 = v112.wrapping_mul(28u64);
			v114 = v10.wrapping_add(v113);
			v115 = v13.wrapping_add(v113);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v118 = (((v116 as u16)) as u32);
			if ((v118 != 0u32)) {
				v122 = (((v115.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v122 != 0u32)) {
					v128 = ceq_r(v108, splat(0u32 as u32));
					v129 = any(&v128);
					if v129 {
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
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
			v132 = (v118 == 0u32);
			if v132 {
				v145 = 1u32;
				break 'b21;
			} else {
				v141 = (((v115.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v143 = (((v141 as u16)) as u32);
				v145 = v143;
				break 'b21;
			}
		}
		v146 = (v145 as u16);
		v147 = (v146 as u32);
		if ((v147 == 0u32)) {
			v152 = ceq_r(v108, splat(0u32 as u32));
			v153 = any(&v152);
			if v153 {
				(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v156 = (((v114.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v158 = (((v114.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v159 = v106.wrapping_mul(v71);
				v163 = v14.wrapping_add((((v159.wrapping_mul(v67) as u64)).wrapping_mul(32u64)));
				v164 = (v159 as u64);
				v166 = v16.wrapping_add(v164.wrapping_mul(4u64));
				v168 = v21.wrapping_add(v164.wrapping_mul(8u64));
				v169 = v22.wrapping_add(v164);
				v173 = v23.wrapping_add((((v106.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v174 = v164.wrapping_mul(2u64);
				v175 = v24.wrapping_add(v174);
				v176 = v25.wrapping_add(v174);
				v177 = v108;
				v179 = ceq_r(v177, splat(0u32 as u32));
				v180 = any(&v179);
				if v180 {
					'b31: {
						if v132 {
							(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v203 = { let b = bits(&v179); let x = (v147 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					(((v39.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v203)[last(&v179)] as u32));
					v206 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v179, 8);
					{ let i = words1(iota(0)); stj_u32(v179, v203, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v209 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v179, splat(v147 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v216 = v20.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v179) & 15] as *const u8, (v216 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v191 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v194 = v17.wrapping_add((((v191 as u64)).wrapping_mul(40u64)));
				v195 = (v146 as i32);
				v196 = ((0i64 as i32) < v195);
				if v196 {
					(v219, v220, v221, v222, v223, v224) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v225 = (v219 as i32);
							v228 = and_r(add_r(splat(v225 as u32), v108), splat(0xffff));
							v229 = v228;
							v231 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v229.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r])) }]);
							v232 = any(&v231);
							if v232 {
								'b45: {
									if v132 {
										v258 = splat(1u32 as u32);
										break 'b45;
									} else {
										v256 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v166 as u64))) as *const u32, v228.0[r], v231.0[r]) }]);
										v258 = v256;
										break 'b45;
									}
								}
								'b61: {
									v259 = f32::from_bits(2139095040u32 as u32);
									v260 = ((-1i64 as i32) as i16);
									v261 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v231, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v231, 8);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v265 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v267 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v231, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v231, 8);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v275 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = cne_r(v258, splat(0u32 as u32));
									v279 = and_r(v231, v278);
									v280 = any(&v279);
									if v280 {
										'b70: {
											if v280 {
												v318 = (v156 as u32);
												if ((0u32 < v318)) {
													(v289, v290, v291) = (0u32, splat(v259.to_bits()), splat((-1i64 as i32) as u32));
													'l76: loop {
														v296 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v229, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
														v299 = add64(v296, splat64((((v289 as u64)).wrapping_mul(32u64)) as u64));
														v301 = lda_i16(add64(v299, splat64(6u64 as u64)), v279);
														v304 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v305 = and_r(v279, v304);
														v306 = bic_r(v279, v305);
														v307 = lda_u32(v299, v306);
														v309 = R([{ let r = 0usize; vfcmpltq_f32_bits(v307.0[r], v290.0[r]) }]);
														v310 = and_r(v306, v309);
														v311 = bsl_r(v310, v307, v290);
														v313 = bsl_r(v310, splat(((v289 as i32)) as u32), v291);
														if v280 {
															v324 = v289.wrapping_add(1u32);
															if v280 {
																if ((v324 < v318)) {
																	(v289, v290, v291) = (v324, v311, v313);
																	continue 'l76;
																} else {
																	(v315, v316) = (v313, v311);
																	break 'b70;
																}
															} else {
																(v315, v316) = (v313, v311);
																break 'b70;
															}
														} else {
															(v315, v316) = (v313, v311);
															break 'b70;
														}
													}
												} else {
													(v315, v316) = (splat((-1i64 as i32) as u32), splat(v259.to_bits()));
													break 'b70;
												}
											} else {
												(v315, v316) = (splat((-1i64 as i32) as u32), splat(v259.to_bits()));
												break 'b70;
											}
										}
										if v280 {
											v333 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v315.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v334 = and_r(v279, v333);
											v335 = any(&v334);
											if v335 {
												v342 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v229, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
												v346 = add64(v342, mul64(cat_w(v315, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v348 = lda_i16(add64(v346, splat64(4u64 as u64)), v334);
												v349 = bsl_r(v334, v348, splat(v260 as i32 as u32));
												v351 = lda_i16(add64(v346, splat64(6u64 as u64)), v334);
												v352 = bsl_r(v334, v351, splat(v260 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v346, splat64(8u64 as u64))), &v334, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v346, splat64(20u64 as u64))), &v334, 12);
												(v284, v285, v286, v287) = (v315, v349, v316, v352);
												break 'b61;
											} else {
												(v284, v285, v286, v287) = (v315, splat(v260 as i32 as u32), v316, splat(v260 as i32 as u32));
												break 'b61;
											}
										} else {
											(v284, v285, v286, v287) = (v315, splat(v260 as i32 as u32), v316, splat(v260 as i32 as u32));
											break 'b61;
										}
									} else {
										(v284, v285, v286, v287) = (splat((-1i64 as i32) as u32), splat(v260 as i32 as u32), splat(v259.to_bits()), splat(v260 as i32 as u32));
										break 'b61;
									}
								}
								if v232 {
									'b88: {
										v359 = (v75 != 0u32);
										if v359 {
											v363 = bsl_r(v231, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v284.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v359 { u32::MAX } else { 0 }));
											v366 = v363;
											break 'b88;
										} else {
											v366 = splat(if v359 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									'b103: {
										v367 = v366;
										v368 = and_r(v231, v367);
										v372 = lda_u32(add64(splat64(v12 as u64), mul64(sx64(v285), splat64(4u64 as u64))), v368);
										v375 = and_r(v366, ceq_r(v372, splat(2u32 as u32)));
										v376 = and_r(v231, v375);
										v377 = any(&v376);
										if v377 {
											'b107: {
												if v377 {
													if ((0u32 < v69)) {
														(v383, v384, v385, v386) = (v376, 0u32, splat(0u32 as u32), v38);
														'l112: loop {
															v392 = (((base_on(&v383, (v11.wrapping_add((((v106.wrapping_mul(v69).wrapping_add(v384) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v395 = ceq_r(splat(v392 as u32), v284);
															v396 = and_r(v383, v395);
															v397 = bsl_r(v396, splat(v384 as u32), v385);
															v398 = orr_r(v386, v396);
															v399 = bic_r(v383, v398);
															v400 = any(&v399);
															if v400 {
																v409 = v384.wrapping_add(1u32);
																if v400 {
																	if ((v409 < v69)) {
																		(v383, v384, v385, v386) = (v399, v409, v397, v398);
																		continue 'l112;
																	} else {
																		v402 = v397;
																		break 'b107;
																	}
																} else {
																	v402 = v397;
																	break 'b107;
																}
															} else {
																v402 = v397;
																break 'b107;
															}
														}
													} else {
														v402 = splat(0u32 as u32);
														break 'b107;
													}
												} else {
													v402 = splat(0u32 as u32);
													break 'b107;
												}
											}
											if v377 {
												v418 = { let b = bits(&v376); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v419 = bsl_r(v376, v418, splat(4294967295u32 as u32));
												v424 = mul_r(add_r(mul_r(add_r(splat(v159 as u32), v228), splat(v69 as u32)), v402), splat(16u32 as u32));
												v427 = add64(splat64(v15 as u64), mul64(cat_w(v424, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v428 = mul_r(v419, splat(16u32 as u32));
												v431 = add64(splat64(v18 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v377 {
													v434 = 0u32;
													'l132: loop {
														v436 = ((v434 as u64)).wrapping_mul(4u64);
														v437 = add64(v431, splat64(v436 as u64));
														v439 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v436 as u64))) as *const u32, v424.0[r], v376.0[r]) }]);
														{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v439, v428, v376); for r in 0..1 { scatter_u32((0u64.wrapping_add((v18 as u64)).wrapping_add((v436 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
														if v377 {
															v444 = v434.wrapping_add(1u32);
															if v377 {
																if ((v444 < 16u32)) {
																	v434 = v444;
																	continue 'l132;
																} else {
																	v381 = v419;
																	break 'b103;
																}
															} else {
																v381 = v419;
																break 'b103;
															}
														} else {
															v381 = v419;
															break 'b103;
														}
													}
												} else {
													v381 = v419;
													break 'b103;
												}
											} else {
												v381 = splat(4294967295u32 as u32);
												break 'b103;
											}
										} else {
											v381 = splat(4294967295u32 as u32);
											break 'b103;
										}
									}
									if v232 {
										v454 = add64(splat64(v194 as u64), mul64(cat_w(v228, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										{ let i = words1(v228); stj_u32(v231, v286, |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v228); stj_u16(v231, v285, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v228); stj_u16(v231, v287, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v194 as u64)).wrapping_add(8u64), v228, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v231, 12);
										cpy(at(0u64.wrapping_add((v194 as u64)).wrapping_add(20u64), v228, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v231, 12);
										{ let i = words1(v228); stj_u32(v231, v258, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v228); stj_u32(v231, v381, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v468 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v231, 4);
										{ let i = words1(iota(0)); stj_u16(v231, splat(v260 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v471 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words1(iota(0)); stj_u16(v231, splat(v260 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v474 = add_r(splat(v191 as u32), v228);
										cpy(at(0u64.wrapping_add((v19 as u64)), v474, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v231, 4);
										v480 = ceq_r(v285, splat((-1i64 as i32) as u32));
										v481 = v480;
										v482 = bic_r(v231, v481);
										v483 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v484 = ceq_r(v483, splat((0i64 as i32) as u32));
										v485 = v484;
										v486 = bic_r(v482, v485);
										v487 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v489 = orr_r(v484, ceq_r(v487, splat((0i64 as i32) as u32)));
										v490 = v489;
										v491 = and_r(v482, v490);
										v492 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v493 = ceq_r(v492, splat((0i64 as i32) as u32));
										v494 = v493;
										v495 = bic_r(v491, v494);
										v496 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v500 = orr_r(v480, and_r(v489, orr_r(v493, ceq_r(v496, splat((0i64 as i32) as u32)))));
										v501 = bsl_r(v231, v500, splat(if false { u32::MAX } else { 0 }));
										if ((v225 == (0i64 as i32))) {
											v505 = bsl_r(v231, v258, v220);
											v506 = bsl_r(v231, v500, v221);
											v508 = ceq_r(v501, R([vdupq_n_u32(0); 1]));
											v509 = and_r(v231, v508);
											v510 = any(&v509);
											if v510 {
												v513 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v514 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v515 = { let (_a, _b) = (v513, v514); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
												v517 = bsl_r(v509, v515, v222);
												v518 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v519 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v521 = bsl_r(v509, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v518.0[r]), vreinterpretq_s32_u32(v519.0[r])) }]), v223);
												(v245, v246, v247, v248, v249) = (v501, v505, v506, v517, v521);
												break 'b42;
											} else {
												(v245, v246, v247, v248, v249) = (v501, v505, v506, v222, v223);
												break 'b42;
											}
										} else {
											(v245, v246, v247, v248, v249) = (v501, v220, v221, v222, v223);
											break 'b42;
										}
									} else {
										(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
										break 'b42;
									}
								} else {
									(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
									break 'b42;
								}
							} else {
								(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
								break 'b42;
							}
						}
						'b55: {
							if ((v73 != 0u32)) {
								'b64: {
									v530 = v245;
									v531 = bits(&v530) as u32;
									v532 = (v531.count_ones() as u32);
									v533 = bits(&v530) as u32;
									v537 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v533 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
									if v232 {
										'b73: {
											v540 = and_r(v231, v530);
											v541 = bic_r(v231, v530);
											v542 = any(&v540);
											if v542 {
												v548 = add64(splat64(v169 as u64), cat_w(v228, R([vdupq_n_u32(0); 1])));
												{ let i = words1(v228); stj_u8(v540, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v551 = v224.wrapping_add(0u32);
												v552 = add_r(splat(v551 as u32), v537);
												{ let i = words1(v552); stj_u16(v540, v228, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v559 = any(&v541);
										if v559 {
											{ let i = words1(v228); stj_u8(v541, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v545 = v224.wrapping_add(v532);
								v524 = v545;
								break 'b55;
							} else {
								v524 = v224;
								break 'b55;
							}
						}
						v526 = (v225.wrapping_add((16i64 as i32)) as u16);
						if ((((v526 as i32)) < v195)) {
							(v219, v220, v221, v222, v223, v224) = (v526, v246, v247, v248, v249, v524);
							continue 'l34;
						} else {
							(v234, v235, v236, v237, v238) = (v524, v247, v246, v248, v249);
							break 'b35;
						}
					}
				} else {
					(v234, v235, v236, v237, v238) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v73 == 0u32)) {
				return;
			} else {
				'b48: {
					v569 = v147.wrapping_sub(v234);
					if ((v569 == 0u32)) {
						v575 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v569 > v234)) {
								v577 = v569.wrapping_sub(v234);
								v580 = v577;
								break 'b58;
							} else {
								v580 = 0u32;
								break 'b58;
							}
						}
						v581 = v147.wrapping_add(v580);
						v575 = v581;
						break 'b48;
					}
				}
				'b67: {
					if v132 {
						v587 = 0u32;
						break 'b67;
					} else {
						v585 = (((v115.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v587 = v585;
						break 'b67;
					}
				}
				'b83: {
					v588 = v587.wrapping_add(v147);
					v590 = (v575 > ((v158 as u32)));
					if v590 {
						v598 = v590;
						break 'b83;
					} else {
						v593 = v588.wrapping_add(v575);
						v595 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v596 = (v593 > v595);
						v598 = v596;
						break 'b83;
					}
				}
				v599 = v598;
				if v599 {
					if v180 {
						(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b104: {
						if v180 {
							v611 = v173.wrapping_add(0u64);
							(((v173.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v611 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b119: {
						if ((v569 > 0u32)) {
							'b127: {
								if v196 {
									(v625, v626, v627) = ((0i64 as i16), 0u32, 0u32);
									'l126: loop {
										'b144: {
											v629 = (((v625 as u16)) as i32);
											v634 = and_r(R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v629 as u32), v108), splat(0xffff)).0[r])))) }]), splat(0xffff));
											v635 = cat_w(v634, R([vdupq_n_u32(0); 1]));
											v637 = add64(splat64(v168 as u64), mul64(v635, splat64(8u64 as u64)));
											v638 = v634;
											v640 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v638.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r])) }]);
											v641 = any(&v640);
											if v641 {
												if ((v629 == (0i64 as i32))) {
													'b163: {
														v668 = bsl_r(v640, v235, splat(if true { u32::MAX } else { 0 }));
														v669 = v668;
														v670 = and_r(v640, v669);
														v671 = bic_r(v640, v669);
														v672 = any(&v670);
														if v672 {
															{ let i = words1(v634); stj_u32(v670, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v634); stj_u32(v670, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b163;
														} else {
															break 'b163;
														}
													}
													v720 = bsl_r(v671, v236, splat((0i64 as i32) as u32));
													v721 = bsl_r(v671, v237, splat(0u32 as u32));
													v722 = bsl_r(v671, v238, splat(if false { u32::MAX } else { 0 }));
													(v652, v653, v654, v655) = (v721, v668, v722, v720);
													break 'b144;
												} else {
													'b164: {
														v675 = add64(splat64(v194 as u64), mul64(v635, splat64(40u64 as u64)));
														v677 = ld_i16((0u64.wrapping_add((v194 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v640, v634), 40);
														v678 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v194 as u64)).wrapping_add(8u64), v634, 40), &v640, 12);
														v681 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v194 as u64)).wrapping_add(20u64), v634, 40), &v640, 12);
														v685 = ceq_r(v677, splat((-1i64 as i32) as u32));
														v686 = v685;
														v687 = bic_r(v640, v686);
														v688 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v689 = ceq_r(v688, splat((0i64 as i32) as u32));
														v690 = v689;
														v691 = bic_r(v687, v690);
														v692 = fla((fp as u64).wrapping_add(33028), 12);
														v693 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v695 = orr_r(v689, ceq_r(v693, splat((0i64 as i32) as u32)));
														v696 = v695;
														v697 = and_r(v687, v696);
														v698 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v699 = ceq_r(v698, splat((0i64 as i32) as u32));
														v700 = v699;
														v701 = bic_r(v697, v700);
														v702 = fla((fp as u64).wrapping_add(33540), 12);
														v703 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v708 = bsl_r(v640, orr_r(v685, and_r(v695, orr_r(v699, ceq_r(v703, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v709 = v708;
														v710 = and_r(v640, v709);
														v711 = bic_r(v640, v709);
														v712 = any(&v710);
														if v712 {
															{ let i = words1(v634); stj_u32(v710, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v634); stj_u32(v710, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b164;
														} else {
															break 'b164;
														}
													}
													v729 = any(&v711);
													if v729 {
														v732 = ld_u32((0u64.wrapping_add((v194 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v711, v634), 40);
														v734 = bsl_r(v711, v732, splat((0i64 as i32) as u32));
														v735 = fla((fp as u64).wrapping_add(33032), 12);
														v736 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v737 = fla((fp as u64).wrapping_add(33544), 12);
														v738 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v739 = { let (_a, _b) = (v736, v738); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
														v741 = bsl_r(v711, v739, splat(0u32 as u32));
														v742 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v743 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v745 = bsl_r(v711, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v742.0[r]), vreinterpretq_s32_u32(v743.0[r])) }]), splat(if false { u32::MAX } else { 0 }));
														(v652, v653, v654, v655) = (v741, v708, v745, v734);
														break 'b144;
													} else {
														(v652, v653, v654, v655) = (splat(0u32 as u32), v708, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b144;
													}
												}
											} else {
												(v652, v653, v654, v655) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b144;
											}
										}
										'b167: {
											v656 = { let mut _a = v652.0[0]; for _r in 1..1 { _a = vaddq_u32(_a, v652.0[_r]); } vaddvq_u32(_a) };
											v658 = ceq_r(v653, R([vdupq_n_u32(0); 1]));
											v659 = bits(&v658) as u32;
											v660 = (v659.count_ones() as u32);
											v661 = bits(&v658) as u32;
											v665 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v661 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
											v666 = any(&v658);
											if v666 {
												'b173: {
													v748 = v626.wrapping_add(0u32);
													v749 = add_r(splat(v748 as u32), v665);
													v751 = clt_r(v749, splat(v234 as u32));
													v752 = and_r(v658, v751);
													v753 = bic_r(v658, v751);
													v755 = mul64(cat_w(v749, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v757 = ld_u16(base_on(&v752, 0u64.wrapping_add((v29 as u64))), ix_on(v752, v749), 2);
													v758 = v757;
													v761 = bsl_r(v753, add_r(splat(v147 as u32), sub_r(v749, splat(v234 as u32))), v758);
													v762 = add64(splat64(v175 as u64), v755);
													v763 = and_r(v761, splat(0xffff));
													{ let i = words1(v749); stj_u16(v658, v763, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v749); stj_u16(v658, v634, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v767 = add_r(splat(1u32 as u32), v749);
													v769 = clt_r(v767, splat(255u32 as u32));
													v770 = and_r(v658, v769);
													v771 = bic_r(v658, v769);
													v772 = any(&v770);
													if v772 {
														v785 = add64(splat64(v169 as u64), cat_w(v761, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v761); stj_u8(v770, and_r(v767, splat(0xff)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v767); stj_u16(v770, v763, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v794 = any(&v771);
													if v794 {
														v797 = add64(splat64(v169 as u64), cat_w(v761, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v761); stj_u8(v771, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v803 = ceq_r(v654, R([vdupq_n_u32(0); 1]));
													v804 = and_r(v658, v803);
													v805 = bic_r(v658, v803);
													v806 = any(&v804);
													if v806 {
														{ let i = words1(v634); stj_u32(v804, v638, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v809 = add64(v637, splat64(4u64 as u64));
														{ let i = words1(v634); stj_u32(v804, v761, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v814 = any(&v805);
													if v814 {
														{ let i = words1(v634); stj_u32(v805, v761, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v634); stj_u32(v805, v638, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												v822 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v658, v634), 8);
												v825 = add64(splat64(v166 as u64), mul64(sx64(v822), splat64(4u64 as u64)));
												v826 = v655;
												v828 = ceq_r(v826, splat(0u32 as u32));
												v829 = bic_r(v658, v828);
												v830 = ((-1i64 as i32) as u32);
												v831 = R([{ let r = 0usize; vclzq_u32(v826.0[r]) }]);
												v834 = bsl_r(v829, sub_r(splat(31u32 as u32), v831), splat(v830 as u32));
												sta_u32(v825, v658, add_r(v826, R([{ let r = 0usize; vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31)))) }])));
												v839 = add64(v637, splat64(4u64 as u64));
												v840 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												v843 = add64(splat64(v166 as u64), mul64(sx64(v840), splat64(4u64 as u64)));
												sta_u32(v843, v658, add_r(v826, R([{ let r = 0usize; vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31)))) }])));
												v848 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v658, 4);
												v850 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v658, v634), 8);
												{ let i = words1(iota(0)); stj_u16(v658, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v850.0[r])))) }]), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v853 = fla((fp as u64).wrapping_add(35586), 4);
												v854 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												{ let i = words1(iota(0)); stj_u16(v658, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v854.0[r])))) }]), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v858 = add_r(splat(v191 as u32), v634);
												cpy(at(0u64.wrapping_add((v19 as u64)), v858, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v658, 4);
												break 'b167;
											} else {
												break 'b167;
											}
										}
										v775 = v627.wrapping_add(v656);
										v776 = v626.wrapping_add(v660);
										v779 = (((v629.wrapping_add((16i64 as i32)) as u16)) as i16);
										if ((((((v779 as u16)) as i32)) < v195)) {
											(v625, v626, v627) = (v779, v776, v775);
											continue 'l126;
										} else {
											(v643, v644) = (v776, v775);
											break 'b127;
										}
									}
								} else {
									(v643, v644) = (0u32, 0u32);
									break 'b127;
								}
							}
							v645 = add_r(splat(v643 as u32), v177);
							(v866, v867) = (v8, v645);
							'l135: loop {
								'b158: {
									v868 = any(&v866);
									if v868 {
										v874 = clt_r(v867, splat(v234 as u32));
										v875 = and_r(v866, v874);
										v876 = any(&v875);
										if v876 {
											v882 = ld_u16((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v875, v867), 2);
											v883 = cat_w(v882, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v882); stj_u8(v875, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(0u32 as u32), v882, v875); for r in 0..1 { scatter_u32((0u64.wrapping_add((v166 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
											if v876 {
												v891 = add_r(v867, splat(16u32 as u32));
												(v866, v867) = (v875, v891);
												continue 'l135;
											} else {
												break 'b158;
											}
										} else {
											break 'b158;
										}
									} else {
										break 'b158;
									}
								}
								v871 = 255u32.min(v575.checked_div(2u32).unwrap_or(0));
								(v894, v895) = (v8, v645);
								'l170: loop {
									v896 = any(&v894);
									if v896 {
										v899 = clt_r(v895, splat(v871 as u32));
										v900 = and_r(v894, v899);
										v901 = any(&v900);
										if v901 {
											v904 = add_r(v895, splat(1u32 as u32));
											{ let i = words1(v904); stj_u16(v900, splat(0u16 as u32), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v901 {
												v911 = add_r(v895, splat(16u32 as u32));
												(v894, v895) = (v900, v911);
												continue 'l170;
											} else {
												v622 = v644;
												break 'b119;
											}
										} else {
											v622 = v644;
											break 'b119;
										}
									} else {
										v622 = v644;
										break 'b119;
									}
								}
							}
						} else {
							v622 = 0u32;
							break 'b119;
						}
					}
					if v180 {
						'b147: {
							(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v147);
							(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v575);
							(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v622);
							(((v115.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v191);
							v922 = v115.wrapping_add(12u64);
							if v132 {
								v928 = 0u32;
								break 'b147;
							} else {
								v926 = (((v922 as u64)) as *const u32).read_unaligned();
								v928 = v926;
								break 'b147;
							}
						}
						(((v922 as u64)) as *mut u32).write_unaligned(v928.wrapping_add(v147));
						(((v115 as u64)) as *mut u32).write_unaligned(v118.wrapping_add(1u32));
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v569);
						if ((v575 > 0u32)) {
							{ let b = bits(&v179); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v575 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v147 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v569 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `copyContinuationBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8b836385d470ff4(cx: Cx) {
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
	let mut v10: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u32).read_unaligned();
		v21 = (((v1 as u64)) as *const u32).read_unaligned();
		v23 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v30 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v34 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 >= v34)) {
				return;
			} else {
				v39 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v44 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 >= v44)) {
					return;
				} else {
					v48 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v53 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 >= v53)) {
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
	v58 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v59 >= v21)) {
		return;
	} else {
		v65 = v2.wrapping_add((((v59 as u64)).wrapping_mul(28u64)));
		v67 = (((v65.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v67 == 0u32)) {
			return;
		} else {
			'b18: {
				v72 = (((v65.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v72 != 1u32)) {
					v75 = (((v65 as u64)) as *const u32).read_unaligned();
					if ((v75 >= v27)) {
						return;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v82 = clt_r(v58, splat(v23 as u32));
			v83 = any(&v82);
			v84 = bic_r(v0, v82);
			v85 = any(&v84);
			if v85 {
				'b25: {
					if v83 {
						v88 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
						v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
						v91 = add64(splat64(v6 as u64), v90);
						cpy(at(0u64.wrapping_add((v6 as u64)), v88, 2), at(0u64.wrapping_add((v3 as u64)), v88, 2), &v82, 2);
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v97 = clt_r(v58, splat(v67 as u32));
				v98 = any(&v97);
				if v98 {
					v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
					v103 = mul64(v102, splat64(12u64 as u64));
					v104 = add64(splat64(v7 as u64), v103);
					cpy(at(0u64.wrapping_add((v7 as u64)), v101, 12), at(0u64.wrapping_add((v4 as u64)), v101, 12), &v97, 12);
					v107 = mul64(v102, splat64(4u64 as u64));
					v108 = add64(splat64(v8 as u64), v107);
					cpy(at(0u64.wrapping_add((v8 as u64)), v101, 4), at(0u64.wrapping_add((v5 as u64)), v101, 4), &v97, 4);
					return;
				} else {
					return;
				}
			} else {
				v128 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
				v130 = mul64(cat_w(v128, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
				v131 = add64(splat64(v6 as u64), v130);
				cpy(at(0u64.wrapping_add((v6 as u64)), v128, 2), at(0u64.wrapping_add((v3 as u64)), v128, 2), &v0, 2);
				v135 = clt_r(v58, splat(v67 as u32));
				v136 = any(&v135);
				if v136 {
					v114 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v115 = cat_w(v114, R([vdupq_n_u32(0); 1]));
					v116 = mul64(v115, splat64(12u64 as u64));
					v117 = add64(splat64(v7 as u64), v116);
					cpy(at(0u64.wrapping_add((v7 as u64)), v114, 12), at(0u64.wrapping_add((v4 as u64)), v114, 12), &v135, 12);
					v120 = mul64(v115, splat64(4u64 as u64));
					v121 = add64(splat64(v8 as u64), v120);
					cpy(at(0u64.wrapping_add((v8 as u64)), v114, 4), at(0u64.wrapping_add((v5 as u64)), v114, 4), &v135, 4);
					return;
				} else {
					return;
				}
			}
		}
	}
}

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbe0eda11e8d4e36(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<1>;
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
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v41: R<1>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v332: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v507: bool;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v735: R<1>;
	let mut v740: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: u32;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v516: R<2>;
	let mut v518: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: f32;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v370: R<1>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: u64;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v473: R<1>;
	let mut v475: R<1>;
	let mut v479: R<2>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: u32;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v412: R<1>;
	let mut v493: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: f32;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v425: R<2>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v435: R<1>;
	let mut v441: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v420: R<1>;
	let mut v444: u32;
	let mut v545: R<1>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v550: u64;
	let mut v552: R<2>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v718: R<2>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v563: R<1>;
	let mut v567: R<1>;
	let mut v572: R<1>;
	let mut v577: R<1>;
	let mut v582: R<1>;
	let mut v586: R<1>;
	let mut v633: R<1>;
	let mut v588: R<1>;
	let mut v592: R<1>;
	let mut v597: R<1>;
	let mut v602: R<1>;
	let mut v607: R<1>;
	let mut v612: R<1>;
	let mut v617: R<1>;
	let mut v622: R<1>;
	let mut v627: R<1>;
	let mut v631: R<1>;
	let mut v732: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v683: u32;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v651: R<1>;
	let mut v664: R<2>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v674: R<1>;
	let mut v680: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v659: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	'b5: {
		v20 = R([vdupq_n_u32(u32::MAX); 1]);
		v21 = (*cx.argv.add(0) as u64);
		v22 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v41 = R([vdupq_n_u32(0); 1]);
		v64 = false;
		v66 = (((v21 as u64)) as *const u32).read_unaligned();
		v68 = (((v21.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v21.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
	v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v104 = iota(cx.lid0);
	v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v106 = and_r(v104, splat(0xffff));
	v109 = v103.wrapping_mul(((((v105 as u16)) as u32)));
	v111 = add_r(splat(v109 as u32), v106);
	v113 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v114 = v66.checked_div(v68).unwrap_or(0);
	v115 = { let w0 = words1(v111); let w1 = words1(splat(v114 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
	v117 = sub_r(v111, mul_r(v115, splat(v114 as u32)));
	v118 = cge_r(v111, splat(v66 as u32));
	v121 = orr_r(v118, cge_r(v117, splat(v113 as u32)));
	v122 = bic_r(v20, v121);
	v123 = any(&v122);
	if v123 {
		'b14: {
			v126 = add_r(mul_r(v117, splat(v68 as u32)), v115);
			v127 = (v70 <= 8u32);
			if ((0u32 < v70)) {
				v132 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(0u64), v117);
				v135 = v132;
				break 'b14;
			} else {
				v135 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v70)) {
				v139 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(32u64), v117);
				v142 = v139;
				break 'b17;
			} else {
				v142 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v70)) {
				v146 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(64u64), v117);
				v149 = v146;
				break 'b20;
			} else {
				v149 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v70)) {
				v153 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(96u64), v117);
				v156 = v153;
				break 'b23;
			} else {
				v156 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v70)) {
				v160 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(128u64), v117);
				v163 = v160;
				break 'b26;
			} else {
				v163 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v70)) {
				v167 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(160u64), v117);
				v170 = v167;
				break 'b29;
			} else {
				v170 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v70)) {
				v174 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(192u64), v117);
				v177 = v174;
				break 'b32;
			} else {
				v177 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v70)) {
				v181 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(224u64), v117);
				v184 = v181;
				break 'b35;
			} else {
				v184 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v127 {
				v194 = bsl_r(v122, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v135, v142), v149), v156), v163), v170), v177), v184), splat(256u32 as u32)), splat(if v127 { u32::MAX } else { 0 }));
				v197 = v194;
				break 'b38;
			} else {
				v197 = splat(if v127 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b43: {
			v198 = v197;
			v199 = and_r(v122, v198);
			v200 = bic_r(v122, v198);
			v202 = orr_r(v135, R([{ let r = 0usize; vshlq_u32(v142.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
			v204 = orr_r(v202, R([{ let r = 0usize; vshlq_u32(v149.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
			v207 = bsl_r(v199, orr_r(v204, R([{ let r = 0usize; vshlq_u32(v156.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
			v209 = orr_r(v163, R([{ let r = 0usize; vshlq_u32(v170.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
			v211 = orr_r(v209, R([{ let r = 0usize; vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
			v214 = bsl_r(v199, orr_r(v211, R([{ let r = 0usize; vshlq_u32(v184.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
			v215 = any(&v200);
			if v215 {
				v219 = bsl_r(v200, orr_r(v135, R([{ let r = 0usize; vshlq_u32(v142.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v222 = bsl_r(v200, orr_r(v149, R([{ let r = 0usize; vshlq_u32(v156.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v225 = bsl_r(v200, orr_r(v163, R([{ let r = 0usize; vshlq_u32(v170.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v228 = bsl_r(v200, orr_r(v177, R([{ let r = 0usize; vshlq_u32(v184.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				if ((!v127)) {
					'b48: {
						if ((8u32 < v70)) {
							v255 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(256u64), v117);
							v258 = v255;
							break 'b48;
						} else {
							v258 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v70)) {
							v262 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(288u64), v117);
							v265 = v262;
							break 'b57;
						} else {
							v265 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b70: {
						if ((10u32 < v70)) {
							v269 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(320u64), v117);
							v272 = v269;
							break 'b70;
						} else {
							v272 = splat(0u32 as u32);
							break 'b70;
						}
					}
					'b83: {
						if ((11u32 < v70)) {
							v276 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(352u64), v117);
							v279 = v276;
							break 'b83;
						} else {
							v279 = splat(0u32 as u32);
							break 'b83;
						}
					}
					'b102: {
						if ((12u32 < v70)) {
							v283 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(384u64), v117);
							v286 = v283;
							break 'b102;
						} else {
							v286 = splat(0u32 as u32);
							break 'b102;
						}
					}
					'b122: {
						if ((13u32 < v70)) {
							v290 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(416u64), v117);
							v293 = v290;
							break 'b122;
						} else {
							v293 = splat(0u32 as u32);
							break 'b122;
						}
					}
					'b134: {
						if ((14u32 < v70)) {
							v297 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(448u64), v117);
							v300 = v297;
							break 'b134;
						} else {
							v300 = splat(0u32 as u32);
							break 'b134;
						}
					}
					'b142: {
						if ((15u32 < v70)) {
							v304 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(480u64), v117);
							v307 = v304;
							break 'b142;
						} else {
							v307 = splat(0u32 as u32);
							break 'b142;
						}
					}
					v310 = bsl_r(v200, orr_r(v258, R([{ let r = 0usize; vshlq_u32(v265.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v313 = bsl_r(v200, orr_r(v272, R([{ let r = 0usize; vshlq_u32(v279.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v316 = bsl_r(v200, orr_r(v286, R([{ let r = 0usize; vshlq_u32(v293.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v319 = bsl_r(v200, orr_r(v300, R([{ let r = 0usize; vshlq_u32(v307.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					(v232, v233, v234, v235, v236, v237, v238, v239) = (v219, v222, v225, v228, v310, v313, v316, v319);
					break 'b43;
				} else {
					(v232, v233, v234, v235, v236, v237, v238, v239) = (v219, v222, v225, v228, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b43;
				}
			} else {
				(v232, v233, v234, v235, v236, v237, v238, v239) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b43;
			}
		}
		'b50: {
			v243 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v115.0[r], v122.0[r]) }]);
			v244 = add_r(v115, splat(1u32 as u32));
			v248 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v244.0[r], v122.0[r]) }]);
			v249 = any(&v199);
			if v249 {
				(v326, v327, v328, v329, v330, v331) = (v199, v243, v41, splat(if v64 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l49: loop {
					v332 = any(&v326);
					if v332 {
						v335 = clt_r(v327, v248);
						v336 = and_r(v326, v335);
						v337 = any(&v336);
						if v337 {
							'b73: {
								v341 = mul64(cat_w(v327, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v343 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v327.0[r], v336.0[r]) }]);
								if v337 {
									if ((0u32 < v72)) {
										(v346, v347, v348, v349, v350) = (v336, v343, v41, v329, 0u32);
										'l78: loop {
											'b96: {
												v352 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v347.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v353 = and_r(v346, v352);
												v354 = orr_r(v348, v353);
												v355 = bic_r(v346, v354);
												v356 = bic_r(v355, v121);
												v357 = any(&v356);
												if v357 {
													'b105: {
														v370 = mul_r(v347, splat(2u32 as u32));
														v372 = mul64(cat_w(v370, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v374 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v356, v370), 8);
														v375 = v27.wrapping_add(8u64);
														v377 = ld_u64((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v356, v370), 8);
														v378 = lo::<1, 2>(v374);
														v380 = lo::<1, 2>(shr64(v374, (32u64 as u32) % 64));
														v381 = and_r(v378, splat(65535u32 as u32));
														v382 = R([{ let r = 0usize; vshlq_u32(v378.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														v384 = clt_r(v381, splat(4u32 as u32));
														v385 = bic_r(v356, v384);
														v386 = bsl_r(v385, v214, v207);
														v390 = and_r(R([{ let r = 0usize; vshlq_u32(v386.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v381, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
														v392 = ceq_r(v382, splat(1u32 as u32));
														v393 = and_r(v356, v392);
														v394 = bic_r(v356, v392);
														v396 = bsl_r(v393, clt_r(v390, v380), v349);
														v397 = any(&v394);
														if v397 {
															v404 = ceq_r(v382, splat(0u32 as u32));
															v405 = and_r(v394, v404);
															v406 = bic_r(v394, v404);
															v408 = bsl_r(v405, ceq_r(v390, v380), v396);
															v409 = any(&v406);
															if v409 {
																v425 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v380, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v427 = and_r(v390, splat(0xffff));
																v428 = clt_r(v427, splat(512u32 as u32));
																v429 = v428;
																v430 = and_r(v406, v429);
																v435 = lda_u32(add64(v425, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v427.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v430);
																v441 = bsl_r(v406, and_r(v428, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v435.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v427, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v408);
																v412 = v441;
																break 'b105;
															} else {
																v412 = v408;
																break 'b105;
															}
														} else {
															v412 = v396;
															break 'b105;
														}
													}
													v413 = v412;
													v414 = bic_r(v356, v413);
													v415 = lo::<1, 2>(v377);
													v420 = bsl_r(v356, bsl_r(v414, (lo::<1, 2>(shr64(v377, (32u64 as u32) % 64))), v415), v347);
													(v400, v401) = (v420, v412);
													break 'b96;
												} else {
													(v400, v401) = (v347, v349);
													break 'b96;
												}
											}
											if v357 {
												v444 = v350.wrapping_add(1u32);
												if v357 {
													if ((v444 < v72)) {
														(v346, v347, v348, v349, v350) = (v356, v400, v354, v401, v444);
														continue 'l78;
													} else {
														(v359, v360) = (v400, v401);
														break 'b73;
													}
												} else {
													(v359, v360) = (v400, v401);
													break 'b73;
												}
											} else {
												(v359, v360) = (v400, v401);
												break 'b73;
											}
										}
									} else {
										(v359, v360) = (v343, v329);
										break 'b73;
									}
								} else {
									(v359, v360) = (v343, v329);
									break 'b73;
								}
							}
							'b88: {
								v361 = bic_r(v336, v121);
								v362 = any(&v361);
								if v362 {
									v453 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v359.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v454 = and_r(v361, v453);
									v455 = f32::from_bits(2143289344u32 as u32);
									v456 = bsl_r(v454, splat(v455.to_bits()), v330);
									v457 = bsl_r(v454, splat(v455.to_bits()), v331);
									v458 = orr_r(v328, v454);
									v459 = bic_r(v361, v458);
									v460 = bic_r(v459, v121);
									v461 = any(&v460);
									if v461 {
										v473 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v359, splat((1i64 as i32) as u32)));
										v475 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v327.0[r], v460.0[r]) }]);
										v479 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v460, v473), 8);
										v482 = ((lo::<1, 2>(v479)));
										v483 = R([{ let r = 0usize; vfmaq_f32_bits(v475.0[r], v482.0[r], v457.0[r]) }]);
										v484 = bsl_r(v460, v483, v457);
										v488 = ((lo::<1, 2>(shr64(v479, (32u64 as u32) % 64))));
										v489 = R([{ let r = 0usize; vfmaq_f32_bits(v475.0[r], v488.0[r], v456.0[r]) }]);
										v490 = bsl_r(v460, v489, v456);
										(v464, v465, v466) = (v458, v490, v484);
										break 'b88;
									} else {
										(v464, v465, v466) = (v458, v456, v457);
										break 'b88;
									}
								} else {
									(v464, v465, v466) = (v328, v330, v331);
									break 'b88;
								}
							}
							v467 = bic_r(v336, v464);
							v468 = bic_r(v467, v121);
							v469 = any(&v468);
							if v469 {
								v493 = add_r(v327, splat(1u32 as u32));
								(v326, v327, v328, v329, v330, v331) = (v468, v493, v464, v360, v465, v466);
								continue 'l49;
							} else {
								(v323, v324) = (v465, v466);
								break 'b50;
							}
						} else {
							(v323, v324) = (v330, v331);
							break 'b50;
						}
					} else {
						(v323, v324) = (v330, v331);
						break 'b50;
					}
				}
			} else {
				(v323, v324) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b50;
			}
		}
		'b61: {
			if v215 {
				(v501, v502, v503, v504, v505, v506) = (v200, v243, v41, splat(if v64 { u32::MAX } else { 0 }), v323, v324);
				'l60: loop {
					v507 = any(&v501);
					if v507 {
						v510 = clt_r(v502, v248);
						v511 = and_r(v501, v510);
						v512 = any(&v511);
						if v512 {
							'b91: {
								v516 = mul64(cat_w(v502, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v518 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v502.0[r], v511.0[r]) }]);
								if v512 {
									if ((0u32 < v72)) {
										(v521, v522, v523, v524, v525) = (v511, v518, v41, v504, 0u32);
										'l99: loop {
											'b119: {
												v527 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v522.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v528 = and_r(v521, v527);
												v529 = orr_r(v523, v528);
												v530 = bic_r(v521, v529);
												v531 = bic_r(v530, v121);
												v532 = any(&v531);
												if v532 {
													'b125: {
														v545 = mul_r(v522, splat(2u32 as u32));
														v547 = mul64(cat_w(v545, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v549 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v531, v545), 8);
														v550 = v27.wrapping_add(8u64);
														v552 = ld_u64((0u64.wrapping_add((v550 as u64))) as *const u8, ix_on(v531, v545), 8);
														v553 = lo::<1, 2>(v549);
														v555 = lo::<1, 2>(shr64(v549, (32u64 as u32) % 64));
														v556 = and_r(v553, splat(65535u32 as u32));
														v557 = R([{ let r = 0usize; vshlq_u32(v553.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														if v127 {
															v563 = R([{ let r = 0usize; vshlq_u32(v556.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v567 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v563, splat(0u32 as u32)), splat(1))), v232);
															v572 = orr_r(v567, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v563, splat(1u32 as u32)), splat(1))), v233));
															v577 = orr_r(v572, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v563, splat(2u32 as u32)), splat(1))), v234));
															v582 = orr_r(v577, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v563, splat(3u32 as u32)), splat(1))), v235));
															v586 = and_r(R([{ let r = 0usize; vshlq_u32(v582.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v556, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v633 = v586;
															break 'b125;
														} else {
															v588 = R([{ let r = 0usize; vshlq_u32(v556.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v592 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v588, splat(0u32 as u32)), splat(1))), v232);
															v597 = orr_r(v592, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v588, splat(1u32 as u32)), splat(1))), v233));
															v602 = orr_r(v597, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v588, splat(2u32 as u32)), splat(1))), v234));
															v607 = orr_r(v602, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v588, splat(3u32 as u32)), splat(1))), v235));
															v612 = orr_r(v607, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v588, splat(4u32 as u32)), splat(1))), v236));
															v617 = orr_r(v612, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v588, splat(5u32 as u32)), splat(1))), v237));
															v622 = orr_r(v617, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v588, splat(6u32 as u32)), splat(1))), v238));
															v627 = orr_r(v622, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v588, splat(7u32 as u32)), splat(1))), v239));
															v631 = and_r(R([{ let r = 0usize; vshlq_u32(v627.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v556, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v633 = v631;
															break 'b125;
														}
													}
													'b137: {
														v635 = ceq_r(v557, splat(1u32 as u32));
														v636 = and_r(v531, v635);
														v637 = bic_r(v531, v635);
														v639 = bsl_r(v636, clt_r(v633, v555), v524);
														v640 = any(&v637);
														if v640 {
															v643 = ceq_r(v557, splat(0u32 as u32));
															v644 = and_r(v637, v643);
															v645 = bic_r(v637, v643);
															v647 = bsl_r(v644, ceq_r(v633, v555), v639);
															v648 = any(&v645);
															if v648 {
																v664 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v555, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v666 = and_r(v633, splat(0xffff));
																v667 = clt_r(v666, splat(512u32 as u32));
																v668 = v667;
																v669 = and_r(v645, v668);
																v674 = lda_u32(add64(v664, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v666.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v669);
																v680 = bsl_r(v645, and_r(v667, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v674.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v666, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v647);
																v651 = v680;
																break 'b137;
															} else {
																v651 = v647;
																break 'b137;
															}
														} else {
															v651 = v639;
															break 'b137;
														}
													}
													v652 = v651;
													v653 = bic_r(v531, v652);
													v654 = lo::<1, 2>(v552);
													v659 = bsl_r(v531, bsl_r(v653, (lo::<1, 2>(shr64(v552, (32u64 as u32) % 64))), v654), v522);
													(v560, v561) = (v659, v651);
													break 'b119;
												} else {
													(v560, v561) = (v522, v524);
													break 'b119;
												}
											}
											if v532 {
												v683 = v525.wrapping_add(1u32);
												if v532 {
													if ((v683 < v72)) {
														(v521, v522, v523, v524, v525) = (v531, v560, v529, v561, v683);
														continue 'l99;
													} else {
														(v534, v535) = (v560, v561);
														break 'b91;
													}
												} else {
													(v534, v535) = (v560, v561);
													break 'b91;
												}
											} else {
												(v534, v535) = (v560, v561);
												break 'b91;
											}
										}
									} else {
										(v534, v535) = (v518, v504);
										break 'b91;
									}
								} else {
									(v534, v535) = (v518, v504);
									break 'b91;
								}
							}
							'b112: {
								v536 = bic_r(v511, v121);
								v537 = any(&v536);
								if v537 {
									v692 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v534.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v693 = and_r(v536, v692);
									v694 = f32::from_bits(2143289344u32 as u32);
									v695 = bsl_r(v693, splat(v694.to_bits()), v505);
									v696 = bsl_r(v693, splat(v694.to_bits()), v506);
									v697 = orr_r(v503, v693);
									v698 = bic_r(v536, v697);
									v699 = bic_r(v698, v121);
									v700 = any(&v699);
									if v700 {
										v712 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v534, splat((1i64 as i32) as u32)));
										v714 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v502.0[r], v699.0[r]) }]);
										v718 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v699, v712), 8);
										v721 = ((lo::<1, 2>(v718)));
										v722 = R([{ let r = 0usize; vfmaq_f32_bits(v714.0[r], v721.0[r], v696.0[r]) }]);
										v723 = bsl_r(v699, v722, v696);
										v727 = ((lo::<1, 2>(shr64(v718, (32u64 as u32) % 64))));
										v728 = R([{ let r = 0usize; vfmaq_f32_bits(v714.0[r], v727.0[r], v695.0[r]) }]);
										v729 = bsl_r(v699, v728, v695);
										(v703, v704, v705) = (v697, v729, v723);
										break 'b112;
									} else {
										(v703, v704, v705) = (v697, v695, v696);
										break 'b112;
									}
								} else {
									(v703, v704, v705) = (v503, v505, v506);
									break 'b112;
								}
							}
							v706 = bic_r(v511, v703);
							v707 = bic_r(v706, v121);
							v708 = any(&v707);
							if v708 {
								v732 = add_r(v502, splat(1u32 as u32));
								(v501, v502, v503, v504, v505, v506) = (v707, v732, v703, v535, v704, v705);
								continue 'l60;
							} else {
								(v498, v499) = (v705, v704);
								break 'b61;
							}
						} else {
							(v498, v499) = (v506, v505);
							break 'b61;
						}
					} else {
						(v498, v499) = (v506, v505);
						break 'b61;
					}
				}
			} else {
				(v498, v499) = (v324, v323);
				break 'b61;
			}
		}
		if v123 {
			v735 = mul_r(splat(2u32 as u32), v126);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v498, v735, v122); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v740 = add_r(v735, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v499, v740, v122); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}


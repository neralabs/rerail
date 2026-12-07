//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i722bb0850bead98f(cx: Cx) {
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

/// `predictValuesForestKernel`'s region 1 (Split(515, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73957478fec86ff9(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<1>;
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v525: R<1>;
	let mut v530: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v539: u32;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v559: R<1>;
	let mut v564: R<1>;
	let mut v544: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v575: u32;
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v19 = (st.add(16) as *const R<1>).read_unaligned();
	v73 = (st.add(80) as *const u32).read_unaligned();
	v110 = (st.add(96) as *const u32).read_unaligned();
	v112 = (st.add(112) as *const R<1>).read_unaligned();
	v113 = (st.add(176) as *const R<1>).read_unaligned();
	v121 = (st.add(240) as *const R<1>).read_unaligned();
	v126 = (st.add(304) as *const R<1>).read_unaligned();
	v128 = (st.add(368) as *const R<1>).read_unaligned();
	v129 = (st.add(432) as *const bool).read_unaligned();
	v135 = (st.add(448) as *const R<1>).read_unaligned();
	v136 = (st.add(512) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v129 {
			v525 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v135, v525, v128); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v530 = add_r(v525, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v136, v530, v128); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v521 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v522 = and_r(v19, v521);
		v523 = any(&v522);
		if v523 {
			'b11: {
				if v523 {
					if ((0u32 < v73)) {
						(v539, v540, v541) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v544 = mul_r(splat(2u32 as u32), add_r(splat(v539.wrapping_mul(v110) as u32), v112));
							v548 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v544.0[r], v522.0[r]) }]);
							v549 = R([{ let r = 0usize; vfaddq_f32_bits(v540.0[r], v548.0[r]) }]);
							v550 = add_r(v544, splat(1u32 as u32));
							v554 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v550.0[r], v522.0[r]) }]);
							v555 = R([{ let r = 0usize; vfaddq_f32_bits(v541.0[r], v554.0[r]) }]);
							if v523 {
								v575 = v539.wrapping_add(1u32);
								if v523 {
									if ((v575 < v73)) {
										(v539, v540, v541) = (v575, v549, v555);
										continue 'l12;
									} else {
										(v557, v558) = (v549, v555);
										break 'b11;
									}
								} else {
									(v557, v558) = (v549, v555);
									break 'b11;
								}
							} else {
								(v557, v558) = (v549, v555);
								break 'b11;
							}
						}
					} else {
						(v557, v558) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v557, v558) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v559 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v557, v559, v522); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v564 = add_r(v559, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v558, v564, v522); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(635, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8157193f923096f9(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v13: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v644: R<1>;
	let mut v649: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v658: u32;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v678: R<1>;
	let mut v683: R<1>;
	let mut v663: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v694: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(576) as *const u32).read_unaligned();
	v105 = (st.add(592) as *const u32).read_unaligned();
	v107 = (st.add(608) as *const R<1>).read_unaligned();
	v108 = (st.add(672) as *const R<1>).read_unaligned();
	v116 = (st.add(736) as *const R<1>).read_unaligned();
	v117 = (st.add(800) as *const R<1>).read_unaligned();
	v118 = (st.add(864) as *const R<1>).read_unaligned();
	v119 = (st.add(928) as *const bool).read_unaligned();
	v125 = (st.add(944) as *const R<1>).read_unaligned();
	v126 = (st.add(1008) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v644 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v125, v644, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v649 = add_r(v644, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v126, v649, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v641 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v642 = any(&v641);
		if v642 {
			'b11: {
				if v642 {
					if ((0u32 < v66)) {
						(v658, v659, v660) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v663 = mul_r(splat(2u32 as u32), add_r(splat(v658.wrapping_mul(v105) as u32), v107));
							v667 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v663.0[r], v641.0[r]) }]);
							v668 = R([{ let r = 0usize; vfaddq_f32_bits(v659.0[r], v667.0[r]) }]);
							v669 = add_r(v663, splat(1u32 as u32));
							v673 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v669.0[r], v641.0[r]) }]);
							v674 = R([{ let r = 0usize; vfaddq_f32_bits(v660.0[r], v673.0[r]) }]);
							if v642 {
								v694 = v658.wrapping_add(1u32);
								if v642 {
									if ((v694 < v66)) {
										(v658, v659, v660) = (v694, v668, v674);
										continue 'l12;
									} else {
										(v676, v677) = (v668, v674);
										break 'b11;
									}
								} else {
									(v676, v677) = (v668, v674);
									break 'b11;
								}
							} else {
								(v676, v677) = (v668, v674);
								break 'b11;
							}
						}
					} else {
						(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v678 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v676, v678, v641); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v683 = add_r(v678, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v677, v683, v641); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `clearBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e45130bb51adb92(cx: Cx, k: R<1>) {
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
																				cpy(at(0u64.wrapping_add((v193 as u64)), v220, 12), [(v127 as u64); 16], &v223, 12);
																				break 'b68;
																			} else {
																				break 'b68;
																			}
																		}
																		if v188 {
																			v235 = v218.wrapping_add(16u32);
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

/// `rootWeightsBatchKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a64263ad7d565ab(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ia551b1e1f83d8bab(cx, st),
		1 => i1f7069562e62460c(cx, st),
		_ => 4294967295,
	}
}

/// `fixupBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d64e0ba25d2c5e2(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: u32;
	let mut v132: u64;
	let mut v134: u16;
	let mut v135: u32;
	let mut v137: u16;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<2>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<1>;
	let mut v160: i32;
	let mut v161: i32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: i32;
	let mut v168: i32;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: i32;
	let mut v175: i32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v212: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v234: u32;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = and_r(v1, v104);
					v106 = bic_r(v1, v105);
					v107 = any(&v106);
					if v107 {
						v109 = v77.wrapping_mul(v30);
						v113 = v8.wrapping_add((((v109.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v114 = (v109 as u64);
						v116 = v9.wrapping_add(v114.wrapping_mul(12u64));
						v120 = v10.wrapping_add((((v109.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v121 = v114.wrapping_mul(2u64);
						v122 = v5.wrapping_add(v121);
						v123 = v6.wrapping_add(v121);
						v124 = R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
						v125 = R([{ let r = 0usize; vshlq_u32(v124.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
						v127 = R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v124, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))) }]);
						if v107 {
							if ((v64 < v96)) {
								v130 = v64;
								'l27: loop {
									'b30: {
										v132 = ((v130 as u64)).wrapping_mul(2u64);
										v134 = (((v122.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v135 = (v134 as u32);
										v137 = (((v123.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v138 = (v137 as u32);
										v140 = ceq_r(v63, splat(0u32 as u32));
										v141 = and_r(v106, v140);
										v142 = any(&v141);
										if v142 {
											v150 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v116.wrapping_add((((v134 as u64)).wrapping_mul(12u64))) as u64); 16], &v141, 12);
											v157 = v116.wrapping_add((((v137 as u64)).wrapping_mul(12u64)));
											v158 = v157.wrapping_add(0u64);
											v159 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v160 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v161 = (((v158 as u64)) as *const i32).read_unaligned();
											(((v158 as u64)) as *mut i32).write_unaligned(v161.wrapping_sub(v160));
											v164 = v157.wrapping_add(4u64);
											v165 = fla((fp as u64).wrapping_add(14852), 12);
											v166 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v167 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v168 = (((v164 as u64)) as *const i32).read_unaligned();
											(((v164 as u64)) as *mut i32).write_unaligned(v168.wrapping_sub(v167));
											v171 = v157.wrapping_add(8u64);
											v172 = fla((fp as u64).wrapping_add(14856), 12);
											v173 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v174 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v175 = (((v171 as u64)) as *const i32).read_unaligned();
											(((v171 as u64)) as *mut i32).write_unaligned(v175.wrapping_sub(v174));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v180 = v135.wrapping_mul(v32);
										v181 = add_r(splat(v180 as u32), v125);
										v185 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v120 as u64))) as *const u32, v181.0[r], v106.0[r]) }]);
										v188 = ceq_r(and_r(v185, v127), splat(0u32 as u32));
										v189 = and_r(v106, v188);
										v190 = bic_r(v106, v189);
										v191 = bic_r(v190, v105);
										v192 = any(&v191);
										if v192 {
											v194 = fla((fp as u64).wrapping_add(14848), 12);
											v196 = add_r(splat(v135.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v113 as u64)), v196, 12), &v191, 12);
											v201 = fla((fp as u64).wrapping_add(14856), 12);
											v202 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v204 = cne_r(v202, splat((0i64 as i32) as u32));
											v205 = and_r(v191, v204);
											v206 = any(&v205);
											if v206 {
												v212 = v113.wrapping_add((((v138.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v215 = add64(splat64(v212 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
												v216 = add64(v215, splat64(0u64 as u64));
												v217 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v218 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v218, v217), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v221 = add64(v215, splat64(4u64 as u64));
												v222 = fla((fp as u64).wrapping_add(14852), 12);
												v223 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v224 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v224, v223), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v227 = add64(v215, splat64(8u64 as u64));
												v228 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v229 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v229, v228), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v107 {
										v234 = v130.wrapping_add(v76);
										if v107 {
											if ((v234 < v96)) {
												v130 = v234;
												continue 'l27;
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

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia551b1e1f83d8bab(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v18 = (((v2 as u64)) as *const u32).read_unaligned();
		v20 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v22 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0)) {
			v29 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v33 = (((v8.wrapping_add((((v9 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v29 >= v33)) {
				return 4294967295;
			} else {
				v38 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v43 = (((v8.wrapping_add((((v9.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v38 >= v43)) {
					return 4294967295;
				} else {
					v47 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v52 = (((v8.wrapping_add((((v9.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 >= v52)) {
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
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v58 = iota(cx.lid0);
	v59 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if ((v57 >= v18)) {
		return 4294967295;
	} else {
		v67 = v3.wrapping_add((((v57.wrapping_mul(v20.wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		v71 = v4.wrapping_add((((v57.wrapping_mul(v22) as u64)).wrapping_mul(4u64)));
		v72 = v57.wrapping_mul(v26);
		v76 = v5.wrapping_add((((v72.wrapping_mul(v24) as u64)).wrapping_mul(12u64)));
		v79 = v6.wrapping_add((((v72 as u64)).wrapping_mul(12u64)));
		v81 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v85 = (((v67.wrapping_add((((v81 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v86 = add_r(splat(v85 as u32), v58);
		(v88, v89, v90, v91, v92) = (v1, v86, splat((0i64 as i32) as u32), splat((0i64 as i32) as u32), splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v93 = any(&v88);
				if v93 {
					v106 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v108 = clt_r(v89, splat(v106 as u32));
					v109 = and_r(v88, v108);
					v110 = any(&v109);
					if v110 {
						v115 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
						v117 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v109, v89), 12);
						v119 = bsl_r(v109, add_r(v90, v117), v90);
						v121 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v109, v89), 12);
						v123 = bsl_r(v109, add_r(v91, v121), v91);
						v125 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v109, v89), 12);
						v127 = bsl_r(v109, add_r(v92, v125), v92);
						if v110 {
							v130 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v109, v130, v119, v123, v127);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v119, v123, v127);
							break 'b17;
						}
					} else {
						(v95, v96, v97) = (v90, v91, v92);
						break 'b17;
					}
				} else {
					(v95, v96, v97) = (v90, v91, v92);
					break 'b17;
				}
			}
			'b22: {
				v99 = cne_r(v95, splat((0i64 as i32) as u32));
				v100 = any(&v99);
				if v100 {
					{ let mut b = bits(&v99); if b != 0 { let a = [(v79.wrapping_add(0u64) as u64); 16]; let xs = words1(v95);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let mut b = bits(&v138); if b != 0 { let a = [(v79.wrapping_add(4u64) as u64); 16]; let xs = words1(v96);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let mut b = bits(&v146); if b != 0 { let a = [(v79.wrapping_add(8u64) as u64); 16]; let xs = words1(v97);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(96) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `decompressRowsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib217aff0ce0495f7(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v27: f32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v34: u32;
	let mut v36: u16;
	let mut v38: u16;
	let mut v40: u32;
	let mut v42: i32;
	let mut v44: f32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v49: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v77: R<1>;
	let mut v67: u32;
	let mut v72: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v86: u32;
	let mut v89: i32;
	let mut v91: i32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v102: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v106: u32;
	let mut v111: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v115: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v122: u64;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v189: R<2>;
	let mut v187: R<2>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v244: R<1>;
	let mut v250: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v237: R<1>;
	let mut v239: f32;
	let mut v251: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v261: R<2>;
	let mut v265: R<1>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as u64);
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v27 = 0.0f32;
		v32 = 0u32;
		v33 = false;
		v34 = (((v8 as u64)) as *const u32).read_unaligned();
		v36 = (((v8.wrapping_add(4u64) as u64)) as *const u16).read_unaligned();
		v38 = (((v8.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
		v40 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v8.wrapping_add(12u64) as u64)) as *const i32).read_unaligned();
		v44 = (((v8.wrapping_add(16u64) as u64)) as *const f32).read_unaligned();
		v46 = (((v8.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v47 = (v13 != 0);
		if v47 {
			v49 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v53 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v49 >= v53)) {
				return;
			} else {
				v58 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v63 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v58 >= v63)) {
					return;
				} else {
					v67 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v72 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v67 >= v72)) {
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
		v77 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v47 {
			v82 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v84 = v82.wrapping_mul(v83);
			v88 = v84;
			break 'b12;
		} else {
			v86 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v88 = v86;
			break 'b12;
		}
	}
	'b15: {
		v89 = (v36 as i32);
		v91 = v89.wrapping_add(((v38 as i32)));
		v93 = (v91.wrapping_add((1i64 as i32)) as u32);
		if ((v93 >= 64u32)) {
			v96 = ((-1i64 as i32) as u64);
			v102 = v96;
			break 'b15;
		} else {
			v100 = 1u64.wrapping_shl(((v93 as u64)) as u32).wrapping_sub(1u64);
			v102 = v100;
			break 'b15;
		}
	}
	'b18: {
		v103 = (v38 as u32);
		if ((v103 >= 32u32)) {
			v106 = ((-1i64 as i32) as u32);
			v111 = v106;
			break 'b18;
		} else {
			v109 = 1u32.wrapping_shl(v103 as u32).wrapping_sub(1u32);
			v111 = v109;
			break 'b18;
		}
	}
	'b21: {
		v112 = (v36 as u32);
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v120 = v115;
			break 'b21;
		} else {
			v118 = 1u32.wrapping_shl(v112 as u32).wrapping_sub(1u32);
			v120 = v118;
			break 'b21;
		}
	}
	v122 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v124, v125, v126, v127, v128, v129, v130, v131) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v132 = any(&v124);
		if v132 {
			v135 = clt_r(v125, splat(v40 as u32));
			v136 = and_r(v124, v135);
			v137 = any(&v136);
			if v137 {
				'b29: {
					v140 = (v93 as i64);
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 1])));
					v144 = lo::<1, 2>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<1, 2>(sub64(v142, cat_w(R([{ let r = 0usize; vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
						v158 = sub_r(splat(v93 as u32), v157);
						v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
						v164 = shrv64(v162, and_r(lo::<1, 2>(cat_w(v148, R([vdupq_n_u32(0); 1]))), splat(63)));
						v166 = cgt_r(v158, splat(0u32 as u32));
						v167 = and_r(v152, v166);
						v168 = add_r(v144, splat(1u32 as u32));
						v172 = ld_u64(base_on(&v167, 0u64.wrapping_add((v9 as u64))), ix_on(v167, v168), 8);
						v178 = bsl_w(v152, and_r(bsl_w(v167, orr_r(v164, shlv64(v172, and_r(lo::<1, 2>(cat_w(v157, R([vdupq_n_u32(0); 1]))), splat(63)))), v164), splat64(v102 as u64)), splat64(0u64 as u64));
						v181 = v178;
						break 'b29;
					} else {
						v181 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v103 == 0u32)) {
						v184 = cat_w(v125, R([vdupq_n_u32(0); 1]));
						v189 = v184;
						break 'b32;
					} else {
						v187 = and_r(v181, splat64(((v111 as u64)) as u64));
						v189 = v187;
						break 'b32;
					}
				}
				'b35: {
					v191 = bsl_r(v136, (lo::<1, 2>(v189)), v126);
					v192 = (v38 as u64);
					v193 = shr64(v181, (v192 as u32) % 64);
					v196 = lo::<1, 2>(and_r(v193, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v200 = R([{ let r = 0usize; vfmulq_f32_bits(R([{ let r = 0usize; vcvtq_f32_u32_bits(v196.0[r]) }]).0[r], splat(v44.to_bits()).0[r]) }]);
						v204 = v200;
						break 'b35;
					} else {
						if ((v42 == (2i64 as i32))) {
							v230 = v196;
							v204 = v230;
							break 'b35;
						} else {
							if ((v42 == (1i64 as i32))) {
								v237 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v10 as u64))) as *const u32, v196.0[r], v136.0[r]) }]);
								v204 = v237;
								break 'b35;
							} else {
								v239 = f32::from_bits(2139095040u32 as u32);
								v204 = splat(v239.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v205 = bsl_r(v136, v204, v127);
					v208 = bsl_r(v136, ne64(and_r(v181, splat64(v122 as u64)), splat64(0u64 as u64)), v128);
					v209 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v191; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					{ let v = v205; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					{ let v = and_r(v208, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v216 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v219 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v221 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v223 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v224 = bsl_r(v136, v219, v129);
					v225 = bsl_r(v136, v221, v130);
					v226 = bsl_r(v136, v223, v131);
					if ((v46 != 0u32)) {
						v244 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v224.0[r], v136.0[r]) }]);
						v250 = v244;
						break 'b42;
					} else {
						v246 = v226;
						v247 = bic_r(v136, v246);
						v248 = bsl_r(v247, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v250 = v248;
						break 'b42;
					}
				}
				v251 = mul_r(splat(2u32 as u32), v125);
				v254 = add64(splat64(v12 as u64), mul64(cat_w(v251, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v256 = R([{ let r = 0usize; vfmaq_f32_bits(eor_r(v225, splat(0x8000_0000u32)).0[r], v250.0[r], v225.0[r]) }]);
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v256, v251, v136); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v258 = add_r(v251, splat(1u32 as u32));
				v261 = add64(splat64(v12 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (R([{ let r = 0usize; vfmulq_f32_bits(v225.0[r], v250.0[r]) }]), v258, v136); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				if v137 {
					v265 = add_r(v125, splat(v88 as u32));
					(v124, v125, v126, v127, v128, v129, v130, v131) = (v136, v265, v191, v205, v208, v224, v225, v226);
					continue 'l22;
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
}


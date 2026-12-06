//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i49f88703ad4fa031(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<2>;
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
	let mut v226: u64;
	let mut v227: u32;
	let mut v230: u64;
	let mut v232: u32;
	let mut v236: u32;
	let mut v237: u32;
	let mut v454: u64;
	let mut v455: u64;
	let mut v457: u64;
	let mut v460: u32;
	let mut v462: u64;
	let mut v464: u64;
	let mut v466: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: i32;
	let mut v218: u32;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v243: u64;
	let mut v247: u64;
	let mut v250: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u32;
	let mut v263: u64;
	let mut v265: u64;
	let mut v266: u32;
	let mut v470: u64;
	let mut v471: i16;
	let mut v488: u8;
	let mut v489: u32;
	let mut v270: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v286: u32;
	let mut v289: u32;
	let mut v295: i32;
	let mut v309: i32;
	let mut v297: u64;
	let mut v299: u64;
	let mut v302: u32;
	let mut v305: u8;
	let mut v476: u64;
	let mut v479: u64;
	let mut v481: i16;
	let mut v482: u32;
	let mut v483: u64;
	let mut v484: u32;
	let mut v311: u64;
	let mut v313: u64;
	let mut v315: u32;
	let mut v318: u32;
	let mut v322: u64;
	let mut v323: i32;
	let mut v326: u32;
	let mut v330: u64;
	let mut v331: i32;
	let mut v492: u32;
	let mut v493: i16;
	let mut v495: u32;
	let mut v498: u64;
	let mut v499: u64;
	let mut v501: u64;
	let mut v502: u32;
	let mut v547: u64;
	let mut v548: u64;
	let mut v553: u64;
	let mut v558: u32;
	let mut v560: u32;
	let mut v561: u32;
	let mut v562: u32;
	let mut v563: u64;
	let mut v564: u64;
	let mut v565: i32;
	let mut v569: u64;
	let mut v570: u64;
	let mut v571: i32;
	let mut v575: f32;
	let mut v576: f32;
	let mut v577: f32;
	let mut v578: u32;
	let mut v581: u64;
	let mut v582: f32;
	let mut v588: u64;
	let mut v589: f32;
	let mut v595: u64;
	let mut v334: i16;
	let mut v351: bool;
	let mut v352: u32;
	let mut v526: bool;
	let mut v507: u64;
	let mut v508: i16;
	let mut v339: u64;
	let mut v342: u64;
	let mut v344: i16;
	let mut v345: u32;
	let mut v346: u64;
	let mut v347: u32;
	let mut v527: u8;
	let mut v513: u64;
	let mut v514: i16;
	let mut v354: u32;
	let mut v355: i16;
	let mut v357: u32;
	let mut v360: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v364: u32;
	let mut v406: u64;
	let mut v407: u64;
	let mut v412: u64;
	let mut v417: u32;
	let mut v419: u32;
	let mut v420: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v423: i32;
	let mut v425: f32;
	let mut v426: u64;
	let mut v427: i32;
	let mut v429: f32;
	let mut v430: f32;
	let mut v431: u32;
	let mut v434: u64;
	let mut v440: u64;
	let mut v443: u32;
	let mut v447: u64;
	let mut v519: u64;
	let mut v520: i32;
	let mut v521: u64;
	let mut v522: i32;
	let mut v369: u64;
	let mut v370: i16;
	let mut v530: u64;
	let mut v531: i32;
	let mut v532: u64;
	let mut v533: i32;
	let mut v375: u64;
	let mut v376: i16;
	let mut v538: u64;
	let mut v539: i32;
	let mut v540: u64;
	let mut v541: i32;
	let mut v381: u64;
	let mut v382: i32;
	let mut v383: u64;
	let mut v384: i32;
	let mut v389: u64;
	let mut v390: i32;
	let mut v391: u64;
	let mut v392: i32;
	let mut v397: u64;
	let mut v398: i32;
	let mut v399: u64;
	let mut v400: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 2]);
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
					'b28: {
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
							'b25: {
								v187 = (fp as u64).wrapping_add(20992);
								v188 = (v178 as u64);
								v190 = v12.wrapping_add(v188.wrapping_mul(40u64));
								core::ptr::copy((v190 as u64) as *const u8, (v187 as u64) as *mut u8, 40);
								v192 = (fp as u64).wrapping_add(20996);
								v193 = (((v192 as u64)) as *const i16).read_unaligned();
								v197 = (((v8.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v199 = (((v197 & 65535u32)) as u16);
								v202 = (((v197.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v205 = (((v197.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v206 = (fp as u64).wrapping_add(20998);
								v207 = (((v206 as u64)) as *const i16).read_unaligned();
								v208 = (v207 as u32);
								if ((((v205 as u32)) == 2u32)) {
									'b30: {
										v221 = v111.wrapping_add(v170);
										v222 = (((v109 as u64)) as *const u32).read_unaligned();
										v224 = v222.wrapping_add(v170).wrapping_mul(16u32);
										v225 = (fp as u64).wrapping_add(23808);
										v226 = (fp as u64).wrapping_add(21028);
										v227 = (((v226 as u64)) as *const u32).read_unaligned();
										(((v225 as u64)) as *mut u32).write_unaligned(v227.wrapping_mul(16u32));
										v230 = (fp as u64).wrapping_add(24064);
										(((v230 as u64)) as *mut u32).write_unaligned(0u32);
										v232 = (((v230 as u64)) as *const u32).read_unaligned();
										if ((v232 < 16u32)) {
											'l29: loop {
												v270 = (((v230 as u64)) as *const u32).read_unaligned();
												v274 = v18.wrapping_add((((v224.wrapping_add(v270) as u64)).wrapping_mul(4u64)));
												v275 = (((v225 as u64)) as *const u32).read_unaligned();
												v276 = (((v230 as u64)) as *const u32).read_unaligned();
												v281 = (((v13.wrapping_add((((v275.wrapping_add(v276) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												(((v274 as u64)) as *mut u32).write_unaligned(v281);
												v283 = (((v230 as u64)) as *const u32).read_unaligned();
												(((v230 as u64)) as *mut u32).write_unaligned(v283.wrapping_add(1u32));
												v286 = (((v230 as u64)) as *const u32).read_unaligned();
												if ((v286 < 16u32)) {
													continue 'l29;
												} else {
													break 'b30;
												}
											}
										} else {
											break 'b30;
										}
									}
									v289 = v170.wrapping_add(1u32);
									(v236, v237) = (v221, v289);
									break 'b25;
								} else {
									(v236, v237) = (v208, v170);
									break 'b25;
								}
							}
							'b40: {
								v238 = v171.wrapping_add(1u32);
								v239 = (fp as u64).wrapping_add(23808);
								v240 = (((v83 as u64)) as *const u32).read_unaligned();
								(((v239 as u64)) as *mut u32).write_unaligned(v240.wrapping_add(v171));
								v243 = (fp as u64).wrapping_add(24064);
								(((v243 as u64)) as *mut i32).write_unaligned(((v105.wrapping_add(v171) as i32)));
								v247 = (fp as u64).wrapping_add(24320);
								core::ptr::write_bytes((v247 as u64) as *mut u8, 0, 16);
								(((v247 as u64)) as *mut u16).write_unaligned(v199);
								v250 = (fp as u64).wrapping_add(24322);
								(((v250 as u64)) as *mut u8).write_unaligned(v202);
								v252 = (fp as u64).wrapping_add(24323);
								(((v252 as u64)) as *mut u8).write_unaligned(v205);
								v254 = (fp as u64).wrapping_add(24324);
								(((v254 as u64)) as *mut u32).write_unaligned(v236);
								v256 = (fp as u64).wrapping_add(24328);
								(((v256 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v258 = (fp as u64).wrapping_add(24332);
								(((v258 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v260 = (((v239 as u64)) as *const u32).read_unaligned();
								v263 = v16.wrapping_add((((v260 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v247 as u64) as *const u8, (v263 as u64) as *mut u8, 16);
								v265 = v27.wrapping_add(v176);
								v266 = (((v239 as u64)) as *const u32).read_unaligned();
								(((v265 as u64)) as *mut u32).write_unaligned(v266);
								if ((v169 == 1u32)) {
									v295 = (((v243 as u64)) as *const i32).read_unaligned();
									v309 = v295;
									break 'b40;
								} else {
									v297 = (fp as u64).wrapping_add(24832);
									v299 = (v174.wrapping_sub(1u32) as u64);
									v302 = (((v27.wrapping_add(v299.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									(((v297 as u64)) as *mut u32).write_unaligned(v302);
									v305 = (((v29.wrapping_add(v299) as u64)) as *const u8).read_unaligned();
									if ((((v305 as u32)) == 1u32)) {
										v318 = (((v297 as u64)) as *const u32).read_unaligned();
										v322 = v16.wrapping_add((((v318 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										v323 = (((v243 as u64)) as *const i32).read_unaligned();
										(((v322 as u64)) as *mut i32).write_unaligned(v323);
										v309 = v172;
										break 'b40;
									} else {
										v326 = (((v297 as u64)) as *const u32).read_unaligned();
										v330 = v16.wrapping_add((((v326 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										v331 = (((v243 as u64)) as *const i32).read_unaligned();
										(((v330 as u64)) as *mut i32).write_unaligned(v331);
										v309 = v172;
										break 'b40;
									}
								}
							}
							'b53: {
								(((v182 as u64)) as *mut u8).write_unaligned(1u8);
								v311 = (fp as u64).wrapping_add(24832);
								v313 = v14.wrapping_add(v188.wrapping_mul(4u64));
								core::ptr::copy((v313 as u64) as *const u8, (v311 as u64) as *mut u8, 4);
								v315 = v181.wrapping_add(1u32);
								if ((v315 < v157)) {
									v334 = (((v311 as u64)) as *const i16).read_unaligned();
									if ((((v334 as i32)) >= (0i64 as i32))) {
										v339 = (fp as u64).wrapping_add(25600);
										v342 = v156.wrapping_add((((v315 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v342 as u64) as *const u8, (v339 as u64) as *mut u8, 8);
										v344 = (((v311 as u64)) as *const i16).read_unaligned();
										v345 = (v344 as u32);
										v346 = (fp as u64).wrapping_add(25604);
										v347 = (((v346 as u64)) as *const u32).read_unaligned();
										if ((v345 < v347)) {
											v354 = (((v339 as u64)) as *const u32).read_unaligned();
											v355 = (((v311 as u64)) as *const i16).read_unaligned();
											v357 = v354.wrapping_add(((v355 as u32)));
											v360 = v12.wrapping_add((((v357 as u64)).wrapping_mul(40u64)));
											v361 = (fp as u64).wrapping_add(27648);
											core::ptr::copy((v360 as u64) as *const u8, (v361 as u64) as *mut u8, 40);
											v363 = (fp as u64).wrapping_add(27680);
											v364 = (((v363 as u64)) as *const u32).read_unaligned();
											if ((v364 == 0u32)) {
												(v351, v352) = (false, v357);
												break 'b53;
											} else {
												v369 = (fp as u64).wrapping_add(27652);
												v370 = (((v369 as u64)) as *const i16).read_unaligned();
												if ((((v370 as i32)) < (0i64 as i32))) {
													(v351, v352) = (false, v357);
													break 'b53;
												} else {
													v375 = (fp as u64).wrapping_add(27654);
													v376 = (((v375 as u64)) as *const i16).read_unaligned();
													if ((((v376 as i32)) < (0i64 as i32))) {
														(v351, v352) = (false, v357);
														break 'b53;
													} else {
														v381 = (fp as u64).wrapping_add(27664);
														v382 = (((v381 as u64)) as *const i32).read_unaligned();
														v383 = (fp as u64).wrapping_add(27676);
														v384 = (((v383 as u64)) as *const i32).read_unaligned();
														if ((v382.wrapping_add(v384) == (0i64 as i32))) {
															(v351, v352) = (false, v357);
															break 'b53;
														} else {
															v389 = (fp as u64).wrapping_add(27656);
															v390 = (((v389 as u64)) as *const i32).read_unaligned();
															v391 = (fp as u64).wrapping_add(27668);
															v392 = (((v391 as u64)) as *const i32).read_unaligned();
															if ((v390.wrapping_add(v392) == (0i64 as i32))) {
																(v351, v352) = (false, v357);
																break 'b53;
															} else {
																v397 = (fp as u64).wrapping_add(27660);
																v398 = (((v397 as u64)) as *const i32).read_unaligned();
																v399 = (fp as u64).wrapping_add(27672);
																v400 = (((v399 as u64)) as *const i32).read_unaligned();
																if ((v398.wrapping_add(v400) == (0i64 as i32))) {
																	(v351, v352) = (false, v357);
																	break 'b53;
																} else {
																	(v351, v352) = (true, v357);
																	break 'b53;
																}
															}
														}
													}
												}
											}
										} else {
											(v351, v352) = (false, 0u32);
											break 'b53;
										}
									} else {
										(v351, v352) = (false, 0u32);
										break 'b53;
									}
								} else {
									(v351, v352) = (false, 0u32);
									break 'b53;
								}
							}
							if v351 {
								v406 = (v169 as u64);
								v407 = v406.wrapping_mul(4u64);
								(((v26.wrapping_add(v407) as u64)) as *mut u32).write_unaligned(v352);
								(((v27.wrapping_add(v407) as u64)) as *mut u32).write_unaligned(0u32);
								v412 = v28.wrapping_add(v406);
								(((v412 as u64)) as *mut u8).write_unaligned(((v315 as u8)));
								(((v29.wrapping_add(v406) as u64)) as *mut u8).write_unaligned(0u8);
								v417 = v169.wrapping_add(1u32);
								(v214, v215, v216, v217, v218) = (v417, v237, v238, v309, v173);
								break 'b28;
							} else {
								v419 = v173.wrapping_add(1u32);
								v420 = (((v106 as u64)) as *const u32).read_unaligned();
								v421 = v420.wrapping_add(v173);
								v422 = (fp as u64).wrapping_add(21000);
								v423 = (((v422 as u64)) as *const i32).read_unaligned();
								v425 = (((v423 as f32)) * f32::from_bits(813694976u32));
								v426 = (fp as u64).wrapping_add(21004);
								v427 = (((v426 as u64)) as *const i32).read_unaligned();
								v429 = (((v427 as f32)) * f32::from_bits(813694976u32));
								v430 = (v425 + v429);
								v431 = v421.wrapping_mul(2u32);
								v434 = v17.wrapping_add((((v431 as u64)).wrapping_mul(4u64)));
								(((v434 as u64)) as *mut f32).write_unaligned(((v425 / v430)));
								v440 = v17.wrapping_add((((v431.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v440 as u64)) as *mut f32).write_unaligned(((v429 / v430)));
								v443 = (((v239 as u64)) as *const u32).read_unaligned();
								v447 = v16.wrapping_add((((v443 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
								(((v447 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v214, v215, v216, v217, v218) = (v169, v237, v238, v309, v419);
								break 'b28;
							}
						} else {
							if ((v184 == 1u32)) {
								'b35: {
									v454 = (fp as u64).wrapping_add(20992);
									v455 = (v178 as u64);
									v457 = v12.wrapping_add(v455.wrapping_mul(40u64));
									core::ptr::copy((v457 as u64) as *const u8, (v454 as u64) as *mut u8, 40);
									v460 = (((v27.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
									(((v182 as u64)) as *mut u8).write_unaligned(2u8);
									v462 = (fp as u64).wrapping_add(22528);
									v464 = v14.wrapping_add(v455.wrapping_mul(4u64));
									core::ptr::copy((v464 as u64) as *const u8, (v462 as u64) as *mut u8, 4);
									v466 = v181.wrapping_add(1u32);
									if ((v466 < v157)) {
										v470 = (fp as u64).wrapping_add(22530);
										v471 = (((v470 as u64)) as *const i16).read_unaligned();
										if ((((v471 as i32)) >= (0i64 as i32))) {
											v476 = (fp as u64).wrapping_add(23296);
											v479 = v156.wrapping_add((((v466 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v479 as u64) as *const u8, (v476 as u64) as *mut u8, 8);
											v481 = (((v470 as u64)) as *const i16).read_unaligned();
											v482 = (v481 as u32);
											v483 = (fp as u64).wrapping_add(23300);
											v484 = (((v483 as u64)) as *const u32).read_unaligned();
											if ((v482 < v484)) {
												'b54: {
													v492 = (((v476 as u64)) as *const u32).read_unaligned();
													v493 = (((v470 as u64)) as *const i16).read_unaligned();
													v495 = v492.wrapping_add(((v493 as u32)));
													v498 = v12.wrapping_add((((v495 as u64)).wrapping_mul(40u64)));
													v499 = (fp as u64).wrapping_add(27648);
													core::ptr::copy((v498 as u64) as *const u8, (v499 as u64) as *mut u8, 40);
													v501 = (fp as u64).wrapping_add(27680);
													v502 = (((v501 as u64)) as *const u32).read_unaligned();
													if ((v502 == 0u32)) {
														v526 = false;
														break 'b54;
													} else {
														v507 = (fp as u64).wrapping_add(27652);
														v508 = (((v507 as u64)) as *const i16).read_unaligned();
														if ((((v508 as i32)) < (0i64 as i32))) {
															v526 = false;
															break 'b54;
														} else {
															v513 = (fp as u64).wrapping_add(27654);
															v514 = (((v513 as u64)) as *const i16).read_unaligned();
															if ((((v514 as i32)) < (0i64 as i32))) {
																v526 = false;
																break 'b54;
															} else {
																v519 = (fp as u64).wrapping_add(27664);
																v520 = (((v519 as u64)) as *const i32).read_unaligned();
																v521 = (fp as u64).wrapping_add(27676);
																v522 = (((v521 as u64)) as *const i32).read_unaligned();
																if ((v520.wrapping_add(v522) == (0i64 as i32))) {
																	v526 = false;
																	break 'b54;
																} else {
																	v530 = (fp as u64).wrapping_add(27656);
																	v531 = (((v530 as u64)) as *const i32).read_unaligned();
																	v532 = (fp as u64).wrapping_add(27668);
																	v533 = (((v532 as u64)) as *const i32).read_unaligned();
																	if ((v531.wrapping_add(v533) == (0i64 as i32))) {
																		v526 = false;
																		break 'b54;
																	} else {
																		v538 = (fp as u64).wrapping_add(27660);
																		v539 = (((v538 as u64)) as *const i32).read_unaligned();
																		v540 = (fp as u64).wrapping_add(27672);
																		v541 = (((v540 as u64)) as *const i32).read_unaligned();
																		if ((v539.wrapping_add(v541) == (0i64 as i32))) {
																			v526 = false;
																			break 'b54;
																		} else {
																			v526 = true;
																			break 'b54;
																		}
																	}
																}
															}
														}
													}
												}
												v527 = (v526 as u8);
												(v488, v489) = (v527, v495);
												break 'b35;
											} else {
												(v488, v489) = (0u8, 0u32);
												break 'b35;
											}
										} else {
											(v488, v489) = (0u8, 0u32);
											break 'b35;
										}
									} else {
										(v488, v489) = (0u8, 0u32);
										break 'b35;
									}
								}
								if ((v488 != 0)) {
									v547 = (v169 as u64);
									v548 = v547.wrapping_mul(4u64);
									(((v26.wrapping_add(v548) as u64)) as *mut u32).write_unaligned(v489);
									(((v27.wrapping_add(v548) as u64)) as *mut u32).write_unaligned(0u32);
									v553 = v28.wrapping_add(v547);
									(((v553 as u64)) as *mut u8).write_unaligned(((v466 as u8)));
									(((v29.wrapping_add(v547) as u64)) as *mut u8).write_unaligned(0u8);
									v558 = v169.wrapping_add(1u32);
									(v214, v215, v216, v217, v218) = (v558, v170, v171, v172, v173);
									break 'b28;
								} else {
									v560 = v173.wrapping_add(1u32);
									v561 = (((v106 as u64)) as *const u32).read_unaligned();
									v562 = v561.wrapping_add(v173);
									v563 = (fp as u64).wrapping_add(23808);
									v564 = (fp as u64).wrapping_add(21012);
									v565 = (((v564 as u64)) as *const i32).read_unaligned();
									(((v563 as u64)) as *mut f32).write_unaligned(((((v565 as f32)) * f32::from_bits(813694976u32))));
									v569 = (fp as u64).wrapping_add(24064);
									v570 = (fp as u64).wrapping_add(21016);
									v571 = (((v570 as u64)) as *const i32).read_unaligned();
									(((v569 as u64)) as *mut f32).write_unaligned(((((v571 as f32)) * f32::from_bits(813694976u32))));
									v575 = (((v563 as u64)) as *const f32).read_unaligned();
									v576 = (((v569 as u64)) as *const f32).read_unaligned();
									v577 = (v575 + v576);
									v578 = v562.wrapping_mul(2u32);
									v581 = v17.wrapping_add((((v578 as u64)).wrapping_mul(4u64)));
									v582 = (((v563 as u64)) as *const f32).read_unaligned();
									(((v581 as u64)) as *mut f32).write_unaligned(((v582 / v577)));
									v588 = v17.wrapping_add((((v578.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									v589 = (((v569 as u64)) as *const f32).read_unaligned();
									(((v588 as u64)) as *mut f32).write_unaligned(((v589 / v577)));
									v595 = v16.wrapping_add((((v460 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v595 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v214, v215, v216, v217, v218) = (v169, v170, v171, v172, v560);
									break 'b28;
								}
							} else {
								(v214, v215, v216, v217, v218) = (v174, v170, v171, v172, v173);
								break 'b28;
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

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
pub(super) unsafe fn i4a0ecc4e9d04d221(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<2>;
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
	let mut v41: R<2>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v347: R<4>;
	let mut v349: R<4>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v170: R<4>;
	let mut v385: R<2>;
	let mut v389: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v401: bool;
	let mut v179: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v655: u32;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v410: R<4>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v658: u32;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v435: bool;
	let mut v421: R<2>;
	let mut v660: u16;
	let mut v661: R<2>;
	let mut v662: R<4>;
	let mut v664: R<2>;
	let mut v665: R<4>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v679: R<2>;
	let mut v681: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v686: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v709: R<2>;
	let mut v712: R<4>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<4>;
	let mut v719: R<2>;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: f32;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v701: u32;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v617: R<2>;
	let mut v618: R<4>;
	let mut v620: R<2>;
	let mut v625: R<4>;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v629: R<4>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v448: R<4>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v457: R<4>;
	let mut v458: u64;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: bool;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v475: R<4>;
	let mut v477: R<4>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v484: R<2>;
	let mut v489: R<2>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v505: R<2>;
	let mut v559: R<2>;
	let mut v507: R<4>;
	let mut v509: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v516: R<2>;
	let mut v521: R<2>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v537: R<2>;
	let mut v542: R<2>;
	let mut v547: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v557: R<2>;
	let mut v652: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v580: R<4>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v590: R<2>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v232: R<4>;
	let mut v612: u32;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	'b5: {
		v20 = k;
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
		v41 = R([vdupq_n_u32(0); 2]);
		v64 = (((v21 as u64)) as *const u32).read_unaligned();
		v66 = (((v21.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v21.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v21.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
	'b12: {
		v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v104 = iota(cx.lid0);
		v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v106 = and_r(v104, splat(0xffff));
		v109 = ((((v105 as u16)) as u32)).checked_div(v72).unwrap_or(0);
		v110 = v106;
		v111 = bsl_r(v20, { let w0 = words2(v110); let w1 = words2(splat(v109 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v112 = bsl_r(v20, { let w0 = words2(v110); let w1 = words2(splat(v109 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v114 = add_r(splat(v103.wrapping_mul(v109) as u32), v111);
		v116 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v117 = v64.checked_div(v66).unwrap_or(0);
		v118 = bsl_r(v20, { let w0 = words2(v114); let w1 = words2(splat(v117 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v120 = sub_r(v114, mul_r(v118, splat(v117 as u32)));
		v121 = clt_r(v114, splat(v64 as u32));
		v123 = and_r(v121, clt_r(v120, splat(v116 as u32)));
		v124 = (v72 == 1u32);
		if v124 {
			v126 = ceq_r(v123, R([vdupq_n_u32(0); 2]));
			v129 = v126;
			break 'b12;
		} else {
			v129 = splat(if v124 { u32::MAX } else { 0 });
			break 'b12;
		}
	}
	v130 = v129;
	v131 = and_r(v20, v130);
	v132 = bic_r(v20, v131);
	v133 = any(&v132);
	if v133 {
		'b19: {
			v136 = add_r(mul_r(v120, splat(v66 as u32)), v118);
			v137 = (v68 <= 8u32);
			v140 = and_r(v123, ceq_r(v112, splat(0u32 as u32)));
			v141 = and_r(v132, v140);
			v142 = any(&v141);
			if v142 {
				'b20: {
					if ((0u32 < v68)) {
						v159 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(0u64), v120[0], v120[1]);
						v162 = v159;
						break 'b20;
					} else {
						v162 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v166 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(32u64), v120[0], v120[1]);
						v169 = v166;
						break 'b28;
					} else {
						v169 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					v170 = fla((fp as u64).wrapping_add(20224), 4);
					if ((2u32 < v68)) {
						v174 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(64u64), v120[0], v120[1]);
						v177 = v174;
						break 'b35;
					} else {
						v177 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					{ let v = v177; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v179 = fla((fp as u64).wrapping_add(20480), 4);
					if ((3u32 < v68)) {
						v183 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(96u64), v120[0], v120[1]);
						v186 = v183;
						break 'b46;
					} else {
						v186 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					{ let v = v186; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					if ((4u32 < v68)) {
						v191 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(128u64), v120[0], v120[1]);
						v194 = v191;
						break 'b58;
					} else {
						v194 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v198 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(160u64), v120[0], v120[1]);
						v201 = v198;
						break 'b71;
					} else {
						v201 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v205 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(192u64), v120[0], v120[1]);
						v208 = v205;
						break 'b83;
					} else {
						v208 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v212 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(224u64), v120[0], v120[1]);
						v215 = v212;
						break 'b89;
					} else {
						v215 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v218 = bsl_r(v141, orr_r(v162, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v219 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
				v220 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
				v223 = bsl_r(v141, orr_r(v219, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v220.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v226 = bsl_r(v141, orr_r(v194, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v201.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v229 = bsl_r(v141, orr_r(v208, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v215.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v137)) {
					'b97: {
						v232 = fla((fp as u64).wrapping_add(21760), 4);
						if ((8u32 < v68)) {
							v237 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(256u64), v120[0], v120[1]);
							v240 = v237;
							break 'b97;
						} else {
							v240 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						{ let v = v240; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						if ((9u32 < v68)) {
							v245 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(288u64), v120[0], v120[1]);
							v248 = v245;
							break 'b100;
						} else {
							v248 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v252 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(320u64), v120[0], v120[1]);
							v255 = v252;
							break 'b103;
						} else {
							v255 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v259 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(352u64), v120[0], v120[1]);
							v262 = v259;
							break 'b106;
						} else {
							v262 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v266 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(384u64), v120[0], v120[1]);
							v269 = v266;
							break 'b109;
						} else {
							v269 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v273 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(416u64), v120[0], v120[1]);
							v276 = v273;
							break 'b112;
						} else {
							v276 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v280 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(448u64), v120[0], v120[1]);
							v283 = v280;
							break 'b115;
						} else {
							v283 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v287 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v141[0], v141[1], v22.wrapping_add(480u64), v120[0], v120[1]);
							v290 = v287;
							break 'b118;
						} else {
							v290 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v291 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
					v294 = bsl_r(v141, orr_r(v291, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v297 = bsl_r(v141, orr_r(v255, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v300 = bsl_r(v141, orr_r(v269, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v276.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v303 = bsl_r(v141, orr_r(v283, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v290.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v218, v223, v226, v229, v294, v297, v300, v303);
					break 'b19;
				} else {
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v218, v223, v226, v229, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v148, v149, v150, v151, v152, v153, v154, v155) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v305 = v148;
				v306 = and_r(v111, splat(0xffff));
				v307 = fla((fp as u64).wrapping_add(25600), 4);
				{ let v = v305; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v309 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
				v310 = v309;
				v311 = v306;
				v312 = { let v = words2(v310); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v314 = v312;
				{ let v = v149; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v317 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
				v319 = { let v = words2(v317); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v321 = v319;
				{ let v = v150; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v324 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
				v326 = { let v = words2(v324); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v328 = v326;
				{ let v = v151; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v331 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
				v333 = { let v = words2(v331); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v335 = v333;
				if ((!v137)) {
					{ let v = v152; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v357 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
					v359 = { let v = words2(v357); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v361 = v359;
					{ let v = v153; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v364 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
					v366 = { let v = words2(v364); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v368 = v366;
					{ let v = v154; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v371 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
					v373 = { let v = words2(v371); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v375 = v373;
					{ let v = v155; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v378 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
					v380 = { let v = words2(v378); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v382 = v380;
					(v339, v340, v341, v342, v343, v344, v345, v346) = (v314, v321, v328, v335, v361, v368, v375, v382);
					break 'b27;
				} else {
					(v339, v340, v341, v342, v343, v344, v345, v346) = (v314, v321, v328, v335, v152, v153, v154, v155);
					break 'b27;
				}
			} else {
				(v339, v340, v341, v342, v343, v344, v345, v346) = (v148, v149, v150, v151, v152, v153, v154, v155);
				break 'b27;
			}
		}
		'b34: {
			v347 = fla((fp as u64).wrapping_add(20224), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v349 = fla((fp as u64).wrapping_add(20480), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v351 = v123;
			v352 = and_r(v132, v351);
			v353 = any(&v352);
			if v353 {
				v385 = add_r(v118, splat(1u32 as u32));
				v389 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v352, v385), 4);
				v393 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v352, v118), 4);
				v394 = add_r(v393, v112);
				(v398, v399, v400) = (v352, v394, v41);
				'l33: loop {
					v401 = any(&v398);
					if v401 {
						v404 = clt_r(v399, v389);
						v405 = and_r(v398, v404);
						v406 = any(&v405);
						if v406 {
							v410 = mul64(cat_w(v399, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v412 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v405, v399), 4);
							v413 = v412;
							(v416, v417, v418) = (v405, 0u32, v413);
							'l47: loop {
								'b61: {
									v419 = any(&v416);
									if v419 {
										'b66: {
											v435 = (v417 < v70);
											if v435 {
												v440 = bsl_r(v416, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v418.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v435 { u32::MAX } else { 0 }));
												v443 = v440;
												break 'b66;
											} else {
												v443 = splat(if v435 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v444 = v443;
										v445 = and_r(v416, v444);
										v446 = any(&v445);
										if v446 {
											'b84: {
												v448 = fla((fp as u64).wrapping_add(21760), 4);
												{ let v = v418; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v445, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v452 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
												v453 = mul_r(v452, splat(2u32 as u32));
												v457 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v445, v453), 8);
												v458 = v27.wrapping_add(8u64);
												v459 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
												v460 = mul_r(v459, splat(2u32 as u32));
												v464 = ld_u64((0u64.wrapping_add((v458 as u64))) as *const u8, ix_on(v445, v460), 8);
												v465 = lo::<2, 4>(v457);
												v467 = lo::<2, 4>(shr64(v457, (32u64 as u32) % 64));
												v468 = lo::<2, 4>(v464);
												v470 = lo::<2, 4>(shr64(v464, (32u64 as u32) % 64));
												v471 = and_r(v465, splat(65535u32 as u32));
												v472 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v465.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v137 {
													v475 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v471; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v445, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v477 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v342; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v445, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v479 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
													v480 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v479.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v484 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v480, splat(0u32 as u32)), splat(1))), v339);
													v489 = orr_r(v484, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v480, splat(1u32 as u32)), splat(1))), v340));
													v494 = orr_r(v489, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v480, splat(2u32 as u32)), splat(1))), v341));
													v497 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v480, splat(3u32 as u32)), splat(1)));
													v498 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
													v500 = orr_r(v494, and_r(v497, v498));
													v501 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
													v505 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v500.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v501, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v559 = v505;
													break 'b84;
												} else {
													v507 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v471; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v445, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v509 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v342; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v445, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v511 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
													v512 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v511.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v516 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(0u32 as u32)), splat(1))), v339);
													v521 = orr_r(v516, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(1u32 as u32)), splat(1))), v340));
													v526 = orr_r(v521, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(2u32 as u32)), splat(1))), v341));
													v529 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(3u32 as u32)), splat(1)));
													v530 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
													v532 = orr_r(v526, and_r(v529, v530));
													v537 = orr_r(v532, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(4u32 as u32)), splat(1))), v343));
													v542 = orr_r(v537, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(5u32 as u32)), splat(1))), v344));
													v547 = orr_r(v542, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(6u32 as u32)), splat(1))), v345));
													v552 = orr_r(v547, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(7u32 as u32)), splat(1))), v346));
													v553 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
													v557 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v552.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v553, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v559 = v557;
													break 'b84;
												}
											}
											'b90: {
												v560 = ceq_r(v472, splat(1u32 as u32));
												v561 = clt_r(v559, v467);
												v562 = and_r(v560, splat(1));
												v564 = and_r(v562, and_r(v561, splat(1)));
												v565 = ceq_r(v472, splat(0u32 as u32));
												v566 = ceq_r(v559, v467);
												v567 = and_r(v565, splat(1));
												v571 = cne_r(orr_r(v564, and_r(v567, and_r(v566, splat(1)))), R([vdupq_n_u32(0); 2]));
												v573 = ceq_r(v472, splat(2u32 as u32));
												v574 = and_r(v445, v573);
												v575 = any(&v574);
												if v575 {
													v580 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v467, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v582 = and_r(v559, splat(0xffff));
													v583 = clt_r(v582, splat(512u32 as u32));
													v584 = v583;
													v585 = and_r(v574, v584);
													v590 = lda_u32(add64(v580, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v582.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v585);
													v596 = bsl_r(v574, and_r(v583, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v590.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v582, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v571);
													v599 = v596;
													break 'b90;
												} else {
													v599 = v571;
													break 'b90;
												}
											}
											v601 = sub_r(R([vdupq_n_u32(0); 2]), and_r(v599, splat(1)));
											v602 = and_r(v601, v468);
											v608 = bsl_r(v445, orr_r(v602, and_r(mvn_r(v601), v470)), v418);
											v609 = bic_r(v445, v131);
											v610 = any(&v609);
											if v610 {
												v612 = v417.wrapping_add(1u32);
												(v416, v417, v418) = (v609, v612, v608);
												continue 'l47;
											} else {
												v421 = v608;
												break 'b61;
											}
										} else {
											v421 = v418;
											break 'b61;
										}
									} else {
										v421 = v418;
										break 'b61;
									}
								}
								'b74: {
									v422 = bic_r(v405, v131);
									v423 = v421;
									v425 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v423.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v426 = and_r(v422, v425);
									v427 = f32::from_bits(2143289344u32 as u32);
									{ let v = splat(v427.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v426, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									{ let v = splat(v427.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v426, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v430 = orr_r(v400, v426);
									v431 = bic_r(v422, v430);
									v432 = bic_r(v431, v131);
									v433 = any(&v432);
									if v433 {
										v617 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v423, splat((1i64 as i32) as u32)));
										v618 = fla((fp as u64).wrapping_add(21760), 4);
										v620 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v432, v399), 4);
										{ let v = v620; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v432, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v625 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v432, v617), 8);
										v626 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
										v628 = (lo::<2, 4>(v625));
										v629 = fla((fp as u64).wrapping_add(25600), 4);
										{ let v = v628; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v432, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v631 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
										v632 = v631;
										v633 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
										v634 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v626.0[r], v632.0[r], v633.0[r])));
										{ let v = v634; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v432, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v636 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
										{ let v = ((lo::<2, 4>(shr64(v625, (32u64 as u32) % 64)))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v432, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v641 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
										v642 = v641;
										v643 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
										v644 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v636.0[r], v642.0[r], v643.0[r])));
										{ let v = v644; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v432, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b74;
									} else {
										break 'b74;
									}
								}
								v648 = bic_r(v405, v430);
								v649 = bic_r(v648, v131);
								v650 = any(&v649);
								if v650 {
									v652 = add_r(v399, splat(v72 as u32));
									(v398, v399, v400) = (v649, v652, v430);
									continue 'l33;
								} else {
									break 'b34;
								}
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
		if v133 {
			'b50: {
				v655 = v72.wrapping_shr(1u32 as u32);
				if v133 {
					if ((v655 > 0u32)) {
						v658 = v655;
						'l55: loop {
							v660 = (v658.wrapping_mul(v109) as u16);
							v661 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
							v662 = fla((fp as u64).wrapping_add(25600), 4);
							{ let v = v661; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v664 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
							v665 = fla((fp as u64).wrapping_add(26624), 4);
							{ let v = v664; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v667 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
							v668 = v667;
							v669 = v668;
							v670 = (v660 as u32);
							v671 = { let v = words2(v669); let l = words2(splat(v670 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let v = v671; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v674 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
							v675 = v674;
							v676 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v676.0[r], v675.0[r]))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v679 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = v679; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v681 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = v681; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v683 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
							v684 = v683;
							v686 = { let v = words2(v684); let l = words2(splat(v670 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let v = v686; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v689 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
							v690 = v689;
							v691 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v691.0[r], v690.0[r]))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v132, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							if v133 {
								v701 = v658.wrapping_shr(1u32 as u32);
								if v133 {
									if ((v701 > 0u32)) {
										v658 = v701;
										continue 'l55;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
					} else {
						break 'b50;
					}
				} else {
					break 'b50;
				}
			}
			if v142 {
				v709 = mul_r(splat(2u32 as u32), v136);
				v712 = add64(splat64(v33 as u64), mul64(cat_w(v709, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v713 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let i = words2(v709); stj_u32(v141, v713, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v715 = add_r(v709, splat(1u32 as u32));
				v718 = add64(splat64(v33 as u64), mul64(cat_w(v715, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v719 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let i = words2(v715); stj_u32(v141, v719, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				return;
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

/// `predictForestKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn i4d212f2eda5ccc7d(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i91ce7ffd369018e2(cx, k, st),
		1 => ib695c9a14d4e93ae(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn i4f971add35766826(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => icef1006fdaf33735(cx, st),
		1 => ie19e0cbe3f9d515b(cx, st),
		_ => 4294967295,
	}
}

/// `scanFlatTreesKernel`'s chunk of some lanes.
pub(super) unsafe fn i50d710892a043618(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v81: u32;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u32).read_unaligned();
		v14 = (((v1 as u64)) as *const u32).read_unaligned();
		if ((v3 != 0)) {
			v17 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v21 = (((v3.wrapping_add((((v4 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 >= v21)) {
				return;
			} else {
				v26 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v31 = (((v3.wrapping_add((((v4.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v26 >= v31)) {
					return;
				} else {
					v35 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v40 = (((v3.wrapping_add((((v4.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 >= v40)) {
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
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = and_r(v0, v47);
	v49 = bic_r(v0, v48);
	v50 = any(&v49);
	if v50 {
		if v50 {
			if ((0u32 < v14)) {
				(v54, v55, v56, v57) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v60 = v2.wrapping_add((((v54 as u64)).wrapping_mul(32u64)));
					(((v60 as u64)) as *mut u32).write_unaligned(v55);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v56);
					(((v60.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v57);
					v67 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v68 = v55.wrapping_add(v67);
					v70 = (((v60.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v71 = v56.wrapping_add(v70);
					v73 = (((v60.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v74 = v57.wrapping_add(v73);
					if v50 {
						v81 = v54.wrapping_add(1u32);
						if v50 {
							if ((v81 < v14)) {
								(v54, v55, v56, v57) = (v81, v68, v71, v74);
								continue 'l16;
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

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i54701d3a96b726a5(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v58: R<2>;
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
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	'b5: {
		v1 = k;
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
					v107 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = clt_r(v89, splat(v107 as u32));
					v110 = and_r(v88, v109);
					v111 = any(&v110);
					if v111 {
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
						v118 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v110, v89), 12);
						v120 = bsl_r(v110, add_r(v90, v118), v90);
						v122 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v110, v89), 12);
						v124 = bsl_r(v110, add_r(v91, v122), v91);
						v126 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v110, v89), 12);
						v128 = bsl_r(v110, add_r(v92, v126), v92);
						if v111 {
							v131 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v110, v131, v120, v124, v128);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v120, v124, v128);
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
				v100 = and_r(v1, v99);
				v101 = any(&v100);
				if v101 {
					{ let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words2(v95); let ys = [0; 8]; let b = bits(&v100); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v139 = cne_r(v96, splat((0i64 as i32) as u32));
				v140 = and_r(v1, v139);
				v141 = any(&v140);
				if v141 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words2(v96); let ys = [0; 8]; let b = bits(&v140); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v148 = cne_r(v97, splat((0i64 as i32) as u32));
				v149 = and_r(v1, v148);
				v150 = any(&v149);
				if v150 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words2(v97); let ys = [0; 8]; let b = bits(&v149); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<2>).write_unaligned(v1);
			(st.add(48) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn i5c0beb8846630c45(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i54701d3a96b726a5(cx, k, st),
		1 => i8f696c98ad5d2d70(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(530, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i60241c06688ce012(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<2>;
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v540: R<2>;
	let mut v545: R<2>;
	let mut v552: R<4>;
	let mut v575: R<2>;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v576: R<2>;
	let mut v581: R<2>;
	let mut v584: R<4>;
	let mut v585: R<2>;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v593: u32;
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v19 = (st.add(16) as *const R<2>).read_unaligned();
	v73 = (st.add(48) as *const u32).read_unaligned();
	v110 = (st.add(64) as *const u32).read_unaligned();
	v112 = (st.add(80) as *const R<2>).read_unaligned();
	v113 = (st.add(112) as *const R<2>).read_unaligned();
	v121 = (st.add(144) as *const R<2>).read_unaligned();
	v126 = (st.add(176) as *const R<2>).read_unaligned();
	v128 = (st.add(208) as *const R<2>).read_unaligned();
	v129 = (st.add(240) as *const bool).read_unaligned();
	v136 = (st.add(256) as *const R<2>).read_unaligned();
	v137 = (st.add(288) as *const R<2>).read_unaligned();
	if ((v73 == 1u32)) {
		if v129 {
			v540 = mul_r(splat(2u32 as u32), v121);
			{ let i = words2(v540); stj_u32(v128, v136, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v545 = add_r(v540, splat(1u32 as u32));
			{ let i = words2(v545); stj_u32(v128, v137, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v536 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v537 = and_r(v19, v536);
		v538 = any(&v537);
		if v538 {
			'b11: {
				v552 = fla((fp as u64).wrapping_add(19200), 4);
				{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v537, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if v538 {
					if ((0u32 < v73)) {
						(v556, v557) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v560 = mul_r(splat(2u32 as u32), add_r(splat(v556.wrapping_mul(v110) as u32), v112));
							v564 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v537, v560), 4);
							v565 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v557.0[r], v564.0[r])));
							v566 = add_r(v560, splat(1u32 as u32));
							v570 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v537, v566), 4);
							v571 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v571.0[r], v570.0[r]))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v537, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							if v538 {
								v593 = v556.wrapping_add(1u32);
								if v538 {
									if ((v593 < v73)) {
										(v556, v557) = (v593, v565);
										continue 'l12;
									} else {
										v575 = v565;
										break 'b11;
									}
								} else {
									v575 = v565;
									break 'b11;
								}
							} else {
								v575 = v565;
								break 'b11;
							}
						}
					} else {
						v575 = splat(f32::from_bits(0u32).to_bits());
						break 'b11;
					}
				} else {
					v575 = splat(f32::from_bits(0u32).to_bits());
					break 'b11;
				}
			}
			v576 = mul_r(splat(2u32 as u32), v121);
			{ let i = words2(v576); stj_u32(v537, v575, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v581 = add_r(v576, splat(1u32 as u32));
			v584 = add64(splat64(v32 as u64), mul64(cat_w(v581, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v585 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r))));
			{ let i = words2(v581); stj_u32(v537, v585, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rowBucketOf`, called.
#[inline]
pub(super) unsafe extern "C" fn i66cf9dbff1180a05(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1]);
	let a1: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v10: R<2>;
	let mut v25: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: i64;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: R<4>;
	let mut v112: i64;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v125: bool;
	let mut v121: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v123: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v143: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: u32;
	'b3: {
		v10 = k;
		v25 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v25 == 2u32)) {
			v29 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = add_r(splat(v29 as u32), a5);
			v34 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v10, v30), 4);
			v36 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v38 = clt_r(v34, splat(v36 as u32));
			v39 = bic_r(v10, v38);
			v41 = (((base_on(&v39, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
			v42 = bsl_r(v39, splat(v41 as u32), v34);
			v46 = v42;
			break 'b3;
		} else {
			if ((v25 == 1u32)) {
				v49 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v50 = add_r(splat(v49 as u32), a5);
				v54 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v10, v50), 4);
				v56 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v57 = a0.wrapping_add(12u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v60 = clt_r(v54, splat(v58 as u32));
				v61 = bic_r(v10, v60);
				v62 = (((base_on(&v61, (v57 as u64)) as u64)) as *const u32).read_unaligned();
				v64 = add_r(splat(v56 as u32), bsl_r(v61, splat(v62 as u32), v54));
				v68 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v10, v64), 4);
				v46 = v68;
				break 'b3;
			} else {
				v71 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v72 = add_r(splat(v71 as u32), a5);
				v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 8);
				v79 = lt64(splat64(9218868437227405312u64 as u64), and_r(v76, splat64(9223372036854775807u64 as u64)));
				v80 = and_r(v10, v79);
				v81 = (9223372036854775808u64 as i64);
				v82 = bic_r(v10, v80);
				v84 = eq64(v76, splat64(9223372036854775808u64 as u64));
				v85 = and_r(v82, v84);
				v87 = bsl_w(v85, splat64(0u64 as u64), v76);
				v89 = lt64s(v87, splat64((0i64 as i64) as u64));
				v90 = bic_r(v82, v89);
				v93 = bsl_w(v82, bsl_w(v90, v87, eor_r(v87, splat64((9223372036854775807i64 as i64) as u64))), splat64(v81 as u64));
				v95 = eq64(v93, splat64(v81 as u64));
				v96 = and_r(v10, v95);
				v97 = bic_r(v10, v95);
				v99 = (((base_on(&v96, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
				v100 = any(&v97);
				if v100 {
					v103 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v106 = a3.wrapping_add((((v103 as u64)).wrapping_mul(8u64)));
					v108 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v110 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v111 = v93;
					v112 = (v106 as i64);
					(v115, v116, v117, v118) = (v97, 0u32, splat(0u32 as u32), splat(v108 as u32));
					'l8: loop {
						'b13: {
							v119 = any(&v115);
							if v119 {
								'b14: {
									v125 = (v116 < 32u32);
									if v125 {
										v129 = bsl_r(v115, clt_r(v117, v118), splat(if v125 { u32::MAX } else { 0 }));
										v132 = v129;
										break 'b14;
									} else {
										v132 = splat(if v125 { u32::MAX } else { 0 });
										break 'b14;
									}
								}
								v133 = v132;
								v134 = and_r(v115, v133);
								v135 = any(&v134);
								if v135 {
									v138 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
									v139 = (v112 as u64);
									v143 = ld_u64((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v134, v138), 8);
									v146 = lt64s(v143, v111);
									v147 = and_r(v134, v146);
									v148 = bic_r(v134, v146);
									v150 = bsl_r(v147, add_r(v138, splat(1u32 as u32)), v117);
									v151 = bsl_r(v148, v138, v118);
									if v135 {
										v154 = v116.wrapping_add(1u32);
										(v115, v116, v117, v118) = (v134, v154, v150, v151);
										continue 'l8;
									} else {
										v121 = v150;
										break 'b13;
									}
								} else {
									v121 = v117;
									break 'b13;
								}
							} else {
								v121 = v117;
								break 'b13;
							}
						}
						v123 = bsl_r(v97, add_r(splat(v110 as u32), v121), splat(v99 as u32));
						v46 = v123;
						break 'b3;
					}
				} else {
					v46 = splat(v99 as u32);
					break 'b3;
				}
			}
		}
	}
	return v46;
}

/// `clearBucketsBatchKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn i67f6402e9b3fa69e(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ieb5a7fc96f5ae9ac(cx, st),
		1 => i9d2261b378489b82(cx, st),
		2 => ic15f61e7a2fc8759(cx, st),
		3 => i69faede82a92a0b4(cx, st),
		_ => 4294967295,
	}
}

/// `clearBucketsBatchKernel`'s region 3 (Split(197, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i69faede82a92a0b4(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: u32;
	let mut v0: R<2>;
	let mut v198: u32;
	v0 = R([vdupq_n_u32(u32::MAX); 2]);
	v31 = (st.add(368) as *const u32).read_unaligned();
	v75 = (st.add(384) as *const u32).read_unaligned();
	v109 = (st.add(400) as *const u32).read_unaligned();
	v115 = (st.add(416) as *const u32).read_unaligned();
	v116 = (st.add(432) as *const u64).read_unaligned();
	v128 = (st.add(448) as *const u64).read_unaligned();
	v131 = (st.add(464) as *const u64).read_unaligned();
	v135 = (st.add(480) as *const u64).read_unaligned();
	v137 = (st.add(496) as *const u64).read_unaligned();
	v139 = (st.add(512) as *const R<2>).read_unaligned();
	v141 = (st.add(544) as *const R<2>).read_unaligned();
	v144 = (st.add(576) as *const u32).read_unaligned();
	v198 = v144.wrapping_add(v75);
	if ((v198 < v109)) {
		v144 = v198;
		(st.add(368) as *mut u32).write_unaligned(v31);
		(st.add(384) as *mut u32).write_unaligned(v75);
		(st.add(400) as *mut u32).write_unaligned(v109);
		(st.add(416) as *mut u32).write_unaligned(v115);
		(st.add(432) as *mut u64).write_unaligned(v116);
		(st.add(448) as *mut u64).write_unaligned(v128);
		(st.add(464) as *mut u64).write_unaligned(v131);
		(st.add(480) as *mut u64).write_unaligned(v135);
		(st.add(496) as *mut u64).write_unaligned(v137);
		(st.add(512) as *mut R<2>).write_unaligned(v139);
		(st.add(544) as *mut R<2>).write_unaligned(v141);
		(st.add(576) as *mut u32).write_unaligned(v144);
		return 1;
	} else {
		return 4294967295;
	}
}


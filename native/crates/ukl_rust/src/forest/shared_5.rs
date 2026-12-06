//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i66194044b5e5f1e9(cx: Cx, st: *mut u8) -> u32 {
	let mut v19: R<2>;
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
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v42: R<2>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v130: bool;
	let mut v131: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v517: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v303: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: u32;
	let mut v311: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v312: bool;
	let mut v326: bool;
	let mut v314: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: f32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v249: R<4>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v487: R<2>;
	let mut v488: R<4>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v339: R<4>;
	let mut v344: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v359: R<2>;
	let mut v363: R<2>;
	let mut v368: R<2>;
	let mut v373: R<2>;
	let mut v378: R<2>;
	let mut v382: R<2>;
	let mut v429: R<2>;
	let mut v384: R<2>;
	let mut v388: R<2>;
	let mut v393: R<2>;
	let mut v398: R<2>;
	let mut v403: R<2>;
	let mut v408: R<2>;
	let mut v413: R<2>;
	let mut v418: R<2>;
	let mut v423: R<2>;
	let mut v427: R<2>;
	let mut v513: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v450: R<4>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v460: R<2>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v482: u32;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	'b5: {
		v19 = R([vdupq_n_u32(u32::MAX); 2]);
		v20 = (*cx.argv.add(0) as u64);
		v21 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(15) as *const u32).read_unaligned();
		v42 = R([vdupq_n_u32(0); 2]);
		v65 = (((v20 as u64)) as *const u32).read_unaligned();
		v67 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return 4294967295;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return 4294967295;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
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
		v104 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v105 = iota(cx.lid0);
		v106 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v107 = and_r(v105, splat(0xffff));
		v110 = ((((v106 as u16)) as u32)).checked_div(v73).unwrap_or(0);
		v111 = v107;
		v112 = { let w0 = words2(v111); let w1 = words2(splat(v110 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v113 = { let w0 = words2(v111); let w1 = words2(splat(v110 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words2(v115); let w1 = words2(splat(v116 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v119 = sub_r(v115, mul_r(v117, splat(v116 as u32)));
		v121 = add_r(mul_r(v119, splat(v67 as u32)), v117);
		v123 = (((v21.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v124 = clt_r(v115, splat(v65 as u32));
		v126 = and_r(v124, clt_r(v119, splat(v123 as u32)));
		v127 = v126;
		v128 = any(&v127);
		if v128 {
			'b15: {
				v130 = (v69 <= 8u32);
				v131 = fla((cx.fp as u64).wrapping_add(19200), 4);
				if ((0u32 < v69)) {
					v140 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(0u64), v22, v23, v24, v25, v119);
					v143 = v140;
					break 'b15;
				} else {
					v143 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<2> = v143; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v127.0[r], v.0[r], o)); } }
				if ((1u32 < v69)) {
					v148 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(32u64), v22, v23, v24, v25, v119);
					v151 = v148;
					break 'b21;
				} else {
					v151 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v155 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(64u64), v22, v23, v24, v25, v119);
					v158 = v155;
					break 'b24;
				} else {
					v158 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v162 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(96u64), v22, v23, v24, v25, v119);
					v165 = v162;
					break 'b27;
				} else {
					v165 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v169 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(128u64), v22, v23, v24, v25, v119);
					v172 = v169;
					break 'b30;
				} else {
					v172 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v176 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(160u64), v22, v23, v24, v25, v119);
					v179 = v176;
					break 'b33;
				} else {
					v179 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v183 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(192u64), v22, v23, v24, v25, v119);
					v186 = v183;
					break 'b36;
				} else {
					v186 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v190 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(224u64), v22, v23, v24, v25, v119);
					v193 = v190;
					break 'b39;
				} else {
					v193 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v194 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(4 * r))));
				v196 = orr_r(v194, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v198 = orr_r(v158, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v165.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v200 = orr_r(v172, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v179.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v202 = orr_r(v186, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v224 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(256u64), v22, v23, v24, v25, v119);
							v227 = v224;
							break 'b45;
						} else {
							v227 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v231 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(288u64), v22, v23, v24, v25, v119);
							v234 = v231;
							break 'b51;
						} else {
							v234 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v238 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(320u64), v22, v23, v24, v25, v119);
							v241 = v238;
							break 'b57;
						} else {
							v241 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v245 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(352u64), v22, v23, v24, v25, v119);
							v248 = v245;
							break 'b65;
						} else {
							v248 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						v249 = fla((cx.fp as u64).wrapping_add(24320), 4);
						if ((12u32 < v69)) {
							v253 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(384u64), v22, v23, v24, v25, v119);
							v256 = v253;
							break 'b74;
						} else {
							v256 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<2> = v256; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v127.0[r], v.0[r], o)); } }
						if ((13u32 < v69)) {
							v261 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(416u64), v22, v23, v24, v25, v119);
							v264 = v261;
							break 'b82;
						} else {
							v264 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v268 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(448u64), v22, v23, v24, v25, v119);
							v271 = v268;
							break 'b88;
						} else {
							v271 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v275 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(480u64), v22, v23, v24, v25, v119);
							v278 = v275;
							break 'b93;
						} else {
							v278 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v280 = orr_r(v227, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v282 = orr_r(v241, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v283 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(4 * r))));
					v285 = orr_r(v283, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v264.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v287 = orr_r(v271, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v278.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v208, v209, v210, v211) = (v280, v282, v285, v287);
					break 'b44;
				} else {
					(v208, v209, v210, v211) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v212 = add_r(v117, splat(1u32 as u32));
			v216 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v127, v212), 4);
			v220 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v127, v117), 4);
			v221 = add_r(v220, v113);
			(v289, v290, v291, v292, v293) = (v127, v221, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v294 = any(&v289);
				if v294 {
					v297 = clt_r(v290, v216);
					v298 = and_r(v289, v297);
					v299 = any(&v298);
					if v299 {
						v303 = mul64(cat_w(v290, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v305 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v298, v290), 4);
						v306 = v305;
						(v309, v310, v311) = (v298, 0u32, v306);
						'l56: loop {
							'b64: {
								v312 = any(&v309);
								if v312 {
									'b66: {
										v326 = (v310 < v71);
										if v326 {
											v331 = bsl_r(v309, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v326 { u32::MAX } else { 0 }));
											v334 = v331;
											break 'b66;
										} else {
											v334 = splat(if v326 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v335 = v334;
									v336 = and_r(v309, v335);
									v337 = any(&v336);
									if v337 {
										'b81: {
											v339 = fla((cx.fp as u64).wrapping_add(24320), 4);
											{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v311.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v336.0[r], v.0[r], o)); } }
											v344 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(4 * r))));
											v348 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v336, v344), 4);
											v349 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(4 * r))));
											v350 = add_r(v349, splat(1u32 as u32));
											v354 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v336, v350), 4);
											v355 = and_r(v348, splat(65535u32 as u32));
											v356 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v348.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v130 {
												v359 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v363 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v359, splat(0u32 as u32)), splat(1))), v196);
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v359, splat(1u32 as u32)), splat(1))), v198));
												v373 = orr_r(v368, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v359, splat(2u32 as u32)), splat(1))), v200));
												v378 = orr_r(v373, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v359, splat(3u32 as u32)), splat(1))), v202));
												v382 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v378.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v355, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v429 = v382;
												break 'b81;
											} else {
												v384 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v388 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v384, splat(0u32 as u32)), splat(1))), v196);
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v384, splat(1u32 as u32)), splat(1))), v198));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v384, splat(2u32 as u32)), splat(1))), v200));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v384, splat(3u32 as u32)), splat(1))), v202));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v384, splat(4u32 as u32)), splat(1))), v208));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v384, splat(5u32 as u32)), splat(1))), v209));
												v418 = orr_r(v413, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v384, splat(6u32 as u32)), splat(1))), v210));
												v423 = orr_r(v418, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v384, splat(7u32 as u32)), splat(1))), v211));
												v427 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v423.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v355, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v429 = v427;
												break 'b81;
											}
										}
										'b87: {
											v430 = ceq_r(v356, splat(1u32 as u32));
											v431 = clt_r(v429, v354);
											v432 = and_r(v430, splat(1));
											v434 = and_r(v432, and_r(v431, splat(1)));
											v435 = ceq_r(v356, splat(0u32 as u32));
											v436 = ceq_r(v429, v354);
											v437 = and_r(v435, splat(1));
											v441 = cne_r(orr_r(v434, and_r(v437, and_r(v436, splat(1)))), R([vdupq_n_u32(0); 2]));
											v443 = ceq_r(v356, splat(2u32 as u32));
											v444 = and_r(v336, v443);
											v445 = any(&v444);
											if v445 {
												v450 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v354, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v452 = and_r(v429, splat(0xffff));
												v453 = clt_r(v452, splat(512u32 as u32));
												v454 = v453;
												v455 = and_r(v444, v454);
												v460 = lda_u32(add64(v450, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v452.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v455);
												v466 = bsl_r(v444, and_r(v453, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v460.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v452, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v441);
												v469 = v466;
												break 'b87;
											} else {
												v469 = v441;
												break 'b87;
											}
										}
										v470 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(4 * r))));
										v473 = add_r(v470, sub_r(splat(3u32 as u32), and_r(v469, splat(1))));
										v477 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v336, v473), 4);
										v480 = bsl_r(v336, v477, v311);
										if v337 {
											v482 = v310.wrapping_add(1u32);
											(v309, v310, v311) = (v336, v482, v480);
											continue 'l56;
										} else {
											v314 = v480;
											break 'b64;
										}
									} else {
										v314 = v311;
										break 'b64;
									}
								} else {
									v314 = v311;
									break 'b64;
								}
							}
							'b73: {
								v315 = v314;
								v317 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v315.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v318 = and_r(v298, v317);
								v319 = f32::from_bits(2143289344u32 as u32);
								v320 = bsl_r(v318, splat(v319.to_bits()), v292);
								v321 = bsl_r(v318, splat(v319.to_bits()), v293);
								v322 = orr_r(v291, v318);
								v323 = bic_r(v298, v322);
								v324 = any(&v323);
								if v324 {
									v487 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v315, splat((1i64 as i32) as u32)));
									v488 = fla((cx.fp as u64).wrapping_add(24320), 4);
									v490 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v323, v290), 4);
									{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<2> = v490; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v323.0[r], v.0[r], o)); } }
									v492 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(4 * r))));
									v493 = mul_r(splat(2u32 as u32), v487);
									v497 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v323, v493), 4);
									v498 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v492.0[r], v497.0[r], v321.0[r])));
									v499 = bsl_r(v323, v498, v321);
									v500 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(4 * r))));
									v501 = add_r(v493, splat(1u32 as u32));
									v505 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v323, v501), 4);
									v506 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v500.0[r], v505.0[r], v320.0[r])));
									v507 = bsl_r(v323, v506, v320);
									(v510, v511) = (v507, v499);
									break 'b73;
								} else {
									(v510, v511) = (v320, v321);
									break 'b73;
								}
							}
							if v324 {
								v513 = add_r(v290, splat(v73 as u32));
								(v289, v290, v291, v292, v293) = (v323, v513, v322, v510, v511);
								continue 'l46;
							} else {
								(v135, v136) = (v511, v510);
								break 'b14;
							}
						}
					} else {
						(v135, v136) = (v293, v292);
						break 'b14;
					}
				} else {
					(v135, v136) = (v293, v292);
					break 'b14;
				}
			}
		} else {
			(v135, v136) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v517 = mul_r(splat((2i64 as i32) as u32), v107);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(v517), splat64(4u64 as u64))), v135);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v517, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v136);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(320) as *mut u32).write_unaligned(v73);
	(st.add(336) as *mut u32).write_unaligned(v110);
	(st.add(352) as *mut R<2>).write_unaligned(v112);
	(st.add(384) as *mut R<2>).write_unaligned(v113);
	(st.add(416) as *mut R<2>).write_unaligned(v121);
	(st.add(448) as *mut R<2>).write_unaligned(v126);
	(st.add(480) as *mut R<2>).write_unaligned(v127);
	(st.add(512) as *mut bool).write_unaligned(v128);
	(st.add(528) as *mut R<2>).write_unaligned(v135);
	(st.add(560) as *mut R<2>).write_unaligned(v136);
	return 1;
}

/// `rootWeightsBatchKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn i66ab588cb124855f(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ibf405d364facf7ca(cx, st),
		1 => i25f228ef823505df(cx, st),
		_ => 4294967295,
	}
}

/// `fixupBucketsBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i696707d7f99c507d(cx: Cx, k: R<2>) {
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
	let mut v63: R<2>;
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
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v132: u64;
	let mut v134: u16;
	let mut v135: u32;
	let mut v137: u16;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v150: R<4>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v160: i32;
	let mut v161: i32;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: i32;
	let mut v168: i32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: i32;
	let mut v175: i32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v212: u64;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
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
						v124 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v125 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v127 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v124, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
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
											v150 = fla((cx.fp as u64).wrapping_add(14848), 12);
											cpy(at((cx.fp as u64).wrapping_add(14848), iota(0), 12), [(v116.wrapping_add((((v134 as u64)).wrapping_mul(12u64))) as u64); 8], &v141, 12);
											v157 = v116.wrapping_add((((v137 as u64)).wrapping_mul(12u64)));
											v158 = v157.wrapping_add(0u64);
											v159 = ld_u32(((cx.fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v160 = (((cx.fp as u64).wrapping_add(14848).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v161 = (((v158 as u64)) as *const i32).read_unaligned();
											(((v158 as u64)) as *mut i32).write_unaligned(v161.wrapping_sub(v160));
											v164 = v157.wrapping_add(4u64);
											v165 = fla((cx.fp as u64).wrapping_add(14852), 12);
											v166 = ld_u32(((cx.fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v167 = (((cx.fp as u64).wrapping_add(14852).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v168 = (((v164 as u64)) as *const i32).read_unaligned();
											(((v164 as u64)) as *mut i32).write_unaligned(v168.wrapping_sub(v167));
											v171 = v157.wrapping_add(8u64);
											v172 = fla((cx.fp as u64).wrapping_add(14856), 12);
											v173 = ld_u32(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v174 = (((cx.fp as u64).wrapping_add(14856).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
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
										v185 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v106, v181), 4);
										v188 = ceq_r(and_r(v185, v127), splat(0u32 as u32));
										v189 = and_r(v106, v188);
										v190 = bic_r(v106, v189);
										v191 = bic_r(v190, v105);
										v192 = any(&v191);
										if v192 {
											v194 = fla((cx.fp as u64).wrapping_add(14848), 12);
											v196 = add_r(splat(v135.wrapping_mul(v102) as u32), v63);
											cpy(at((cx.fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v113 as u64)), v196, 12), &v191, 12);
											v201 = fla((cx.fp as u64).wrapping_add(14856), 12);
											v202 = ld_u32(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v204 = cne_r(v202, splat((0i64 as i32) as u32));
											v205 = and_r(v191, v204);
											v206 = any(&v205);
											if v206 {
												v212 = v113.wrapping_add((((v138.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v215 = add64(splat64(v212 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
												v216 = add64(v215, splat64(0u64 as u64));
												v217 = ld_u32(((cx.fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v218 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v218, v217), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v221 = add64(v215, splat64(4u64 as u64));
												v222 = fla((cx.fp as u64).wrapping_add(14852), 12);
												v223 = ld_u32(((cx.fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v224 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v224, v223), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v227 = add64(v215, splat64(8u64 as u64));
												v228 = ld_u32(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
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

/// `fixupBucketsBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i6ab30e278489b097(cx: Cx) {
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
	let mut v63: R<2>;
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
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: u32;
	let mut v131: u64;
	let mut v133: u16;
	let mut v134: u32;
	let mut v136: u16;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v149: R<4>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v159: i32;
	let mut v160: i32;
	let mut v163: u64;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v166: i32;
	let mut v167: i32;
	let mut v170: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: i32;
	let mut v174: i32;
	let mut v179: u32;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v211: u64;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v233: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
					v105 = bic_r(v1, v104);
					v106 = any(&v105);
					if v106 {
						v108 = v77.wrapping_mul(v30);
						v112 = v8.wrapping_add((((v108.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v113 = (v108 as u64);
						v115 = v9.wrapping_add(v113.wrapping_mul(12u64));
						v119 = v10.wrapping_add((((v108.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v120 = v113.wrapping_mul(2u64);
						v121 = v5.wrapping_add(v120);
						v122 = v6.wrapping_add(v120);
						v123 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v124 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v126 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v123, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
						if v106 {
							if ((v64 < v96)) {
								v129 = v64;
								'l27: loop {
									'b30: {
										v131 = ((v129 as u64)).wrapping_mul(2u64);
										v133 = (((v121.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v134 = (v133 as u32);
										v136 = (((v122.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v137 = (v136 as u32);
										v139 = ceq_r(v63, splat(0u32 as u32));
										v140 = and_r(v105, v139);
										v141 = any(&v140);
										if v141 {
											v149 = fla((cx.fp as u64).wrapping_add(14848), 12);
											cpy(at((cx.fp as u64).wrapping_add(14848), iota(0), 12), [(v115.wrapping_add((((v133 as u64)).wrapping_mul(12u64))) as u64); 8], &v140, 12);
											v156 = v115.wrapping_add((((v136 as u64)).wrapping_mul(12u64)));
											v157 = v156.wrapping_add(0u64);
											v158 = ld_u32(((cx.fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v159 = (((cx.fp as u64).wrapping_add(14848).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v160 = (((v157 as u64)) as *const i32).read_unaligned();
											(((v157 as u64)) as *mut i32).write_unaligned(v160.wrapping_sub(v159));
											v163 = v156.wrapping_add(4u64);
											v164 = fla((cx.fp as u64).wrapping_add(14852), 12);
											v165 = ld_u32(((cx.fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v166 = (((cx.fp as u64).wrapping_add(14852).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v167 = (((v163 as u64)) as *const i32).read_unaligned();
											(((v163 as u64)) as *mut i32).write_unaligned(v167.wrapping_sub(v166));
											v170 = v156.wrapping_add(8u64);
											v171 = fla((cx.fp as u64).wrapping_add(14856), 12);
											v172 = ld_u32(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v173 = (((cx.fp as u64).wrapping_add(14856).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v174 = (((v170 as u64)) as *const i32).read_unaligned();
											(((v170 as u64)) as *mut i32).write_unaligned(v174.wrapping_sub(v173));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v179 = v134.wrapping_mul(v32);
										v180 = add_r(splat(v179 as u32), v124);
										v184 = ld_u32((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v105, v180), 4);
										v187 = ceq_r(and_r(v184, v126), splat(0u32 as u32));
										v188 = and_r(v105, v187);
										v189 = bic_r(v105, v188);
										v190 = bic_r(v189, v104);
										v191 = any(&v190);
										if v191 {
											v193 = fla((cx.fp as u64).wrapping_add(14848), 12);
											v195 = add_r(splat(v134.wrapping_mul(v102) as u32), v63);
											cpy(at((cx.fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v112 as u64)), v195, 12), &v190, 12);
											v200 = fla((cx.fp as u64).wrapping_add(14856), 12);
											v201 = ld_u32(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v203 = cne_r(v201, splat((0i64 as i32) as u32));
											v204 = and_r(v190, v203);
											v205 = any(&v204);
											if v205 {
												v211 = v112.wrapping_add((((v137.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v214 = add64(splat64(v211 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
												v215 = add64(v214, splat64(0u64 as u64));
												v216 = ld_u32(((cx.fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v217 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v217, v216), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v220 = add64(v214, splat64(4u64 as u64));
												v221 = fla((cx.fp as u64).wrapping_add(14852), 12);
												v222 = ld_u32(((cx.fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v223 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v223, v222), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v226 = add64(v214, splat64(8u64 as u64));
												v227 = ld_u32(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v228 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v228, v227), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v106 {
										v233 = v129.wrapping_add(v76);
										if v106 {
											if ((v233 < v96)) {
												v129 = v233;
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

/// `predictValuesForestKernel`'s region 1 (Split(530, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i7267daac09214baa(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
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
				v552 = fla((cx.fp as u64).wrapping_add(19200), 4);
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<2> = splat(f32::from_bits(0u32).to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
				if v538 {
					if ((0u32 < v73)) {
						(v556, v557) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v560 = mul_r(splat(2u32 as u32), add_r(splat(v556.wrapping_mul(v110) as u32), v112));
							v564 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v537, v560), 4);
							v565 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v557.0[r], v564.0[r])));
							v566 = add_r(v560, splat(1u32 as u32));
							v570 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v537, v566), 4);
							v571 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v571.0[r], v570.0[r]))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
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
			v585 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(4 * r))));
			{ let i = words2(v581); stj_u32(v537, v585, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `clearBucketsBatchKernel`'s region 2 (Split(190, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i776512b50b32e6bb(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let mut v0: R<2>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: u32;
	let mut v173: R<4>;
	let mut v177: R<2>;
	let mut v62: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: R<2>;
	let mut v203: bool;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = (st.add(16) as *const R<2>).read_unaligned();
	v31 = (st.add(48) as *const u32).read_unaligned();
	v75 = (st.add(64) as *const u32).read_unaligned();
	v110 = (st.add(80) as *const u32).read_unaligned();
	v116 = (st.add(96) as *const u32).read_unaligned();
	v117 = (st.add(112) as *const u64).read_unaligned();
	v129 = (st.add(128) as *const u64).read_unaligned();
	v132 = (st.add(144) as *const u64).read_unaligned();
	v136 = (st.add(160) as *const u64).read_unaligned();
	v138 = (st.add(176) as *const u64).read_unaligned();
	v140 = (st.add(192) as *const R<2>).read_unaligned();
	v142 = (st.add(224) as *const R<2>).read_unaligned();
	v145 = (st.add(256) as *const u32).read_unaligned();
	v173 = (st.add(272) as *const R<4>).read_unaligned();
	v177 = (st.add(336) as *const R<2>).read_unaligned();
	'b3: {
		v194 = and_r(v177, ceq_r(and_r(v62, splat(31u32 as u32)), splat(0u32 as u32)));
		v195 = and_r(v0, v194);
		v196 = any(&v195);
		if v196 {
			{ let a = l64(v173); let xs = words2(mvn_r(v142)); let ys = [0; 8]; let b = bits(&v195); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_and((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	(st.add(16) as *mut R<2>).write_unaligned(v0);
	(st.add(48) as *mut u32).write_unaligned(v31);
	(st.add(64) as *mut u32).write_unaligned(v75);
	(st.add(80) as *mut u32).write_unaligned(v110);
	(st.add(96) as *mut u32).write_unaligned(v116);
	(st.add(112) as *mut u64).write_unaligned(v117);
	(st.add(128) as *mut u64).write_unaligned(v129);
	(st.add(144) as *mut u64).write_unaligned(v132);
	(st.add(160) as *mut u64).write_unaligned(v136);
	(st.add(176) as *mut u64).write_unaligned(v138);
	(st.add(192) as *mut R<2>).write_unaligned(v140);
	(st.add(224) as *mut R<2>).write_unaligned(v142);
	(st.add(256) as *mut u32).write_unaligned(v145);
	return 3;
}

/// `markCodesKernel`'s chunk of every lane.
pub(super) unsafe fn i7eb71c2f526dd097(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v10: u32;
	let mut v12: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v10 = (((v2 as u64)) as *const u32).read_unaligned();
		v12 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v15 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v19 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v15 >= v19)) {
				return;
			} else {
				v24 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v29 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v24 >= v29)) {
					return;
				} else {
					v33 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v38 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v33 >= v38)) {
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
	v43 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v45 = cge_r(v43, splat(v10 as u32));
	v46 = bic_r(v1, v45);
	v47 = any(&v46);
	if v47 {
		v52 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v46, v43), 4);
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let i = words2(v56); stj_u32(v46, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `numericBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn i80febdac68439142(cx: Cx) {
	let mut v2: R<2>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v70: R<2>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v79: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v81: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v110: u32;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 2]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = bic_r(v2, v51);
	v53 = any(&v52);
	if v53 {
		'b15: {
			v55 = cat_w(v49, R([vdupq_n_u32(0); 2]));
			v58 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v52, v49), 8);
			v60 = add64(splat64(v6 as u64), mul64(v55, splat64(4u64 as u64)));
			v63 = eq64(v58, splat64(((9223372036854775808u64 as i64)) as u64));
			v64 = bic_r(v52, v63);
			v65 = any(&v64);
			if v65 {
				(v73, v74, v75, v76) = (v64, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v77 = any(&v73);
						if v77 {
							'b21: {
								v83 = (v74 < 32u32);
								if v83 {
									v87 = bsl_r(v73, clt_r(v75, v76), splat(if v83 { u32::MAX } else { 0 }));
									v90 = v87;
									break 'b21;
								} else {
									v90 = splat(if v83 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v91 = v90;
							v92 = and_r(v73, v91);
							v93 = any(&v92);
							if v93 {
								v96 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v75, v76).0[r], vdupq_n_s32(-1))));
								v100 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v92, v96), 8);
								v102 = lt64s(v100, v58);
								v103 = and_r(v92, v102);
								v104 = bic_r(v92, v102);
								v106 = bsl_r(v103, add_r(v96, splat(1u32 as u32)), v75);
								v107 = bsl_r(v104, v96, v76);
								if v93 {
									v110 = v74.wrapping_add(1u32);
									(v73, v74, v75, v76) = (v92, v110, v106, v107);
									continue 'l14;
								} else {
									v79 = v106;
									break 'b20;
								}
							} else {
								v79 = v75;
								break 'b20;
							}
						} else {
							v79 = v75;
							break 'b20;
						}
					}
					v81 = bsl_r(v64, add_r(splat(v18 as u32), v79), splat(0u32 as u32));
					v70 = v81;
					break 'b15;
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b15;
			}
		}
		stj_u32(v52, v70, |j| ((0u64.wrapping_add((v6 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// `clearBucketsBatchKernel`'s region 3 (Split(202, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i83a7ad00eea9659f(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let mut v0: R<2>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: u32;
	let mut v203: bool;
	let mut v205: u32;
	v0 = (st.add(16) as *const R<2>).read_unaligned();
	v31 = (st.add(48) as *const u32).read_unaligned();
	v75 = (st.add(64) as *const u32).read_unaligned();
	v110 = (st.add(80) as *const u32).read_unaligned();
	v116 = (st.add(96) as *const u32).read_unaligned();
	v117 = (st.add(112) as *const u64).read_unaligned();
	v129 = (st.add(128) as *const u64).read_unaligned();
	v132 = (st.add(144) as *const u64).read_unaligned();
	v136 = (st.add(160) as *const u64).read_unaligned();
	v138 = (st.add(176) as *const u64).read_unaligned();
	v140 = (st.add(192) as *const R<2>).read_unaligned();
	v142 = (st.add(224) as *const R<2>).read_unaligned();
	v145 = (st.add(256) as *const u32).read_unaligned();
	v203 = any(&v0);
	if v203 {
		v205 = v145.wrapping_add(v75);
		if v203 {
			if ((v205 < v110)) {
				v145 = v205;
				(st.add(16) as *mut R<2>).write_unaligned(v0);
				(st.add(48) as *mut u32).write_unaligned(v31);
				(st.add(64) as *mut u32).write_unaligned(v75);
				(st.add(80) as *mut u32).write_unaligned(v110);
				(st.add(96) as *mut u32).write_unaligned(v116);
				(st.add(112) as *mut u64).write_unaligned(v117);
				(st.add(128) as *mut u64).write_unaligned(v129);
				(st.add(144) as *mut u64).write_unaligned(v132);
				(st.add(160) as *mut u64).write_unaligned(v136);
				(st.add(176) as *mut u64).write_unaligned(v138);
				(st.add(192) as *mut R<2>).write_unaligned(v140);
				(st.add(224) as *mut R<2>).write_unaligned(v142);
				(st.add(256) as *mut u32).write_unaligned(v145);
				return 1;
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

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
pub(super) unsafe fn i8c548039371dd667(cx: Cx, k: R<2>) {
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
						v159 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(0u64), v23, v24, v25, v26, v120);
						v162 = v159;
						break 'b20;
					} else {
						v162 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v166 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(32u64), v23, v24, v25, v26, v120);
						v169 = v166;
						break 'b28;
					} else {
						v169 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					v170 = fla((cx.fp as u64).wrapping_add(20224), 4);
					if ((2u32 < v68)) {
						v174 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(64u64), v23, v24, v25, v26, v120);
						v177 = v174;
						break 'b35;
					} else {
						v177 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<2> = v177; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v141.0[r], v.0[r], o)); } }
					v179 = fla((cx.fp as u64).wrapping_add(20480), 4);
					if ((3u32 < v68)) {
						v183 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(96u64), v23, v24, v25, v26, v120);
						v186 = v183;
						break 'b46;
					} else {
						v186 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<2> = v186; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v141.0[r], v.0[r], o)); } }
					if ((4u32 < v68)) {
						v191 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(128u64), v23, v24, v25, v26, v120);
						v194 = v191;
						break 'b58;
					} else {
						v194 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v198 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(160u64), v23, v24, v25, v26, v120);
						v201 = v198;
						break 'b71;
					} else {
						v201 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v205 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(192u64), v23, v24, v25, v26, v120);
						v208 = v205;
						break 'b83;
					} else {
						v208 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v212 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(224u64), v23, v24, v25, v26, v120);
						v215 = v212;
						break 'b89;
					} else {
						v215 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v218 = bsl_r(v141, orr_r(v162, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v219 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(4 * r))));
				v220 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(4 * r))));
				v223 = bsl_r(v141, orr_r(v219, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v220.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v226 = bsl_r(v141, orr_r(v194, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v201.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v229 = bsl_r(v141, orr_r(v208, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v215.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v137)) {
					'b97: {
						v232 = fla((cx.fp as u64).wrapping_add(21760), 4);
						if ((8u32 < v68)) {
							v237 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(256u64), v23, v24, v25, v26, v120);
							v240 = v237;
							break 'b97;
						} else {
							v240 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						{ let p = ((cx.fp as u64).wrapping_add(21760)) as *mut u32; let v: R<2> = v240; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v141.0[r], v.0[r], o)); } }
						if ((9u32 < v68)) {
							v245 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(288u64), v23, v24, v25, v26, v120);
							v248 = v245;
							break 'b100;
						} else {
							v248 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v252 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(320u64), v23, v24, v25, v26, v120);
							v255 = v252;
							break 'b103;
						} else {
							v255 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v259 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(352u64), v23, v24, v25, v26, v120);
							v262 = v259;
							break 'b106;
						} else {
							v262 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v266 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(384u64), v23, v24, v25, v26, v120);
							v269 = v266;
							break 'b109;
						} else {
							v269 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v273 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(416u64), v23, v24, v25, v26, v120);
							v276 = v273;
							break 'b112;
						} else {
							v276 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v280 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(448u64), v23, v24, v25, v26, v120);
							v283 = v280;
							break 'b115;
						} else {
							v283 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v287 = i9390f9b960938a0f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(480u64), v23, v24, v25, v26, v120);
							v290 = v287;
							break 'b118;
						} else {
							v290 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v291 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(4 * r))));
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
				v307 = fla((cx.fp as u64).wrapping_add(25600), 4);
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v305; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
				v309 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
				v310 = v309;
				v311 = v306;
				v312 = { let v = words2(v310); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v314 = v312;
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v149; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
				v317 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
				v319 = { let v = words2(v317); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v321 = v319;
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v150; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
				v324 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
				v326 = { let v = words2(v324); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v328 = v326;
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v151; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
				v331 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
				v333 = { let v = words2(v331); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v335 = v333;
				if ((!v137)) {
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v152; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
					v357 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
					v359 = { let v = words2(v357); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v361 = v359;
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v153; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
					v364 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
					v366 = { let v = words2(v364); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v368 = v366;
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v154; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
					v371 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
					v373 = { let v = words2(v371); let l = words2(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v375 = v373;
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v155; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
					v378 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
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
			v347 = fla((cx.fp as u64).wrapping_add(20224), 4);
			{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<2> = splat(f32::from_bits(0u32).to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
			v349 = fla((cx.fp as u64).wrapping_add(20480), 4);
			{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<2> = splat(f32::from_bits(0u32).to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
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
												v448 = fla((cx.fp as u64).wrapping_add(21760), 4);
												{ let p = ((cx.fp as u64).wrapping_add(21760)) as *mut u32; let v: R<2> = v418; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
												v452 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(4 * r))));
												v453 = mul_r(v452, splat(2u32 as u32));
												v457 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v445, v453), 8);
												v458 = v27.wrapping_add(8u64);
												v459 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(4 * r))));
												v460 = mul_r(v459, splat(2u32 as u32));
												v464 = ld_u64((0u64.wrapping_add((v458 as u64))) as *const u8, ix_on(v445, v460), 8);
												v465 = lo::<2, 4>(v457);
												v467 = lo::<2, 4>(shr64(v457, (32u64 as u32) % 64));
												v468 = lo::<2, 4>(v464);
												v470 = lo::<2, 4>(shr64(v464, (32u64 as u32) % 64));
												v471 = and_r(v465, splat(65535u32 as u32));
												v472 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v465.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v137 {
													v475 = fla((cx.fp as u64).wrapping_add(25600), 4);
													{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v471; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
													v477 = fla((cx.fp as u64).wrapping_add(26624), 4);
													{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<2> = v342; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
													v479 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
													v480 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v479.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v484 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v480, splat(0u32 as u32)), splat(1))), v339);
													v489 = orr_r(v484, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v480, splat(1u32 as u32)), splat(1))), v340));
													v494 = orr_r(v489, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v480, splat(2u32 as u32)), splat(1))), v341));
													v497 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v480, splat(3u32 as u32)), splat(1)));
													v498 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(4 * r))));
													v500 = orr_r(v494, and_r(v497, v498));
													v501 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
													v505 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v500.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v501, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v559 = v505;
													break 'b84;
												} else {
													v507 = fla((cx.fp as u64).wrapping_add(25600), 4);
													{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v471; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
													v509 = fla((cx.fp as u64).wrapping_add(26624), 4);
													{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<2> = v342; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
													v511 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
													v512 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v511.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v516 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(0u32 as u32)), splat(1))), v339);
													v521 = orr_r(v516, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(1u32 as u32)), splat(1))), v340));
													v526 = orr_r(v521, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(2u32 as u32)), splat(1))), v341));
													v529 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(3u32 as u32)), splat(1)));
													v530 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(4 * r))));
													v532 = orr_r(v526, and_r(v529, v530));
													v537 = orr_r(v532, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(4u32 as u32)), splat(1))), v343));
													v542 = orr_r(v537, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(5u32 as u32)), splat(1))), v344));
													v547 = orr_r(v542, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(6u32 as u32)), splat(1))), v345));
													v552 = orr_r(v547, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v512, splat(7u32 as u32)), splat(1))), v346));
													v553 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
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
									{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<2> = splat(v427.to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v426.0[r], v.0[r], o)); } }
									{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<2> = splat(v427.to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v426.0[r], v.0[r], o)); } }
									v430 = orr_r(v400, v426);
									v431 = bic_r(v422, v430);
									v432 = bic_r(v431, v131);
									v433 = any(&v432);
									if v433 {
										v617 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v423, splat((1i64 as i32) as u32)));
										v618 = fla((cx.fp as u64).wrapping_add(21760), 4);
										v620 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v432, v399), 4);
										{ let p = ((cx.fp as u64).wrapping_add(21760)) as *mut u32; let v: R<2> = v620; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
										v625 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v432, v617), 8);
										v626 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(4 * r))));
										v628 = (lo::<2, 4>(v625));
										v629 = fla((cx.fp as u64).wrapping_add(25600), 4);
										{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v628; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
										v631 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
										v632 = v631;
										v633 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(4 * r))));
										v634 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v626.0[r], v632.0[r], v633.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<2> = v634; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
										v636 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(4 * r))));
										{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = ((lo::<2, 4>(shr64(v625, (32u64 as u32) % 64)))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
										v641 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
										v642 = v641;
										v643 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(4 * r))));
										v644 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v636.0[r], v642.0[r], v643.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<2> = v644; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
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
							v661 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(4 * r))));
							v662 = fla((cx.fp as u64).wrapping_add(25600), 4);
							{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v661; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v664 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
							v665 = fla((cx.fp as u64).wrapping_add(26624), 4);
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<2> = v664; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v667 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(4 * r))));
							v668 = v667;
							v669 = v668;
							v670 = (v660 as u32);
							v671 = { let v = words2(v669); let l = words2(splat(v670 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<2> = v671; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v674 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(4 * r))));
							v675 = v674;
							v676 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v676.0[r], v675.0[r]))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v679 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<2> = v679; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v681 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<2> = v681; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v683 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(4 * r))));
							v684 = v683;
							v686 = { let v = words2(v684); let l = words2(splat(v670 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<2> = v686; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v689 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(4 * r))));
							v690 = v689;
							v691 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v691.0[r], v690.0[r]))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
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
				v713 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(4 * r))));
				{ let i = words2(v709); stj_u32(v141, v713, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v715 = add_r(v709, splat(1u32 as u32));
				v718 = add64(splat64(v33 as u64), mul64(cat_w(v715, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v719 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(4 * r))));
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


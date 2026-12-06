//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba393e0673582c61(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v19: R<1>;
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
	let mut v42: R<1>;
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
	let mut v105: R<1>;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v131: bool;
	let mut v132: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v518: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v313: bool;
	let mut v327: bool;
	let mut v315: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: f32;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v250: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v340: R<2>;
	let mut v345: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v374: R<1>;
	let mut v379: R<1>;
	let mut v383: R<1>;
	let mut v430: R<1>;
	let mut v385: R<1>;
	let mut v389: R<1>;
	let mut v394: R<1>;
	let mut v399: R<1>;
	let mut v404: R<1>;
	let mut v409: R<1>;
	let mut v414: R<1>;
	let mut v419: R<1>;
	let mut v424: R<1>;
	let mut v428: R<1>;
	let mut v514: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v451: R<2>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v461: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v483: u32;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	'b5: {
		v19 = k;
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
		v42 = R([vdupq_n_u32(0); 1]);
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
		v112 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v113 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = bsl_r(v19, { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v119 = sub_r(v115, mul_r(v117, splat(v116 as u32)));
		v121 = add_r(mul_r(v119, splat(v67 as u32)), v117);
		v123 = (((v21.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v124 = clt_r(v115, splat(v65 as u32));
		v126 = and_r(v124, clt_r(v119, splat(v123 as u32)));
		v127 = v126;
		v128 = and_r(v19, v127);
		v129 = any(&v128);
		if v129 {
			'b15: {
				v131 = (v69 <= 8u32);
				v132 = fla((cx.fp as u64).wrapping_add(19200), 4);
				if ((0u32 < v69)) {
					v141 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(0u64), v22, v23, v24, v25, v119);
					v144 = v141;
					break 'b15;
				} else {
					v144 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = v144; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v128.0[r], v.0[r], o)); } }
				if ((1u32 < v69)) {
					v149 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(32u64), v22, v23, v24, v25, v119);
					v152 = v149;
					break 'b21;
				} else {
					v152 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v156 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(64u64), v22, v23, v24, v25, v119);
					v159 = v156;
					break 'b24;
				} else {
					v159 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v163 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(96u64), v22, v23, v24, v25, v119);
					v166 = v163;
					break 'b27;
				} else {
					v166 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v170 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(128u64), v22, v23, v24, v25, v119);
					v173 = v170;
					break 'b30;
				} else {
					v173 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v177 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(160u64), v22, v23, v24, v25, v119);
					v180 = v177;
					break 'b33;
				} else {
					v180 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v184 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(192u64), v22, v23, v24, v25, v119);
					v187 = v184;
					break 'b36;
				} else {
					v187 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v191 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(224u64), v22, v23, v24, v25, v119);
					v194 = v191;
					break 'b39;
				} else {
					v194 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(16 * r))));
				v197 = orr_r(v195, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v152.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v199 = orr_r(v159, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v166.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v201 = orr_r(v173, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v180.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v203 = orr_r(v187, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v225 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(256u64), v22, v23, v24, v25, v119);
							v228 = v225;
							break 'b45;
						} else {
							v228 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v232 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(288u64), v22, v23, v24, v25, v119);
							v235 = v232;
							break 'b51;
						} else {
							v235 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v239 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(320u64), v22, v23, v24, v25, v119);
							v242 = v239;
							break 'b57;
						} else {
							v242 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v246 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(352u64), v22, v23, v24, v25, v119);
							v249 = v246;
							break 'b65;
						} else {
							v249 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						v250 = fla((cx.fp as u64).wrapping_add(24320), 4);
						if ((12u32 < v69)) {
							v254 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(384u64), v22, v23, v24, v25, v119);
							v257 = v254;
							break 'b74;
						} else {
							v257 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<1> = v257; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v128.0[r], v.0[r], o)); } }
						if ((13u32 < v69)) {
							v262 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(416u64), v22, v23, v24, v25, v119);
							v265 = v262;
							break 'b82;
						} else {
							v265 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v269 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(448u64), v22, v23, v24, v25, v119);
							v272 = v269;
							break 'b88;
						} else {
							v272 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v276 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(480u64), v22, v23, v24, v25, v119);
							v279 = v276;
							break 'b93;
						} else {
							v279 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v281 = orr_r(v228, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v283 = orr_r(v242, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v249.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
					v286 = orr_r(v284, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v265.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v288 = orr_r(v272, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v279.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v209, v210, v211, v212) = (v281, v283, v286, v288);
					break 'b44;
				} else {
					(v209, v210, v211, v212) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v213 = add_r(v117, splat(1u32 as u32));
			v217 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v213.0[r], v128.0[r])));
			v221 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v128.0[r])));
			v222 = add_r(v221, v113);
			(v290, v291, v292, v293, v294) = (v128, v222, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v295 = any(&v290);
				if v295 {
					v298 = clt_r(v291, v217);
					v299 = and_r(v290, v298);
					v300 = any(&v299);
					if v300 {
						v304 = mul64(cat_w(v291, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v306 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v291.0[r], v299.0[r])));
						v307 = v306;
						(v310, v311, v312) = (v299, 0u32, v307);
						'l56: loop {
							'b64: {
								v313 = any(&v310);
								if v313 {
									'b66: {
										v327 = (v311 < v71);
										if v327 {
											v332 = bsl_r(v310, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v312.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v327 { u32::MAX } else { 0 }));
											v335 = v332;
											break 'b66;
										} else {
											v335 = splat(if v327 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v336 = v335;
									v337 = and_r(v310, v336);
									v338 = any(&v337);
									if v338 {
										'b81: {
											v340 = fla((cx.fp as u64).wrapping_add(24320), 4);
											{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v337.0[r], v.0[r], o)); } }
											v345 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
											v349 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v345.0[r], v337.0[r])));
											v350 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
											v351 = add_r(v350, splat(1u32 as u32));
											v355 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v351.0[r], v337.0[r])));
											v356 = and_r(v349, splat(65535u32 as u32));
											v357 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v349.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v131 {
												v360 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v364 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(0u32 as u32)), splat(1))), v197);
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(1u32 as u32)), splat(1))), v199));
												v374 = orr_r(v369, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(2u32 as u32)), splat(1))), v201));
												v379 = orr_r(v374, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(3u32 as u32)), splat(1))), v203));
												v383 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v379.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v383;
												break 'b81;
											} else {
												v385 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v389 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(0u32 as u32)), splat(1))), v197);
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(1u32 as u32)), splat(1))), v199));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(2u32 as u32)), splat(1))), v201));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(3u32 as u32)), splat(1))), v203));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(4u32 as u32)), splat(1))), v209));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(5u32 as u32)), splat(1))), v210));
												v419 = orr_r(v414, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(6u32 as u32)), splat(1))), v211));
												v424 = orr_r(v419, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(7u32 as u32)), splat(1))), v212));
												v428 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v424.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v428;
												break 'b81;
											}
										}
										'b87: {
											v431 = ceq_r(v357, splat(1u32 as u32));
											v432 = clt_r(v430, v355);
											v433 = and_r(v431, splat(1));
											v435 = and_r(v433, and_r(v432, splat(1)));
											v436 = ceq_r(v357, splat(0u32 as u32));
											v437 = ceq_r(v430, v355);
											v438 = and_r(v436, splat(1));
											v442 = cne_r(orr_r(v435, and_r(v438, and_r(v437, splat(1)))), R([vdupq_n_u32(0); 1]));
											v444 = ceq_r(v357, splat(2u32 as u32));
											v445 = and_r(v337, v444);
											v446 = any(&v445);
											if v446 {
												v451 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v355, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v453 = and_r(v430, splat(0xffff));
												v454 = clt_r(v453, splat(512u32 as u32));
												v455 = v454;
												v456 = and_r(v445, v455);
												v461 = lda_u32(add64(v451, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v453.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v456);
												v467 = bsl_r(v445, and_r(v454, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v461.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v453, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v442);
												v470 = v467;
												break 'b87;
											} else {
												v470 = v442;
												break 'b87;
											}
										}
										v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
										v474 = add_r(v471, sub_r(splat(3u32 as u32), and_r(v470, splat(1))));
										v478 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v474.0[r], v337.0[r])));
										v481 = bsl_r(v337, v478, v312);
										if v338 {
											v483 = v311.wrapping_add(1u32);
											(v310, v311, v312) = (v337, v483, v481);
											continue 'l56;
										} else {
											v315 = v481;
											break 'b64;
										}
									} else {
										v315 = v312;
										break 'b64;
									}
								} else {
									v315 = v312;
									break 'b64;
								}
							}
							'b73: {
								v316 = v315;
								v318 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v319 = and_r(v299, v318);
								v320 = f32::from_bits(2143289344u32 as u32);
								v321 = bsl_r(v319, splat(v320.to_bits()), v293);
								v322 = bsl_r(v319, splat(v320.to_bits()), v294);
								v323 = orr_r(v292, v319);
								v324 = bic_r(v299, v323);
								v325 = any(&v324);
								if v325 {
									v488 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v316, splat((1i64 as i32) as u32)));
									v489 = fla((cx.fp as u64).wrapping_add(24320), 4);
									v491 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v291.0[r], v324.0[r])));
									{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<1> = v491; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v324.0[r], v.0[r], o)); } }
									v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
									v494 = mul_r(splat(2u32 as u32), v488);
									v498 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v494.0[r], v324.0[r])));
									v499 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v493.0[r], v498.0[r], v322.0[r])));
									v500 = bsl_r(v324, v499, v322);
									v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
									v502 = add_r(v494, splat(1u32 as u32));
									v506 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v502.0[r], v324.0[r])));
									v507 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v501.0[r], v506.0[r], v321.0[r])));
									v508 = bsl_r(v324, v507, v321);
									(v511, v512) = (v508, v500);
									break 'b73;
								} else {
									(v511, v512) = (v321, v322);
									break 'b73;
								}
							}
							if v325 {
								v514 = add_r(v291, splat(v73 as u32));
								(v290, v291, v292, v293, v294) = (v324, v514, v323, v511, v512);
								continue 'l46;
							} else {
								(v136, v137) = (v512, v511);
								break 'b14;
							}
						}
					} else {
						(v136, v137) = (v294, v293);
						break 'b14;
					}
				} else {
					(v136, v137) = (v294, v293);
					break 'b14;
				}
			}
		} else {
			(v136, v137) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v518 = mul_r(splat((2i64 as i32) as u32), v107);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(v518), splat64(4u64 as u64))), v19, v136);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v518, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v19, v137);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v19);
	(st.add(80) as *mut u32).write_unaligned(v73);
	(st.add(96) as *mut u32).write_unaligned(v110);
	(st.add(112) as *mut R<1>).write_unaligned(v112);
	(st.add(176) as *mut R<1>).write_unaligned(v113);
	(st.add(240) as *mut R<1>).write_unaligned(v121);
	(st.add(304) as *mut R<1>).write_unaligned(v126);
	(st.add(368) as *mut R<1>).write_unaligned(v128);
	(st.add(432) as *mut bool).write_unaligned(v129);
	(st.add(448) as *mut R<1>).write_unaligned(v136);
	(st.add(512) as *mut R<1>).write_unaligned(v137);
	return 1;
}

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd5189117680d252(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v26: u32;
	let mut v33: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v121: bool;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v140: R<1>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v635: R<1>;
	let mut v401: bool;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v410: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: R<1>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v419: bool;
	let mut v433: bool;
	let mut v421: R<1>;
	let mut v196: u64;
	let mut v198: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: f32;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v205: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v605: R<1>;
	let mut v606: R<2>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v446: R<2>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v470: R<1>;
	let mut v475: R<1>;
	let mut v480: R<1>;
	let mut v485: R<1>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v631: R<1>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v510: R<1>;
	let mut v514: R<1>;
	let mut v519: R<1>;
	let mut v524: R<1>;
	let mut v529: R<1>;
	let mut v534: R<1>;
	let mut v539: R<1>;
	let mut v544: R<1>;
	let mut v549: R<1>;
	let mut v553: R<1>;
	let mut v558: R<2>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v568: R<2>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v578: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v600: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v308: u64;
	let mut v310: u32;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v322: u64;
	let mut v324: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v364: u64;
	let mut v366: u32;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v378: u64;
	let mut v380: u32;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 1]);
		v14 = (*cx.argv.add(0) as u64);
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u32).read_unaligned();
		v33 = R([vdupq_n_u32(0); 1]);
		v58 = (((v14 as u64)) as *const u32).read_unaligned();
		v60 = (((v14.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v14.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v75 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v71 >= v75)) {
				return 4294967295;
			} else {
				v80 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v85 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v80 >= v85)) {
					return 4294967295;
				} else {
					v89 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v94 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v89 >= v94)) {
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
		v99 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v100 = iota(cx.lid0);
		v101 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v102 = and_r(v100, splat(0xffff));
		v105 = ((((v101 as u16)) as u32)).checked_div(v66).unwrap_or(0);
		v106 = v102;
		v107 = { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v108 = { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words1(v110); let w1 = words1(splat(v111 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v114 = sub_r(v110, mul_r(v112, splat(v111 as u32)));
		v116 = add_r(mul_r(v114, splat(v60 as u32)), v112);
		v117 = clt_r(v110, splat(v58 as u32));
		v118 = v117;
		v119 = any(&v118);
		if v119 {
			'b17: {
				v121 = (v62 <= 8u32);
				v122 = (v62 <= 16u32);
				if v122 {
					'b20: {
						if ((0u32 < v62)) {
							v154 = v15.wrapping_add((((0u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v156 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v158 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v154, ((v156 as u16)), v114);
							v159 = v158;
							v162 = v159;
							break 'b20;
						} else {
							v162 = splat(0u32 as u32);
							break 'b20;
						}
					}
					'b27: {
						if ((1u32 < v62)) {
							v168 = v15.wrapping_add((((1u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v170 = (((v16.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v172 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v168, ((v170 as u16)), v114);
							v173 = v172;
							v176 = v173;
							break 'b27;
						} else {
							v176 = splat(0u32 as u32);
							break 'b27;
						}
					}
					'b33: {
						if ((2u32 < v62)) {
							v182 = v15.wrapping_add((((2u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v184 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v186 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v182, ((v184 as u16)), v114);
							v187 = v186;
							v190 = v187;
							break 'b33;
						} else {
							v190 = splat(0u32 as u32);
							break 'b33;
						}
					}
					'b41: {
						if ((3u32 < v62)) {
							v196 = v15.wrapping_add((((3u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v198 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v200 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v196, ((v198 as u16)), v114);
							v201 = v200;
							v204 = v201;
							break 'b41;
						} else {
							v204 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						v205 = fla((cx.fp as u64).wrapping_add(19968), 4);
						if ((4u32 < v62)) {
							v211 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v213 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v215 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v211, ((v213 as u16)), v114);
							v216 = v215;
							v219 = v216;
							break 'b50;
						} else {
							v219 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<1> = v219; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
						if ((5u32 < v62)) {
							v226 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v228 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v230 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v226, ((v228 as u16)), v114);
							v231 = v230;
							v234 = v231;
							break 'b60;
						} else {
							v234 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v240 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v242 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v244 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v240, ((v242 as u16)), v114);
							v245 = v244;
							v248 = v245;
							break 'b66;
						} else {
							v248 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v254 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v256 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v258 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v254, ((v256 as u16)), v114);
							v259 = v258;
							v262 = v259;
							break 'b71;
						} else {
							v262 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v264 = orr_r(v162, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v266 = orr_r(v190, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v204.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
					v269 = orr_r(v267, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v271 = orr_r(v248, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v280 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v282 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v284 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v280, ((v282 as u16)), v114);
								v285 = v284;
								v288 = v285;
								break 'b76;
							} else {
								v288 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v294 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v296 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v298 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v294, ((v296 as u16)), v114);
								v299 = v298;
								v302 = v299;
								break 'b79;
							} else {
								v302 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v308 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v310 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v312 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v308, ((v310 as u16)), v114);
								v313 = v312;
								v316 = v313;
								break 'b82;
							} else {
								v316 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v322 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v324 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v326 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v322, ((v324 as u16)), v114);
								v327 = v326;
								v330 = v327;
								break 'b85;
							} else {
								v330 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v336 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v338 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v340 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v336, ((v338 as u16)), v114);
								v341 = v340;
								v344 = v341;
								break 'b88;
							} else {
								v344 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v350 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v352 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v354 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v350, ((v352 as u16)), v114);
								v355 = v354;
								v358 = v355;
								break 'b91;
							} else {
								v358 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v364 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v366 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v368 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v364, ((v366 as u16)), v114);
								v369 = v368;
								v372 = v369;
								break 'b94;
							} else {
								v372 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v378 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v380 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v382 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v378, ((v380 as u16)), v114);
								v383 = v382;
								v386 = v383;
								break 'b97;
							} else {
								v386 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v388 = orr_r(v288, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v302.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v390 = orr_r(v316, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v392 = orr_r(v344, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v358.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v394 = orr_r(v372, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v386.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v264, v266, v269, v271, v388, v390, v392, v394);
						break 'b17;
					} else {
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v264, v266, v269, v271, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v132, v133, v134, v135, v136, v137, v138, v139) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v140 = add_r(v112, splat(1u32 as u32));
			v144 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v140.0[r], v118.0[r])));
			v148 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v118.0[r])));
			v149 = add_r(v148, v108);
			(v396, v397, v398, v399, v400) = (v118, v149, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v401 = any(&v396);
				if v401 {
					v404 = clt_r(v397, v144);
					v405 = and_r(v396, v404);
					v406 = any(&v405);
					if v406 {
						v410 = mul64(cat_w(v397, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v412 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v397.0[r], v405.0[r])));
						v413 = v412;
						(v416, v417, v418) = (v405, 0u32, v413);
						'l32: loop {
							'b40: {
								v419 = any(&v416);
								if v419 {
									'b42: {
										v433 = (v417 < v64);
										if v433 {
											v438 = bsl_r(v416, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v418.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v433 { u32::MAX } else { 0 }));
											v441 = v438;
											break 'b42;
										} else {
											v441 = splat(if v433 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v442 = v441;
									v443 = and_r(v416, v442);
									v444 = any(&v443);
									if v444 {
										'b57: {
											v446 = fla((cx.fp as u64).wrapping_add(19968), 4);
											{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v418.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v443.0[r], v.0[r], o)); } }
											v451 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
											v455 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v451.0[r], v443.0[r])));
											v456 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
											v457 = add_r(v456, splat(1u32 as u32));
											v461 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v457.0[r], v443.0[r])));
											v462 = and_r(v455, splat(65535u32 as u32));
											v463 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v455.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v121 {
												v466 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v462.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v470 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v466, splat(0u32 as u32)), splat(1))), v132);
												v475 = orr_r(v470, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v466, splat(1u32 as u32)), splat(1))), v133));
												v480 = orr_r(v475, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v466, splat(2u32 as u32)), splat(1))), v134));
												v485 = orr_r(v480, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v466, splat(3u32 as u32)), splat(1))), v135));
												v489 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v485.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v462, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v492 = v489;
												break 'b57;
											} else {
												if v122 {
													v510 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v462.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v514 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(0u32 as u32)), splat(1))), v132);
													v519 = orr_r(v514, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(1u32 as u32)), splat(1))), v133));
													v524 = orr_r(v519, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(2u32 as u32)), splat(1))), v134));
													v529 = orr_r(v524, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(3u32 as u32)), splat(1))), v135));
													v534 = orr_r(v529, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(4u32 as u32)), splat(1))), v136));
													v539 = orr_r(v534, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(5u32 as u32)), splat(1))), v137));
													v544 = orr_r(v539, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(6u32 as u32)), splat(1))), v138));
													v549 = orr_r(v544, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(7u32 as u32)), splat(1))), v139));
													v553 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v549.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v462, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v492 = v553;
													break 'b57;
												} else {
													v558 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v462, splat(v68 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v562 = i445bf51bda385124(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v443, v558, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v455.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v114);
													v563 = v562;
													v492 = v563;
													break 'b57;
												}
											}
										}
										'b65: {
											v493 = ceq_r(v463, splat(1u32 as u32));
											v494 = clt_r(v492, v461);
											v495 = and_r(v493, splat(1));
											v497 = and_r(v495, and_r(v494, splat(1)));
											v498 = ceq_r(v463, splat(0u32 as u32));
											v499 = ceq_r(v492, v461);
											v500 = and_r(v498, splat(1));
											v504 = cne_r(orr_r(v497, and_r(v500, and_r(v499, splat(1)))), R([vdupq_n_u32(0); 1]));
											v506 = ceq_r(v463, splat(2u32 as u32));
											v507 = and_r(v443, v506);
											v508 = any(&v507);
											if v508 {
												v568 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v461, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v570 = and_r(v492, splat(0xffff));
												v571 = clt_r(v570, splat(512u32 as u32));
												v572 = v571;
												v573 = and_r(v507, v572);
												v578 = lda_u32(add64(v568, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v573);
												v584 = bsl_r(v507, and_r(v571, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v578.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v570, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v504);
												v587 = v584;
												break 'b65;
											} else {
												v587 = v504;
												break 'b65;
											}
										}
										v588 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
										v591 = add_r(v588, sub_r(splat(3u32 as u32), and_r(v587, splat(1))));
										v595 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v591.0[r], v443.0[r])));
										v598 = bsl_r(v443, v595, v418);
										if v444 {
											v600 = v417.wrapping_add(1u32);
											(v416, v417, v418) = (v443, v600, v598);
											continue 'l32;
										} else {
											v421 = v598;
											break 'b40;
										}
									} else {
										v421 = v418;
										break 'b40;
									}
								} else {
									v421 = v418;
									break 'b40;
								}
							}
							'b49: {
								v422 = v421;
								v424 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v422.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v425 = and_r(v405, v424);
								v426 = f32::from_bits(2143289344u32 as u32);
								v427 = bsl_r(v425, splat(v426.to_bits()), v399);
								v428 = bsl_r(v425, splat(v426.to_bits()), v400);
								v429 = orr_r(v398, v425);
								v430 = bic_r(v405, v429);
								v431 = any(&v430);
								if v431 {
									v605 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v422, splat((1i64 as i32) as u32)));
									v606 = fla((cx.fp as u64).wrapping_add(19968), 4);
									v608 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v397.0[r], v430.0[r])));
									{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<1> = v608; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v430.0[r], v.0[r], o)); } }
									v610 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
									v611 = mul_r(splat(2u32 as u32), v605);
									v615 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v611.0[r], v430.0[r])));
									v616 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v610.0[r], v615.0[r], v428.0[r])));
									v617 = bsl_r(v430, v616, v428);
									v618 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
									v619 = add_r(v611, splat(1u32 as u32));
									v623 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v619.0[r], v430.0[r])));
									v624 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v618.0[r], v623.0[r], v427.0[r])));
									v625 = bsl_r(v430, v624, v427);
									(v628, v629) = (v625, v617);
									break 'b49;
								} else {
									(v628, v629) = (v427, v428);
									break 'b49;
								}
							}
							if v431 {
								v631 = add_r(v397, splat(v66 as u32));
								(v396, v397, v398, v399, v400) = (v430, v631, v429, v628, v629);
								continue 'l21;
							} else {
								(v125, v126) = (v629, v628);
								break 'b14;
							}
						}
					} else {
						(v125, v126) = (v400, v399);
						break 'b14;
					}
				} else {
					(v125, v126) = (v400, v399);
					break 'b14;
				}
			}
		} else {
			(v125, v126) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b22: {
		if ((v66 != 1u32)) {
			v635 = mul_r(splat((2i64 as i32) as u32), v102);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(v635), splat64(4u64 as u64))), v125);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v635, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v126);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(576) as *mut u32).write_unaligned(v66);
	(st.add(592) as *mut u32).write_unaligned(v105);
	(st.add(608) as *mut R<1>).write_unaligned(v107);
	(st.add(672) as *mut R<1>).write_unaligned(v108);
	(st.add(736) as *mut R<1>).write_unaligned(v116);
	(st.add(800) as *mut R<1>).write_unaligned(v117);
	(st.add(864) as *mut R<1>).write_unaligned(v118);
	(st.add(928) as *mut bool).write_unaligned(v119);
	(st.add(944) as *mut R<1>).write_unaligned(v125);
	(st.add(1008) as *mut R<1>).write_unaligned(v126);
	return 1;
}

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf388614afd1dd23(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<1> {
	let mut v10: R<1>;
	let mut v25: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: i64;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: i64;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: bool;
	let mut v121: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v123: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: u64;
	let mut v143: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: u32;
	'b3: {
		v10 = k;
		v25 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v25 == 2u32)) {
			v29 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = add_r(splat(v29 as u32), a5);
			v34 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v30.0[r], v10.0[r])));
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
				v54 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v50.0[r], v10.0[r])));
				v56 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v57 = a0.wrapping_add(12u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v60 = clt_r(v54, splat(v58 as u32));
				v61 = bic_r(v10, v60);
				v62 = (((base_on(&v61, (v57 as u64)) as u64)) as *const u32).read_unaligned();
				v64 = add_r(splat(v56 as u32), bsl_r(v61, splat(v62 as u32), v54));
				v68 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a4 as u64))) as *const u32, v64.0[r], v10.0[r])));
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
									v138 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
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

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic06430f3a65a1862(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v1: R<1>;
	let mut v79: u64;
	let mut v58: R<1>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v164: u64;
	let mut v165: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v1 = (st.add(16) as *const R<1>).read_unaligned();
	v79 = (st.add(80) as *const u64).read_unaligned();
	v158 = ceq_r(v58, splat(0u32 as u32));
	v159 = and_r(v1, v158);
	v160 = any(&v159);
	if v160 {
		v164 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v165 = v79.wrapping_add(0u64);
		core::ptr::copy((v165 as u64) as *const u8, (v164 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `packBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5773d4fe40fe019(cx: Cx) {
	let mut v3: R<1>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v77: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	'b5: {
		v3 = R([vdupq_n_u32(u32::MAX); 1]);
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 1]);
		v15 = (((v4 as u64)) as *const u32).read_unaligned();
		v17 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v4.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v52 = cge_r(v50, splat(v19 as u32));
	v53 = bic_r(v3, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = mul_r(splat(32u32 as u32), v50);
			v57 = bsl_r(v53, { let w0 = words1(v56); let w1 = words1(splat(v17 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			if v54 {
				(v60, v61, v62, v63) = (v53, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v64 = add_r(v57, splat(v61 as u32));
						v65 = cge_r(v64, splat(v15 as u32));
						v66 = mul_r(v64, splat(v17 as u32));
						v70 = orr_r(v65, cge_r(v66, add_r(v56, splat(32u32 as u32))));
						v71 = and_r(v60, v70);
						v72 = orr_r(v62, v71);
						v73 = bic_r(v60, v72);
						v74 = bic_r(v73, v52);
						v75 = any(&v74);
						if v75 {
							v81 = v66;
							v83 = sub_r(v81, v56);
							v87 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v64.0[r], v74.0[r])));
							v89 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v90 = bic_r(v74, v89);
							v92 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v87.0[r], vreinterpretq_s32_u32(vandq_u32(v83.0[r], vdupq_n_u32(31))))));
							v98 = bsl_r(v74, orr_r(v63, bsl_r(v90, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v87.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v83).0[r], vdupq_n_u32(31))))))), v92)), v63);
							v101 = v98;
							break 'b20;
						} else {
							v101 = v63;
							break 'b20;
						}
					}
					if v75 {
						v103 = v61.wrapping_add(1u32);
						if v75 {
							if ((v103 < 34u32)) {
								(v60, v61, v62, v63) = (v74, v103, v72, v101);
								continue 'l14;
							} else {
								v77 = v101;
								break 'b15;
							}
						} else {
							v77 = v101;
							break 'b15;
						}
					} else {
						v77 = v101;
						break 'b15;
					}
				}
			} else {
				v77 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v54 {
			{ let v: R<1> = v77; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v53.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0e92354ca71976e(cx: Cx, k: R<1>) {
	let mut v14: R<1>;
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
	let mut v26: u32;
	let mut v32: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v88: u32;
	let mut v93: u32;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v129: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v171: u64;
	let mut v173: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v491: R<1>;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<2>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v507: bool;
	let mut v185: u64;
	let mut v187: u32;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v772: u32;
	let mut v194: R<2>;
	let mut v516: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v523: u32;
	let mut v524: R<1>;
	let mut v200: u64;
	let mut v202: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v525: bool;
	let mut v775: u32;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v210: R<2>;
	let mut v541: bool;
	let mut v527: R<1>;
	let mut v777: u16;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v781: R<1>;
	let mut v782: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: u32;
	let mut v788: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v796: R<1>;
	let mut v798: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v831: R<1>;
	let mut v834: R<2>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v840: R<2>;
	let mut v841: R<1>;
	let mut v216: u64;
	let mut v218: u32;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: f32;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v823: u32;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v737: R<1>;
	let mut v742: R<2>;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v746: R<2>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v554: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v563: R<2>;
	let mut v564: u64;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v570: R<2>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: bool;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v590: R<1>;
	let mut v595: R<1>;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v769: R<1>;
	let mut v245: u64;
	let mut v247: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v641: R<1>;
	let mut v646: R<1>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v662: R<1>;
	let mut v667: R<1>;
	let mut v672: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v682: R<1>;
	let mut v687: R<2>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v697: R<2>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v707: R<1>;
	let mut v713: R<1>;
	let mut v716: R<1>;
	let mut v259: u64;
	let mut v261: u32;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v729: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v298: R<2>;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v320: u64;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v334: u64;
	let mut v336: u32;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v376: u64;
	let mut v378: u32;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v390: u64;
	let mut v392: u32;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	'b5: {
		v14 = k;
		v15 = (*cx.argv.add(0) as u64);
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v32 = R([vdupq_n_u32(0); 1]);
		v57 = (((v15 as u64)) as *const u32).read_unaligned();
		v59 = (((v15.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v15.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v15.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v70 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v74 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v70 >= v74)) {
				return;
			} else {
				v79 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v84 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v79 >= v84)) {
					return;
				} else {
					v88 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v93 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v88 >= v93)) {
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
		v98 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v99 = iota(cx.lid0);
		v100 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v101 = and_r(v99, splat(0xffff));
		v104 = ((((v100 as u16)) as u32)).checked_div(v65).unwrap_or(0);
		v105 = v101;
		v106 = bsl_r(v14, { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v107 = bsl_r(v14, { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v109 = add_r(splat(v98.wrapping_mul(v104) as u32), v106);
		v110 = (v65 == 1u32);
		if v110 {
			v112 = cge_r(v109, splat(v57 as u32));
			v115 = v112;
			break 'b12;
		} else {
			v115 = splat(if v110 { u32::MAX } else { 0 });
			break 'b12;
		}
	}
	v116 = v115;
	v117 = and_r(v14, v116);
	v118 = bic_r(v14, v117);
	v119 = any(&v118);
	if v119 {
		'b19: {
			v121 = v57.checked_div(v59).unwrap_or(0);
			v122 = bsl_r(v118, { let w0 = words1(v109); let w1 = words1(splat(v121 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v124 = sub_r(v109, mul_r(v122, splat(v121 as u32)));
			v126 = add_r(mul_r(v124, splat(v59 as u32)), v122);
			v127 = clt_r(v109, splat(v57 as u32));
			v128 = (v61 <= 8u32);
			v129 = (v61 <= 16u32);
			if v129 {
				'b22: {
					v134 = and_r(v127, ceq_r(v107, splat(0u32 as u32)));
					v135 = and_r(v118, v134);
					v136 = any(&v135);
					if v136 {
						'b25: {
							if ((0u32 < v61)) {
								v171 = v16.wrapping_add((((0u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v173 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v175 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v171, ((v173 as u16)), v124);
								v176 = v175;
								v179 = v176;
								break 'b25;
							} else {
								v179 = splat(0u32 as u32);
								break 'b25;
							}
						}
						'b38: {
							if ((1u32 < v61)) {
								v185 = v16.wrapping_add((((1u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v187 = (((v17.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v189 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v185, ((v187 as u16)), v124);
								v190 = v189;
								v193 = v190;
								break 'b38;
							} else {
								v193 = splat(0u32 as u32);
								break 'b38;
							}
						}
						'b49: {
							v194 = fla((cx.fp as u64).wrapping_add(18176), 4);
							if ((2u32 < v61)) {
								v200 = v16.wrapping_add((((2u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v202 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v204 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v200, ((v202 as u16)), v124);
								v205 = v204;
								v208 = v205;
								break 'b49;
							} else {
								v208 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = v208; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v135.0[r], v.0[r], o)); } }
							v210 = fla((cx.fp as u64).wrapping_add(18432), 4);
							if ((3u32 < v61)) {
								v216 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v218 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v220 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v216, ((v218 as u16)), v124);
								v221 = v220;
								v224 = v221;
								break 'b62;
							} else {
								v224 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = v224; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v135.0[r], v.0[r], o)); } }
							if ((4u32 < v61)) {
								v231 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v233 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v231, ((v233 as u16)), v124);
								v236 = v235;
								v239 = v236;
								break 'b75;
							} else {
								v239 = splat(0u32 as u32);
								break 'b75;
							}
						}
						'b85: {
							if ((5u32 < v61)) {
								v245 = v16.wrapping_add((((5u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v247 = (((v17.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v249 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v245, ((v247 as u16)), v124);
								v250 = v249;
								v253 = v250;
								break 'b85;
							} else {
								v253 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b91: {
							if ((6u32 < v61)) {
								v259 = v16.wrapping_add((((6u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v261 = (((v17.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v263 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v259, ((v261 as u16)), v124);
								v264 = v263;
								v267 = v264;
								break 'b91;
							} else {
								v267 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b96: {
							if ((7u32 < v61)) {
								v273 = v16.wrapping_add((((7u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v275 = (((v17.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v277 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v273, ((v275 as u16)), v124);
								v278 = v277;
								v281 = v278;
								break 'b96;
							} else {
								v281 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v284 = bsl_r(v135, orr_r(v179, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v285 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
						v286 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
						v289 = bsl_r(v135, orr_r(v285, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v286.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v292 = bsl_r(v135, orr_r(v239, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v253.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v295 = bsl_r(v135, orr_r(v267, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v128)) {
							'b101: {
								v298 = fla((cx.fp as u64).wrapping_add(19712), 4);
								if ((8u32 < v61)) {
									v305 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v307 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v309 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v305, ((v307 as u16)), v124);
									v310 = v309;
									v313 = v310;
									break 'b101;
								} else {
									v313 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<1> = v313; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v135.0[r], v.0[r], o)); } }
								if ((9u32 < v61)) {
									v320 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v322 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v324 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v320, ((v322 as u16)), v124);
									v325 = v324;
									v328 = v325;
									break 'b104;
								} else {
									v328 = splat(0u32 as u32);
									break 'b104;
								}
							}
							'b107: {
								if ((10u32 < v61)) {
									v334 = v16.wrapping_add((((10u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v336 = (((v17.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v338 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v334, ((v336 as u16)), v124);
									v339 = v338;
									v342 = v339;
									break 'b107;
								} else {
									v342 = splat(0u32 as u32);
									break 'b107;
								}
							}
							'b110: {
								if ((11u32 < v61)) {
									v348 = v16.wrapping_add((((11u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v350 = (((v17.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v352 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v348, ((v350 as u16)), v124);
									v353 = v352;
									v356 = v353;
									break 'b110;
								} else {
									v356 = splat(0u32 as u32);
									break 'b110;
								}
							}
							'b113: {
								if ((12u32 < v61)) {
									v362 = v16.wrapping_add((((12u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v364 = (((v17.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v366 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v362, ((v364 as u16)), v124);
									v367 = v366;
									v370 = v367;
									break 'b113;
								} else {
									v370 = splat(0u32 as u32);
									break 'b113;
								}
							}
							'b116: {
								if ((13u32 < v61)) {
									v376 = v16.wrapping_add((((13u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v378 = (((v17.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v380 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v376, ((v378 as u16)), v124);
									v381 = v380;
									v384 = v381;
									break 'b116;
								} else {
									v384 = splat(0u32 as u32);
									break 'b116;
								}
							}
							'b119: {
								if ((14u32 < v61)) {
									v390 = v16.wrapping_add((((14u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v392 = (((v17.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
									v394 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v390, ((v392 as u16)), v124);
									v395 = v394;
									v398 = v395;
									break 'b119;
								} else {
									v398 = splat(0u32 as u32);
									break 'b119;
								}
							}
							'b122: {
								if ((15u32 < v61)) {
									v404 = v16.wrapping_add((((15u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v406 = (((v17.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
									v408 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v135, v404, ((v406 as u16)), v124);
									v409 = v408;
									v412 = v409;
									break 'b122;
								} else {
									v412 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v413 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
							v416 = bsl_r(v135, orr_r(v413, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v328.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v419 = bsl_r(v135, orr_r(v342, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v422 = bsl_r(v135, orr_r(v370, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v384.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v425 = bsl_r(v135, orr_r(v398, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v412.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							(v158, v159, v160, v161, v162, v163, v164, v165) = (v284, v289, v292, v295, v416, v419, v422, v425);
							break 'b22;
						} else {
							(v158, v159, v160, v161, v162, v163, v164, v165) = (v284, v289, v292, v295, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b22;
						}
					} else {
						(v158, v159, v160, v161, v162, v163, v164, v165) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b22;
					}
				}
				if ((v65 > 1u32)) {
					v427 = v158;
					v428 = and_r(v106, splat(0xffff));
					v429 = fla((cx.fp as u64).wrapping_add(23552), 4);
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v427; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
					v431 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
					v432 = v431;
					v433 = v428;
					v434 = { let v = words1(v432); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v436 = v434;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v159; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
					v439 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
					v441 = { let v = words1(v439); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v443 = v441;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v160; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
					v446 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
					v448 = { let v = words1(v446); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v450 = v448;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v161; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
					v453 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
					v455 = { let v = words1(v453); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v457 = v455;
					if ((!v128)) {
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v162; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
						v463 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
						v465 = { let v = words1(v463); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v467 = v465;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v163; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
						v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
						v472 = { let v = words1(v470); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v474 = v472;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v164; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
						v477 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
						v479 = { let v = words1(v477); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v481 = v479;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v165; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
						v484 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
						v486 = { let v = words1(v484); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v488 = v486;
						(v139, v140, v141, v142, v143, v144, v145, v146) = (v436, v443, v450, v457, v467, v474, v481, v488);
						break 'b19;
					} else {
						(v139, v140, v141, v142, v143, v144, v145, v146) = (v436, v443, v450, v457, v162, v163, v164, v165);
						break 'b19;
					}
				} else {
					(v139, v140, v141, v142, v143, v144, v145, v146) = (v158, v159, v160, v161, v162, v163, v164, v165);
					break 'b19;
				}
			} else {
				(v139, v140, v141, v142, v143, v144, v145, v146) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b29: {
			v147 = fla((cx.fp as u64).wrapping_add(18176), 4);
			{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
			v149 = fla((cx.fp as u64).wrapping_add(18432), 4);
			{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
			v151 = v127;
			v152 = and_r(v118, v151);
			v153 = any(&v152);
			if v153 {
				v491 = add_r(v122, splat(1u32 as u32));
				v495 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v491.0[r], v152.0[r])));
				v499 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v122.0[r], v152.0[r])));
				v500 = add_r(v499, v107);
				(v504, v505, v506) = (v152, v500, v32);
				'l28: loop {
					v507 = any(&v504);
					if v507 {
						v510 = clt_r(v505, v495);
						v511 = and_r(v504, v510);
						v512 = any(&v511);
						if v512 {
							v516 = mul64(cat_w(v505, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v518 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v505.0[r], v511.0[r])));
							v519 = v518;
							(v522, v523, v524) = (v511, 0u32, v519);
							'l45: loop {
								'b59: {
									v525 = any(&v522);
									if v525 {
										'b63: {
											v541 = (v523 < v63);
											if v541 {
												v546 = bsl_r(v522, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v524.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v541 { u32::MAX } else { 0 }));
												v549 = v546;
												break 'b63;
											} else {
												v549 = splat(if v541 { u32::MAX } else { 0 });
												break 'b63;
											}
										}
										v550 = v549;
										v551 = and_r(v522, v550);
										v552 = any(&v551);
										if v552 {
											'b82: {
												v554 = fla((cx.fp as u64).wrapping_add(19712), 4);
												{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<1> = v524; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v551.0[r], v.0[r], o)); } }
												v558 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
												v559 = mul_r(v558, splat(2u32 as u32));
												v563 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v551, v559), 8);
												v564 = v18.wrapping_add(8u64);
												v565 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
												v566 = mul_r(v565, splat(2u32 as u32));
												v570 = ld_u64((0u64.wrapping_add((v564 as u64))) as *const u8, ix_on(v551, v566), 8);
												v571 = lo::<1, 2>(v563);
												v573 = lo::<1, 2>(shr64(v563, (32u64 as u32) % 64));
												v574 = lo::<1, 2>(v570);
												v576 = lo::<1, 2>(shr64(v570, (32u64 as u32) % 64));
												v577 = and_r(v571, splat(65535u32 as u32));
												v578 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v128 {
													v581 = fla((cx.fp as u64).wrapping_add(23552), 4);
													{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v577; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v551.0[r], v.0[r], o)); } }
													v583 = fla((cx.fp as u64).wrapping_add(24576), 4);
													{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v142; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v551.0[r], v.0[r], o)); } }
													v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
													v586 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v585.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v590 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(0u32 as u32)), splat(1))), v139);
													v595 = orr_r(v590, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(1u32 as u32)), splat(1))), v140));
													v600 = orr_r(v595, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(2u32 as u32)), splat(1))), v141));
													v603 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(3u32 as u32)), splat(1)));
													v604 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
													v606 = orr_r(v600, and_r(v603, v604));
													v607 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
													v611 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v606.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v607, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v614 = v611;
													break 'b82;
												} else {
													if v129 {
														v632 = fla((cx.fp as u64).wrapping_add(23552), 4);
														{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v577; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v551.0[r], v.0[r], o)); } }
														v634 = fla((cx.fp as u64).wrapping_add(24576), 4);
														{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v142; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v551.0[r], v.0[r], o)); } }
														v636 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
														v637 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v636.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v641 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(0u32 as u32)), splat(1))), v139);
														v646 = orr_r(v641, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(1u32 as u32)), splat(1))), v140));
														v651 = orr_r(v646, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(2u32 as u32)), splat(1))), v141));
														v654 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(3u32 as u32)), splat(1)));
														v655 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
														v657 = orr_r(v651, and_r(v654, v655));
														v662 = orr_r(v657, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(4u32 as u32)), splat(1))), v143));
														v667 = orr_r(v662, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(5u32 as u32)), splat(1))), v144));
														v672 = orr_r(v667, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(6u32 as u32)), splat(1))), v145));
														v677 = orr_r(v672, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(7u32 as u32)), splat(1))), v146));
														v678 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
														v682 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v677.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v678, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v614 = v682;
														break 'b82;
													} else {
														v687 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v577, splat(v67 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v691 = i445bf51bda385124(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v551, v687, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v124);
														v692 = v691;
														v614 = v692;
														break 'b82;
													}
												}
											}
											'b90: {
												v615 = ceq_r(v578, splat(1u32 as u32));
												v616 = clt_r(v614, v573);
												v617 = and_r(v615, splat(1));
												v619 = and_r(v617, and_r(v616, splat(1)));
												v620 = ceq_r(v578, splat(0u32 as u32));
												v621 = ceq_r(v614, v573);
												v622 = and_r(v620, splat(1));
												v626 = cne_r(orr_r(v619, and_r(v622, and_r(v621, splat(1)))), R([vdupq_n_u32(0); 1]));
												v628 = ceq_r(v578, splat(2u32 as u32));
												v629 = and_r(v551, v628);
												v630 = any(&v629);
												if v630 {
													v697 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v573, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v699 = and_r(v614, splat(0xffff));
													v700 = clt_r(v699, splat(512u32 as u32));
													v701 = v700;
													v702 = and_r(v629, v701);
													v707 = lda_u32(add64(v697, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v699.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v702);
													v713 = bsl_r(v629, and_r(v700, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v707.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v699, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v626);
													v716 = v713;
													break 'b90;
												} else {
													v716 = v626;
													break 'b90;
												}
											}
											v718 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v716, splat(1)));
											v719 = and_r(v718, v574);
											v725 = bsl_r(v551, orr_r(v719, and_r(mvn_r(v718), v576)), v524);
											v726 = bic_r(v551, v117);
											v727 = any(&v726);
											if v727 {
												v729 = v523.wrapping_add(1u32);
												(v522, v523, v524) = (v726, v729, v725);
												continue 'l45;
											} else {
												v527 = v725;
												break 'b59;
											}
										} else {
											v527 = v524;
											break 'b59;
										}
									} else {
										v527 = v524;
										break 'b59;
									}
								}
								'b72: {
									v528 = bic_r(v511, v117);
									v529 = v527;
									v531 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v529.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v532 = and_r(v528, v531);
									v533 = f32::from_bits(2143289344u32 as u32);
									{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = splat(v533.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v532.0[r], v.0[r], o)); } }
									{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = splat(v533.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v532.0[r], v.0[r], o)); } }
									v536 = orr_r(v506, v532);
									v537 = bic_r(v528, v536);
									v538 = bic_r(v537, v117);
									v539 = any(&v538);
									if v539 {
										v734 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v529, splat((1i64 as i32) as u32)));
										v735 = fla((cx.fp as u64).wrapping_add(19712), 4);
										v737 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v505.0[r], v538.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<1> = v737; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v538.0[r], v.0[r], o)); } }
										v742 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v538, v734), 8);
										v743 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
										v745 = (lo::<1, 2>(v742));
										v746 = fla((cx.fp as u64).wrapping_add(23552), 4);
										{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v745; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v538.0[r], v.0[r], o)); } }
										v748 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
										v749 = v748;
										v750 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
										v751 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v743.0[r], v749.0[r], v750.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = v751; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v538.0[r], v.0[r], o)); } }
										v753 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
										{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = ((lo::<1, 2>(shr64(v742, (32u64 as u32) % 64)))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v538.0[r], v.0[r], o)); } }
										v758 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
										v759 = v758;
										v760 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
										v761 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v753.0[r], v759.0[r], v760.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = v761; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v538.0[r], v.0[r], o)); } }
										break 'b72;
									} else {
										break 'b72;
									}
								}
								v765 = bic_r(v511, v536);
								v766 = bic_r(v765, v117);
								v767 = any(&v766);
								if v767 {
									v769 = add_r(v505, splat(v65 as u32));
									(v504, v505, v506) = (v766, v769, v536);
									continue 'l28;
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
			} else {
				break 'b29;
			}
		}
		if v119 {
			'b48: {
				v772 = v65.wrapping_shr(1u32 as u32);
				if v119 {
					if ((v772 > 0u32)) {
						v775 = v772;
						'l52: loop {
							v777 = (v775.wrapping_mul(v104) as u16);
							v778 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
							v779 = fla((cx.fp as u64).wrapping_add(23552), 4);
							{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v778; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
							v781 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
							v782 = fla((cx.fp as u64).wrapping_add(24576), 4);
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v781; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
							v784 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
							v785 = v784;
							v786 = v785;
							v787 = (v777 as u32);
							v788 = { let v = words1(v786); let l = words1(splat(v787 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v788; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
							v791 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
							v792 = v791;
							v793 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v793.0[r], v792.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
							v796 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v796; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
							v798 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v798; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
							v800 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
							v801 = v800;
							v803 = { let v = words1(v801); let l = words1(splat(v787 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v803; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
							v806 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
							v807 = v806;
							v808 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v808.0[r], v807.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
							if v119 {
								v823 = v775.wrapping_shr(1u32 as u32);
								if v119 {
									if ((v823 > 0u32)) {
										v775 = v823;
										continue 'l52;
									} else {
										break 'b48;
									}
								} else {
									break 'b48;
								}
							} else {
								break 'b48;
							}
						}
					} else {
						break 'b48;
					}
				} else {
					break 'b48;
				}
			}
			v814 = and_r(v127, ceq_r(v107, splat(0u32 as u32)));
			v815 = and_r(v118, v814);
			v816 = any(&v815);
			if v816 {
				v831 = mul_r(splat(2u32 as u32), v126);
				v834 = add64(splat64(v24 as u64), mul64(cat_w(v831, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v835 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v835, v831, v815); for r in 0..1 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v837 = add_r(v831, splat(1u32 as u32));
				v840 = add64(splat64(v24 as u64), mul64(cat_w(v837, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v841 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v841, v837, v815); for r in 0..1 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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


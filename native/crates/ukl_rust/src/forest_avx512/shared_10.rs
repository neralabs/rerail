//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie10109101f195e22(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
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
		v13 = mul_r(a1, a2);
		v14 = R([{ let r = 0usize; vshlq_u32(v13.0[r], vdupq_n_s32(-5)) }]);
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = a1;
		v22 = { let (_a, _b) = (v17, and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(v17, v23), splat(0xffff));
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

/// `predictValuesForestKernel`'s region 1 (Split(514, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a117baaa098276(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v19: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v523: R<1>;
	let mut v528: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v537: u32;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v557: R<1>;
	let mut v562: R<1>;
	let mut v542: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v573: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 1]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(576) as *const u32).read_unaligned();
	v110 = (st.add(592) as *const u32).read_unaligned();
	v112 = (st.add(608) as *const R<1>).read_unaligned();
	v113 = (st.add(672) as *const R<1>).read_unaligned();
	v121 = (st.add(736) as *const R<1>).read_unaligned();
	v126 = (st.add(800) as *const R<1>).read_unaligned();
	v127 = (st.add(864) as *const R<1>).read_unaligned();
	v128 = (st.add(928) as *const bool).read_unaligned();
	v134 = (st.add(944) as *const R<1>).read_unaligned();
	v135 = (st.add(1008) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v523 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v134, v523, v127); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v528 = add_r(v523, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v135, v528, v127); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v520 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v521 = any(&v520);
		if v521 {
			'b11: {
				if v521 {
					if ((0u32 < v73)) {
						(v537, v538, v539) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v542 = mul_r(splat(2u32 as u32), add_r(splat(v537.wrapping_mul(v110) as u32), v112));
							v546 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v542.0[r], v520.0[r]) }]);
							v547 = R([{ let r = 0usize; vfaddq_f32_bits(v538.0[r], v546.0[r]) }]);
							v548 = add_r(v542, splat(1u32 as u32));
							v552 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v548.0[r], v520.0[r]) }]);
							v553 = R([{ let r = 0usize; vfaddq_f32_bits(v539.0[r], v552.0[r]) }]);
							if v521 {
								v573 = v537.wrapping_add(1u32);
								if v521 {
									if ((v573 < v73)) {
										(v537, v538, v539) = (v573, v547, v553);
										continue 'l12;
									} else {
										(v555, v556) = (v547, v553);
										break 'b11;
									}
								} else {
									(v555, v556) = (v547, v553);
									break 'b11;
								}
							} else {
								(v555, v556) = (v547, v553);
								break 'b11;
							}
						}
					} else {
						(v555, v556) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v555, v556) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v557 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v555, v557, v520); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v562 = add_r(v557, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v556, v562, v520); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief44cb7a3e91d27e(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v503: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v306: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v307: bool;
	let mut v321: bool;
	let mut v309: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: f32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v336: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v373: R<1>;
	let mut v420: R<1>;
	let mut v375: R<1>;
	let mut v379: R<1>;
	let mut v384: R<1>;
	let mut v389: R<1>;
	let mut v394: R<1>;
	let mut v399: R<1>;
	let mut v404: R<1>;
	let mut v409: R<1>;
	let mut v414: R<1>;
	let mut v418: R<1>;
	let mut v499: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v441: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v451: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v472: u32;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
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
		v112 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
		v113 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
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
				if ((0u32 < v69)) {
					v140 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(0u64), v119);
					v143 = v140;
					break 'b15;
				} else {
					v143 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v147 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(32u64), v119);
					v150 = v147;
					break 'b21;
				} else {
					v150 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v154 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(64u64), v119);
					v157 = v154;
					break 'b24;
				} else {
					v157 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v161 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(96u64), v119);
					v164 = v161;
					break 'b27;
				} else {
					v164 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v168 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(128u64), v119);
					v171 = v168;
					break 'b30;
				} else {
					v171 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v175 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(160u64), v119);
					v178 = v175;
					break 'b33;
				} else {
					v178 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v182 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(192u64), v119);
					v185 = v182;
					break 'b36;
				} else {
					v185 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v189 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(224u64), v119);
					v192 = v189;
					break 'b39;
				} else {
					v192 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v194 = orr_r(v143, R([{ let r = 0usize; vshlq_u32(v150.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v196 = orr_r(v157, R([{ let r = 0usize; vshlq_u32(v164.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v198 = orr_r(v171, R([{ let r = 0usize; vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v200 = orr_r(v185, R([{ let r = 0usize; vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v222 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(256u64), v119);
							v225 = v222;
							break 'b45;
						} else {
							v225 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v229 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(288u64), v119);
							v232 = v229;
							break 'b51;
						} else {
							v232 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v236 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(320u64), v119);
							v239 = v236;
							break 'b57;
						} else {
							v239 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v243 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(352u64), v119);
							v246 = v243;
							break 'b65;
						} else {
							v246 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v250 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(384u64), v119);
							v253 = v250;
							break 'b74;
						} else {
							v253 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v257 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(416u64), v119);
							v260 = v257;
							break 'b82;
						} else {
							v260 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v264 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(448u64), v119);
							v267 = v264;
							break 'b88;
						} else {
							v267 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v271 = id68a1e9313477193(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(480u64), v119);
							v274 = v271;
							break 'b93;
						} else {
							v274 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v276 = orr_r(v225, R([{ let r = 0usize; vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v278 = orr_r(v239, R([{ let r = 0usize; vshlq_u32(v246.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v280 = orr_r(v253, R([{ let r = 0usize; vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v282 = orr_r(v267, R([{ let r = 0usize; vshlq_u32(v274.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					(v206, v207, v208, v209) = (v276, v278, v280, v282);
					break 'b44;
				} else {
					(v206, v207, v208, v209) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v210 = add_r(v117, splat(1u32 as u32));
			v214 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v210.0[r], v128.0[r]) }]);
			v218 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v128.0[r]) }]);
			v219 = add_r(v218, v113);
			(v284, v285, v286, v287, v288) = (v128, v219, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v289 = any(&v284);
				if v289 {
					v292 = clt_r(v285, v214);
					v293 = and_r(v284, v292);
					v294 = any(&v293);
					if v294 {
						v298 = mul64(cat_w(v285, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v300 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v285.0[r], v293.0[r]) }]);
						v301 = v300;
						(v304, v305, v306) = (v293, 0u32, v301);
						'l56: loop {
							'b64: {
								v307 = any(&v304);
								if v307 {
									'b66: {
										v321 = (v305 < v71);
										if v321 {
											v326 = bsl_r(v304, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v321 { u32::MAX } else { 0 }));
											v329 = v326;
											break 'b66;
										} else {
											v329 = splat(if v321 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v330 = v329;
									v331 = and_r(v304, v330);
									v332 = any(&v331);
									if v332 {
										'b81: {
											v336 = R([{ let r = 0usize; vshlq_u32(v306.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]);
											v340 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v336.0[r], v331.0[r]) }]);
											v341 = add_r(v336, splat(1u32 as u32));
											v345 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v341.0[r], v331.0[r]) }]);
											v346 = and_r(v340, splat(65535u32 as u32));
											v347 = R([{ let r = 0usize; vshlq_u32(v340.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
											if v131 {
												v350 = R([{ let r = 0usize; vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v354 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v350, splat(0u32 as u32)), splat(1))), v194);
												v359 = orr_r(v354, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v350, splat(1u32 as u32)), splat(1))), v196));
												v364 = orr_r(v359, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v350, splat(2u32 as u32)), splat(1))), v198));
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v350, splat(3u32 as u32)), splat(1))), v200));
												v373 = and_r(R([{ let r = 0usize; vshlq_u32(v369.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v420 = v373;
												break 'b81;
											} else {
												v375 = R([{ let r = 0usize; vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v379 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(0u32 as u32)), splat(1))), v194);
												v384 = orr_r(v379, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(1u32 as u32)), splat(1))), v196));
												v389 = orr_r(v384, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(2u32 as u32)), splat(1))), v198));
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(3u32 as u32)), splat(1))), v200));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(4u32 as u32)), splat(1))), v206));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(5u32 as u32)), splat(1))), v207));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(6u32 as u32)), splat(1))), v208));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(7u32 as u32)), splat(1))), v209));
												v418 = and_r(R([{ let r = 0usize; vshlq_u32(v414.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v420 = v418;
												break 'b81;
											}
										}
										'b87: {
											v421 = ceq_r(v347, splat(1u32 as u32));
											v422 = clt_r(v420, v345);
											v423 = and_r(v421, splat(1));
											v425 = and_r(v423, and_r(v422, splat(1)));
											v426 = ceq_r(v347, splat(0u32 as u32));
											v427 = ceq_r(v420, v345);
											v428 = and_r(v426, splat(1));
											v432 = cne_r(orr_r(v425, and_r(v428, and_r(v427, splat(1)))), R([vdupq_n_u32(0); 1]));
											v434 = ceq_r(v347, splat(2u32 as u32));
											v435 = and_r(v331, v434);
											v436 = any(&v435);
											if v436 {
												v441 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v345, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v443 = and_r(v420, splat(0xffff));
												v444 = clt_r(v443, splat(512u32 as u32));
												v445 = v444;
												v446 = and_r(v435, v445);
												v451 = lda_u32(add64(v441, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v443.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v446);
												v457 = bsl_r(v435, and_r(v444, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v451.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v443, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v432);
												v460 = v457;
												break 'b87;
											} else {
												v460 = v432;
												break 'b87;
											}
										}
										v463 = add_r(v336, sub_r(splat(3u32 as u32), and_r(v460, splat(1))));
										v467 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v463.0[r], v331.0[r]) }]);
										v470 = bsl_r(v331, v467, v306);
										if v332 {
											v472 = v305.wrapping_add(1u32);
											(v304, v305, v306) = (v331, v472, v470);
											continue 'l56;
										} else {
											v309 = v470;
											break 'b64;
										}
									} else {
										v309 = v306;
										break 'b64;
									}
								} else {
									v309 = v306;
									break 'b64;
								}
							}
							'b73: {
								v310 = v309;
								v312 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v310.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v313 = and_r(v293, v312);
								v314 = f32::from_bits(2143289344u32 as u32);
								v315 = bsl_r(v313, splat(v314.to_bits()), v287);
								v316 = bsl_r(v313, splat(v314.to_bits()), v288);
								v317 = orr_r(v286, v313);
								v318 = bic_r(v293, v317);
								v319 = any(&v318);
								if v319 {
									v477 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v310, splat((1i64 as i32) as u32)));
									v479 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v285.0[r], v318.0[r]) }]);
									v480 = mul_r(splat(2u32 as u32), v477);
									v484 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v480.0[r], v318.0[r]) }]);
									v485 = R([{ let r = 0usize; vfmaq_f32_bits(v479.0[r], v484.0[r], v316.0[r]) }]);
									v486 = bsl_r(v318, v485, v316);
									v487 = add_r(v480, splat(1u32 as u32));
									v491 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v487.0[r], v318.0[r]) }]);
									v492 = R([{ let r = 0usize; vfmaq_f32_bits(v479.0[r], v491.0[r], v315.0[r]) }]);
									v493 = bsl_r(v318, v492, v315);
									(v496, v497) = (v493, v486);
									break 'b73;
								} else {
									(v496, v497) = (v315, v316);
									break 'b73;
								}
							}
							if v319 {
								v499 = add_r(v285, splat(v73 as u32));
								(v284, v285, v286, v287, v288) = (v318, v499, v317, v496, v497);
								continue 'l46;
							} else {
								(v135, v136) = (v497, v496);
								break 'b14;
							}
						}
					} else {
						(v135, v136) = (v288, v287);
						break 'b14;
					}
				} else {
					(v135, v136) = (v288, v287);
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
			v503 = mul_r(splat((2i64 as i32) as u32), v107);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(v503), splat64(4u64 as u64))), v19, v135);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v503, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v19, v136);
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
	(st.add(448) as *mut R<1>).write_unaligned(v135);
	(st.add(512) as *mut R<1>).write_unaligned(v136);
	return 1;
}

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief9f413820be96a1(cx: Cx) {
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

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if900bf1c7beef82e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a5: R<1>) -> R<1> {
	let a1: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: i64;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v142: R<1>;
	let mut v149: bool;
	let mut v143: R<1>;
	let mut v155: bool;
	let mut v151: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v153: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: u32;
	'b3: {
		v10 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v27 = lda_u32(add64(a0, splat64(0u64 as u64)), v10);
		v29 = ceq_r(v27, splat(2u32 as u32));
		v30 = and_r(v10, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u32(add64(a0, splat64(8u64 as u64)), v30);
			v35 = add_r(v34, a5);
			v39 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v35.0[r], v30.0[r]) }]);
			v41 = lda_u32(add64(a0, splat64(12u64 as u64)), v30);
			v43 = clt_r(v39, v41);
			v44 = bic_r(v30, v43);
			v46 = lda_u32(add64(a0, splat64(24u64 as u64)), v44);
			v47 = bsl_r(v44, v46, v39);
			(v50, v51) = (v30, v47);
			break 'b3;
		} else {
			(v50, v51) = (v18, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v52 = bic_r(v10, v50);
		v53 = any(&v52);
		if v53 {
			'b9: {
				v56 = ceq_r(v27, splat(1u32 as u32));
				v57 = and_r(v52, v56);
				v58 = any(&v57);
				if v58 {
					v64 = lda_u32(add64(a0, splat64(8u64 as u64)), v57);
					v65 = add_r(v64, a5);
					v69 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v65.0[r], v57.0[r]) }]);
					v71 = lda_u32(add64(a0, splat64(16u64 as u64)), v57);
					v72 = add64(a0, splat64(12u64 as u64));
					v73 = lda_u32(v72, v57);
					v75 = clt_r(v69, v73);
					v76 = bic_r(v57, v75);
					v77 = lda_u32(v72, v76);
					v79 = add_r(v71, bsl_r(v76, v77, v69));
					v83 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a4 as u64))) as *const u32, v79.0[r], v57.0[r]) }]);
					v84 = bsl_r(v57, v83, v51);
					v85 = orr_r(v50, v57);
					(v88, v89) = (v85, v84);
					break 'b9;
				} else {
					(v88, v89) = (v50, v51);
					break 'b9;
				}
			}
			v90 = bic_r(v52, v88);
			v91 = any(&v90);
			if v91 {
				'b14: {
					v94 = lda_u32(add64(a0, splat64(8u64 as u64)), v90);
					v95 = add_r(v94, a5);
					v99 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v90, v95), 8);
					v102 = lt64(splat64(9218868437227405312u64 as u64), and_r(v99, splat64(9223372036854775807u64 as u64)));
					v103 = and_r(v90, v102);
					v104 = (9223372036854775808u64 as i64);
					v105 = bic_r(v90, v103);
					v106 = any(&v105);
					if v106 {
						v110 = eq64(v99, splat64(9223372036854775808u64 as u64));
						v111 = and_r(v105, v110);
						v113 = bsl_w(v111, splat64(0u64 as u64), v99);
						v115 = lt64s(v113, splat64((0i64 as i64) as u64));
						v116 = bic_r(v105, v115);
						v119 = bsl_w(v105, bsl_w(v116, v113, eor_r(v113, splat64((9223372036854775807i64 as i64) as u64))), splat64(v104 as u64));
						v122 = v119;
						break 'b14;
					} else {
						v122 = splat64(v104 as u64);
						break 'b14;
					}
				}
				'b18: {
					v124 = eq64(v122, splat64(v104 as u64));
					v125 = and_r(v90, v124);
					v126 = bic_r(v90, v124);
					v128 = lda_u32(add64(a0, splat64(24u64 as u64)), v125);
					v129 = any(&v126);
					if v129 {
						v132 = lda_u32(add64(a0, splat64(16u64 as u64)), v126);
						v135 = add64(splat64(a3 as u64), mul64(cat_w(v132, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
						v137 = lda_u32(add64(a0, splat64(12u64 as u64)), v126);
						v139 = lda_u32(add64(a0, splat64(20u64 as u64)), v126);
						(v145, v146, v147, v148) = (v126, 0u32, splat(0u32 as u32), v137);
						'l17: loop {
							'b23: {
								v149 = any(&v145);
								if v149 {
									'b24: {
										v155 = (v146 < 32u32);
										if v155 {
											v159 = bsl_r(v145, clt_r(v147, v148), splat(if v155 { u32::MAX } else { 0 }));
											v162 = v159;
											break 'b24;
										} else {
											v162 = splat(if v155 { u32::MAX } else { 0 });
											break 'b24;
										}
									}
									v163 = v162;
									v164 = and_r(v145, v163);
									v165 = any(&v164);
									if v165 {
										v168 = R([{ let r = 0usize; vshlq_u32(add_r(v147, v148).0[r], vdupq_n_s32(-1)) }]);
										v172 = lda_u64(add64(v135, mul64(cat_w(v168, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v164);
										v174 = lt64s(v172, v122);
										v175 = and_r(v164, v174);
										v176 = bic_r(v164, v174);
										v178 = bsl_r(v175, add_r(v168, splat(1u32 as u32)), v147);
										v179 = bsl_r(v176, v168, v148);
										if v165 {
											v182 = v146.wrapping_add(1u32);
											(v145, v146, v147, v148) = (v164, v182, v178, v179);
											continue 'l17;
										} else {
											v151 = v178;
											break 'b23;
										}
									} else {
										v151 = v147;
										break 'b23;
									}
								} else {
									v151 = v147;
									break 'b23;
								}
							}
							v153 = bsl_r(v126, add_r(v139, v151), v128);
							v142 = v153;
							break 'b18;
						}
					} else {
						v142 = v128;
						break 'b18;
					}
				}
				v143 = bsl_r(v90, v142, v89);
				v61 = v143;
				break 'b8;
			} else {
				v61 = v89;
				break 'b8;
			}
		} else {
			v61 = v51;
			break 'b8;
		}
	}
	return v61;
}

/// `categoricalBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc2d2a826472fdfe(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v53 = R([{ let r = 0usize; load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v47.0[r]) }]);
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v58.0[r], v47.0[r]) }]);
		{ let v: R<1> = v62; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v47.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `copyContinuationBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcff85b09adfd181(cx: Cx, k: R<1>) {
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
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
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
			'b21: {
				v82 = clt_r(v58, splat(v23 as u32));
				v83 = and_r(v0, v82);
				v84 = any(&v83);
				if v84 {
					v87 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
					v89 = mul64(cat_w(v87, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
					v90 = add64(splat64(v6 as u64), v89);
					cpy(at(0u64.wrapping_add((v6 as u64)), v87, 2), at(0u64.wrapping_add((v3 as u64)), v87, 2), &v83, 2);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			v96 = clt_r(v58, splat(v67 as u32));
			v97 = and_r(v0, v96);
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
		}
	}
}


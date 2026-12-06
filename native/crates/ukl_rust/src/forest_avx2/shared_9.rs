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
pub(super) unsafe fn if7156f5b6f662c78(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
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

/// `scanFlatTreesKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbf7e7eff850f64e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v80: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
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
	v48 = bic_r(v0, v47);
	v49 = any(&v48);
	if v49 {
		if v49 {
			if ((0u32 < v14)) {
				(v53, v54, v55, v56) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v59 = v2.wrapping_add((((v53 as u64)).wrapping_mul(32u64)));
					(((v59 as u64)) as *mut u32).write_unaligned(v54);
					(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v55);
					(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v56);
					v66 = (((v59.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v67 = v54.wrapping_add(v66);
					v69 = (((v59.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v70 = v55.wrapping_add(v69);
					v72 = (((v59.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v73 = v56.wrapping_add(v72);
					if v49 {
						v80 = v53.wrapping_add(1u32);
						if v49 {
							if ((v80 < v14)) {
								(v53, v54, v55, v56) = (v80, v67, v70, v73);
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

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc257b0f1e099384(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v128: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v502: R<1>;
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
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v297: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v306: bool;
	let mut v320: bool;
	let mut v308: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: f32;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v353: R<1>;
	let mut v358: R<1>;
	let mut v363: R<1>;
	let mut v368: R<1>;
	let mut v372: R<1>;
	let mut v419: R<1>;
	let mut v374: R<1>;
	let mut v378: R<1>;
	let mut v383: R<1>;
	let mut v388: R<1>;
	let mut v393: R<1>;
	let mut v398: R<1>;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v413: R<1>;
	let mut v417: R<1>;
	let mut v498: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v440: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v450: R<1>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v462: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v471: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	'b5: {
		v19 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v112 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v113 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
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
				if ((0u32 < v69)) {
					v139 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(0u64), v119);
					v142 = v139;
					break 'b15;
				} else {
					v142 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v146 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(32u64), v119);
					v149 = v146;
					break 'b21;
				} else {
					v149 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v153 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(64u64), v119);
					v156 = v153;
					break 'b24;
				} else {
					v156 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v160 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(96u64), v119);
					v163 = v160;
					break 'b27;
				} else {
					v163 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v167 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(128u64), v119);
					v170 = v167;
					break 'b30;
				} else {
					v170 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v174 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(160u64), v119);
					v177 = v174;
					break 'b33;
				} else {
					v177 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v181 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(192u64), v119);
					v184 = v181;
					break 'b36;
				} else {
					v184 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v188 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(224u64), v119);
					v191 = v188;
					break 'b39;
				} else {
					v191 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v193 = orr_r(v142, R([{ let r = 0usize; vshlq_u32(v149.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v195 = orr_r(v156, R([{ let r = 0usize; vshlq_u32(v163.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v197 = orr_r(v170, R([{ let r = 0usize; vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v199 = orr_r(v184, R([{ let r = 0usize; vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v221 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(256u64), v119);
							v224 = v221;
							break 'b45;
						} else {
							v224 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v228 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(288u64), v119);
							v231 = v228;
							break 'b51;
						} else {
							v231 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v235 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(320u64), v119);
							v238 = v235;
							break 'b57;
						} else {
							v238 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v242 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(352u64), v119);
							v245 = v242;
							break 'b65;
						} else {
							v245 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v249 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(384u64), v119);
							v252 = v249;
							break 'b74;
						} else {
							v252 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v256 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(416u64), v119);
							v259 = v256;
							break 'b82;
						} else {
							v259 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v263 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(448u64), v119);
							v266 = v263;
							break 'b88;
						} else {
							v266 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v270 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(480u64), v119);
							v273 = v270;
							break 'b93;
						} else {
							v273 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v275 = orr_r(v224, R([{ let r = 0usize; vshlq_u32(v231.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v277 = orr_r(v238, R([{ let r = 0usize; vshlq_u32(v245.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v279 = orr_r(v252, R([{ let r = 0usize; vshlq_u32(v259.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v281 = orr_r(v266, R([{ let r = 0usize; vshlq_u32(v273.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					(v205, v206, v207, v208) = (v275, v277, v279, v281);
					break 'b44;
				} else {
					(v205, v206, v207, v208) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v209 = add_r(v117, splat(1u32 as u32));
			v213 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v209.0[r], v127.0[r]) }]);
			v217 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v127.0[r]) }]);
			v218 = add_r(v217, v113);
			(v283, v284, v285, v286, v287) = (v127, v218, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v288 = any(&v283);
				if v288 {
					v291 = clt_r(v284, v213);
					v292 = and_r(v283, v291);
					v293 = any(&v292);
					if v293 {
						v297 = mul64(cat_w(v284, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v299 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v284.0[r], v292.0[r]) }]);
						v300 = v299;
						(v303, v304, v305) = (v292, 0u32, v300);
						'l56: loop {
							'b64: {
								v306 = any(&v303);
								if v306 {
									'b66: {
										v320 = (v304 < v71);
										if v320 {
											v325 = bsl_r(v303, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v305.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v320 { u32::MAX } else { 0 }));
											v328 = v325;
											break 'b66;
										} else {
											v328 = splat(if v320 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v329 = v328;
									v330 = and_r(v303, v329);
									v331 = any(&v330);
									if v331 {
										'b81: {
											v335 = R([{ let r = 0usize; vshlq_u32(v305.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]);
											v339 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v335.0[r], v330.0[r]) }]);
											v340 = add_r(v335, splat(1u32 as u32));
											v344 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v340.0[r], v330.0[r]) }]);
											v345 = and_r(v339, splat(65535u32 as u32));
											v346 = R([{ let r = 0usize; vshlq_u32(v339.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
											if v130 {
												v349 = R([{ let r = 0usize; vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v353 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(0u32 as u32)), splat(1))), v193);
												v358 = orr_r(v353, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(1u32 as u32)), splat(1))), v195));
												v363 = orr_r(v358, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(2u32 as u32)), splat(1))), v197));
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(3u32 as u32)), splat(1))), v199));
												v372 = and_r(R([{ let r = 0usize; vshlq_u32(v368.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v419 = v372;
												break 'b81;
											} else {
												v374 = R([{ let r = 0usize; vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v378 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(0u32 as u32)), splat(1))), v193);
												v383 = orr_r(v378, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(1u32 as u32)), splat(1))), v195));
												v388 = orr_r(v383, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(2u32 as u32)), splat(1))), v197));
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(3u32 as u32)), splat(1))), v199));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(4u32 as u32)), splat(1))), v205));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(5u32 as u32)), splat(1))), v206));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(6u32 as u32)), splat(1))), v207));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(7u32 as u32)), splat(1))), v208));
												v417 = and_r(R([{ let r = 0usize; vshlq_u32(v413.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v419 = v417;
												break 'b81;
											}
										}
										'b87: {
											v420 = ceq_r(v346, splat(1u32 as u32));
											v421 = clt_r(v419, v344);
											v422 = and_r(v420, splat(1));
											v424 = and_r(v422, and_r(v421, splat(1)));
											v425 = ceq_r(v346, splat(0u32 as u32));
											v426 = ceq_r(v419, v344);
											v427 = and_r(v425, splat(1));
											v431 = cne_r(orr_r(v424, and_r(v427, and_r(v426, splat(1)))), R([vdupq_n_u32(0); 1]));
											v433 = ceq_r(v346, splat(2u32 as u32));
											v434 = and_r(v330, v433);
											v435 = any(&v434);
											if v435 {
												v440 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v344, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v442 = and_r(v419, splat(0xffff));
												v443 = clt_r(v442, splat(512u32 as u32));
												v444 = v443;
												v445 = and_r(v434, v444);
												v450 = lda_u32(add64(v440, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v442.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v445);
												v456 = bsl_r(v434, and_r(v443, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v450.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v442, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v431);
												v459 = v456;
												break 'b87;
											} else {
												v459 = v431;
												break 'b87;
											}
										}
										v462 = add_r(v335, sub_r(splat(3u32 as u32), and_r(v459, splat(1))));
										v466 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v462.0[r], v330.0[r]) }]);
										v469 = bsl_r(v330, v466, v305);
										if v331 {
											v471 = v304.wrapping_add(1u32);
											(v303, v304, v305) = (v330, v471, v469);
											continue 'l56;
										} else {
											v308 = v469;
											break 'b64;
										}
									} else {
										v308 = v305;
										break 'b64;
									}
								} else {
									v308 = v305;
									break 'b64;
								}
							}
							'b73: {
								v309 = v308;
								v311 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v309.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v312 = and_r(v292, v311);
								v313 = f32::from_bits(2143289344u32 as u32);
								v314 = bsl_r(v312, splat(v313.to_bits()), v286);
								v315 = bsl_r(v312, splat(v313.to_bits()), v287);
								v316 = orr_r(v285, v312);
								v317 = bic_r(v292, v316);
								v318 = any(&v317);
								if v318 {
									v476 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v309, splat((1i64 as i32) as u32)));
									v478 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v284.0[r], v317.0[r]) }]);
									v479 = mul_r(splat(2u32 as u32), v476);
									v483 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v479.0[r], v317.0[r]) }]);
									v484 = R([{ let r = 0usize; vfmaq_f32_bits(v478.0[r], v483.0[r], v315.0[r]) }]);
									v485 = bsl_r(v317, v484, v315);
									v486 = add_r(v479, splat(1u32 as u32));
									v490 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v486.0[r], v317.0[r]) }]);
									v491 = R([{ let r = 0usize; vfmaq_f32_bits(v478.0[r], v490.0[r], v314.0[r]) }]);
									v492 = bsl_r(v317, v491, v314);
									(v495, v496) = (v492, v485);
									break 'b73;
								} else {
									(v495, v496) = (v314, v315);
									break 'b73;
								}
							}
							if v318 {
								v498 = add_r(v284, splat(v73 as u32));
								(v283, v284, v285, v286, v287) = (v317, v498, v316, v495, v496);
								continue 'l46;
							} else {
								(v134, v135) = (v496, v495);
								break 'b14;
							}
						}
					} else {
						(v134, v135) = (v287, v286);
						break 'b14;
					}
				} else {
					(v134, v135) = (v287, v286);
					break 'b14;
				}
			}
		} else {
			(v134, v135) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v502 = mul_r(splat((2i64 as i32) as u32), v107);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(v502), splat64(4u64 as u64))), v134);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v502, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v135);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(320) as *mut u32).write_unaligned(v73);
	(st.add(336) as *mut u32).write_unaligned(v110);
	(st.add(352) as *mut R<1>).write_unaligned(v112);
	(st.add(384) as *mut R<1>).write_unaligned(v113);
	(st.add(416) as *mut R<1>).write_unaligned(v121);
	(st.add(448) as *mut R<1>).write_unaligned(v126);
	(st.add(480) as *mut R<1>).write_unaligned(v127);
	(st.add(512) as *mut bool).write_unaligned(v128);
	(st.add(528) as *mut R<1>).write_unaligned(v134);
	(st.add(560) as *mut R<1>).write_unaligned(v135);
	return 1;
}


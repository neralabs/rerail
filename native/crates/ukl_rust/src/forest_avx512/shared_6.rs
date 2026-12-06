//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `rowBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie21f9b66043f1cd8(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v5: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v124: u32;
	'b5: {
		v5 = k;
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 1]);
		v21 = (((v6 as u64)) as *const u32).read_unaligned();
		v23 = (((v6.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v6.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0)) {
			v28 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v32 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v28 >= v32)) {
				return;
			} else {
				v37 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v42 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v37 >= v42)) {
					return;
				} else {
					v46 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v51 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v46 >= v51)) {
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
	v56 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = cge_r(v56, splat(v23.wrapping_mul(v25) as u32));
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b16: {
			v64 = bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
			v66 = mul_r(bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v71 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v66.0[r], v61.0[r]) }]);
			v73 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v66.0[r], v61.0[r]) }]);
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = bsl_r(v76, { let w0 = words1(v80); let w1 = words1(v71); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
				if v77 {
					(v86, v87, v88, v89) = (v76, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v90 = add_r(v81, splat(v87 as u32));
							v91 = cge_r(v90, splat(v21 as u32));
							v92 = mul_r(v90, v71);
							v96 = orr_r(v91, cge_r(v92, add_r(v80, splat(32u32 as u32))));
							v97 = and_r(v86, v96);
							v98 = orr_r(v88, v97);
							v99 = bic_r(v86, v98);
							v100 = bic_r(v99, v60);
							v101 = any(&v100);
							if v101 {
								v105 = v92;
								v107 = sub_r(v105, v80);
								v108 = i10001ce20201bfd0(cx, fp.wrapping_add(11264), v100, v69, v90);
								v110 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v111 = bic_r(v100, v110);
								v113 = R([{ let r = 0usize; vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31)))) }]);
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, R([{ let r = 0usize; vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v107).0[r], vdupq_n_u32(31))))) }]), v113)), v89);
								v122 = v119;
								break 'b22;
							} else {
								v122 = v89;
								break 'b22;
							}
						}
						if v101 {
							v124 = v87.wrapping_add(1u32);
							if v101 {
								if ((v124 < 34u32)) {
									(v86, v87, v88, v89) = (v100, v124, v98, v122);
									continue 'l17;
								} else {
									v84 = v122;
									break 'b16;
								}
							} else {
								v84 = v122;
								break 'b16;
							}
						} else {
							v84 = v122;
							break 'b16;
						}
					}
				} else {
					v84 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v62 {
			{ let v: R<1> = v84; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v61.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6bccdf9a1f79a2c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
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

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6f5b360569b1f25(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i5bb596e1f79e8c0f(cx, k, st),
		1 => i2d42498328b07eff(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie727666ce32a773c(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<1>;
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
	let mut v29: u32;
	let mut v35: R<1>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v90: u32;
	let mut v95: u32;
	let mut v115: u32;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v122: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v170: u64;
	let mut v172: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v449: bool;
	let mut v441: bool;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v458: R<2>;
	let mut v460: R<1>;
	let mut v624: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v863: R<1>;
	let mut v868: R<1>;
	let mut v198: u64;
	let mut v200: u32;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: u32;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v633: R<2>;
	let mut v635: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: f32;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v487: R<1>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v492: u64;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v596: R<2>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: u32;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v529: R<1>;
	let mut v610: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: f32;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v542: R<2>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v552: R<1>;
	let mut v558: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v537: R<1>;
	let mut v561: u32;
	let mut v662: R<1>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v667: u64;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v840: R<1>;
	let mut v842: R<1>;
	let mut v846: R<2>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v680: R<1>;
	let mut v684: R<1>;
	let mut v689: R<1>;
	let mut v694: R<1>;
	let mut v699: R<1>;
	let mut v703: R<1>;
	let mut v706: R<1>;
	let mut v860: R<1>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v715: R<1>;
	let mut v719: R<1>;
	let mut v724: R<1>;
	let mut v729: R<1>;
	let mut v734: R<1>;
	let mut v739: R<1>;
	let mut v744: R<1>;
	let mut v749: R<1>;
	let mut v754: R<1>;
	let mut v758: R<1>;
	let mut v763: R<2>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v811: u32;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v779: R<1>;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v792: R<2>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v802: R<1>;
	let mut v808: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v787: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v317: u64;
	let mut v319: u32;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v359: u64;
	let mut v361: u32;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v401: u64;
	let mut v403: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v415: u64;
	let mut v417: u32;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	'b5: {
		v17 = k;
		v18 = (*cx.argv.add(0) as u64);
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v35 = R([vdupq_n_u32(0); 1]);
		v59 = false;
		v61 = (((v18 as u64)) as *const u32).read_unaligned();
		v63 = (((v18.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v18.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v28.wrapping_add((((v29 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v28.wrapping_add((((v29.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v28.wrapping_add((((v29.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = and_r(v101, splat(0xffff));
	v106 = v100.wrapping_mul(((((v102 as u16)) as u32)));
	v108 = add_r(splat(v106 as u32), v103);
	v110 = cge_r(v108, splat(v61 as u32));
	v111 = and_r(v17, v110);
	v112 = bic_r(v17, v111);
	v113 = any(&v112);
	if v113 {
		'b16: {
			v115 = v61.checked_div(v63).unwrap_or(0);
			v116 = bsl_r(v112, { let w0 = words1(v108); let w1 = words1(splat(v115 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
			v118 = sub_r(v108, mul_r(v116, splat(v115 as u32)));
			v120 = add_r(mul_r(v118, splat(v63 as u32)), v116);
			v121 = (v65 <= 8u32);
			v122 = (v65 <= 16u32);
			if v122 {
				'b17: {
					if ((0u32 < v65)) {
						v156 = v19.wrapping_add((((0u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v158 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v160 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v112, v156, ((v158 as u16)), v118);
						v161 = v160;
						v164 = v161;
						break 'b17;
					} else {
						v164 = splat(0u32 as u32);
						break 'b17;
					}
				}
				'b24: {
					if ((1u32 < v65)) {
						v170 = v19.wrapping_add((((1u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v172 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v174 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v112, v170, ((v172 as u16)), v118);
						v175 = v174;
						v178 = v175;
						break 'b24;
					} else {
						v178 = splat(0u32 as u32);
						break 'b24;
					}
				}
				'b35: {
					if ((2u32 < v65)) {
						v184 = v19.wrapping_add((((2u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v186 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v188 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v112, v184, ((v186 as u16)), v118);
						v189 = v188;
						v192 = v189;
						break 'b35;
					} else {
						v192 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b49: {
					if ((3u32 < v65)) {
						v198 = v19.wrapping_add((((3u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v200 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v202 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v112, v198, ((v200 as u16)), v118);
						v203 = v202;
						v206 = v203;
						break 'b49;
					} else {
						v206 = splat(0u32 as u32);
						break 'b49;
					}
				}
				'b65: {
					if ((4u32 < v65)) {
						v212 = v19.wrapping_add((((4u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v214 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v216 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v112, v212, ((v214 as u16)), v118);
						v217 = v216;
						v220 = v217;
						break 'b65;
					} else {
						v220 = splat(0u32 as u32);
						break 'b65;
					}
				}
				'b86: {
					if ((5u32 < v65)) {
						v226 = v19.wrapping_add((((5u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v228 = (((v20.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v230 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v112, v226, ((v228 as u16)), v118);
						v231 = v230;
						v234 = v231;
						break 'b86;
					} else {
						v234 = splat(0u32 as u32);
						break 'b86;
					}
				}
				'b103: {
					if ((6u32 < v65)) {
						v240 = v19.wrapping_add((((6u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v242 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v244 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v112, v240, ((v242 as u16)), v118);
						v245 = v244;
						v248 = v245;
						break 'b103;
					} else {
						v248 = splat(0u32 as u32);
						break 'b103;
					}
				}
				'b115: {
					if ((7u32 < v65)) {
						v254 = v19.wrapping_add((((7u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v256 = (((v20.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v258 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v112, v254, ((v256 as u16)), v118);
						v259 = v258;
						v262 = v259;
						break 'b115;
					} else {
						v262 = splat(0u32 as u32);
						break 'b115;
					}
				}
				'b118: {
					if v121 {
						v272 = bsl_r(v112, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v164, v178), v192), v206), v220), v234), v248), v262), splat(256u32 as u32)), splat(if v121 { u32::MAX } else { 0 }));
						v275 = v272;
						break 'b118;
					} else {
						v275 = splat(if v121 { u32::MAX } else { 0 });
						break 'b118;
					}
				}
				v276 = v275;
				v277 = and_r(v112, v276);
				v278 = bic_r(v112, v276);
				v279 = bsl_r(v277, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v281 = orr_r(v164, R([{ let r = 0usize; vshlq_u32(v178.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
				v283 = orr_r(v281, R([{ let r = 0usize; vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v286 = bsl_r(v277, orr_r(v283, R([{ let r = 0usize; vshlq_u32(v206.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v288 = orr_r(v220, R([{ let r = 0usize; vshlq_u32(v234.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
				v290 = orr_r(v288, R([{ let r = 0usize; vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v293 = bsl_r(v277, orr_r(v290, R([{ let r = 0usize; vshlq_u32(v262.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v294 = any(&v278);
				if v294 {
					v298 = bsl_r(v278, orr_r(v164, R([{ let r = 0usize; vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v301 = bsl_r(v278, orr_r(v192, R([{ let r = 0usize; vshlq_u32(v206.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v304 = bsl_r(v278, orr_r(v220, R([{ let r = 0usize; vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v307 = bsl_r(v278, orr_r(v248, R([{ let r = 0usize; vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					if ((!v121)) {
						'b125: {
							if ((8u32 < v65)) {
								v317 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v319 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v321 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v278, v317, ((v319 as u16)), v118);
								v322 = v321;
								v325 = v322;
								break 'b125;
							} else {
								v325 = splat(0u32 as u32);
								break 'b125;
							}
						}
						'b128: {
							if ((9u32 < v65)) {
								v331 = v19.wrapping_add((((9u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v333 = (((v20.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v335 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v278, v331, ((v333 as u16)), v118);
								v336 = v335;
								v339 = v336;
								break 'b128;
							} else {
								v339 = splat(0u32 as u32);
								break 'b128;
							}
						}
						'b131: {
							if ((10u32 < v65)) {
								v345 = v19.wrapping_add((((10u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v347 = (((v20.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v349 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v278, v345, ((v347 as u16)), v118);
								v350 = v349;
								v353 = v350;
								break 'b131;
							} else {
								v353 = splat(0u32 as u32);
								break 'b131;
							}
						}
						'b134: {
							if ((11u32 < v65)) {
								v359 = v19.wrapping_add((((11u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v361 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v363 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v278, v359, ((v361 as u16)), v118);
								v364 = v363;
								v367 = v364;
								break 'b134;
							} else {
								v367 = splat(0u32 as u32);
								break 'b134;
							}
						}
						'b137: {
							if ((12u32 < v65)) {
								v373 = v19.wrapping_add((((12u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v375 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v377 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v278, v373, ((v375 as u16)), v118);
								v378 = v377;
								v381 = v378;
								break 'b137;
							} else {
								v381 = splat(0u32 as u32);
								break 'b137;
							}
						}
						'b140: {
							if ((13u32 < v65)) {
								v387 = v19.wrapping_add((((13u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v389 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v391 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v278, v387, ((v389 as u16)), v118);
								v392 = v391;
								v395 = v392;
								break 'b140;
							} else {
								v395 = splat(0u32 as u32);
								break 'b140;
							}
						}
						'b143: {
							if ((14u32 < v65)) {
								v401 = v19.wrapping_add((((14u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v403 = (((v20.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v405 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v278, v401, ((v403 as u16)), v118);
								v406 = v405;
								v409 = v406;
								break 'b143;
							} else {
								v409 = splat(0u32 as u32);
								break 'b143;
							}
						}
						'b146: {
							if ((15u32 < v65)) {
								v415 = v19.wrapping_add((((15u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v417 = (((v20.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v419 = if41e907cff3e99b8(cx, fp.wrapping_add(27136), v278, v415, ((v417 as u16)), v118);
								v420 = v419;
								v423 = v420;
								break 'b146;
							} else {
								v423 = splat(0u32 as u32);
								break 'b146;
							}
						}
						v426 = bsl_r(v278, orr_r(v325, R([{ let r = 0usize; vshlq_u32(v339.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
						v429 = bsl_r(v278, orr_r(v353, R([{ let r = 0usize; vshlq_u32(v367.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
						v432 = bsl_r(v278, orr_r(v381, R([{ let r = 0usize; vshlq_u32(v395.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
						v435 = bsl_r(v278, orr_r(v409, R([{ let r = 0usize; vshlq_u32(v423.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, v298, v301, v304, v307, v426, v429, v432, v435);
						break 'b16;
					} else {
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, v298, v301, v304, v307, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b16;
					}
				} else {
					(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b16;
				}
			} else {
				(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b16;
			}
		}
		'b23: {
			v142 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v116.0[r], v112.0[r]) }]);
			v143 = add_r(v116, splat(1u32 as u32));
			v147 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v143.0[r], v112.0[r]) }]);
			v148 = v128;
			v149 = and_r(v112, v148);
			v150 = bic_r(v112, v148);
			v151 = any(&v149);
			if v151 {
				(v443, v444, v445, v446, v447, v448) = (v149, v142, v35, splat(if v59 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l22: loop {
					v449 = any(&v443);
					if v449 {
						v452 = clt_r(v444, v147);
						v453 = and_r(v443, v452);
						v454 = any(&v453);
						if v454 {
							'b46: {
								v458 = mul64(cat_w(v444, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v460 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v444.0[r], v453.0[r]) }]);
								if v454 {
									if ((0u32 < v67)) {
										(v463, v464, v465, v466, v467) = (v453, v460, v35, v446, 0u32);
										'l50: loop {
											'b68: {
												v469 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v470 = and_r(v463, v469);
												v471 = orr_r(v465, v470);
												v472 = bic_r(v463, v471);
												v473 = bic_r(v472, v111);
												v474 = any(&v473);
												if v474 {
													'b78: {
														v487 = mul_r(v464, splat(2u32 as u32));
														v489 = mul64(cat_w(v487, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v491 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v473, v487), 8);
														v492 = v21.wrapping_add(8u64);
														v494 = ld_u64((0u64.wrapping_add((v492 as u64))) as *const u8, ix_on(v473, v487), 8);
														v495 = lo::<1, 2>(v491);
														v497 = lo::<1, 2>(shr64(v491, (32u64 as u32) % 64));
														v498 = and_r(v495, splat(65535u32 as u32));
														v499 = R([{ let r = 0usize; vshlq_u32(v495.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														v501 = clt_r(v498, splat(4u32 as u32));
														v502 = bic_r(v473, v501);
														v503 = bsl_r(v502, v130, v129);
														v507 = and_r(R([{ let r = 0usize; vshlq_u32(v503.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v498, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
														v509 = ceq_r(v499, splat(1u32 as u32));
														v510 = and_r(v473, v509);
														v511 = bic_r(v473, v509);
														v513 = bsl_r(v510, clt_r(v507, v497), v466);
														v514 = any(&v511);
														if v514 {
															v521 = ceq_r(v499, splat(0u32 as u32));
															v522 = and_r(v511, v521);
															v523 = bic_r(v511, v521);
															v525 = bsl_r(v522, ceq_r(v507, v497), v513);
															v526 = any(&v523);
															if v526 {
																v542 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v497, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v544 = and_r(v507, splat(0xffff));
																v545 = clt_r(v544, splat(512u32 as u32));
																v546 = v545;
																v547 = and_r(v523, v546);
																v552 = lda_u32(add64(v542, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v544.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v547);
																v558 = bsl_r(v523, and_r(v545, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v552.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v544, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v525);
																v529 = v558;
																break 'b78;
															} else {
																v529 = v525;
																break 'b78;
															}
														} else {
															v529 = v513;
															break 'b78;
														}
													}
													v530 = v529;
													v531 = bic_r(v473, v530);
													v532 = lo::<1, 2>(v494);
													v537 = bsl_r(v473, bsl_r(v531, (lo::<1, 2>(shr64(v494, (32u64 as u32) % 64))), v532), v464);
													(v517, v518) = (v537, v529);
													break 'b68;
												} else {
													(v517, v518) = (v464, v466);
													break 'b68;
												}
											}
											if v474 {
												v561 = v467.wrapping_add(1u32);
												if v474 {
													if ((v561 < v67)) {
														(v463, v464, v465, v466, v467) = (v473, v517, v471, v518, v561);
														continue 'l50;
													} else {
														(v476, v477) = (v517, v518);
														break 'b46;
													}
												} else {
													(v476, v477) = (v517, v518);
													break 'b46;
												}
											} else {
												(v476, v477) = (v517, v518);
												break 'b46;
											}
										}
									} else {
										(v476, v477) = (v460, v446);
										break 'b46;
									}
								} else {
									(v476, v477) = (v460, v446);
									break 'b46;
								}
							}
							'b61: {
								v478 = bic_r(v453, v111);
								v479 = any(&v478);
								if v479 {
									v570 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v476.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v571 = and_r(v478, v570);
									v572 = f32::from_bits(2143289344u32 as u32);
									v573 = bsl_r(v571, splat(v572.to_bits()), v447);
									v574 = bsl_r(v571, splat(v572.to_bits()), v448);
									v575 = orr_r(v445, v571);
									v576 = bic_r(v478, v575);
									v577 = bic_r(v576, v111);
									v578 = any(&v577);
									if v578 {
										v590 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v476, splat((1i64 as i32) as u32)));
										v592 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v444.0[r], v577.0[r]) }]);
										v596 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v577, v590), 8);
										v599 = ((lo::<1, 2>(v596)));
										v600 = R([{ let r = 0usize; vfmaq_f32_bits(v592.0[r], v599.0[r], v574.0[r]) }]);
										v601 = bsl_r(v577, v600, v574);
										v605 = ((lo::<1, 2>(shr64(v596, (32u64 as u32) % 64))));
										v606 = R([{ let r = 0usize; vfmaq_f32_bits(v592.0[r], v605.0[r], v573.0[r]) }]);
										v607 = bsl_r(v577, v606, v573);
										(v581, v582, v583) = (v575, v607, v601);
										break 'b61;
									} else {
										(v581, v582, v583) = (v575, v573, v574);
										break 'b61;
									}
								} else {
									(v581, v582, v583) = (v445, v447, v448);
									break 'b61;
								}
							}
							v584 = bic_r(v453, v581);
							v585 = bic_r(v584, v111);
							v586 = any(&v585);
							if v586 {
								v610 = add_r(v444, splat(1u32 as u32));
								(v443, v444, v445, v446, v447, v448) = (v585, v610, v581, v477, v582, v583);
								continue 'l22;
							} else {
								(v439, v440) = (v582, v583);
								break 'b23;
							}
						} else {
							(v439, v440) = (v447, v448);
							break 'b23;
						}
					} else {
						(v439, v440) = (v447, v448);
						break 'b23;
					}
				}
			} else {
				(v439, v440) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b23;
			}
		}
		'b34: {
			v441 = any(&v150);
			if v441 {
				(v618, v619, v620, v621, v622, v623) = (v150, v142, v35, splat(if v59 { u32::MAX } else { 0 }), v439, v440);
				'l33: loop {
					v624 = any(&v618);
					if v624 {
						v627 = clt_r(v619, v147);
						v628 = and_r(v618, v627);
						v629 = any(&v628);
						if v629 {
							'b64: {
								v633 = mul64(cat_w(v619, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v635 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v619.0[r], v628.0[r]) }]);
								if v629 {
									if ((0u32 < v67)) {
										(v638, v639, v640, v641, v642) = (v628, v635, v35, v621, 0u32);
										'l71: loop {
											'b91: {
												v644 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v645 = and_r(v638, v644);
												v646 = orr_r(v640, v645);
												v647 = bic_r(v638, v646);
												v648 = bic_r(v647, v111);
												v649 = any(&v648);
												if v649 {
													'b98: {
														v662 = mul_r(v639, splat(2u32 as u32));
														v664 = mul64(cat_w(v662, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v666 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v648, v662), 8);
														v667 = v21.wrapping_add(8u64);
														v669 = ld_u64((0u64.wrapping_add((v667 as u64))) as *const u8, ix_on(v648, v662), 8);
														v670 = lo::<1, 2>(v666);
														v672 = lo::<1, 2>(shr64(v666, (32u64 as u32) % 64));
														v673 = and_r(v670, splat(65535u32 as u32));
														v674 = R([{ let r = 0usize; vshlq_u32(v670.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														if v121 {
															v680 = R([{ let r = 0usize; vshlq_u32(v673.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v684 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v680, splat(0u32 as u32)), splat(1))), v131);
															v689 = orr_r(v684, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v680, splat(1u32 as u32)), splat(1))), v132));
															v694 = orr_r(v689, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v680, splat(2u32 as u32)), splat(1))), v133));
															v699 = orr_r(v694, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v680, splat(3u32 as u32)), splat(1))), v134));
															v703 = and_r(R([{ let r = 0usize; vshlq_u32(v699.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v673, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v706 = v703;
															break 'b98;
														} else {
															if v122 {
																v715 = R([{ let r = 0usize; vshlq_u32(v673.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
																v719 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v715, splat(0u32 as u32)), splat(1))), v131);
																v724 = orr_r(v719, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v715, splat(1u32 as u32)), splat(1))), v132));
																v729 = orr_r(v724, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v715, splat(2u32 as u32)), splat(1))), v133));
																v734 = orr_r(v729, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v715, splat(3u32 as u32)), splat(1))), v134));
																v739 = orr_r(v734, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v715, splat(4u32 as u32)), splat(1))), v135));
																v744 = orr_r(v739, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v715, splat(5u32 as u32)), splat(1))), v136));
																v749 = orr_r(v744, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v715, splat(6u32 as u32)), splat(1))), v137));
																v754 = orr_r(v749, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v715, splat(7u32 as u32)), splat(1))), v138));
																v758 = and_r(R([{ let r = 0usize; vshlq_u32(v754.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v673, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
																v706 = v758;
																break 'b98;
															} else {
																v763 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v673, splat(v69 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v767 = i43d333dc3a45650c(cx, fp.wrapping_add(27136), v648, v763, and_r(and_r(R([{ let r = 0usize; vshlq_u32(v670.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(0xffff)), v118);
																v768 = v767;
																v706 = v768;
																break 'b98;
															}
														}
													}
													'b112: {
														v708 = ceq_r(v674, splat(1u32 as u32));
														v709 = and_r(v648, v708);
														v710 = bic_r(v648, v708);
														v712 = bsl_r(v709, clt_r(v706, v672), v641);
														v713 = any(&v710);
														if v713 {
															v771 = ceq_r(v674, splat(0u32 as u32));
															v772 = and_r(v710, v771);
															v773 = bic_r(v710, v771);
															v775 = bsl_r(v772, ceq_r(v706, v672), v712);
															v776 = any(&v773);
															if v776 {
																v792 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v672, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v794 = and_r(v706, splat(0xffff));
																v795 = clt_r(v794, splat(512u32 as u32));
																v796 = v795;
																v797 = and_r(v773, v796);
																v802 = lda_u32(add64(v792, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v794.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v797);
																v808 = bsl_r(v773, and_r(v795, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v802.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v794, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v775);
																v779 = v808;
																break 'b112;
															} else {
																v779 = v775;
																break 'b112;
															}
														} else {
															v779 = v712;
															break 'b112;
														}
													}
													v780 = v779;
													v781 = bic_r(v648, v780);
													v782 = lo::<1, 2>(v669);
													v787 = bsl_r(v648, bsl_r(v781, (lo::<1, 2>(shr64(v669, (32u64 as u32) % 64))), v782), v639);
													(v677, v678) = (v787, v779);
													break 'b91;
												} else {
													(v677, v678) = (v639, v641);
													break 'b91;
												}
											}
											if v649 {
												v811 = v642.wrapping_add(1u32);
												if v649 {
													if ((v811 < v67)) {
														(v638, v639, v640, v641, v642) = (v648, v677, v646, v678, v811);
														continue 'l71;
													} else {
														(v651, v652) = (v677, v678);
														break 'b64;
													}
												} else {
													(v651, v652) = (v677, v678);
													break 'b64;
												}
											} else {
												(v651, v652) = (v677, v678);
												break 'b64;
											}
										}
									} else {
										(v651, v652) = (v635, v621);
										break 'b64;
									}
								} else {
									(v651, v652) = (v635, v621);
									break 'b64;
								}
							}
							'b85: {
								v653 = bic_r(v628, v111);
								v654 = any(&v653);
								if v654 {
									v820 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v651.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v821 = and_r(v653, v820);
									v822 = f32::from_bits(2143289344u32 as u32);
									v823 = bsl_r(v821, splat(v822.to_bits()), v622);
									v824 = bsl_r(v821, splat(v822.to_bits()), v623);
									v825 = orr_r(v620, v821);
									v826 = bic_r(v653, v825);
									v827 = bic_r(v826, v111);
									v828 = any(&v827);
									if v828 {
										v840 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v651, splat((1i64 as i32) as u32)));
										v842 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v619.0[r], v827.0[r]) }]);
										v846 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v827, v840), 8);
										v849 = ((lo::<1, 2>(v846)));
										v850 = R([{ let r = 0usize; vfmaq_f32_bits(v842.0[r], v849.0[r], v824.0[r]) }]);
										v851 = bsl_r(v827, v850, v824);
										v855 = ((lo::<1, 2>(shr64(v846, (32u64 as u32) % 64))));
										v856 = R([{ let r = 0usize; vfmaq_f32_bits(v842.0[r], v855.0[r], v823.0[r]) }]);
										v857 = bsl_r(v827, v856, v823);
										(v831, v832, v833) = (v825, v857, v851);
										break 'b85;
									} else {
										(v831, v832, v833) = (v825, v823, v824);
										break 'b85;
									}
								} else {
									(v831, v832, v833) = (v620, v622, v623);
									break 'b85;
								}
							}
							v834 = bic_r(v628, v831);
							v835 = bic_r(v834, v111);
							v836 = any(&v835);
							if v836 {
								v860 = add_r(v619, splat(1u32 as u32));
								(v618, v619, v620, v621, v622, v623) = (v835, v860, v831, v652, v832, v833);
								continue 'l33;
							} else {
								(v615, v616) = (v833, v832);
								break 'b34;
							}
						} else {
							(v615, v616) = (v623, v622);
							break 'b34;
						}
					} else {
						(v615, v616) = (v623, v622);
						break 'b34;
					}
				}
			} else {
				(v615, v616) = (v440, v439);
				break 'b34;
			}
		}
		if v113 {
			v863 = mul_r(splat(2u32 as u32), v120);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v615, v863, v112); for r in 0..1 { scatter_u32((0u64.wrapping_add((v27 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v868 = add_r(v863, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v616, v868, v112); for r in 0..1 { scatter_u32((0u64.wrapping_add((v27 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictForestKernel`'s region 1 (Split(636, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3059e4d58fb6304(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<1>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v646: R<1>;
	let mut v651: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v660: u32;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v680: R<1>;
	let mut v685: R<1>;
	let mut v665: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v696: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v66 = (st.add(80) as *const u32).read_unaligned();
	v105 = (st.add(96) as *const u32).read_unaligned();
	v107 = (st.add(112) as *const R<1>).read_unaligned();
	v108 = (st.add(176) as *const R<1>).read_unaligned();
	v116 = (st.add(240) as *const R<1>).read_unaligned();
	v117 = (st.add(304) as *const R<1>).read_unaligned();
	v119 = (st.add(368) as *const R<1>).read_unaligned();
	v120 = (st.add(432) as *const bool).read_unaligned();
	v126 = (st.add(448) as *const R<1>).read_unaligned();
	v127 = (st.add(512) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v646 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v126, v646, v119); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v651 = add_r(v646, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v127, v651, v119); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v642 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v643 = and_r(v13, v642);
		v644 = any(&v643);
		if v644 {
			'b11: {
				if v644 {
					if ((0u32 < v66)) {
						(v660, v661, v662) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v665 = mul_r(splat(2u32 as u32), add_r(splat(v660.wrapping_mul(v105) as u32), v107));
							v669 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v665.0[r], v643.0[r]) }]);
							v670 = R([{ let r = 0usize; vfaddq_f32_bits(v661.0[r], v669.0[r]) }]);
							v671 = add_r(v665, splat(1u32 as u32));
							v675 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v671.0[r], v643.0[r]) }]);
							v676 = R([{ let r = 0usize; vfaddq_f32_bits(v662.0[r], v675.0[r]) }]);
							if v644 {
								v696 = v660.wrapping_add(1u32);
								if v644 {
									if ((v696 < v66)) {
										(v660, v661, v662) = (v696, v670, v676);
										continue 'l12;
									} else {
										(v678, v679) = (v670, v676);
										break 'b11;
									}
								} else {
									(v678, v679) = (v670, v676);
									break 'b11;
								}
							} else {
								(v678, v679) = (v670, v676);
								break 'b11;
							}
						}
					} else {
						(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v680 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v678, v680, v643); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v685 = add_r(v680, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v679, v685, v643); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `countFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if37514972e2bfcb2(cx: Cx) {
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
	let mut v15: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: bool;
	let mut v126: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: bool;
	let mut v153: u64;
	let mut v154: i16;
	let mut v159: u64;
	let mut v160: i16;
	let mut v193: u64;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v167: u64;
	let mut v168: i32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v213: u8;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u8;
	let mut v217: u32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v175: u64;
	let mut v176: i32;
	let mut v226: u64;
	let mut v230: i16;
	let mut v234: u32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v183: u64;
	let mut v184: i32;
	let mut v220: bool;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v248: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v244: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v357: u64;
	let mut v358: i16;
	let mut v373: bool;
	let mut v374: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v365: u64;
	let mut v366: i16;
	let mut v367: u32;
	let mut v369: u32;
	let mut v263: i16;
	let mut v278: bool;
	let mut v279: u32;
	let mut v376: u32;
	let mut v377: i16;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v428: u64;
	let mut v432: u64;
	let mut v437: u32;
	let mut v439: u32;
	let mut v270: u64;
	let mut v271: i16;
	let mut v272: u32;
	let mut v274: u32;
	let mut v391: u64;
	let mut v392: i16;
	let mut v281: u32;
	let mut v282: i16;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v290: u64;
	let mut v291: u32;
	let mut v333: u64;
	let mut v337: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v397: u64;
	let mut v398: i16;
	let mut v296: u64;
	let mut v297: i16;
	let mut v403: u64;
	let mut v404: i32;
	let mut v405: u64;
	let mut v406: i32;
	let mut v302: u64;
	let mut v303: i16;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
	let mut v308: u64;
	let mut v309: i32;
	let mut v310: u64;
	let mut v311: i32;
	let mut v419: u64;
	let mut v420: i32;
	let mut v421: u64;
	let mut v422: i32;
	let mut v316: u64;
	let mut v317: i32;
	let mut v318: u64;
	let mut v319: i32;
	let mut v324: u64;
	let mut v325: i32;
	let mut v326: u64;
	let mut v327: i32;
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
		v15 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v20 = (cx.tg as u64).wrapping_add(0);
		v21 = (cx.tg as u64).wrapping_add(128);
		v22 = (cx.tg as u64).wrapping_add(160);
		v36 = (((v7 as u64)) as *const u32).read_unaligned();
		v38 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v71 >= v36)) {
		return;
	} else {
		'b14: {
			v75 = (v71 as u64);
			v77 = v9.wrapping_add(v75.wrapping_mul(28u64));
			v78 = (fp as u64).wrapping_add(10496);
			core::ptr::write_bytes((v78 as u64) as *mut u8, 0, 32);
			(((v78 as u64)) as *mut u32).write_unaligned(0u32);
			v81 = (fp as u64).wrapping_add(10500);
			(((v81 as u64)) as *mut u32).write_unaligned(0u32);
			v83 = (fp as u64).wrapping_add(10504);
			(((v83 as u64)) as *mut u32).write_unaligned(0u32);
			v85 = (fp as u64).wrapping_add(10508);
			(((v85 as u64)) as *mut u32).write_unaligned(0u32);
			v87 = (fp as u64).wrapping_add(10512);
			(((v87 as u64)) as *mut u32).write_unaligned(0u32);
			v89 = (fp as u64).wrapping_add(10516);
			(((v89 as u64)) as *mut u32).write_unaligned(0u32);
			v91 = (fp as u64).wrapping_add(10520);
			(((v91 as u64)) as *mut i32).write_unaligned((0i64 as i32));
			v93 = (fp as u64).wrapping_add(10524);
			(((v93 as u64)) as *mut u32).write_unaligned(0u32);
			v96 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v103 = v97;
				break 'b14;
			} else {
				v100 = (((v77 as u64)) as *const u32).read_unaligned();
				v101 = (v100 < v40);
				if v101 {
					v106 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 > 0u32);
					v103 = v107;
					break 'b14;
				} else {
					v103 = v101;
					break 'b14;
				}
			}
		}
		'b19: {
			if v103 {
				v114 = v103;
				break 'b19;
			} else {
				v111 = (((v77 as u64)) as *const u32).read_unaligned();
				v112 = (v111 > 31u32);
				v114 = v112;
				break 'b19;
			}
		}
		'b24: {
			if ((!v114)) {
				'b25: {
					v120 = v10.wrapping_add((((v71.wrapping_mul(v38) as u64)).wrapping_mul(8u64)));
					v121 = (((v77 as u64)) as *const u32).read_unaligned();
					v122 = (v121 > 0u32);
					if v122 {
						v131 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = (v131 > 0u32);
						v135 = v132;
						break 'b25;
					} else {
						v135 = v122;
						break 'b25;
					}
				}
				'b30: {
					if v135 {
						v138 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
						v142 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v141 as u64) as *const u8, (v142 as u64) as *mut u8, 40);
						v144 = (fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((v145 == 0u32)) {
							v149 = false;
							break 'b30;
						} else {
							v153 = (fp as u64).wrapping_add(18436);
							v154 = (((v153 as u64)) as *const i16).read_unaligned();
							if ((((v154 as i32)) < (0i64 as i32))) {
								v149 = false;
								break 'b30;
							} else {
								v159 = (fp as u64).wrapping_add(18438);
								v160 = (((v159 as u64)) as *const i16).read_unaligned();
								if ((((v160 as i32)) < (0i64 as i32))) {
									v149 = false;
									break 'b30;
								} else {
									v165 = (fp as u64).wrapping_add(18448);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									v167 = (fp as u64).wrapping_add(18460);
									v168 = (((v167 as u64)) as *const i32).read_unaligned();
									if ((v166.wrapping_add(v168) == (0i64 as i32))) {
										v149 = false;
										break 'b30;
									} else {
										v173 = (fp as u64).wrapping_add(18440);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										v175 = (fp as u64).wrapping_add(18452);
										v176 = (((v175 as u64)) as *const i32).read_unaligned();
										if ((v174.wrapping_add(v176) == (0i64 as i32))) {
											v149 = false;
											break 'b30;
										} else {
											v181 = (fp as u64).wrapping_add(18444);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											v183 = (fp as u64).wrapping_add(18456);
											v184 = (((v183 as u64)) as *const i32).read_unaligned();
											if ((v182.wrapping_add(v184) == (0i64 as i32))) {
												v149 = false;
												break 'b30;
											} else {
												v149 = true;
												break 'b30;
											}
										}
									}
								}
							}
						}
					} else {
						v149 = v135;
						break 'b30;
					}
				}
				if ((!v149)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v193 = v20.wrapping_add(0u64);
					v195 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v193 as u64)) as *mut u32).write_unaligned(v195);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v202, v203, v204, v205, v206) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l37: loop {
						'b50: {
							'b55: {
								v207 = v202.wrapping_sub(1u32);
								v208 = (v207 as u64);
								v211 = (((v20.wrapping_add(v208.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v213 = (((v21.wrapping_add(v208) as u64)) as *const u8).read_unaligned();
								v214 = (v213 as u32);
								v215 = v22.wrapping_add(v208);
								v216 = (((v215 as u64)) as *const u8).read_unaligned();
								v217 = (v216 as u32);
								if ((v217 == 0u32)) {
									v226 = (v211 as u64);
									v230 = (((v11.wrapping_add(v226.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v234 = (((v8.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v234 & 65535u32)) == 65535u32)) {
										(v220, v221, v222, v223, v224) = (false, v203, v205, v204, v206);
										break 'b50;
									} else {
										'b58: {
											v248 = v203.wrapping_add(1u32);
											if ((((v234.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v253 = v204.wrapping_add(1u32);
												v256 = v253;
												break 'b58;
											} else {
												v256 = v204;
												break 'b58;
											}
										}
										'b72: {
											(((v215 as u64)) as *mut u8).write_unaligned(1u8);
											v259 = v12.wrapping_add(v226.wrapping_mul(4u64));
											v260 = v214.wrapping_add(1u32);
											if ((v260 < v121)) {
												v263 = (((v259 as u64)) as *const i16).read_unaligned();
												if ((((v263 as i32)) >= (0i64 as i32))) {
													v270 = v120.wrapping_add((((v260 as u64)).wrapping_mul(8u64)));
													v271 = (((v259 as u64)) as *const i16).read_unaligned();
													v272 = (v271 as u32);
													v274 = (((v270.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v272 < v274)) {
														v281 = (((v270 as u64)) as *const u32).read_unaligned();
														v282 = (((v259 as u64)) as *const i16).read_unaligned();
														v284 = v281.wrapping_add(((v282 as u32)));
														v287 = v11.wrapping_add((((v284 as u64)).wrapping_mul(40u64)));
														v288 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v287 as u64) as *const u8, (v288 as u64) as *mut u8, 40);
														v290 = (fp as u64).wrapping_add(18464);
														v291 = (((v290 as u64)) as *const u32).read_unaligned();
														if ((v291 == 0u32)) {
															(v278, v279) = (false, v284);
															break 'b72;
														} else {
															v296 = (fp as u64).wrapping_add(18436);
															v297 = (((v296 as u64)) as *const i16).read_unaligned();
															if ((((v297 as i32)) < (0i64 as i32))) {
																(v278, v279) = (false, v284);
																break 'b72;
															} else {
																v302 = (fp as u64).wrapping_add(18438);
																v303 = (((v302 as u64)) as *const i16).read_unaligned();
																if ((((v303 as i32)) < (0i64 as i32))) {
																	(v278, v279) = (false, v284);
																	break 'b72;
																} else {
																	v308 = (fp as u64).wrapping_add(18448);
																	v309 = (((v308 as u64)) as *const i32).read_unaligned();
																	v310 = (fp as u64).wrapping_add(18460);
																	v311 = (((v310 as u64)) as *const i32).read_unaligned();
																	if ((v309.wrapping_add(v311) == (0i64 as i32))) {
																		(v278, v279) = (false, v284);
																		break 'b72;
																	} else {
																		v316 = (fp as u64).wrapping_add(18440);
																		v317 = (((v316 as u64)) as *const i32).read_unaligned();
																		v318 = (fp as u64).wrapping_add(18452);
																		v319 = (((v318 as u64)) as *const i32).read_unaligned();
																		if ((v317.wrapping_add(v319) == (0i64 as i32))) {
																			(v278, v279) = (false, v284);
																			break 'b72;
																		} else {
																			v324 = (fp as u64).wrapping_add(18444);
																			v325 = (((v324 as u64)) as *const i32).read_unaligned();
																			v326 = (fp as u64).wrapping_add(18456);
																			v327 = (((v326 as u64)) as *const i32).read_unaligned();
																			if ((v325.wrapping_add(v327) == (0i64 as i32))) {
																				(v278, v279) = (false, v284);
																				break 'b72;
																			} else {
																				(v278, v279) = (true, v284);
																				break 'b72;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v278, v279) = (false, 0u32);
														break 'b72;
													}
												} else {
													(v278, v279) = (false, 0u32);
													break 'b72;
												}
											} else {
												(v278, v279) = (false, 0u32);
												break 'b72;
											}
										}
										if v278 {
											v333 = (v202 as u64);
											(((v20.wrapping_add(v333.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v279);
											v337 = v21.wrapping_add(v333);
											(((v337 as u64)) as *mut u8).write_unaligned(((v260 as u8)));
											(((v22.wrapping_add(v333) as u64)) as *mut u8).write_unaligned(0u8);
											v342 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v342, v248, v256, v205, v206);
											break 'b55;
										} else {
											v344 = v205.wrapping_add(1u32);
											if ((v260 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v260);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v206);
												break 'b55;
											}
										}
									}
								} else {
									if ((v217 == 1u32)) {
										'b61: {
											(((v215 as u64)) as *mut u8).write_unaligned(2u8);
											v352 = v12.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
											v353 = v214.wrapping_add(1u32);
											if ((v353 < v121)) {
												v357 = v352.wrapping_add(2u64);
												v358 = (((v357 as u64)) as *const i16).read_unaligned();
												if ((((v358 as i32)) >= (0i64 as i32))) {
													v365 = v120.wrapping_add((((v353 as u64)).wrapping_mul(8u64)));
													v366 = (((v357 as u64)) as *const i16).read_unaligned();
													v367 = (v366 as u32);
													v369 = (((v365.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v367 < v369)) {
														v376 = (((v365 as u64)) as *const u32).read_unaligned();
														v377 = (((v357 as u64)) as *const i16).read_unaligned();
														v379 = v376.wrapping_add(((v377 as u32)));
														v382 = v11.wrapping_add((((v379 as u64)).wrapping_mul(40u64)));
														v383 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v382 as u64) as *const u8, (v383 as u64) as *mut u8, 40);
														v385 = (fp as u64).wrapping_add(18464);
														v386 = (((v385 as u64)) as *const u32).read_unaligned();
														if ((v386 == 0u32)) {
															(v373, v374) = (false, v379);
															break 'b61;
														} else {
															v391 = (fp as u64).wrapping_add(18436);
															v392 = (((v391 as u64)) as *const i16).read_unaligned();
															if ((((v392 as i32)) < (0i64 as i32))) {
																(v373, v374) = (false, v379);
																break 'b61;
															} else {
																v397 = (fp as u64).wrapping_add(18438);
																v398 = (((v397 as u64)) as *const i16).read_unaligned();
																if ((((v398 as i32)) < (0i64 as i32))) {
																	(v373, v374) = (false, v379);
																	break 'b61;
																} else {
																	v403 = (fp as u64).wrapping_add(18448);
																	v404 = (((v403 as u64)) as *const i32).read_unaligned();
																	v405 = (fp as u64).wrapping_add(18460);
																	v406 = (((v405 as u64)) as *const i32).read_unaligned();
																	if ((v404.wrapping_add(v406) == (0i64 as i32))) {
																		(v373, v374) = (false, v379);
																		break 'b61;
																	} else {
																		v411 = (fp as u64).wrapping_add(18440);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (fp as u64).wrapping_add(18452);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v373, v374) = (false, v379);
																			break 'b61;
																		} else {
																			v419 = (fp as u64).wrapping_add(18444);
																			v420 = (((v419 as u64)) as *const i32).read_unaligned();
																			v421 = (fp as u64).wrapping_add(18456);
																			v422 = (((v421 as u64)) as *const i32).read_unaligned();
																			if ((v420.wrapping_add(v422) == (0i64 as i32))) {
																				(v373, v374) = (false, v379);
																				break 'b61;
																			} else {
																				(v373, v374) = (true, v379);
																				break 'b61;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v373, v374) = (false, 0u32);
														break 'b61;
													}
												} else {
													(v373, v374) = (false, 0u32);
													break 'b61;
												}
											} else {
												(v373, v374) = (false, 0u32);
												break 'b61;
											}
										}
										if v373 {
											v428 = (v202 as u64);
											(((v20.wrapping_add(v428.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v374);
											v432 = v21.wrapping_add(v428);
											(((v432 as u64)) as *mut u8).write_unaligned(((v353 as u8)));
											(((v22.wrapping_add(v428) as u64)) as *mut u8).write_unaligned(0u8);
											v437 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v437, v203, v204, v205, v206);
											break 'b55;
										} else {
											v439 = v205.wrapping_add(1u32);
											if ((v353 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v353);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v206);
												break 'b55;
											}
										}
									} else {
										(v240, v241, v242, v243, v244) = (v207, v203, v204, v205, v206);
										break 'b55;
									}
								}
							}
							if ((v240 > 0u32)) {
								(v202, v203, v204, v205, v206) = (v240, v241, v242, v243, v244);
								continue 'l37;
							} else {
								(v220, v221, v222, v223, v224) = (true, v241, v243, v242, v244);
								break 'b50;
							}
						}
						if v220 {
							(((v81 as u64)) as *mut u32).write_unaligned(v221);
							(((v85 as u64)) as *mut u32).write_unaligned(v222);
							(((v89 as u64)) as *mut u32).write_unaligned(v223);
							(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v224)));
							break 'b24;
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v126 = v13.wrapping_add(v75.wrapping_mul(32u64));
		core::ptr::copy((v78 as u64) as *const u8, (v126 as u64) as *mut u8, 32);
		return;
	}
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if41e907cff3e99b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u16, a2: R<1>) -> R<1> {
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4f5f76dbb346174(cx: Cx) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v81: R<1>;
	let mut v71: u32;
	let mut v76: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v90: u32;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v114: u16;
	let mut v116: u16;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: bool;
	let mut v170: u32;
	let mut v179: u32;
	let mut v180: u32;
	let mut v182: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v163: u32;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v197: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: u16;
	let mut v203: i32;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v297: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v329: R<1>;
	let mut v333: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v343: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v364: R<1>;
	let mut v365: u32;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v370: u32;
	let mut v371: u32;
	let mut v373: u32;
	let mut v357: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v381: R<1>;
	let mut v382: u32;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v426: u32;
	let mut v387: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v430: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v403: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<1>;
	let mut v415: R<1>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v422: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v442: u64;
	let mut v446: R<1>;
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
		v44 = (((v3 as u64)) as *const u32).read_unaligned();
		v46 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v51 = (v19 != 0);
		if v51 {
			v53 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v57 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v53 >= v57)) {
				return;
			} else {
				v62 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v67 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v62 >= v67)) {
					return;
				} else {
					v71 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v76 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v71 >= v76)) {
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
		v81 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v51 {
			v86 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v88 = v86.wrapping_mul(v87);
			v92 = v88;
			break 'b12;
		} else {
			v90 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v92 = v90;
			break 'b12;
		}
	}
	v93 = iota(cx.lid0);
	v94 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v94 >= v44)) {
		return;
	} else {
		v98 = (v94 as u64);
		v99 = v98.wrapping_mul(28u64);
		v100 = v5.wrapping_add(v99);
		v102 = (((v100.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v102 != 0u32)) {
			return;
		} else {
			v107 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v107 == 0u32)) {
				return;
			} else {
				v111 = v4.wrapping_add(v99);
				v112 = (((v100 as u64)) as *const u32).read_unaligned();
				v114 = (v112.wrapping_sub(1u32) as u16);
				v116 = (((v111.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v117 = (v116 as u32);
				v119 = v46.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v123 = v6.wrapping_add((((v94.wrapping_mul(v46) as u64)).wrapping_mul(2u64)));
				v127 = v7.wrapping_add((((v94.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
				v129 = v8.wrapping_add(v98.wrapping_mul(4u64));
				v133 = v9.wrapping_add((((v94.wrapping_mul(v119) as u64)).wrapping_mul(16u64)));
				v135 = (v94.wrapping_mul(v48) as u64);
				v136 = v10.wrapping_add(v135);
				v138 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
				v143 = v13.wrapping_add(v135.wrapping_mul(8u64));
				v148 = v18.wrapping_add((((v117.wrapping_mul(v46).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v150 = { let mut _a = [0u32; 16]; vst1q_u32(_a.as_mut_ptr(), R([{ let r = 0usize; vshlq_u32(v81.0[r], vdupq_n_s32(-4)) }]).0[0]); splat(_a[0]) };
				v151 = v92.checked_div(16u32).unwrap_or(0);
				v153 = v46.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v154 = (words1(v150)[first(&v2) & 15] as u32);
				if ((v154 < v153)) {
					v157 = v154;
					'l21: loop {
						'b27: {
							'b26: {
								v159 = (((v114 as u32)) != 0u32);
								if v159 {
									v170 = (((v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v170.wrapping_shr(((v157 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										(v179, v180) = (0u32, 0u32);
										break 'b26;
									}
								} else {
									(v179, v180) = (0u32, 0u32);
									break 'b26;
								}
							}
							'l26: loop {
								'b32: {
									v182 = v157.wrapping_mul(32u32).wrapping_add(v179);
									v183 = add_r(splat(v182 as u32), v93);
									v184 = clt_r(v183, splat(v46 as u32));
									v185 = v184;
									v186 = bic_r(v2, v185);
									v189 = add64(splat64(v123 as u64), mul64(cat_w(v183, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
									v190 = ld_i16(base_on(&v185, 0u64.wrapping_add((v123 as u64))), ix_on(v185, v183), 2);
									v193 = and_r(bsl_r(v186, splat(0u32 as u32), v190), splat(0xffff));
									if v159 {
										v195 = v193;
										v199 = v195;
										break 'b32;
									} else {
										'b37: {
											v197 = any(&v185);
											if v197 {
												v209 = mul_r(splat(2u32 as u32), v183);
												v213 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v209.0[r], v185.0[r]) }]);
												v214 = v213;
												v215 = and_r(v214, splat((2147483647i64 as i32) as u32));
												v216 = add_r(v209, splat(1u32 as u32));
												v220 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v216.0[r], v185.0[r]) }]);
												v221 = v220;
												v225 = bsl_r(v185, ceq_r(orr_r(v215, and_r(v221, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v184);
												v228 = v225;
												break 'b37;
											} else {
												v228 = v184;
												break 'b37;
											}
										}
										v229 = v228;
										v230 = bic_r(v2, v229);
										v233 = bsl_r(v230, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
										v199 = v233;
										break 'b32;
									}
								}
								'b40: {
									v200 = and_r(v199, splat(0xffff));
									v201 = v200;
									v202 = ((-1i64 as i32) as u16);
									v203 = (v202 as i32);
									v206 = and_r(v184, cne_r(v201, splat(v203 as u32)));
									v207 = any(&v206);
									if v207 {
										v237 = add64(splat64(v143 as u64), mul64(cat_w(v200, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
										v238 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v206, v200), 8);
										v240 = ld_u32((0u64.wrapping_add((v143 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v206, v200), 8);
										v241 = ceq_r(v238, splat((-1i64 as i32) as u32));
										v244 = orr_r(v241, ceq_r(v240, splat((-1i64 as i32) as u32)));
										v245 = and_r(v206, v244);
										v246 = bic_r(v206, v244);
										v247 = bsl_r(v245, splat(v202 as u32), v200);
										v248 = any(&v246);
										if v248 {
											'b47: {
												v265 = add64(splat64(v141 as u64), mul64(cat_w(v247, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
												v267 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v246, v247), 40);
												v268 = and_r(v267, splat(65535u32 as u32));
												v269 = R([{ let r = 0usize; vshlq_u32(v267.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]);
												v271 = mul64(cat_w(v268, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
												v273 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v268.0[r], v246.0[r]) }]);
												v275 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v268.0[r], v246.0[r]) }]);
												v278 = add64(splat64(v14 as u64), mul64(cat_w(v275, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v280 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v268.0[r], v246.0[r]) }]);
												v281 = mul_r(v280, v183);
												v282 = R([{ let r = 0usize; vshlq_u32(v281.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
												v283 = and_r(v281, splat(31u32 as u32));
												v287 = lda_u32(add64(v278, mul64(cat_w(v282, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v246);
												v288 = R([{ let r = 0usize; vshlq_u32(v287.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v283.0[r], vdupq_n_u32(31))))) }]);
												v291 = cgt_r(add_r(v283, v280), splat(32u32 as u32));
												v292 = and_r(v246, v291);
												v297 = lda_u32(add64(v278, mul64(cat_w(add_r(v282, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v292);
												v301 = bsl_r(v292, orr_r(v288, R([{ let r = 0usize; vshlq_u32(v297.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v283).0[r], vdupq_n_u32(31)))) }])), v288);
												v304 = and_r(v301, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v280.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)));
												v306 = ceq_r(v273, splat(1u32 as u32));
												v307 = bic_r(v246, v306);
												v309 = and_r(cge_r(v304, v269), splat(1));
												v310 = any(&v307);
												if v310 {
													'b49: {
														v314 = ceq_r(v273, splat(2u32 as u32));
														v315 = and_r(v307, v314);
														v316 = bic_r(v307, v314);
														v317 = any(&v315);
														if v317 {
															v329 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v315, v247), 40);
															v333 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v329, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v335 = and_r(v304, splat(0xffff));
															v336 = clt_r(v335, splat(512u32 as u32));
															v337 = v336;
															v338 = and_r(v315, v337);
															v343 = lda_u32(add64(v333, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v335.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v338);
															v350 = and_r(ceq_r(and_r(v336, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v343.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v335, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
															v353 = v350;
															break 'b49;
														} else {
															v353 = splat(v38 as u32);
															break 'b49;
														}
													}
													v357 = bsl_r(v307, bsl_r(v316, and_r(cne_r(v304, v269), splat(1)), v353), v309);
													v320 = v357;
													break 'b47;
												} else {
													v320 = v309;
													break 'b47;
												}
											}
											v322 = cne_r(v320, R([vdupq_n_u32(0); 1]));
											v323 = bic_r(v246, v322);
											v326 = bsl_r(v246, and_r(bsl_r(v323, v238, v240), splat(0xffff)), v247);
											v251 = v326;
											break 'b40;
										} else {
											v251 = v247;
											break 'b40;
										}
									} else {
										v251 = v200;
										break 'b40;
									}
								}
								'b48: {
									v252 = v251;
									v254 = and_r(v184, cne_r(v252, v201));
									v255 = cne_r(v252, splat(v203 as u32));
									v256 = and_r(v254, v255);
									v260 = and_r(v184, cne_r(v252, v193));
									v261 = any(&v260);
									if v261 {
										stj_u16(v260, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v251.0[r])))) }]), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(((((v182 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
										break 'b48;
									} else {
										break 'b48;
									}
								}
								'b54: {
									v364 = and_r(v184, v255);
									v365 = bits(&v364) as u32;
									v366 = (v180 | v365);
									v367 = v256;
									v368 = bits(&v367) as u32;
									v370 = (((v368 as i32)) as u32);
									v371 = (v370.count_ones() as u32);
									v373 = (((v371 as u16)) as u32);
									if ((v373 != 0u32)) {
										'b55: {
											v377 = ceq_r(v93, splat(0u32 as u32));
											v378 = any(&v377);
											if v378 {
												v381 = { let b = bits(&v377); let x = (v373 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v382 = (words1(v381)[first(&v377) & 15] as u32);
												v383 = bsl_r(v377, splat(v382 as u32), splat(0u32 as u32));
												v386 = v383;
												break 'b55;
											} else {
												v386 = splat(0u32 as u32);
												break 'b55;
											}
										}
										v387 = { let mut _a = [0u32; 16]; vst1q_u32(_a.as_mut_ptr(), v386.0[0]); splat(_a[0]) };
										v393 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v370 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v93, splat(0xffff)).0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
										v394 = any(&v367);
										if v394 {
											v398 = ld_u8((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v367, v251), 1);
											v399 = v398;
											v400 = add_r(v387, v393);
											v403 = add64(splat64(v133 as u64), mul64(cat_w(v400, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
											{ let i = words1(v400); stj_u32(v367, v183, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words1(v400); stj_u16(v367, v251, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words1(v400); stj_u16(v367, v399, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v409 = add64(v403, splat64(8u64 as u64));
											v410 = add64(v409, splat64(0u64 as u64));
											v411 = mul_r(splat(2u32 as u32), v183);
											v415 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v411.0[r], v367.0[r]) }]);
											{ let i = words1(v400); stj_u32(v367, v415, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v417 = add64(v409, splat64(4u64 as u64));
											v418 = add_r(v411, splat(1u32 as u32));
											v422 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v418.0[r], v367.0[r]) }]);
											{ let i = words1(v400); stj_u32(v367, v422, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											break 'b54;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								}
								v426 = v179.wrapping_add(16u32);
								if ((v426 < 32u32)) {
									(v179, v180) = (v426, v366);
									continue 'l26;
								} else {
									'b62: {
										v430 = (v366 == 0u32);
										if v430 {
											v432 = ceq_r(v93, splat(0u32 as u32));
											v435 = v432;
											break 'b62;
										} else {
											v435 = splat(if v430 { u32::MAX } else { 0 });
											break 'b62;
										}
									}
									v436 = v435;
									v437 = any(&v436);
									if v437 {
										v442 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
										{ let b = bits(&v436); let xs = words1(splat(((!1u32.wrapping_shl(((v157 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v442 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
										break 'b27;
									} else {
										break 'b27;
									}
								}
							}
						}
						v163 = v157.wrapping_add(v151);
						if ((v163 < v153)) {
							v157 = v163;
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

/// `fixupBucketsBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if516281054ca7189(cx: Cx) {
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
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: u32;
	let mut v131: u64;
	let mut v133: u16;
	let mut v134: u32;
	let mut v136: u16;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v149: R<2>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v159: i32;
	let mut v160: i32;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v166: i32;
	let mut v167: i32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: i32;
	let mut v174: i32;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v211: u64;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v233: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
						v123 = R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
						v124 = R([{ let r = 0usize; vshlq_u32(v123.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
						v126 = R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v123, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))) }]);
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
											v149 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v115.wrapping_add((((v133 as u64)).wrapping_mul(12u64))) as u64); 16], &v140, 12);
											v156 = v115.wrapping_add((((v136 as u64)).wrapping_mul(12u64)));
											v157 = v156.wrapping_add(0u64);
											v158 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v159 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v160 = (((v157 as u64)) as *const i32).read_unaligned();
											(((v157 as u64)) as *mut i32).write_unaligned(v160.wrapping_sub(v159));
											v163 = v156.wrapping_add(4u64);
											v164 = fla((fp as u64).wrapping_add(14852), 12);
											v165 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v166 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v167 = (((v163 as u64)) as *const i32).read_unaligned();
											(((v163 as u64)) as *mut i32).write_unaligned(v167.wrapping_sub(v166));
											v170 = v156.wrapping_add(8u64);
											v171 = fla((fp as u64).wrapping_add(14856), 12);
											v172 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v173 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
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
										v184 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v119 as u64))) as *const u32, v180.0[r], v105.0[r]) }]);
										v187 = ceq_r(and_r(v184, v126), splat(0u32 as u32));
										v188 = and_r(v105, v187);
										v189 = bic_r(v105, v188);
										v190 = bic_r(v189, v104);
										v191 = any(&v190);
										if v191 {
											v193 = fla((fp as u64).wrapping_add(14848), 12);
											v195 = add_r(splat(v134.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v112 as u64)), v195, 12), &v190, 12);
											v200 = fla((fp as u64).wrapping_add(14856), 12);
											v201 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v203 = cne_r(v201, splat((0i64 as i32) as u32));
											v204 = and_r(v190, v203);
											v205 = any(&v204);
											if v205 {
												v211 = v112.wrapping_add((((v137.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v214 = add64(splat64(v211 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
												v215 = add64(v214, splat64(0u64 as u64));
												v216 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v217 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v217, v216), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v220 = add64(v214, splat64(4u64 as u64));
												v221 = fla((fp as u64).wrapping_add(14852), 12);
												v222 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v223 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v223, v222), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v226 = add64(v214, splat64(8u64 as u64));
												v227 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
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


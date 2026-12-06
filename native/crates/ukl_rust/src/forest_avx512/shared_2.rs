//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `categoricalBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a226f5a95616ba4(cx: Cx, k: R<1>) {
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
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	'b5: {
		v1 = k;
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
	v47 = and_r(v1, v46);
	v48 = bic_r(v1, v47);
	v49 = any(&v48);
	if v49 {
		v52 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v54 = R([{ let r = 0usize; load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v48.0[r]) }]);
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v59.0[r], v48.0[r]) }]);
		{ let v: R<1> = v63; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v48.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `predictForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b98e8add04f03f4(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i2b19074dfc14866b(cx, st),
		1 => i8157193f923096f9(cx, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(514, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e77ba71ae193ea0(cx: Cx, st: *mut u8) -> u32 {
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

/// `rootWeightsBatchKernel`'s region 1 (Split(153, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f7069562e62460c(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v79: u64;
	let mut v58: R<1>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: u64;
	let mut v161: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v79 = (st.add(96) as *const u64).read_unaligned();
	v155 = ceq_r(v58, splat(0u32 as u32));
	v156 = any(&v155);
	if v156 {
		v160 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v161 = v79.wrapping_add(0u64);
		core::ptr::copy((v161 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `predictForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25273f55ea3b5147(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v122: bool;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v624: R<1>;
	let mut v399: bool;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v408: R<2>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v417: bool;
	let mut v431: bool;
	let mut v419: R<1>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: f32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v446: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v464: R<1>;
	let mut v469: R<1>;
	let mut v474: R<1>;
	let mut v479: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v620: R<1>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v504: R<1>;
	let mut v508: R<1>;
	let mut v513: R<1>;
	let mut v518: R<1>;
	let mut v523: R<1>;
	let mut v528: R<1>;
	let mut v533: R<1>;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v547: R<1>;
	let mut v552: R<2>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v572: R<1>;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v239: u64;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v584: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v593: u32;
	let mut v253: u64;
	let mut v255: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v278: u64;
	let mut v280: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v292: u64;
	let mut v294: u32;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v306: u64;
	let mut v308: u32;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v314: R<1>;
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
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	'b5: {
		v13 = k;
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
		v107 = bsl_r(v13, { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v108 = bsl_r(v13, { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = bsl_r(v13, { let w0 = words1(v110); let w1 = words1(splat(v111 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v114 = sub_r(v110, mul_r(v112, splat(v111 as u32)));
		v116 = add_r(mul_r(v114, splat(v60 as u32)), v112);
		v117 = clt_r(v110, splat(v58 as u32));
		v118 = v117;
		v119 = and_r(v13, v118);
		v120 = any(&v119);
		if v120 {
			'b17: {
				v122 = (v62 <= 8u32);
				v123 = (v62 <= 16u32);
				if v123 {
					'b20: {
						if ((0u32 < v62)) {
							v155 = v15.wrapping_add((((0u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v157 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v159 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v155, ((v157 as u16)), v114);
							v160 = v159;
							v163 = v160;
							break 'b20;
						} else {
							v163 = splat(0u32 as u32);
							break 'b20;
						}
					}
					'b27: {
						if ((1u32 < v62)) {
							v169 = v15.wrapping_add((((1u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v171 = (((v16.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v173 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v169, ((v171 as u16)), v114);
							v174 = v173;
							v177 = v174;
							break 'b27;
						} else {
							v177 = splat(0u32 as u32);
							break 'b27;
						}
					}
					'b33: {
						if ((2u32 < v62)) {
							v183 = v15.wrapping_add((((2u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v185 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v187 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v183, ((v185 as u16)), v114);
							v188 = v187;
							v191 = v188;
							break 'b33;
						} else {
							v191 = splat(0u32 as u32);
							break 'b33;
						}
					}
					'b41: {
						if ((3u32 < v62)) {
							v197 = v15.wrapping_add((((3u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v199 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v201 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v197, ((v199 as u16)), v114);
							v202 = v201;
							v205 = v202;
							break 'b41;
						} else {
							v205 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						if ((4u32 < v62)) {
							v211 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v213 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v215 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v211, ((v213 as u16)), v114);
							v216 = v215;
							v219 = v216;
							break 'b50;
						} else {
							v219 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						if ((5u32 < v62)) {
							v225 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v227 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v229 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v225, ((v227 as u16)), v114);
							v230 = v229;
							v233 = v230;
							break 'b60;
						} else {
							v233 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v239 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v241 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v243 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v239, ((v241 as u16)), v114);
							v244 = v243;
							v247 = v244;
							break 'b66;
						} else {
							v247 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v253 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v255 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v257 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v253, ((v255 as u16)), v114);
							v258 = v257;
							v261 = v258;
							break 'b71;
						} else {
							v261 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v263 = orr_r(v163, R([{ let r = 0usize; vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v265 = orr_r(v191, R([{ let r = 0usize; vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v267 = orr_r(v219, R([{ let r = 0usize; vshlq_u32(v233.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v269 = orr_r(v247, R([{ let r = 0usize; vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v278 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v280 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v282 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v278, ((v280 as u16)), v114);
								v283 = v282;
								v286 = v283;
								break 'b76;
							} else {
								v286 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v292 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v294 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v296 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v292, ((v294 as u16)), v114);
								v297 = v296;
								v300 = v297;
								break 'b79;
							} else {
								v300 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v306 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v308 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v310 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v306, ((v308 as u16)), v114);
								v311 = v310;
								v314 = v311;
								break 'b82;
							} else {
								v314 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v320 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v322 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v324 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v320, ((v322 as u16)), v114);
								v325 = v324;
								v328 = v325;
								break 'b85;
							} else {
								v328 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v334 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v336 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v338 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v334, ((v336 as u16)), v114);
								v339 = v338;
								v342 = v339;
								break 'b88;
							} else {
								v342 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v348 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v350 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v352 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v348, ((v350 as u16)), v114);
								v353 = v352;
								v356 = v353;
								break 'b91;
							} else {
								v356 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v362 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v364 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v366 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v362, ((v364 as u16)), v114);
								v367 = v366;
								v370 = v367;
								break 'b94;
							} else {
								v370 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v376 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v378 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v380 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v119, v376, ((v378 as u16)), v114);
								v381 = v380;
								v384 = v381;
								break 'b97;
							} else {
								v384 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v386 = orr_r(v286, R([{ let r = 0usize; vshlq_u32(v300.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						v388 = orr_r(v314, R([{ let r = 0usize; vshlq_u32(v328.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						v390 = orr_r(v342, R([{ let r = 0usize; vshlq_u32(v356.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						v392 = orr_r(v370, R([{ let r = 0usize; vshlq_u32(v384.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v263, v265, v267, v269, v386, v388, v390, v392);
						break 'b17;
					} else {
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v263, v265, v267, v269, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v133, v134, v135, v136, v137, v138, v139, v140) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v141 = add_r(v112, splat(1u32 as u32));
			v145 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v141.0[r], v119.0[r]) }]);
			v149 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v119.0[r]) }]);
			v150 = add_r(v149, v108);
			(v394, v395, v396, v397, v398) = (v119, v150, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v399 = any(&v394);
				if v399 {
					v402 = clt_r(v395, v145);
					v403 = and_r(v394, v402);
					v404 = any(&v403);
					if v404 {
						v408 = mul64(cat_w(v395, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v410 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v395.0[r], v403.0[r]) }]);
						v411 = v410;
						(v414, v415, v416) = (v403, 0u32, v411);
						'l32: loop {
							'b40: {
								v417 = any(&v414);
								if v417 {
									'b42: {
										v431 = (v415 < v64);
										if v431 {
											v436 = bsl_r(v414, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v416.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v431 { u32::MAX } else { 0 }));
											v439 = v436;
											break 'b42;
										} else {
											v439 = splat(if v431 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v440 = v439;
									v441 = and_r(v414, v440);
									v442 = any(&v441);
									if v442 {
										'b57: {
											v446 = R([{ let r = 0usize; vshlq_u32(v416.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]);
											v450 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v446.0[r], v441.0[r]) }]);
											v451 = add_r(v446, splat(1u32 as u32));
											v455 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v451.0[r], v441.0[r]) }]);
											v456 = and_r(v450, splat(65535u32 as u32));
											v457 = R([{ let r = 0usize; vshlq_u32(v450.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
											if v122 {
												v460 = R([{ let r = 0usize; vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v464 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v460, splat(0u32 as u32)), splat(1))), v133);
												v469 = orr_r(v464, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v460, splat(1u32 as u32)), splat(1))), v134));
												v474 = orr_r(v469, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v460, splat(2u32 as u32)), splat(1))), v135));
												v479 = orr_r(v474, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v460, splat(3u32 as u32)), splat(1))), v136));
												v483 = and_r(R([{ let r = 0usize; vshlq_u32(v479.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v486 = v483;
												break 'b57;
											} else {
												if v123 {
													v504 = R([{ let r = 0usize; vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
													v508 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(0u32 as u32)), splat(1))), v133);
													v513 = orr_r(v508, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(1u32 as u32)), splat(1))), v134));
													v518 = orr_r(v513, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(2u32 as u32)), splat(1))), v135));
													v523 = orr_r(v518, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(3u32 as u32)), splat(1))), v136));
													v528 = orr_r(v523, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(4u32 as u32)), splat(1))), v137));
													v533 = orr_r(v528, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(5u32 as u32)), splat(1))), v138));
													v538 = orr_r(v533, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(6u32 as u32)), splat(1))), v139));
													v543 = orr_r(v538, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(7u32 as u32)), splat(1))), v140));
													v547 = and_r(R([{ let r = 0usize; vshlq_u32(v543.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
													v486 = v547;
													break 'b57;
												} else {
													v552 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v456, splat(v68 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v556 = i43d333dc3a45650c(cx, fp.wrapping_add(24576), v441, v552, and_r(and_r(R([{ let r = 0usize; vshlq_u32(v450.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(0xffff)), v114);
													v557 = v556;
													v486 = v557;
													break 'b57;
												}
											}
										}
										'b65: {
											v487 = ceq_r(v457, splat(1u32 as u32));
											v488 = clt_r(v486, v455);
											v489 = and_r(v487, splat(1));
											v491 = and_r(v489, and_r(v488, splat(1)));
											v492 = ceq_r(v457, splat(0u32 as u32));
											v493 = ceq_r(v486, v455);
											v494 = and_r(v492, splat(1));
											v498 = cne_r(orr_r(v491, and_r(v494, and_r(v493, splat(1)))), R([vdupq_n_u32(0); 1]));
											v500 = ceq_r(v457, splat(2u32 as u32));
											v501 = and_r(v441, v500);
											v502 = any(&v501);
											if v502 {
												v562 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v455, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v564 = and_r(v486, splat(0xffff));
												v565 = clt_r(v564, splat(512u32 as u32));
												v566 = v565;
												v567 = and_r(v501, v566);
												v572 = lda_u32(add64(v562, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v564.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v567);
												v578 = bsl_r(v501, and_r(v565, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v572.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v564, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v498);
												v581 = v578;
												break 'b65;
											} else {
												v581 = v498;
												break 'b65;
											}
										}
										v584 = add_r(v446, sub_r(splat(3u32 as u32), and_r(v581, splat(1))));
										v588 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v584.0[r], v441.0[r]) }]);
										v591 = bsl_r(v441, v588, v416);
										if v442 {
											v593 = v415.wrapping_add(1u32);
											(v414, v415, v416) = (v441, v593, v591);
											continue 'l32;
										} else {
											v419 = v591;
											break 'b40;
										}
									} else {
										v419 = v416;
										break 'b40;
									}
								} else {
									v419 = v416;
									break 'b40;
								}
							}
							'b49: {
								v420 = v419;
								v422 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v420.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v423 = and_r(v403, v422);
								v424 = f32::from_bits(2143289344u32 as u32);
								v425 = bsl_r(v423, splat(v424.to_bits()), v397);
								v426 = bsl_r(v423, splat(v424.to_bits()), v398);
								v427 = orr_r(v396, v423);
								v428 = bic_r(v403, v427);
								v429 = any(&v428);
								if v429 {
									v598 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v420, splat((1i64 as i32) as u32)));
									v600 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v395.0[r], v428.0[r]) }]);
									v601 = mul_r(splat(2u32 as u32), v598);
									v605 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v601.0[r], v428.0[r]) }]);
									v606 = R([{ let r = 0usize; vfmaq_f32_bits(v600.0[r], v605.0[r], v426.0[r]) }]);
									v607 = bsl_r(v428, v606, v426);
									v608 = add_r(v601, splat(1u32 as u32));
									v612 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v608.0[r], v428.0[r]) }]);
									v613 = R([{ let r = 0usize; vfmaq_f32_bits(v600.0[r], v612.0[r], v425.0[r]) }]);
									v614 = bsl_r(v428, v613, v425);
									(v617, v618) = (v614, v607);
									break 'b49;
								} else {
									(v617, v618) = (v425, v426);
									break 'b49;
								}
							}
							if v429 {
								v620 = add_r(v395, splat(v66 as u32));
								(v394, v395, v396, v397, v398) = (v428, v620, v427, v617, v618);
								continue 'l21;
							} else {
								(v126, v127) = (v618, v617);
								break 'b14;
							}
						}
					} else {
						(v126, v127) = (v398, v397);
						break 'b14;
					}
				} else {
					(v126, v127) = (v398, v397);
					break 'b14;
				}
			}
		} else {
			(v126, v127) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b22: {
		if ((v66 != 1u32)) {
			v624 = mul_r(splat((2i64 as i32) as u32), v102);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(v624), splat64(4u64 as u64))), v13, v126);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v624, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v13, v127);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(80) as *mut u32).write_unaligned(v66);
	(st.add(96) as *mut u32).write_unaligned(v105);
	(st.add(112) as *mut R<1>).write_unaligned(v107);
	(st.add(176) as *mut R<1>).write_unaligned(v108);
	(st.add(240) as *mut R<1>).write_unaligned(v116);
	(st.add(304) as *mut R<1>).write_unaligned(v117);
	(st.add(368) as *mut R<1>).write_unaligned(v119);
	(st.add(432) as *mut bool).write_unaligned(v120);
	(st.add(448) as *mut R<1>).write_unaligned(v126);
	(st.add(512) as *mut R<1>).write_unaligned(v127);
	return 1;
}

/// `packBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i285df705f31683c3(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v78: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v104: u32;
	'b5: {
		v3 = k;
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
	v53 = and_r(v3, v52);
	v54 = bic_r(v3, v53);
	v55 = any(&v54);
	if v55 {
		'b15: {
			v57 = mul_r(splat(32u32 as u32), v50);
			v58 = bsl_r(v54, { let w0 = words1(v57); let w1 = words1(splat(v17 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
			if v55 {
				(v61, v62, v63, v64) = (v54, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v65 = add_r(v58, splat(v62 as u32));
						v66 = cge_r(v65, splat(v15 as u32));
						v67 = mul_r(v65, splat(v17 as u32));
						v71 = orr_r(v66, cge_r(v67, add_r(v57, splat(32u32 as u32))));
						v72 = and_r(v61, v71);
						v73 = orr_r(v63, v72);
						v74 = bic_r(v61, v73);
						v75 = bic_r(v74, v53);
						v76 = any(&v75);
						if v76 {
							v82 = v67;
							v84 = sub_r(v82, v57);
							v88 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v65.0[r], v75.0[r]) }]);
							v90 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v84.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
							v91 = bic_r(v75, v90);
							v93 = R([{ let r = 0usize; vshlq_u32(v88.0[r], vreinterpretq_s32_u32(vandq_u32(v84.0[r], vdupq_n_u32(31)))) }]);
							v99 = bsl_r(v75, orr_r(v64, bsl_r(v91, R([{ let r = 0usize; vshlq_u32(v88.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v84).0[r], vdupq_n_u32(31))))) }]), v93)), v64);
							v102 = v99;
							break 'b20;
						} else {
							v102 = v64;
							break 'b20;
						}
					}
					if v76 {
						v104 = v62.wrapping_add(1u32);
						if v76 {
							if ((v104 < 34u32)) {
								(v61, v62, v63, v64) = (v75, v104, v73, v102);
								continue 'l14;
							} else {
								v78 = v102;
								break 'b15;
							}
						} else {
							v78 = v102;
							break 'b15;
						}
					} else {
						v78 = v102;
						break 'b15;
					}
				}
			} else {
				v78 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v55 {
			{ let v: R<1> = v78; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v54.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b19074dfc14866b(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v623: R<1>;
	let mut v398: bool;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v407: R<2>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: u32;
	let mut v415: R<1>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v416: bool;
	let mut v430: bool;
	let mut v418: R<1>;
	let mut v196: u64;
	let mut v198: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: f32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v597: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v210: u64;
	let mut v212: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v445: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v463: R<1>;
	let mut v468: R<1>;
	let mut v473: R<1>;
	let mut v478: R<1>;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v619: R<1>;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v503: R<1>;
	let mut v507: R<1>;
	let mut v512: R<1>;
	let mut v517: R<1>;
	let mut v522: R<1>;
	let mut v527: R<1>;
	let mut v532: R<1>;
	let mut v537: R<1>;
	let mut v542: R<1>;
	let mut v546: R<1>;
	let mut v551: R<2>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v561: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v571: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v238: u64;
	let mut v240: u32;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v583: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v592: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v277: u64;
	let mut v279: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v333: u64;
	let mut v335: u32;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v347: u64;
	let mut v349: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v361: u64;
	let mut v363: u32;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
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
		v107 = { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v108 = { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words1(v110); let w1 = words1(splat(v111 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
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
							v158 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v154, ((v156 as u16)), v114);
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
							v172 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v168, ((v170 as u16)), v114);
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
							v186 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v182, ((v184 as u16)), v114);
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
							v200 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v196, ((v198 as u16)), v114);
							v201 = v200;
							v204 = v201;
							break 'b41;
						} else {
							v204 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						if ((4u32 < v62)) {
							v210 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v212 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v214 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v210, ((v212 as u16)), v114);
							v215 = v214;
							v218 = v215;
							break 'b50;
						} else {
							v218 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						if ((5u32 < v62)) {
							v224 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v226 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v228 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v224, ((v226 as u16)), v114);
							v229 = v228;
							v232 = v229;
							break 'b60;
						} else {
							v232 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v238 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v240 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v242 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v238, ((v240 as u16)), v114);
							v243 = v242;
							v246 = v243;
							break 'b66;
						} else {
							v246 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v252 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v254 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v256 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v252, ((v254 as u16)), v114);
							v257 = v256;
							v260 = v257;
							break 'b71;
						} else {
							v260 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v262 = orr_r(v162, R([{ let r = 0usize; vshlq_u32(v176.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v264 = orr_r(v190, R([{ let r = 0usize; vshlq_u32(v204.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v266 = orr_r(v218, R([{ let r = 0usize; vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v268 = orr_r(v246, R([{ let r = 0usize; vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v277 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v279 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v281 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v277, ((v279 as u16)), v114);
								v282 = v281;
								v285 = v282;
								break 'b76;
							} else {
								v285 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v291 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v293 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v295 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v291, ((v293 as u16)), v114);
								v296 = v295;
								v299 = v296;
								break 'b79;
							} else {
								v299 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v305 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v307 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v309 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v305, ((v307 as u16)), v114);
								v310 = v309;
								v313 = v310;
								break 'b82;
							} else {
								v313 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v319 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v321 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v323 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v319, ((v321 as u16)), v114);
								v324 = v323;
								v327 = v324;
								break 'b85;
							} else {
								v327 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v333 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v335 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v337 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v333, ((v335 as u16)), v114);
								v338 = v337;
								v341 = v338;
								break 'b88;
							} else {
								v341 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v347 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v349 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v351 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v347, ((v349 as u16)), v114);
								v352 = v351;
								v355 = v352;
								break 'b91;
							} else {
								v355 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v361 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v363 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v365 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v361, ((v363 as u16)), v114);
								v366 = v365;
								v369 = v366;
								break 'b94;
							} else {
								v369 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v375 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v377 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v379 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v375, ((v377 as u16)), v114);
								v380 = v379;
								v383 = v380;
								break 'b97;
							} else {
								v383 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v385 = orr_r(v285, R([{ let r = 0usize; vshlq_u32(v299.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						v387 = orr_r(v313, R([{ let r = 0usize; vshlq_u32(v327.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						v389 = orr_r(v341, R([{ let r = 0usize; vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						v391 = orr_r(v369, R([{ let r = 0usize; vshlq_u32(v383.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v262, v264, v266, v268, v385, v387, v389, v391);
						break 'b17;
					} else {
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v262, v264, v266, v268, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v132, v133, v134, v135, v136, v137, v138, v139) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v140 = add_r(v112, splat(1u32 as u32));
			v144 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v140.0[r], v118.0[r]) }]);
			v148 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v118.0[r]) }]);
			v149 = add_r(v148, v108);
			(v393, v394, v395, v396, v397) = (v118, v149, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v398 = any(&v393);
				if v398 {
					v401 = clt_r(v394, v144);
					v402 = and_r(v393, v401);
					v403 = any(&v402);
					if v403 {
						v407 = mul64(cat_w(v394, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v409 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v394.0[r], v402.0[r]) }]);
						v410 = v409;
						(v413, v414, v415) = (v402, 0u32, v410);
						'l32: loop {
							'b40: {
								v416 = any(&v413);
								if v416 {
									'b42: {
										v430 = (v414 < v64);
										if v430 {
											v435 = bsl_r(v413, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v415.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v430 { u32::MAX } else { 0 }));
											v438 = v435;
											break 'b42;
										} else {
											v438 = splat(if v430 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v439 = v438;
									v440 = and_r(v413, v439);
									v441 = any(&v440);
									if v441 {
										'b57: {
											v445 = R([{ let r = 0usize; vshlq_u32(v415.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]);
											v449 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v445.0[r], v440.0[r]) }]);
											v450 = add_r(v445, splat(1u32 as u32));
											v454 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v450.0[r], v440.0[r]) }]);
											v455 = and_r(v449, splat(65535u32 as u32));
											v456 = R([{ let r = 0usize; vshlq_u32(v449.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
											if v121 {
												v459 = R([{ let r = 0usize; vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v463 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v459, splat(0u32 as u32)), splat(1))), v132);
												v468 = orr_r(v463, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v459, splat(1u32 as u32)), splat(1))), v133));
												v473 = orr_r(v468, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v459, splat(2u32 as u32)), splat(1))), v134));
												v478 = orr_r(v473, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v459, splat(3u32 as u32)), splat(1))), v135));
												v482 = and_r(R([{ let r = 0usize; vshlq_u32(v478.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v485 = v482;
												break 'b57;
											} else {
												if v122 {
													v503 = R([{ let r = 0usize; vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
													v507 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(0u32 as u32)), splat(1))), v132);
													v512 = orr_r(v507, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(1u32 as u32)), splat(1))), v133));
													v517 = orr_r(v512, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(2u32 as u32)), splat(1))), v134));
													v522 = orr_r(v517, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(3u32 as u32)), splat(1))), v135));
													v527 = orr_r(v522, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(4u32 as u32)), splat(1))), v136));
													v532 = orr_r(v527, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(5u32 as u32)), splat(1))), v137));
													v537 = orr_r(v532, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(6u32 as u32)), splat(1))), v138));
													v542 = orr_r(v537, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(7u32 as u32)), splat(1))), v139));
													v546 = and_r(R([{ let r = 0usize; vshlq_u32(v542.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
													v485 = v546;
													break 'b57;
												} else {
													v551 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v455, splat(v68 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v555 = i43d333dc3a45650c(cx, fp.wrapping_add(24576), v440, v551, and_r(and_r(R([{ let r = 0usize; vshlq_u32(v449.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(0xffff)), v114);
													v556 = v555;
													v485 = v556;
													break 'b57;
												}
											}
										}
										'b65: {
											v486 = ceq_r(v456, splat(1u32 as u32));
											v487 = clt_r(v485, v454);
											v488 = and_r(v486, splat(1));
											v490 = and_r(v488, and_r(v487, splat(1)));
											v491 = ceq_r(v456, splat(0u32 as u32));
											v492 = ceq_r(v485, v454);
											v493 = and_r(v491, splat(1));
											v497 = cne_r(orr_r(v490, and_r(v493, and_r(v492, splat(1)))), R([vdupq_n_u32(0); 1]));
											v499 = ceq_r(v456, splat(2u32 as u32));
											v500 = and_r(v440, v499);
											v501 = any(&v500);
											if v501 {
												v561 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v454, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v563 = and_r(v485, splat(0xffff));
												v564 = clt_r(v563, splat(512u32 as u32));
												v565 = v564;
												v566 = and_r(v500, v565);
												v571 = lda_u32(add64(v561, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v563.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v566);
												v577 = bsl_r(v500, and_r(v564, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v571.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v563, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v497);
												v580 = v577;
												break 'b65;
											} else {
												v580 = v497;
												break 'b65;
											}
										}
										v583 = add_r(v445, sub_r(splat(3u32 as u32), and_r(v580, splat(1))));
										v587 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v583.0[r], v440.0[r]) }]);
										v590 = bsl_r(v440, v587, v415);
										if v441 {
											v592 = v414.wrapping_add(1u32);
											(v413, v414, v415) = (v440, v592, v590);
											continue 'l32;
										} else {
											v418 = v590;
											break 'b40;
										}
									} else {
										v418 = v415;
										break 'b40;
									}
								} else {
									v418 = v415;
									break 'b40;
								}
							}
							'b49: {
								v419 = v418;
								v421 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v419.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v422 = and_r(v402, v421);
								v423 = f32::from_bits(2143289344u32 as u32);
								v424 = bsl_r(v422, splat(v423.to_bits()), v396);
								v425 = bsl_r(v422, splat(v423.to_bits()), v397);
								v426 = orr_r(v395, v422);
								v427 = bic_r(v402, v426);
								v428 = any(&v427);
								if v428 {
									v597 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v419, splat((1i64 as i32) as u32)));
									v599 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v394.0[r], v427.0[r]) }]);
									v600 = mul_r(splat(2u32 as u32), v597);
									v604 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v600.0[r], v427.0[r]) }]);
									v605 = R([{ let r = 0usize; vfmaq_f32_bits(v599.0[r], v604.0[r], v425.0[r]) }]);
									v606 = bsl_r(v427, v605, v425);
									v607 = add_r(v600, splat(1u32 as u32));
									v611 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v607.0[r], v427.0[r]) }]);
									v612 = R([{ let r = 0usize; vfmaq_f32_bits(v599.0[r], v611.0[r], v424.0[r]) }]);
									v613 = bsl_r(v427, v612, v424);
									(v616, v617) = (v613, v606);
									break 'b49;
								} else {
									(v616, v617) = (v424, v425);
									break 'b49;
								}
							}
							if v428 {
								v619 = add_r(v394, splat(v66 as u32));
								(v393, v394, v395, v396, v397) = (v427, v619, v426, v616, v617);
								continue 'l21;
							} else {
								(v125, v126) = (v617, v616);
								break 'b14;
							}
						}
					} else {
						(v125, v126) = (v397, v396);
						break 'b14;
					}
				} else {
					(v125, v126) = (v397, v396);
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
			v623 = mul_r(splat((2i64 as i32) as u32), v102);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(v623), splat64(4u64 as u64))), v125);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v623, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v126);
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

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d42498328b07eff(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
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

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i327ec7c3a8118105(cx: Cx, st: *mut u8) -> u32 {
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
		v112 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v113 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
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
					v139 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(0u64), v119);
					v142 = v139;
					break 'b15;
				} else {
					v142 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v146 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(32u64), v119);
					v149 = v146;
					break 'b21;
				} else {
					v149 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v153 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(64u64), v119);
					v156 = v153;
					break 'b24;
				} else {
					v156 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v160 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(96u64), v119);
					v163 = v160;
					break 'b27;
				} else {
					v163 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v167 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(128u64), v119);
					v170 = v167;
					break 'b30;
				} else {
					v170 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v174 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(160u64), v119);
					v177 = v174;
					break 'b33;
				} else {
					v177 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v181 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(192u64), v119);
					v184 = v181;
					break 'b36;
				} else {
					v184 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v188 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(224u64), v119);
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
							v221 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(256u64), v119);
							v224 = v221;
							break 'b45;
						} else {
							v224 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v228 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(288u64), v119);
							v231 = v228;
							break 'b51;
						} else {
							v231 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v235 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(320u64), v119);
							v238 = v235;
							break 'b57;
						} else {
							v238 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v242 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(352u64), v119);
							v245 = v242;
							break 'b65;
						} else {
							v245 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v249 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(384u64), v119);
							v252 = v249;
							break 'b74;
						} else {
							v252 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v256 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(416u64), v119);
							v259 = v256;
							break 'b82;
						} else {
							v259 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v263 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(448u64), v119);
							v266 = v263;
							break 'b88;
						} else {
							v266 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v270 = i0e3fe12d41620737(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(480u64), v119);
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
	(st.add(576) as *mut u32).write_unaligned(v73);
	(st.add(592) as *mut u32).write_unaligned(v110);
	(st.add(608) as *mut R<1>).write_unaligned(v112);
	(st.add(672) as *mut R<1>).write_unaligned(v113);
	(st.add(736) as *mut R<1>).write_unaligned(v121);
	(st.add(800) as *mut R<1>).write_unaligned(v126);
	(st.add(864) as *mut R<1>).write_unaligned(v127);
	(st.add(928) as *mut bool).write_unaligned(v128);
	(st.add(944) as *mut R<1>).write_unaligned(v134);
	(st.add(1008) as *mut R<1>).write_unaligned(v135);
	return 1;
}

/// `predictForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3774125daacaf708(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i25273f55ea3b5147(cx, k, st),
		1 => if3059e4d58fb6304(cx, k, st),
		_ => 4294967295,
	}
}

/// `categoricalBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b8c44d4a08939f4(cx: Cx) {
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3de559991ef2c53f(cx: Cx, k: R<1>) {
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


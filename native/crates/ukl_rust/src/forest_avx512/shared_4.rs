//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a2c879310188ef6(cx: Cx, st: *mut u8) -> u32 {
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
					{ let a = [(v79.wrapping_add(0u64) as u64); 16]; let xs = words1(v95); let ys = [0; 16]; let b = bits(&v99); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 16]; let xs = words1(v96); let ys = [0; 16]; let b = bits(&v138); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 16]; let xs = words1(v97); let ys = [0; 16]; let b = bits(&v146); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bccfebcd4e1e9d1(cx: Cx, k: R<1>) {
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
	let mut v230: u64;
	let mut v231: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v468: u64;
	let mut v469: u64;
	let mut v471: u64;
	let mut v474: u32;
	let mut v476: u64;
	let mut v478: u64;
	let mut v480: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: i32;
	let mut v222: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v247: u64;
	let mut v251: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u64;
	let mut v262: u64;
	let mut v264: u32;
	let mut v267: u64;
	let mut v269: u64;
	let mut v270: u32;
	let mut v484: u64;
	let mut v485: i16;
	let mut v502: u8;
	let mut v503: u32;
	let mut v223: bool;
	let mut v274: u32;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: u32;
	let mut v285: u32;
	let mut v287: bool;
	let mut v289: u32;
	let mut v304: i32;
	let mut v318: i32;
	let mut v306: u64;
	let mut v308: u64;
	let mut v311: u32;
	let mut v314: u8;
	let mut v490: u64;
	let mut v493: u64;
	let mut v495: i16;
	let mut v496: u32;
	let mut v497: u64;
	let mut v498: u32;
	let mut v293: u32;
	let mut v320: u64;
	let mut v322: u64;
	let mut v324: u32;
	let mut v327: u32;
	let mut v331: u64;
	let mut v332: i32;
	let mut v335: u32;
	let mut v339: u64;
	let mut v340: i32;
	let mut v506: u32;
	let mut v507: i16;
	let mut v509: u32;
	let mut v512: u64;
	let mut v513: u64;
	let mut v515: u64;
	let mut v516: u32;
	let mut v561: u64;
	let mut v562: u64;
	let mut v567: u64;
	let mut v572: u32;
	let mut v574: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v577: u64;
	let mut v578: u64;
	let mut v579: i32;
	let mut v583: u64;
	let mut v584: u64;
	let mut v585: i32;
	let mut v589: f32;
	let mut v590: f32;
	let mut v591: f32;
	let mut v592: u32;
	let mut v595: u64;
	let mut v596: f32;
	let mut v602: u64;
	let mut v603: f32;
	let mut v609: u64;
	let mut v298: u32;
	let mut v343: i16;
	let mut v360: bool;
	let mut v361: u32;
	let mut v540: bool;
	let mut v521: u64;
	let mut v522: i16;
	let mut v348: u64;
	let mut v351: u64;
	let mut v353: i16;
	let mut v354: u32;
	let mut v355: u64;
	let mut v356: u32;
	let mut v541: u8;
	let mut v527: u64;
	let mut v528: i16;
	let mut v363: u32;
	let mut v364: i16;
	let mut v366: u32;
	let mut v369: u64;
	let mut v370: u64;
	let mut v372: u64;
	let mut v373: u32;
	let mut v420: u64;
	let mut v421: u64;
	let mut v426: u64;
	let mut v431: u32;
	let mut v433: u32;
	let mut v434: u32;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: i32;
	let mut v439: f32;
	let mut v440: u64;
	let mut v441: i32;
	let mut v443: f32;
	let mut v444: f32;
	let mut v445: u32;
	let mut v448: u64;
	let mut v454: u64;
	let mut v457: u32;
	let mut v461: u64;
	let mut v533: u64;
	let mut v534: i32;
	let mut v535: u64;
	let mut v536: i32;
	let mut v378: u64;
	let mut v379: i16;
	let mut v544: u64;
	let mut v545: i32;
	let mut v546: u64;
	let mut v547: i32;
	let mut v384: u64;
	let mut v385: i16;
	let mut v552: u64;
	let mut v553: i32;
	let mut v554: u64;
	let mut v555: i32;
	let mut v390: bool;
	let mut v392: u64;
	let mut v393: i32;
	let mut v394: u64;
	let mut v395: i32;
	let mut v402: u64;
	let mut v403: i32;
	let mut v404: u64;
	let mut v405: i32;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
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
					'b28: {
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
							'b25: {
								v191 = (fp as u64).wrapping_add(20992);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (fp as u64).wrapping_add(20996);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (fp as u64).wrapping_add(20998);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									'b30: {
										v225 = v112.wrapping_add(v171);
										v226 = (((v110 as u64)) as *const u32).read_unaligned();
										v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
										v229 = (fp as u64).wrapping_add(23808);
										v230 = (fp as u64).wrapping_add(21028);
										v231 = (((v230 as u64)) as *const u32).read_unaligned();
										(((v229 as u64)) as *mut u32).write_unaligned(v231.wrapping_mul(16u32));
										v234 = (fp as u64).wrapping_add(24064);
										(((v234 as u64)) as *mut u32).write_unaligned(0u32);
										v236 = (((v234 as u64)) as *const u32).read_unaligned();
										if ((v236 < 16u32)) {
											'l29: loop {
												v274 = (((v234 as u64)) as *const u32).read_unaligned();
												v278 = v18.wrapping_add((((v228.wrapping_add(v274) as u64)).wrapping_mul(4u64)));
												v279 = (((v229 as u64)) as *const u32).read_unaligned();
												v280 = (((v234 as u64)) as *const u32).read_unaligned();
												v285 = (((v13.wrapping_add((((v279.wrapping_add(v280) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												(((v278 as u64)) as *mut u32).write_unaligned(v285);
												v287 = any(&v6);
												if v287 {
													v293 = (((v234 as u64)) as *const u32).read_unaligned();
													(((v234 as u64)) as *mut u32).write_unaligned(v293.wrapping_add(1u32));
													if v287 {
														v298 = (((v234 as u64)) as *const u32).read_unaligned();
														if ((v298 < 16u32)) {
															continue 'l29;
														} else {
															break 'b30;
														}
													} else {
														break 'b30;
													}
												} else {
													break 'b30;
												}
											}
										} else {
											break 'b30;
										}
									}
									v289 = v171.wrapping_add(1u32);
									(v240, v241) = (v225, v289);
									break 'b25;
								} else {
									(v240, v241) = (v212, v171);
									break 'b25;
								}
							}
							'b40: {
								v242 = v172.wrapping_add(1u32);
								v243 = (fp as u64).wrapping_add(23808);
								v244 = (((v84 as u64)) as *const u32).read_unaligned();
								(((v243 as u64)) as *mut u32).write_unaligned(v244.wrapping_add(v172));
								v247 = (fp as u64).wrapping_add(24064);
								(((v247 as u64)) as *mut i32).write_unaligned(((v106.wrapping_add(v172) as i32)));
								v251 = (fp as u64).wrapping_add(24320);
								core::ptr::write_bytes((v251 as u64) as *mut u8, 0, 16);
								(((v251 as u64)) as *mut u16).write_unaligned(v203);
								v254 = (fp as u64).wrapping_add(24322);
								(((v254 as u64)) as *mut u8).write_unaligned(v206);
								v256 = (fp as u64).wrapping_add(24323);
								(((v256 as u64)) as *mut u8).write_unaligned(v209);
								v258 = (fp as u64).wrapping_add(24324);
								(((v258 as u64)) as *mut u32).write_unaligned(v240);
								v260 = (fp as u64).wrapping_add(24328);
								(((v260 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v262 = (fp as u64).wrapping_add(24332);
								(((v262 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v264 = (((v243 as u64)) as *const u32).read_unaligned();
								v267 = v16.wrapping_add((((v264 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v251 as u64) as *const u8, (v267 as u64) as *mut u8, 16);
								v269 = v27.wrapping_add(v177);
								v270 = (((v243 as u64)) as *const u32).read_unaligned();
								(((v269 as u64)) as *mut u32).write_unaligned(v270);
								if ((v170 == 1u32)) {
									v304 = (((v247 as u64)) as *const i32).read_unaligned();
									v318 = v304;
									break 'b40;
								} else {
									v306 = (fp as u64).wrapping_add(24832);
									v308 = (v175.wrapping_sub(1u32) as u64);
									v311 = (((v27.wrapping_add(v308.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									(((v306 as u64)) as *mut u32).write_unaligned(v311);
									v314 = (((v29.wrapping_add(v308) as u64)) as *const u8).read_unaligned();
									if ((((v314 as u32)) == 1u32)) {
										v327 = (((v306 as u64)) as *const u32).read_unaligned();
										v331 = v16.wrapping_add((((v327 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										v332 = (((v247 as u64)) as *const i32).read_unaligned();
										(((v331 as u64)) as *mut i32).write_unaligned(v332);
										v318 = v173;
										break 'b40;
									} else {
										v335 = (((v306 as u64)) as *const u32).read_unaligned();
										v339 = v16.wrapping_add((((v335 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										v340 = (((v247 as u64)) as *const i32).read_unaligned();
										(((v339 as u64)) as *mut i32).write_unaligned(v340);
										v318 = v173;
										break 'b40;
									}
								}
							}
							'b60: {
								(((v183 as u64)) as *mut u8).write_unaligned(1u8);
								v320 = (fp as u64).wrapping_add(24832);
								v322 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v322 as u64) as *const u8, (v320 as u64) as *mut u8, 4);
								v324 = v182.wrapping_add(1u32);
								if ((v324 < v158)) {
									v343 = (((v320 as u64)) as *const i16).read_unaligned();
									if ((((v343 as i32)) >= (0i64 as i32))) {
										v348 = (fp as u64).wrapping_add(25600);
										v351 = v157.wrapping_add((((v324 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v351 as u64) as *const u8, (v348 as u64) as *mut u8, 8);
										v353 = (((v320 as u64)) as *const i16).read_unaligned();
										v354 = (v353 as u32);
										v355 = (fp as u64).wrapping_add(25604);
										v356 = (((v355 as u64)) as *const u32).read_unaligned();
										if ((v354 < v356)) {
											v363 = (((v348 as u64)) as *const u32).read_unaligned();
											v364 = (((v320 as u64)) as *const i16).read_unaligned();
											v366 = v363.wrapping_add(((v364 as u32)));
											v369 = v12.wrapping_add((((v366 as u64)).wrapping_mul(40u64)));
											v370 = (fp as u64).wrapping_add(27648);
											core::ptr::copy((v369 as u64) as *const u8, (v370 as u64) as *mut u8, 40);
											v372 = (fp as u64).wrapping_add(27680);
											v373 = (((v372 as u64)) as *const u32).read_unaligned();
											if ((v373 == 0u32)) {
												(v360, v361) = (false, v366);
												break 'b60;
											} else {
												v378 = (fp as u64).wrapping_add(27652);
												v379 = (((v378 as u64)) as *const i16).read_unaligned();
												if ((((v379 as i32)) < (0i64 as i32))) {
													(v360, v361) = (false, v366);
													break 'b60;
												} else {
													v384 = (fp as u64).wrapping_add(27654);
													v385 = (((v384 as u64)) as *const i16).read_unaligned();
													if ((((v385 as i32)) < (0i64 as i32))) {
														(v360, v361) = (false, v366);
														break 'b60;
													} else {
														v390 = any(&v6);
														if v390 {
															v392 = (fp as u64).wrapping_add(27664);
															v393 = (((v392 as u64)) as *const i32).read_unaligned();
															v394 = (fp as u64).wrapping_add(27676);
															v395 = (((v394 as u64)) as *const i32).read_unaligned();
															if ((v393.wrapping_add(v395) == (0i64 as i32))) {
																(v360, v361) = (false, v366);
																break 'b60;
															} else {
																if v390 {
																	v402 = (fp as u64).wrapping_add(27656);
																	v403 = (((v402 as u64)) as *const i32).read_unaligned();
																	v404 = (fp as u64).wrapping_add(27668);
																	v405 = (((v404 as u64)) as *const i32).read_unaligned();
																	if ((v403.wrapping_add(v405) == (0i64 as i32))) {
																		(v360, v361) = (false, v366);
																		break 'b60;
																	} else {
																		v411 = (fp as u64).wrapping_add(27660);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (fp as u64).wrapping_add(27672);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v360, v361) = (false, v366);
																			break 'b60;
																		} else {
																			(v360, v361) = (true, v366);
																			break 'b60;
																		}
																	}
																} else {
																	(v360, v361) = (v44, v366);
																	break 'b60;
																}
															}
														} else {
															(v360, v361) = (v44, v366);
															break 'b60;
														}
													}
												}
											}
										} else {
											(v360, v361) = (false, 0u32);
											break 'b60;
										}
									} else {
										(v360, v361) = (false, 0u32);
										break 'b60;
									}
								} else {
									(v360, v361) = (false, 0u32);
									break 'b60;
								}
							}
							if v360 {
								v420 = (v170 as u64);
								v421 = v420.wrapping_mul(4u64);
								(((v26.wrapping_add(v421) as u64)) as *mut u32).write_unaligned(v361);
								(((v27.wrapping_add(v421) as u64)) as *mut u32).write_unaligned(0u32);
								v426 = v28.wrapping_add(v420);
								(((v426 as u64)) as *mut u8).write_unaligned(((v324 as u8)));
								(((v29.wrapping_add(v420) as u64)) as *mut u8).write_unaligned(0u8);
								v431 = v170.wrapping_add(1u32);
								(v218, v219, v220, v221, v222) = (v431, v241, v242, v318, v174);
								break 'b28;
							} else {
								v433 = v174.wrapping_add(1u32);
								v434 = (((v107 as u64)) as *const u32).read_unaligned();
								v435 = v434.wrapping_add(v174);
								v436 = (fp as u64).wrapping_add(21000);
								v437 = (((v436 as u64)) as *const i32).read_unaligned();
								v439 = (((v437 as f32)) * f32::from_bits(813694976u32));
								v440 = (fp as u64).wrapping_add(21004);
								v441 = (((v440 as u64)) as *const i32).read_unaligned();
								v443 = (((v441 as f32)) * f32::from_bits(813694976u32));
								v444 = (v439 + v443);
								v445 = v435.wrapping_mul(2u32);
								v448 = v17.wrapping_add((((v445 as u64)).wrapping_mul(4u64)));
								(((v448 as u64)) as *mut f32).write_unaligned(((v439 / v444)));
								v454 = v17.wrapping_add((((v445.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v454 as u64)) as *mut f32).write_unaligned(((v443 / v444)));
								v457 = (((v243 as u64)) as *const u32).read_unaligned();
								v461 = v16.wrapping_add((((v457 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
								(((v461 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v218, v219, v220, v221, v222) = (v170, v241, v242, v318, v433);
								break 'b28;
							}
						} else {
							if ((v185 == 1u32)) {
								'b35: {
									v468 = (fp as u64).wrapping_add(20992);
									v469 = (v179 as u64);
									v471 = v12.wrapping_add(v469.wrapping_mul(40u64));
									core::ptr::copy((v471 as u64) as *const u8, (v468 as u64) as *mut u8, 40);
									v474 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v476 = (fp as u64).wrapping_add(22528);
									v478 = v14.wrapping_add(v469.wrapping_mul(4u64));
									core::ptr::copy((v478 as u64) as *const u8, (v476 as u64) as *mut u8, 4);
									v480 = v182.wrapping_add(1u32);
									if ((v480 < v158)) {
										v484 = (fp as u64).wrapping_add(22530);
										v485 = (((v484 as u64)) as *const i16).read_unaligned();
										if ((((v485 as i32)) >= (0i64 as i32))) {
											v490 = (fp as u64).wrapping_add(23296);
											v493 = v157.wrapping_add((((v480 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v493 as u64) as *const u8, (v490 as u64) as *mut u8, 8);
											v495 = (((v484 as u64)) as *const i16).read_unaligned();
											v496 = (v495 as u32);
											v497 = (fp as u64).wrapping_add(23300);
											v498 = (((v497 as u64)) as *const u32).read_unaligned();
											if ((v496 < v498)) {
												'b61: {
													v506 = (((v490 as u64)) as *const u32).read_unaligned();
													v507 = (((v484 as u64)) as *const i16).read_unaligned();
													v509 = v506.wrapping_add(((v507 as u32)));
													v512 = v12.wrapping_add((((v509 as u64)).wrapping_mul(40u64)));
													v513 = (fp as u64).wrapping_add(27648);
													core::ptr::copy((v512 as u64) as *const u8, (v513 as u64) as *mut u8, 40);
													v515 = (fp as u64).wrapping_add(27680);
													v516 = (((v515 as u64)) as *const u32).read_unaligned();
													if ((v516 == 0u32)) {
														v540 = false;
														break 'b61;
													} else {
														v521 = (fp as u64).wrapping_add(27652);
														v522 = (((v521 as u64)) as *const i16).read_unaligned();
														if ((((v522 as i32)) < (0i64 as i32))) {
															v540 = false;
															break 'b61;
														} else {
															v527 = (fp as u64).wrapping_add(27654);
															v528 = (((v527 as u64)) as *const i16).read_unaligned();
															if ((((v528 as i32)) < (0i64 as i32))) {
																v540 = false;
																break 'b61;
															} else {
																v533 = (fp as u64).wrapping_add(27664);
																v534 = (((v533 as u64)) as *const i32).read_unaligned();
																v535 = (fp as u64).wrapping_add(27676);
																v536 = (((v535 as u64)) as *const i32).read_unaligned();
																if ((v534.wrapping_add(v536) == (0i64 as i32))) {
																	v540 = false;
																	break 'b61;
																} else {
																	v544 = (fp as u64).wrapping_add(27656);
																	v545 = (((v544 as u64)) as *const i32).read_unaligned();
																	v546 = (fp as u64).wrapping_add(27668);
																	v547 = (((v546 as u64)) as *const i32).read_unaligned();
																	if ((v545.wrapping_add(v547) == (0i64 as i32))) {
																		v540 = false;
																		break 'b61;
																	} else {
																		v552 = (fp as u64).wrapping_add(27660);
																		v553 = (((v552 as u64)) as *const i32).read_unaligned();
																		v554 = (fp as u64).wrapping_add(27672);
																		v555 = (((v554 as u64)) as *const i32).read_unaligned();
																		if ((v553.wrapping_add(v555) == (0i64 as i32))) {
																			v540 = false;
																			break 'b61;
																		} else {
																			v540 = true;
																			break 'b61;
																		}
																	}
																}
															}
														}
													}
												}
												v541 = (v540 as u8);
												(v502, v503) = (v541, v509);
												break 'b35;
											} else {
												(v502, v503) = (0u8, 0u32);
												break 'b35;
											}
										} else {
											(v502, v503) = (0u8, 0u32);
											break 'b35;
										}
									} else {
										(v502, v503) = (0u8, 0u32);
										break 'b35;
									}
								}
								if ((v502 != 0)) {
									v561 = (v170 as u64);
									v562 = v561.wrapping_mul(4u64);
									(((v26.wrapping_add(v562) as u64)) as *mut u32).write_unaligned(v503);
									(((v27.wrapping_add(v562) as u64)) as *mut u32).write_unaligned(0u32);
									v567 = v28.wrapping_add(v561);
									(((v567 as u64)) as *mut u8).write_unaligned(((v480 as u8)));
									(((v29.wrapping_add(v561) as u64)) as *mut u8).write_unaligned(0u8);
									v572 = v170.wrapping_add(1u32);
									(v218, v219, v220, v221, v222) = (v572, v171, v172, v173, v174);
									break 'b28;
								} else {
									v574 = v174.wrapping_add(1u32);
									v575 = (((v107 as u64)) as *const u32).read_unaligned();
									v576 = v575.wrapping_add(v174);
									v577 = (fp as u64).wrapping_add(23808);
									v578 = (fp as u64).wrapping_add(21012);
									v579 = (((v578 as u64)) as *const i32).read_unaligned();
									(((v577 as u64)) as *mut f32).write_unaligned(((((v579 as f32)) * f32::from_bits(813694976u32))));
									v583 = (fp as u64).wrapping_add(24064);
									v584 = (fp as u64).wrapping_add(21016);
									v585 = (((v584 as u64)) as *const i32).read_unaligned();
									(((v583 as u64)) as *mut f32).write_unaligned(((((v585 as f32)) * f32::from_bits(813694976u32))));
									v589 = (((v577 as u64)) as *const f32).read_unaligned();
									v590 = (((v583 as u64)) as *const f32).read_unaligned();
									v591 = (v589 + v590);
									v592 = v576.wrapping_mul(2u32);
									v595 = v17.wrapping_add((((v592 as u64)).wrapping_mul(4u64)));
									v596 = (((v577 as u64)) as *const f32).read_unaligned();
									(((v595 as u64)) as *mut f32).write_unaligned(((v596 / v591)));
									v602 = v17.wrapping_add((((v592.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									v603 = (((v583 as u64)) as *const f32).read_unaligned();
									(((v602 as u64)) as *mut f32).write_unaligned(((v603 / v591)));
									v609 = v16.wrapping_add((((v474 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v609 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v218, v219, v220, v221, v222) = (v170, v171, v172, v173, v574);
									break 'b28;
								}
							} else {
								(v218, v219, v220, v221, v222) = (v175, v171, v172, v173, v174);
								break 'b28;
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

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42fbb0f6e26dcf20(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v131: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v517: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v312: bool;
	let mut v326: bool;
	let mut v314: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: f32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v249: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v339: R<2>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v363: R<1>;
	let mut v368: R<1>;
	let mut v373: R<1>;
	let mut v378: R<1>;
	let mut v382: R<1>;
	let mut v429: R<1>;
	let mut v384: R<1>;
	let mut v388: R<1>;
	let mut v393: R<1>;
	let mut v398: R<1>;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v413: R<1>;
	let mut v418: R<1>;
	let mut v423: R<1>;
	let mut v427: R<1>;
	let mut v513: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v450: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v460: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v482: u32;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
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
		v112 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v113 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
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
				v131 = fla((fp as u64).wrapping_add(19200), 4);
				if ((0u32 < v69)) {
					v140 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(0u64), v119);
					v143 = v140;
					break 'b15;
				} else {
					v143 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				{ let v = v143; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v127, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				if ((1u32 < v69)) {
					v148 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(32u64), v119);
					v151 = v148;
					break 'b21;
				} else {
					v151 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v155 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(64u64), v119);
					v158 = v155;
					break 'b24;
				} else {
					v158 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v162 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(96u64), v119);
					v165 = v162;
					break 'b27;
				} else {
					v165 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v169 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(128u64), v119);
					v172 = v169;
					break 'b30;
				} else {
					v172 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v176 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(160u64), v119);
					v179 = v176;
					break 'b33;
				} else {
					v179 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v183 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(192u64), v119);
					v186 = v183;
					break 'b36;
				} else {
					v186 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v190 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(224u64), v119);
					v193 = v190;
					break 'b39;
				} else {
					v193 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r))));
				v196 = orr_r(v194, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v198 = orr_r(v158, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v165.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v200 = orr_r(v172, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v179.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v202 = orr_r(v186, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v224 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(256u64), v119);
							v227 = v224;
							break 'b45;
						} else {
							v227 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v231 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(288u64), v119);
							v234 = v231;
							break 'b51;
						} else {
							v234 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v238 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(320u64), v119);
							v241 = v238;
							break 'b57;
						} else {
							v241 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v245 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(352u64), v119);
							v248 = v245;
							break 'b65;
						} else {
							v248 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						v249 = fla((fp as u64).wrapping_add(24320), 4);
						if ((12u32 < v69)) {
							v253 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(384u64), v119);
							v256 = v253;
							break 'b74;
						} else {
							v256 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						{ let v = v256; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v127, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						if ((13u32 < v69)) {
							v261 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(416u64), v119);
							v264 = v261;
							break 'b82;
						} else {
							v264 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v268 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(448u64), v119);
							v271 = v268;
							break 'b88;
						} else {
							v271 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v275 = if96515c6933e516a(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(480u64), v119);
							v278 = v275;
							break 'b93;
						} else {
							v278 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v280 = orr_r(v227, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v282 = orr_r(v241, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v283 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
					v285 = orr_r(v283, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v264.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v287 = orr_r(v271, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v278.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v208, v209, v210, v211) = (v280, v282, v285, v287);
					break 'b44;
				} else {
					(v208, v209, v210, v211) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v212 = add_r(v117, splat(1u32 as u32));
			v216 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v212.0[r], v127.0[r])));
			v220 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v127.0[r])));
			v221 = add_r(v220, v113);
			(v289, v290, v291, v292, v293) = (v127, v221, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v294 = any(&v289);
				if v294 {
					v297 = clt_r(v290, v216);
					v298 = and_r(v289, v297);
					v299 = any(&v298);
					if v299 {
						v303 = mul64(cat_w(v290, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v305 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v290.0[r], v298.0[r])));
						v306 = v305;
						(v309, v310, v311) = (v298, 0u32, v306);
						'l56: loop {
							'b64: {
								v312 = any(&v309);
								if v312 {
									'b66: {
										v326 = (v310 < v71);
										if v326 {
											v331 = bsl_r(v309, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v326 { u32::MAX } else { 0 }));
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
											v339 = fla((fp as u64).wrapping_add(24320), 4);
											{ let v = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v311.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v336, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											v344 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
											v348 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v344.0[r], v336.0[r])));
											v349 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
											v350 = add_r(v349, splat(1u32 as u32));
											v354 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v350.0[r], v336.0[r])));
											v355 = and_r(v348, splat(65535u32 as u32));
											v356 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v348.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v130 {
												v359 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v363 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(0u32 as u32)), splat(1))), v196);
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(1u32 as u32)), splat(1))), v198));
												v373 = orr_r(v368, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(2u32 as u32)), splat(1))), v200));
												v378 = orr_r(v373, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(3u32 as u32)), splat(1))), v202));
												v382 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v378.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v355, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v429 = v382;
												break 'b81;
											} else {
												v384 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v388 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(0u32 as u32)), splat(1))), v196);
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(1u32 as u32)), splat(1))), v198));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(2u32 as u32)), splat(1))), v200));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(3u32 as u32)), splat(1))), v202));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(4u32 as u32)), splat(1))), v208));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(5u32 as u32)), splat(1))), v209));
												v418 = orr_r(v413, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(6u32 as u32)), splat(1))), v210));
												v423 = orr_r(v418, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(7u32 as u32)), splat(1))), v211));
												v427 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v423.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v355, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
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
											v441 = cne_r(orr_r(v434, and_r(v437, and_r(v436, splat(1)))), R([vdupq_n_u32(0); 1]));
											v443 = ceq_r(v356, splat(2u32 as u32));
											v444 = and_r(v336, v443);
											v445 = any(&v444);
											if v445 {
												v450 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v354, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v452 = and_r(v429, splat(0xffff));
												v453 = clt_r(v452, splat(512u32 as u32));
												v454 = v453;
												v455 = and_r(v444, v454);
												v460 = lda_u32(add64(v450, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v452.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v455);
												v466 = bsl_r(v444, and_r(v453, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v460.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v452, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v441);
												v469 = v466;
												break 'b87;
											} else {
												v469 = v441;
												break 'b87;
											}
										}
										v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
										v473 = add_r(v470, sub_r(splat(3u32 as u32), and_r(v469, splat(1))));
										v477 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v473.0[r], v336.0[r])));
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
								v317 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v315.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v318 = and_r(v298, v317);
								v319 = f32::from_bits(2143289344u32 as u32);
								v320 = bsl_r(v318, splat(v319.to_bits()), v292);
								v321 = bsl_r(v318, splat(v319.to_bits()), v293);
								v322 = orr_r(v291, v318);
								v323 = bic_r(v298, v322);
								v324 = any(&v323);
								if v324 {
									v487 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v315, splat((1i64 as i32) as u32)));
									v488 = fla((fp as u64).wrapping_add(24320), 4);
									v490 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v290.0[r], v323.0[r])));
									{ let v = v490; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v323, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v492 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
									v493 = mul_r(splat(2u32 as u32), v487);
									v497 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v493.0[r], v323.0[r])));
									v498 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v492.0[r], v497.0[r], v321.0[r])));
									v499 = bsl_r(v323, v498, v321);
									v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
									v501 = add_r(v493, splat(1u32 as u32));
									v505 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v501.0[r], v323.0[r])));
									v506 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v500.0[r], v505.0[r], v320.0[r])));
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
	(st.add(576) as *mut u32).write_unaligned(v73);
	(st.add(592) as *mut u32).write_unaligned(v110);
	(st.add(608) as *mut R<1>).write_unaligned(v112);
	(st.add(672) as *mut R<1>).write_unaligned(v113);
	(st.add(736) as *mut R<1>).write_unaligned(v121);
	(st.add(800) as *mut R<1>).write_unaligned(v126);
	(st.add(864) as *mut R<1>).write_unaligned(v127);
	(st.add(928) as *mut bool).write_unaligned(v128);
	(st.add(944) as *mut R<1>).write_unaligned(v135);
	(st.add(1008) as *mut R<1>).write_unaligned(v136);
	return 1;
}

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46ae2038e9a9b958(cx: Cx, st: *mut u8) -> u32 {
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
							v158 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v154, ((v156 as u16)), v114);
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
							v172 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v168, ((v170 as u16)), v114);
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
							v186 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v182, ((v184 as u16)), v114);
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
							v200 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v196, ((v198 as u16)), v114);
							v201 = v200;
							v204 = v201;
							break 'b41;
						} else {
							v204 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						v205 = fla((fp as u64).wrapping_add(19968), 4);
						if ((4u32 < v62)) {
							v211 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v213 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v215 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v211, ((v213 as u16)), v114);
							v216 = v215;
							v219 = v216;
							break 'b50;
						} else {
							v219 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let v = v219; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						if ((5u32 < v62)) {
							v226 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v228 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v230 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v226, ((v228 as u16)), v114);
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
							v244 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v240, ((v242 as u16)), v114);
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
							v258 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v254, ((v256 as u16)), v114);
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
					v267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
					v269 = orr_r(v267, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v271 = orr_r(v248, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v280 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v282 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v284 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v280, ((v282 as u16)), v114);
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
								v298 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v294, ((v296 as u16)), v114);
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
								v312 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v308, ((v310 as u16)), v114);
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
								v326 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v322, ((v324 as u16)), v114);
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
								v340 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v336, ((v338 as u16)), v114);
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
								v354 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v350, ((v352 as u16)), v114);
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
								v368 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v364, ((v366 as u16)), v114);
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
								v382 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v118, v378, ((v380 as u16)), v114);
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
											v446 = fla((fp as u64).wrapping_add(19968), 4);
											{ let v = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v418.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v443, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											v451 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
											v455 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v451.0[r], v443.0[r])));
											v456 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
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
													v562 = iffe0b0e71ee6c51d(cx, fp.wrapping_add(23552), v443, v558, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v455.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v114);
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
										v588 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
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
									v606 = fla((fp as u64).wrapping_add(19968), 4);
									v608 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v397.0[r], v430.0[r])));
									{ let v = v608; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v430, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v610 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
									v611 = mul_r(splat(2u32 as u32), v605);
									v615 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v611.0[r], v430.0[r])));
									v616 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v610.0[r], v615.0[r], v428.0[r])));
									v617 = bsl_r(v430, v616, v428);
									v618 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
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

/// `scanFlatTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b5afdfed0d25e5b(cx: Cx, k: R<1>) {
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
	let mut v49: R<1>;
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

/// `rootWeightsBatchKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bbf58b605396b91(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i3a2c879310188ef6(cx, st),
		1 => i1f7069562e62460c(cx, st),
		_ => 4294967295,
	}
}


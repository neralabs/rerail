//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish`'s chunk of every lane.
pub(super) unsafe fn iabe41f7f8cf45c4f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i29e5936ff4a881b4(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `merge_segments_inner`, called.
pub(super) unsafe extern "C" fn iabe544f605168e3c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(55808);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(38912), v5[0], v5[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v5[0], v5[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v5[0], v5[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(58880);
				i16f2f9b1bb968194(cx, fp.wrapping_add(38912), v98[0], v98[1], v48, v63, v66, false, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v98[0], v98[1], v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(41984);
				iee0448bf5190c878(cx, fp.wrapping_add(38912), v98[0], v98[1], v110, v107[0], v107[1], v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v98[0], v98[1], v48, v115);
				v117 = fla((fp as u64).wrapping_add(33792), 64);
				id598f3a559322481(cx, fp.wrapping_add(38912), v98[0], v98[1], v101[0], v101[1], v101[2], v101[3], v117[0], v117[1], v117[2], v117[3], v89[0], v89[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `semi_group`, called.
pub(super) unsafe extern "C" fn iabfc89bde20acb3c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32, a8: u64, a9: u64) {
	let k = R([k_0, k_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v3: R<2>;
	let mut v21: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v57: bool;
	let mut v59: bool;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v63: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v74: R<4>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: u64;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v115: i32;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v156: bool;
	let mut v136: R<4>;
	let mut v536: u64;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v174: u32;
	let mut v175: R<4>;
	let mut v537: u64;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v149: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v213: u64;
	let mut v193: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v218: u32;
	let mut v219: R<4>;
	let mut v221: u32;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v210: R<2>;
	let mut v229: u64;
	let mut v241: bool;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v231: u32;
	let mut v234: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v538: u64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v373: bool;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v375: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v386: R<4>;
	let mut v539: u64;
	let mut v388: R<4>;
	let mut v390: u32;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: u32;
	let mut v398: bool;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v377: u32;
	let mut v378: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v418: u32;
	let mut v420: u32;
	let mut v421: R<4>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: u64;
	let mut v280: u64;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: u64;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v326: u64;
	let mut v327: u32;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: u64;
	let mut v440: u64;
	let mut v443: R<2>;
	let mut v444: u64;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: u64;
	let mut v303: u32;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: u64;
	let mut v318: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: u32;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v462: R<2>;
	let mut v304: R<2>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v333: u32;
	let mut v365: u32;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v485: u64;
	let mut v486: R<2>;
	let mut v336: u32;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v501: u32;
	let mut v503: u32;
	let mut v504: R<4>;
	let mut v523: u64;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v516: R<4>;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v533: u32;
	'b5: {
		v3 = k;
		v21 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (fp as u64).wrapping_add(7940);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v45 as u64) as *mut u8, 0, 8);
		v48 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48 as u32)));
		v51 = (fp as u64).wrapping_add(8452);
		v53 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v51 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v56 = (((v40 as u64)) as *const u32).read_unaligned();
		v57 = (v56 != 4294967295u32);
		if v57 {
			v59 = (!a2);
			if v59 {
				v62 = v59;
				break 'b5;
			} else {
				v66 = (((v51 as u64)) as *const u32).read_unaligned();
				v67 = (v66 != 4294967295u32);
				v62 = v67;
				break 'b5;
			}
		} else {
			v62 = v57;
			break 'b5;
		}
	}
	'b8: {
		v63 = (a5 != 0u64);
		if v63 {
			v69 = (((v51 as u64)) as *const u32).read_unaligned();
			v70 = (v69 != 4294967295u32);
			v73 = v70;
			break 'b8;
		} else {
			v73 = v63;
			break 'b8;
		}
	}
	'b11: {
		v74 = fla((fp as u64).wrapping_add(9472), 24);
		v75 = (fp as u64).wrapping_add(9472);
		v76 = (fp as u64).wrapping_add(31232);
		{ let c0: R<4> = splat64(a0 as u64); i72051326a646ba99(cx, fp.wrapping_add(18944), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], v35, v75.wrapping_sub(v76)) };
		v80 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(16u64)) as *const u8, iota(0), 24);
		v82 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(20u64)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
		v83 = fla((fp as u64).wrapping_add(11008), 24);
		v84 = (fp as u64).wrapping_add(11008);
		{ let c0: R<4> = splat64(a0 as u64); i72051326a646ba99(cx, fp.wrapping_add(18944), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], v45, v84.wrapping_sub(v76)) };
		v88 = ld_u32(((fp as u64).wrapping_add(11008).wrapping_add(16u64)) as *const u8, iota(0), 24);
		if v62 {
			v92 = v80;
			break 'b11;
		} else {
			v92 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v73 {
				v96 = splat(if v73 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v62 {
					v103 = ceq_r(v82, R([vdupq_n_u32(0); 2]));
					v96 = v103;
					break 'b16;
				} else {
					v96 = splat(if v62 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v96 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v97 = v96;
		v98 = bic_r(v3, v97);
		v99 = bsl_r(v98, splat(0u32 as u32), v88);
		if v62 {
			v108 = a2;
			break 'b21;
		} else {
			v108 = v62;
			break 'b21;
		}
	}
	'b24: {
		if v108 {
			v110 = ceq_r(v82, R([vdupq_n_u32(0); 2]));
			v113 = v110;
			break 'b24;
		} else {
			v113 = splat(if v108 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v115 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v116 = (v115 as u32);
	(v118, v119, v120) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v121 = any(&v118);
			if v121 {
				v124 = clt_r(v119, v92);
				v125 = and_r(v118, v124);
				v126 = any(&v125);
				if v126 {
					'b35: {
						v129 = { let c0: R<4> = splat64(a0 as u64); i5cf0b6c93b937904(cx, fp.wrapping_add(18944), v125[0], v125[1], c0[0], c0[1], c0[2], c0[3], v74[0], v74[1], v74[2], v74[3], v119[0], v119[1]) };
						v130 = cne_r(v129, splat(4294967295u32 as u32));
						v131 = v130;
						v132 = and_r(v125, v131);
						v133 = any(&v132);
						if v133 {
							v136 = fla((fp as u64).wrapping_add(14336), 4);
							v536 = (fp as u64).wrapping_add(14336);
							v137 = { let c0: R<4> = splat64(a0 as u64); i518d316a617a3842(cx, fp.wrapping_add(18944), v132[0], v132[1], c0[0], c0[1], c0[2], c0[3], a1, a2, v129[0], v129[1], v536) };
							v139 = bsl_r(v132, cne_r(v137, splat((0i64 as i32) as u32)), v130);
							v142 = v139;
							break 'b35;
						} else {
							v142 = v130;
							break 'b35;
						}
					}
					v143 = v142;
					v144 = bic_r(v125, v143);
					v147 = bsl_r(v125, add_r(v120, bsl_r(v144, splat(0u32 as u32), splat(1u32 as u32))), v120);
					if v126 {
						v149 = add_r(v119, splat(a7 as u32));
						(v118, v119, v120) = (v125, v149, v147);
						continue 'l25;
					} else {
						(v152, v153, v154, v155) = (v3, a6, splat(0u32 as u32), v147);
						break 'b30;
					}
				} else {
					(v152, v153, v154, v155) = (v3, a6, splat(0u32 as u32), v120);
					break 'b30;
				}
			} else {
				(v152, v153, v154, v155) = (v3, a6, splat(0u32 as u32), v120);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v156 = any(&v152);
				if v156 {
					v168 = clt_r(v153, v99);
					v169 = and_r(v152, v168);
					v170 = any(&v169);
					if v170 {
						'b47: {
							v174 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v175 = fla((fp as u64).wrapping_add(14336), 4);
							v537 = (fp as u64).wrapping_add(14336);
							v176 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v45 as u64); i0102444ab43b953c(cx, fp.wrapping_add(18944), v169[0], v169[1], c0[0], c0[1], c0[2], c0[3], v83[0], v83[1], v83[2], v83[3], c1[0], c1[1], c1[2], c1[3], v174, v153[0], v153[1], v537) };
							v180 = ceq_r(v176, splat((0i64 as i32) as u32));
							v181 = and_r(v169, v180);
							v182 = bic_r(v169, v181);
							v183 = any(&v182);
							if v183 {
								'b51: {
									if v73 {
										v193 = 1u32;
										break 'b51;
									} else {
										v193 = 0u32;
										break 'b51;
									}
								}
								v195 = bsl_r(v182, add_r(v154, splat(v193 as u32)), v154);
								v196 = v113;
								v197 = and_r(v182, v196);
								v198 = any(&v197);
								if v198 {
									v201 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v203 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v204 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
									v205 = { let c0: R<2> = splat((0i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); let c2: R<2> = splat(0u32 as u32); ifddd4156f54b9125(cx, fp.wrapping_add(18944), v197[0], v197[1], a0, v35, v201, v203, v204[0], v204[1], v204[2], v204[3], c0[0], c0[1], 0u64, c1[0], c1[1], 0u64, c2[0], c2[1], v116) };
									v207 = bsl_r(v197, add_r(v155, v205), v155);
									(v188, v189) = (v195, v207);
									break 'b47;
								} else {
									(v188, v189) = (v195, v155);
									break 'b47;
								}
							} else {
								(v188, v189) = (v154, v155);
								break 'b47;
							}
						}
						if v170 {
							v210 = add_r(v153, splat(a7 as u32));
							(v152, v153, v154, v155) = (v169, v210, v188, v189);
							continue 'l30;
						} else {
							(v158, v159) = (v189, v188);
							break 'b38;
						}
					} else {
						(v158, v159) = (v155, v154);
						break 'b38;
					}
				} else {
					(v158, v159) = (v155, v154);
					break 'b38;
				}
			}
			'b50: {
				v160 = iff6d1abd5b5387bc(cx, fp.wrapping_add(18944), v3[0], v3[1], v158[0], v158[1], a6[0], a6[1], a7, a8);
				v161 = iff6d1abd5b5387bc(cx, fp.wrapping_add(18944), v3[0], v3[1], v159[0], v159[1], a6[0], a6[1], a7, a8);
				v163 = ceq_r(a6, splat(0u32 as u32));
				v164 = and_r(v3, v163);
				v165 = any(&v164);
				if v165 {
					'b54: {
						v213 = a9.wrapping_add(0u64);
						if v62 {
							v224 = i4302870f757a2200(cx, fp.wrapping_add(18944), v164[0], v164[1], a3, v160);
							v227 = v224;
							break 'b54;
						} else {
							v227 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v213 as u64)) as *mut u32).write_unaligned(v227);
						v229 = a9.wrapping_add(4u64);
						if v73 {
							v231 = i4302870f757a2200(cx, fp.wrapping_add(18944), v164[0], v164[1], a5, v161);
							v234 = v231;
							break 'b62;
						} else {
							v234 = 4294967295u32;
							break 'b62;
						}
					}
					(((v229 as u64)) as *mut u32).write_unaligned(v234);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v218 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v219 = fla((fp as u64).wrapping_add(14336), 4);
			v221 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let v = splat(v221 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v237, v238, v239, v240) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v241 = any(&v237);
					if v241 {
						v244 = clt_r(splat(v238 as u32), v92);
						v245 = and_r(v237, v244);
						v246 = any(&v245);
						if v246 {
							'b70: {
								v249 = add_r(splat(v238 as u32), a6);
								v250 = fla((fp as u64).wrapping_add(15872), 4);
								v538 = (fp as u64).wrapping_add(15872);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v245, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v253 = clt_r(v249, v92);
								v254 = and_r(v245, v253);
								v255 = bic_r(v245, v253);
								v256 = any(&v254);
								if v256 {
									v259 = { let c0: R<4> = splat64(a0 as u64); i5cf0b6c93b937904(cx, fp.wrapping_add(18944), v254[0], v254[1], c0[0], c0[1], c0[2], c0[3], v74[0], v74[1], v74[2], v74[3], v249[0], v249[1]) };
									v262 = v259;
									break 'b70;
								} else {
									v262 = splat(v21 as u32);
									break 'b70;
								}
							}
							'b78: {
								v263 = bsl_r(v255, splat(4294967295u32 as u32), v262);
								v265 = cne_r(v263, splat(4294967295u32 as u32));
								v266 = and_r(v245, v265);
								v267 = bic_r(v245, v265);
								v268 = any(&v266);
								if v268 {
									v270 = { let c0: R<4> = splat64(a0 as u64); i518d316a617a3842(cx, fp.wrapping_add(18944), v266[0], v266[1], c0[0], c0[1], c0[2], c0[3], a1, a2, v263[0], v263[1], v538) };
									v273 = v270;
									break 'b78;
								} else {
									v273 = splat(v29 as u32);
									break 'b78;
								}
							}
							'b86: {
								v274 = bsl_r(v267, splat((0i64 as i32) as u32), v273);
								v275 = cne_r(v274, splat((0i64 as i32) as u32));
								v276 = v275;
								v277 = bic_r(v245, v276);
								v278 = bsl_r(v277, splat(0u32 as u32), splat(1u32 as u32));
								v279 = (fp as u64).wrapping_add(16640);
								v280 = (fp as u64).wrapping_add(22016);
								i0a9796d8669cf7eb(cx, fp.wrapping_add(18944), v245[0], v245[1], v278[0], v278[1], a6[0], a6[1], a7, a8, v279.wrapping_sub(v280));
								v286 = and_r(v275, ceq_r(v274, splat(v116 as u32)));
								v287 = bic_r(v245, v286);
								v288 = bsl_r(v287, splat(0u32 as u32), splat(1u32 as u32));
								v289 = (fp as u64).wrapping_add(17152);
								i0a9796d8669cf7eb(cx, fp.wrapping_add(18944), v245[0], v245[1], v288[0], v288[1], a6[0], a6[1], a7, a8, v289.wrapping_sub(v280));
								v294 = and_r(v275, splat(if ((v218 != 4294967295u32)) { u32::MAX } else { 0 }));
								v295 = and_r(v245, v294);
								v296 = any(&v295);
								if v296 {
									'b90: {
										if v296 {
											v326 = a1.wrapping_add(32u64);
											v327 = (((v326 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v327)) {
												v303 = 0u32;
												'l95: loop {
													v304 = add_r(splat(v218 as u32), v239);
													v305 = fla((fp as u64).wrapping_add(16640), 8);
													v306 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v307 = add_r(v304, v306);
													v308 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
													v309 = { let c0: R<2> = splat(v303 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(18944), v295[0], v295[1], a0, v308[0], v308[1], v263[0], v263[1], c0[0], c0[1]) };
													{ let c0: R<2> = splat(v303 as u32); i9561afe9d339cb2e(cx, fp.wrapping_add(18944), v295[0], v295[1], a3, v307[0], v307[1], c0[0], c0[1], v309[0], v309[1], v309[2], v309[3]) };
													if v296 {
														v333 = v303.wrapping_add(1u32);
														if v296 {
															v336 = (((v326 as u64)) as *const u32).read_unaligned();
															if ((v333 < v336)) {
																v303 = v333;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v312 = add_r(splat(v218 as u32), v239);
									v313 = fla((fp as u64).wrapping_add(16640), 8);
									v314 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v315 = add_r(v312, v314);
									v317 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v318 = mul_r(splat(4u32 as u32), v315);
									{ let i = words2(v318); stj_u32(v295, v274, |j| ((0u64.wrapping_add((v317 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ie89bf9ae9270f598(cx, fp.wrapping_add(20480), v295[0], v295[1], a3, v315[0], v315[1], v274[0], v274[1]);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v300 = and_r(v245, v286);
								v301 = any(&v300);
								if v301 {
									v342 = fla((fp as u64).wrapping_add(17152), 8);
									v343 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v344 = add_r(v240, v343);
									v345 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
									v347 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v348 = { let c0: R<2> = splat(v347 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(18944), v300[0], v300[1], a0, v345[0], v345[1], v263[0], v263[1], c0[0], c0[1]) };
									v350 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v344));
									{ let i = words2(v350); stj_u64(v300, v348, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v356 = fla((fp as u64).wrapping_add(16644), 8);
							v357 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v359 = bsl_r(v245, add_r(v239, v357), v239);
							v360 = fla((fp as u64).wrapping_add(17156), 8);
							v361 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v363 = bsl_r(v245, add_r(v240, v361), v240);
							if v246 {
								v365 = v238.wrapping_add(a7);
								(v237, v238, v239, v240) = (v245, v365, v359, v363);
								continue 'l55;
							} else {
								(v368, v369, v370, v371, v372) = (v3, 0u32, splat(0u32 as u32), v359, v363);
								break 'b65;
							}
						} else {
							(v368, v369, v370, v371, v372) = (v3, 0u32, splat(0u32 as u32), v239, v240);
							break 'b65;
						}
					} else {
						(v368, v369, v370, v371, v372) = (v3, 0u32, splat(0u32 as u32), v239, v240);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v373 = any(&v368);
						if v373 {
							v381 = clt_r(splat(v369 as u32), v99);
							v382 = and_r(v368, v381);
							v383 = any(&v382);
							if v383 {
								'b79: {
									v386 = fla((fp as u64).wrapping_add(15616), 4);
									v539 = (fp as u64).wrapping_add(15616);
									{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v382, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v382, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v388 = fla((fp as u64).wrapping_add(15872), 4);
									v390 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v392 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v45 as u64); let c2: R<2> = add_r(splat(v369 as u32), a6); i0102444ab43b953c(cx, fp.wrapping_add(18944), v382[0], v382[1], c0[0], c0[1], c0[2], c0[3], v83[0], v83[1], v83[2], v83[3], c1[0], c1[1], c1[2], c1[3], v390, c2[0], c2[1], v539) };
									{ let v = v392; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v382, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v394 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
									v395 = ceq_r(v394, splat((1i64 as i32) as u32));
									v397 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v398 = (v397 != 0u32);
									v399 = and_r(v395, splat(1));
									v402 = cne_r(v399, splat(((v398 as i32)) as u32));
									v403 = bic_r(v382, v402);
									v405 = bsl_r(v403, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v406 = v113;
									v407 = and_r(v382, v406);
									v408 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
									v411 = and_r(v113, cne_r(v408, splat((0i64 as i32) as u32)));
									v412 = and_r(v382, v411);
									v413 = bic_r(v382, v411);
									v414 = any(&v412);
									if v414 {
										v418 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v420 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v421 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
										v423 = { let c0: R<2> = splat(0u32 as u32); let c1: R<2> = splat(0u32 as u32); ifddd4156f54b9125(cx, fp.wrapping_add(18944), v412[0], v412[1], a0, v35, v418, v420, v421[0], v421[1], v421[2], v421[3], v405[0], v405[1], 0u64, c0[0], c0[1], 0u64, c1[0], c1[1], v116) };
										v426 = v423;
										break 'b79;
									} else {
										v426 = splat(v21 as u32);
										break 'b79;
									}
								}
								'b87: {
									v428 = bsl_r(v413, splat(0u32 as u32), v426);
									if v73 {
										v430 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
										v432 = bsl_r(v382, cne_r(v430, splat((0i64 as i32) as u32)), splat(if v73 { u32::MAX } else { 0 }));
										v435 = v432;
										break 'b87;
									} else {
										v435 = splat(if v73 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v436 = v435;
									v437 = bic_r(v382, v436);
									v438 = bsl_r(v437, splat(0u32 as u32), splat(1u32 as u32));
									v439 = (fp as u64).wrapping_add(16640);
									v440 = (fp as u64).wrapping_add(22016);
									i0a9796d8669cf7eb(cx, fp.wrapping_add(18944), v382[0], v382[1], v438[0], v438[1], a6[0], a6[1], a7, a8, v439.wrapping_sub(v440));
									v443 = v428;
									v444 = (fp as u64).wrapping_add(17152);
									i0a9796d8669cf7eb(cx, fp.wrapping_add(18944), v382[0], v382[1], v443[0], v443[1], a6[0], a6[1], a7, a8, v444.wrapping_sub(v440));
									v447 = v405;
									v450 = ceq_r(v447, splat(v116 as u32));
									v451 = bic_r(v382, v450);
									v452 = bsl_r(v451, splat(0u32 as u32), v443);
									v453 = (fp as u64).wrapping_add(17664);
									i0a9796d8669cf7eb(cx, fp.wrapping_add(18944), v382[0], v382[1], v452[0], v452[1], a6[0], a6[1], a7, a8, v453.wrapping_sub(v440));
									if v73 {
										v457 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
										v459 = bsl_r(v382, cne_r(v457, splat((0i64 as i32) as u32)), splat(if v73 { u32::MAX } else { 0 }));
										v462 = v459;
										break 'b97;
									} else {
										v462 = splat(if v73 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v463 = v462;
									v464 = and_r(v382, v463);
									v465 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r))));
									v468 = and_r(v462, cne_r(v465, splat(4294967295u32 as u32)));
									v469 = and_r(v382, v468);
									v470 = any(&v469);
									if v470 {
										v472 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r))));
										v473 = add_r(v472, v370);
										v474 = fla((fp as u64).wrapping_add(16640), 8);
										v475 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v476 = add_r(v473, v475);
										v477 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
										{ let c0: R<2> = splat(0u32 as u32); i9561afe9d339cb2e(cx, fp.wrapping_add(18944), v469[0], v469[1], a5, v476[0], v476[1], c0[0], c0[1], v477[0], v477[1], v477[2], v477[3]) };
										v479 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r))));
										v480 = add_r(v479, v370);
										v481 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v482 = add_r(v480, v481);
										v483 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r))));
										v485 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v486 = mul_r(splat(4u32 as u32), v482);
										{ let i = words2(v486); stj_u32(v469, v483, |j| ((0u64.wrapping_add((v485 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ie89bf9ae9270f598(cx, fp.wrapping_add(20480), v469[0], v469[1], a5, v482[0], v482[1], v483[0], v483[1]);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v496 = cne_r(v443, splat(0u32 as u32));
									v497 = and_r(v382, v496);
									v498 = any(&v497);
									if v498 {
										'b114: {
											v501 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v503 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v504 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
											if ((v218 != 4294967295u32)) {
												v523 = a3;
												break 'b114;
											} else {
												v523 = 0u64;
												break 'b114;
											}
										}
										v524 = add_r(splat(v218 as u32), v371);
										v525 = fla((fp as u64).wrapping_add(17152), 8);
										v526 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v527 = add_r(v524, v526);
										v528 = fla((fp as u64).wrapping_add(17664), 8);
										v529 = ld_u32(((fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v531 = { let c0: R<2> = add_r(v372, v529); ifddd4156f54b9125(cx, fp.wrapping_add(18944), v497[0], v497[1], a0, v35, v501, v503, v504[0], v504[1], v504[2], v504[3], v447[0], v447[1], v523, v527[0], v527[1], a4, c0[0], c0[1], v116) };
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v508 = fla((fp as u64).wrapping_add(16644), 8);
								v509 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v511 = bsl_r(v382, add_r(v370, v509), v370);
								v512 = fla((fp as u64).wrapping_add(17156), 8);
								v513 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v515 = bsl_r(v382, add_r(v371, v513), v371);
								v516 = fla((fp as u64).wrapping_add(17668), 8);
								v517 = ld_u32(((fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v519 = bsl_r(v382, add_r(v372, v517), v372);
								if v383 {
									v533 = v369.wrapping_add(a7);
									(v368, v369, v370, v371, v372) = (v382, v533, v511, v515, v519);
									continue 'l65;
								} else {
									v375 = v519;
									break 'b73;
								}
							} else {
								v375 = v372;
								break 'b73;
							}
						} else {
							v375 = v372;
							break 'b73;
						}
					}
					v377 = (words2(v375)[first(&v3) & 7] as u32);
					v378 = i904aa90432abd689(cx, fp.wrapping_add(18944), v3[0], v3[1], a4, v377, a6[0], a6[1], a7, a8);
					return ;
				}
			}
		}
	}
}

/// `merge_header`'s chunk of every lane.
pub(super) unsafe fn iac0ed429a076d15b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i4d9b18fc3919374d(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_bloom_may`, called.
pub(super) unsafe extern "C" fn iac3269e07131c245(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v53: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v43 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = { let c0: R<2> = splat(a1 as u32); ic8942f42a3753fd5(cx, fp.wrapping_add(7680), v4[0], v4[1], a0, c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `wave_retract_header_inner`, called.
pub(super) unsafe extern "C" fn iac3cf29765c5d88a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v10: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v120: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v136: u32;
	let mut v144: u32;
	let mut v139: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v157: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v171: u32;
	let mut v197: u32;
	let mut v192: u32;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v210: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u64;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v242: u32;
	let mut v224: u32;
	let mut v250: u32;
	let mut v245: u32;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v272: u64;
	let mut v285: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: u32;
	let mut v295: u32;
	let mut v277: u32;
	let mut v303: u32;
	let mut v298: u32;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v310: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v325: u64;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v348: u32;
	let mut v330: u32;
	let mut v356: u32;
	let mut v351: u32;
	let mut v358: u32;
	let mut v359: u64;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v378: u64;
	let mut v391: u64;
	let mut v392: u32;
	let mut v393: u64;
	let mut v395: u32;
	let mut v397: u32;
	let mut v401: u32;
	let mut v383: u32;
	let mut v409: u32;
	let mut v404: u32;
	let mut v411: u32;
	let mut v412: u64;
	let mut v413: u32;
	let mut v416: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v431: u64;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v448: u32;
	let mut v450: u32;
	let mut v454: u32;
	let mut v436: u32;
	let mut v462: u32;
	let mut v457: u32;
	let mut v464: u32;
	let mut v465: u64;
	let mut v466: u32;
	let mut v469: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v475: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v484: u64;
	let mut v497: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v501: u32;
	let mut v503: u32;
	let mut v507: u32;
	let mut v489: u32;
	let mut v510: u32;
	let mut v512: u32;
	let mut v513: u64;
	let mut v514: u32;
	let mut v517: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v523: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v532: u64;
	let mut v537: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(37888);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20992), v10[0], v10[1], v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v10) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v72 = (((v64.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v73 = i21caf6f2fed31640(cx, fp.wrapping_add(20992), v10[0], v10[1], a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20992), v10[0], v10[1], v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v62) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v10, v114);
			v116 = bic_r(v10, v115);
			v117 = any(&v116);
			if v117 {
				'b14: {
					v119 = v84.wrapping_add(16u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v120.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v126 = v81.wrapping_add(0u64);
							v127 = (((v126 as u64)) as *const u32).read_unaligned();
							v128 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v127);
							v130 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v132 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v136 = v130.wrapping_add(128u32.wrapping_mul(v132.wrapping_mul(8u32).wrapping_add(0u32)));
							if v117 {
								v144 = 0u32;
								'l15: loop {
									v146 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v147 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v146);
									v148 = 4u32.wrapping_mul(v144);
									v151 = v147.wrapping_add(((344u32.wrapping_add(v148) as u64)));
									v152 = (((v126 as u64)) as *const u32).read_unaligned();
									v153 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v152);
									v157 = (((v153.wrapping_add(((v136.wrapping_add(v148) as u64))) as u64)) as *const u32).read_unaligned();
									(((v151 as u64)) as *mut u32).write_unaligned(v157);
									if v117 {
										v171 = v144.wrapping_add(1u32);
										if v117 {
											if ((v171 < 32u32)) {
												v144 = v171;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v160 = v81.wrapping_add(8u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v161);
						v163 = (((v160 as u64)) as *const u32).read_unaligned();
						v164 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v163);
						v166 = (((v164.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v162, v166);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v139 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v139.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v179 = v81.wrapping_add(0u64);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v180);
							v183 = (((v181.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v185 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v189 = v183.wrapping_add(128u32.wrapping_mul(v185.wrapping_mul(8u32).wrapping_add(1u32)));
							if v117 {
								v197 = 0u32;
								'l26: loop {
									v199 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v200 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v199);
									v201 = 4u32.wrapping_mul(v197);
									v204 = v200.wrapping_add(((344u32.wrapping_add(v201) as u64)));
									v205 = (((v179 as u64)) as *const u32).read_unaligned();
									v206 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v205);
									v210 = (((v206.wrapping_add(((v189.wrapping_add(v201) as u64))) as u64)) as *const u32).read_unaligned();
									(((v204 as u64)) as *mut u32).write_unaligned(v210);
									if v117 {
										v224 = v197.wrapping_add(1u32);
										if v117 {
											if ((v224 < 32u32)) {
												v197 = v224;
												continue 'l26;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								}
							} else {
								break 'b27;
							}
						}
						v213 = v81.wrapping_add(12u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v216);
						v219 = (((v217.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v215, v219);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v192 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v232 = v81.wrapping_add(0u64);
							v233 = (((v232 as u64)) as *const u32).read_unaligned();
							v234 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v233);
							v236 = (((v234.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v238 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v242 = v236.wrapping_add(128u32.wrapping_mul(v238.wrapping_mul(8u32).wrapping_add(2u32)));
							if v117 {
								v250 = 0u32;
								'l39: loop {
									v252 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v253 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v252);
									v254 = 4u32.wrapping_mul(v250);
									v257 = v253.wrapping_add(((344u32.wrapping_add(v254) as u64)));
									v258 = (((v232 as u64)) as *const u32).read_unaligned();
									v259 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v258);
									v263 = (((v259.wrapping_add(((v242.wrapping_add(v254) as u64))) as u64)) as *const u32).read_unaligned();
									(((v257 as u64)) as *mut u32).write_unaligned(v263);
									if v117 {
										v277 = v250.wrapping_add(1u32);
										if v117 {
											if ((v277 < 32u32)) {
												v250 = v277;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v266 = v81.wrapping_add(16u64);
						v267 = (((v266 as u64)) as *const u32).read_unaligned();
						v268 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v267);
						v269 = (((v266 as u64)) as *const u32).read_unaligned();
						v270 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v269);
						v272 = (((v270.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v268, v272);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v245 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v245.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v285 = v81.wrapping_add(0u64);
							v286 = (((v285 as u64)) as *const u32).read_unaligned();
							v287 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v286);
							v289 = (((v287.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v291 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v295 = v289.wrapping_add(128u32.wrapping_mul(v291.wrapping_mul(8u32).wrapping_add(3u32)));
							if v117 {
								v303 = 0u32;
								'l52: loop {
									v305 = (((v81.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v306 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v305);
									v307 = 4u32.wrapping_mul(v303);
									v310 = v306.wrapping_add(((344u32.wrapping_add(v307) as u64)));
									v311 = (((v285 as u64)) as *const u32).read_unaligned();
									v312 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v311);
									v316 = (((v312.wrapping_add(((v295.wrapping_add(v307) as u64))) as u64)) as *const u32).read_unaligned();
									(((v310 as u64)) as *mut u32).write_unaligned(v316);
									if v117 {
										v330 = v303.wrapping_add(1u32);
										if v117 {
											if ((v330 < 32u32)) {
												v303 = v330;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v319 = v81.wrapping_add(20u64);
						v320 = (((v319 as u64)) as *const u32).read_unaligned();
						v321 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v320);
						v322 = (((v319 as u64)) as *const u32).read_unaligned();
						v323 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v322);
						v325 = (((v323.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v321, v325);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v298 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v298.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v338 = v81.wrapping_add(0u64);
							v339 = (((v338 as u64)) as *const u32).read_unaligned();
							v340 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v339);
							v342 = (((v340.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v344 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v348 = v342.wrapping_add(128u32.wrapping_mul(v344.wrapping_mul(8u32).wrapping_add(4u32)));
							if v117 {
								v356 = 0u32;
								'l65: loop {
									v358 = (((v81.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v359 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v358);
									v360 = 4u32.wrapping_mul(v356);
									v363 = v359.wrapping_add(((344u32.wrapping_add(v360) as u64)));
									v364 = (((v338 as u64)) as *const u32).read_unaligned();
									v365 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v364);
									v369 = (((v365.wrapping_add(((v348.wrapping_add(v360) as u64))) as u64)) as *const u32).read_unaligned();
									(((v363 as u64)) as *mut u32).write_unaligned(v369);
									if v117 {
										v383 = v356.wrapping_add(1u32);
										if v117 {
											if ((v383 < 32u32)) {
												v356 = v383;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v372 = v81.wrapping_add(24u64);
						v373 = (((v372 as u64)) as *const u32).read_unaligned();
						v374 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v373);
						v375 = (((v372 as u64)) as *const u32).read_unaligned();
						v376 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v375);
						v378 = (((v376.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v374, v378);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v351 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v351.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v391 = v81.wrapping_add(0u64);
							v392 = (((v391 as u64)) as *const u32).read_unaligned();
							v393 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v392);
							v395 = (((v393.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v397 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v401 = v395.wrapping_add(128u32.wrapping_mul(v397.wrapping_mul(8u32).wrapping_add(5u32)));
							if v117 {
								v409 = 0u32;
								'l78: loop {
									v411 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v412 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v411);
									v413 = 4u32.wrapping_mul(v409);
									v416 = v412.wrapping_add(((344u32.wrapping_add(v413) as u64)));
									v417 = (((v391 as u64)) as *const u32).read_unaligned();
									v418 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v417);
									v422 = (((v418.wrapping_add(((v401.wrapping_add(v413) as u64))) as u64)) as *const u32).read_unaligned();
									(((v416 as u64)) as *mut u32).write_unaligned(v422);
									if v117 {
										v436 = v409.wrapping_add(1u32);
										if v117 {
											if ((v436 < 32u32)) {
												v409 = v436;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v425 = v81.wrapping_add(28u64);
						v426 = (((v425 as u64)) as *const u32).read_unaligned();
						v427 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v426);
						v428 = (((v425 as u64)) as *const u32).read_unaligned();
						v429 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v428);
						v431 = (((v429.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v427, v431);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v404 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v404.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v444 = v81.wrapping_add(0u64);
							v445 = (((v444 as u64)) as *const u32).read_unaligned();
							v446 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v445);
							v448 = (((v446.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v450 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v454 = v448.wrapping_add(128u32.wrapping_mul(v450.wrapping_mul(8u32).wrapping_add(6u32)));
							if v117 {
								v462 = 0u32;
								'l91: loop {
									v464 = (((v81.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v465 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v464);
									v466 = 4u32.wrapping_mul(v462);
									v469 = v465.wrapping_add(((344u32.wrapping_add(v466) as u64)));
									v470 = (((v444 as u64)) as *const u32).read_unaligned();
									v471 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v470);
									v475 = (((v471.wrapping_add(((v454.wrapping_add(v466) as u64))) as u64)) as *const u32).read_unaligned();
									(((v469 as u64)) as *mut u32).write_unaligned(v475);
									if v117 {
										v489 = v462.wrapping_add(1u32);
										if v117 {
											if ((v489 < 32u32)) {
												v462 = v489;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v478 = v81.wrapping_add(32u64);
						v479 = (((v478 as u64)) as *const u32).read_unaligned();
						v480 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v479);
						v481 = (((v478 as u64)) as *const u32).read_unaligned();
						v482 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v481);
						v484 = (((v482.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v480, v484);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v457 = (((v119 as u64)) as *const u32).read_unaligned();
				if ((((v457.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v497 = v81.wrapping_add(0u64);
						v498 = (((v497 as u64)) as *const u32).read_unaligned();
						v499 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v498);
						v501 = (((v499.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v503 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v507 = v501.wrapping_add(128u32.wrapping_mul(v503.wrapping_mul(8u32).wrapping_add(7u32)));
						if v117 {
							v510 = 0u32;
							'l103: loop {
								v512 = (((v81.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v513 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v512);
								v514 = 4u32.wrapping_mul(v510);
								v517 = v513.wrapping_add(((344u32.wrapping_add(v514) as u64)));
								v518 = (((v497 as u64)) as *const u32).read_unaligned();
								v519 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v518);
								v523 = (((v519.wrapping_add(((v507.wrapping_add(v514) as u64))) as u64)) as *const u32).read_unaligned();
								(((v517 as u64)) as *mut u32).write_unaligned(v523);
								if v117 {
									v537 = v510.wrapping_add(1u32);
									if v117 {
										if ((v537 < 32u32)) {
											v510 = v537;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v526 = v81.wrapping_add(36u64);
					v527 = (((v526 as u64)) as *const u32).read_unaligned();
					v528 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v116[0], v116[1], v64, v527);
					v529 = (((v526 as u64)) as *const u32).read_unaligned();
					v530 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v116[0], v116[1], v72, v529);
					v532 = (((v530.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20992), v116[0], v116[1], v528, v532);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wv_end_rel`, called.
pub(super) unsafe extern "C" fn iacc08a00868f630e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v14.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v32 == 0u32)) {
			v43 = 4294967295u32;
			break 'b3;
		} else {
			v36 = i5a7dd0a10ca1badc(cx, fp.wrapping_add(2048), v2[0], v2[1], a0, v21, a4);
			v40 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = i493c5b8bad199850(cx, fp.wrapping_add(2048), v2[0], v2[1], a1, v40);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `ch_derived`, called.
pub(super) unsafe extern "C" fn iace7c9274bf95fb7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v56: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u32;
	'b5: {
		v2 = k;
		v11 = add64(a0, splat64(176u64 as u64));
		v12 = lda_u32(v11, v2);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			'b8: {
				v19 = lda_u32(v11, v16);
				v21 = ceq_r(v19, splat(4294967295u32 as u32));
				v22 = bic_r(v16, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v28 = fla((fp as u64).wrapping_add(14080), 80);
						v29 = (l64(a0)[first(&v22) & 7] as u64);
						v31 = eq64(a0, splat64(v29 as u64));
						v32 = bic_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v38 = (fp as u64).wrapping_add(14080);
							v39 = (fp as u64).wrapping_add(26112);
							i94a2db6dfe82339a(cx, fp.wrapping_add(17408), v22[0], v22[1], a0[0], a0[1], a0[2], a0[3], v19[0], v19[1], v38.wrapping_sub(v39));
							break 'b9;
						} else {
							v43 = (fp as u64).wrapping_add(14080);
							v44 = (fp as u64).wrapping_add(26112);
							i66cd761a4e455055(cx, fp.wrapping_add(17408), v22[0], v22[1], v29, v19[0], v19[1], v43.wrapping_sub(v44));
							break 'b9;
						}
					}
					v49 = ld_u32(((fp as u64).wrapping_add(14080).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v50 = bsl_r(v22, v49, splat(0u32 as u32));
					v36 = v50;
					break 'b8;
				} else {
					v36 = splat(0u32 as u32);
					break 'b8;
				}
			}
			(v52, v53, v54, v55) = (v16, 0u32, splat(if false { u32::MAX } else { 0 }), v15);
			'l10: loop {
				'b15: {
					v56 = any(&v52);
					if v56 {
						v64 = clt_r(splat(v53 as u32), v36);
						v65 = and_r(v52, v64);
						v66 = any(&v65);
						if v66 {
							'b18: {
								v69 = lda_u32(v11, v65);
								v70 = { let c0: R<2> = splat(v53 as u32); i224aeec1c8a1da69(cx, fp.wrapping_add(8192), v65[0], v65[1], a0[0], a0[1], a0[2], a0[3], v69[0], v69[1], c0[0], c0[1]) };
								v71 = v70;
								v72 = and_r(v65, v71);
								v73 = any(&v72);
								if v73 {
									v76 = lda_u32(v11, v72);
									v77 = { let c0: R<2> = splat(v53 as u32); let c1: R<2> = splat(2u32 as u32); ifc3f9504c78f6e15(cx, fp.wrapping_add(8192), v72[0], v72[1], a0[0], a0[1], a0[2], a0[3], v76[0], v76[1], c0[0], c0[1], c1[0], c1[1]) };
									v79 = bsl_r(v72, eq64(v77, a1), v70);
									v82 = v79;
									break 'b18;
								} else {
									v82 = v70;
									break 'b18;
								}
							}
							v83 = v82;
							v84 = and_r(v65, v83);
							v85 = bsl_r(v84, splat(if true { u32::MAX } else { 0 }), v54);
							v86 = orr_r(v55, v84);
							v87 = bic_r(v65, v86);
							v88 = any(&v87);
							if v88 {
								v90 = v53.wrapping_add(1u32);
								(v52, v53, v54, v55) = (v87, v90, v85, v86);
								continue 'l10;
							} else {
								(v58, v59) = (v86, v85);
								break 'b15;
							}
						} else {
							(v58, v59) = (v55, v54);
							break 'b15;
						}
					} else {
						(v58, v59) = (v55, v54);
						break 'b15;
					}
				}
				v60 = bic_r(v16, v58);
				v61 = bsl_r(v60, splat(if false { u32::MAX } else { 0 }), v59);
				v26 = v61;
				break 'b5;
			}
		} else {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v26;
}

/// `wv_run_key`, called.
pub(super) unsafe extern "C" fn iad023ebc8c46a7a3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v23: R<4>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v21: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: u32;
	v1 = k;
	v12 = add64(a0, splat64(176u64 as u64));
	v13 = lda_u64(v12, v1);
	v14 = ib40e2f0d08f5935b(cx, fp.wrapping_add(11264), v1[0], v1[1], v13[0], v13[1], v13[2], v13[3], a2[0], a2[1]);
	(v16, v17, v18) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v23 = lda_u64(v12, v16);
				v27 = lda_u32(add64(v23, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v16);
				v30 = and_r(clt_r(splat(v17 as u32), v27), v18);
				v31 = and_r(v16, v30);
				v32 = any(&v31);
				if v32 {
					'b9: {
						v38 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v17 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v39 = and_r(v31, v38);
						v40 = any(&v39);
						if v40 {
							v43 = { let c0: R<2> = splat(v17 as u32); i6df3337434839141(cx, fp.wrapping_add(11264), v39[0], v39[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1]) };
							v48 = { let c0: R<2> = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v17))) as u32)); ic2b2c142abd69a63(cx, fp.wrapping_add(11264), v39[0], v39[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
							v50 = bsl_r(v39, eq64(v43, v48), v18);
							v53 = v50;
							break 'b9;
						} else {
							v53 = v18;
							break 'b9;
						}
					}
					if v32 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18) = (v31, v55, v53);
						continue 'l1;
					} else {
						v21 = v53;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `k0_pass_stmts_inner`, called.
pub(super) unsafe extern "C" fn iad1fff3c4a86c909(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v11: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<2>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<2>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: u32;
	let mut v186: u32;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v219: u32;
	let mut v221: u32;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v232: u32;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v240: R<2>;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v251: u32;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(8704);
	v58 = (fp as u64).wrapping_add(52736);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(35840), v11[0], v11[1], v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(8704), 176);
	v62 = (l64(v61)[first(&v11) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = i21caf6f2fed31640(cx, fp.wrapping_add(35840), v11[0], v11[1], a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i7ae4700ab417ae6a(cx, fp.wrapping_add(35840), v11[0], v11[1], v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v11, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words2(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = ifb64803d849ff25c(cx, fp.wrapping_add(35840), v11[0], v11[1], v57, v128);
				v130 = (fp as u64).wrapping_add(35840);
				core::ptr::copy((v57 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = ifb64803d849ff25c(cx, fp.wrapping_add(42496), v11[0], v11[1], v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v137 = ifb64803d849ff25c(cx, fp.wrapping_add(35840), v11[0], v11[1], v57, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 436u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = id7eb99bc5f9c8526(cx, fp.wrapping_add(35840), v11[0], v11[1], v83, 2u32, ((v148.wrapping_add(44u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v11);
							if v171 {
								v186 = v163.wrapping_add(1u32);
								if v171 {
									if ((v186 < v84)) {
										(v163, v164) = (v186, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((fp as u64).wrapping_add(22528), 176);
				v175 = fla((fp as u64).wrapping_add(28160), 176);
				v176 = (fp as u64).wrapping_add(28160);
				v177 = (fp as u64).wrapping_add(48128);
				i278c3551637c7bd7(cx, fp.wrapping_add(35840), v11[0], v11[1], v57, v134, v137, v84, v176.wrapping_sub(v177));
				cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(28160), &v11, 176);
				v181 = i4628fac9ad5dbe3a(cx, fp.wrapping_add(35840), v11[0], v11[1], v57, v134, v84);
				if ((0u32 < v181)) {
					(v194, v195) = (0u32, splat(v173 as u32));
					'l29: loop {
						'b34: {
							v196 = add_r(splat(v194 as u32), a30);
							v197 = clt_r(v196, splat(v181 as u32));
							v198 = v197;
							v199 = and_r(v11, v198);
							v200 = any(&v199);
							if v200 {
								v204 = i27c7a60c63849fc6(cx, fp.wrapping_add(35840), v199[0], v199[1], v174[0], v174[1], v174[2], v174[3], v196[0], v196[1]);
								v205 = bsl_r(v199, v204, v197);
								v208 = v205;
								break 'b34;
							} else {
								v208 = v197;
								break 'b34;
							}
						}
						'b37: {
							v209 = v208;
							v210 = bic_r(v11, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = (fp as u64).wrapping_add(34816);
							v213 = (fp as u64).wrapping_add(38912);
							i0a9796d8669cf7eb(cx, fp.wrapping_add(35840), v11[0], v11[1], v211[0], v211[1], a30[0], a30[1], a31, a27, v212.wrapping_sub(v213));
							v216 = and_r(v11, v209);
							v217 = any(&v216);
							if v217 {
								v219 = (((v144 as u64)) as *const u32).read_unaligned();
								v221 = v148.wrapping_add(36u32.wrapping_mul(v219));
								v222 = fla((fp as u64).wrapping_add(34816), 8);
								v223 = ld_u32(((fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v228 = add_r(splat(v221 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v195, v223)), splat(0u32 as u32))));
								{ let i = words2(v228); stj_u32(v216, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v232 = (((v144 as u64)) as *const u32).read_unaligned();
								v234 = v148.wrapping_add(36u32.wrapping_mul(v232));
								v235 = ld_u32(((fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v240 = add_r(splat(v234 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v195, v235)), splat(1u32 as u32))));
								{ let i = words2(v240); stj_u32(v216, v196, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b37;
							} else {
								break 'b37;
							}
						}
						v246 = fla((fp as u64).wrapping_add(34820), 8);
						v247 = ld_u32(((fp as u64).wrapping_add(34820)) as *const u8, iota(0), 8);
						v248 = add_r(v195, v247);
						v249 = any(&v11);
						if v249 {
							v251 = v194.wrapping_add(a31);
							if v249 {
								if ((v251 < v181)) {
									(v194, v195) = (v251, v248);
									continue 'l29;
								} else {
									return ;
								}
							} else {
								return ;
							}
						} else {
							return ;
						}
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `k0_pass_count_items`'s chunk of every lane.
pub(super) unsafe fn iad3a69d1e62b37d0(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ic7a292f764cff786(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `replace_rows_clear_items_inner`, called.
pub(super) unsafe extern "C" fn iad3f3eaed607353d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i268045ecf3b2eea4(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `claim`, called.
pub(super) unsafe extern "C" fn iad3f71c3309a29f6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = { let c0: R<4> = add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))); idb7e7f4cebd769e7(cx, fp.wrapping_add(2560), v17[0], v17[1], a0, a1, c0[0], c0[1], c0[2], c0[3]) };
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `ukl_blocks`, called.
pub(super) unsafe extern "C" fn iad4aa516bbb20d99(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a21: u64) {
	let k = R([k_0, k_1]);
	let a0: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let mut v0: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	v0 = k;
	v44 = (fp as u64).wrapping_add(10752);
	v45 = a21.wrapping_add(v44);
	(((v45.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v45.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v45.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v45.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v45.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v45.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v45.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v45.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v45.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v45.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v45.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v45.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v45.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v45.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v45.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v45.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v45.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v45.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v45.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v45.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v45.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `consolidate_encwords`'s chunk of every lane.
pub(super) unsafe fn iad4d05a629c90ac8(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	{ let c0: R<4> = splat64(v5 as u64); i82a9c84816c52286(cx, fp.wrapping_add(8192), v1[0], v1[1], c0[0], c0[1], c0[2], c0[3], v64, v65[0], v65[1]) };
	return;
}

/// `wv_pcol`, called.
pub(super) unsafe extern "C" fn iadaa6c685723208d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(260u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 2]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(276u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(a2 as u32)));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `part_of`, called.
pub(super) unsafe extern "C" fn iadd59d1b2e394ce3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v27: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	'b3: {
		v2 = k;
		v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v27 = splat64((0i64 as i64) as u64);
			break 'b3;
		} else {
			v21 = add_r(splat(v14 as u32), mul_r(splat(4u32 as u32), a2));
			v24 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ib23331bf9df2774d(cx, fp.wrapping_add(10240), v2[0], v2[1], a0, v24[0], v24[1], v16);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `consolidate_place_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8539c5f6e6538fe3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(56832);
	ifda0216f638d56dc(cx, fp.wrapping_add(39936), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(8704), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = ic2c17aa8155b9af3(cx, fp.wrapping_add(39936), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ib9bd12cf59c960a7(cx, fp.wrapping_add(39936), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = (fp as u64).wrapping_add(20992);
			v123 = (fp as u64).wrapping_add(59904);
			i611b8821592718e6(cx, fp.wrapping_add(39936), v6, v51, v66, v69, true, v122.wrapping_sub(v123));
			v127 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v6, v51, v129);
			v131 = (fp as u64).wrapping_add(34816);
			v132 = (fp as u64).wrapping_add(43008);
			i4f9879bb9be50fdf(cx, fp.wrapping_add(39936), v6, v130, v127, v131.wrapping_sub(v132));
			v135 = (((v128 as u64)) as *const u32).read_unaligned();
			v136 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v6, v51, v135);
			v137 = fla((fp as u64).wrapping_add(34816), 64);
			i41809250faf7b898(cx, fp.wrapping_add(39936), v6, v121, v137, splat64(v136 as u64), v78, a30, a31, a27);
			return ;
		}
	}
}

/// `runs_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i856d3acf541076e1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v19: u32;
	let mut v23: u32;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v23 = (if true { AtomicU32::from_ptr((v11.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v23 == a1.wrapping_add(1u32)));
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i85797fb035434c09(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v27: R<2>;
	let mut v58: R<2>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<4>;
	let mut v93: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<2>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v183: u32;
	let mut v187: u32;
	let mut v188: bool;
	let mut v239: bool;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v289: R<2>;
	let mut v290: u32;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v248: u32;
	let mut v251: u64;
	let mut v252: u32;
	let mut v254: bool;
	let mut v291: bool;
	let mut v204: u32;
	let mut v208: u32;
	let mut v209: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v259: u32;
	let mut v264: u32;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v339: R<2>;
	let mut v340: u32;
	let mut v227: bool;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v300: u32;
	let mut v304: u32;
	let mut v305: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v311: u32;
	let mut v313: bool;
	let mut v341: bool;
	let mut v232: R<2>;
	let mut v234: u32;
	let mut v278: u32;
	let mut v316: bool;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v350: u32;
	let mut v354: u32;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v381: bool;
	let mut v286: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v396: u32;
	let mut v399: u32;
	let mut v403: u32;
	let mut v407: u32;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v336: u32;
	let mut v371: u32;
	let mut v416: bool;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v552: R<2>;
	let mut v555: R<2>;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v434: bool;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v569: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v544: u32;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v447: u32;
	let mut v451: u32;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v465: u32;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v471: u32;
	let mut v586: u32;
	let mut v589: u32;
	let mut v593: u32;
	let mut v597: u32;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v605: R<2>;
	let mut v606: i64;
	let mut v607: i32;
	let mut v608: i64;
	let mut v609: u32;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v914: u64;
	let mut v915: u32;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: bool;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v633: bool;
	let mut v647: R<2>;
	let mut v648: u32;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v956: u64;
	let mut v958: u32;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v541: u32;
	let mut v492: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v657: bool;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v500: bool;
	let mut v503: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v911: u32;
	let mut v517: u32;
	let mut v521: u32;
	let mut v522: bool;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v528: R<2>;
	let mut v508: R<2>;
	let mut v511: R<2>;
	let mut v665: u32;
	let mut v670: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v679: u32;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v693: u32;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v699: u32;
	let mut v534: bool;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v539: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v721: u64;
	let mut v722: u32;
	let mut v725: R<2>;
	let mut v726: u32;
	let mut v727: R<2>;
	let mut v908: u32;
	let mut v728: bool;
	let mut v756: bool;
	let mut v730: R<2>;
	let mut v760: R<2>;
	let mut v763: R<2>;
	let mut v731: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v745: u64;
	let mut v746: u32;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: u32;
	let mut v751: R<2>;
	let mut v752: u32;
	let mut v754: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v792: R<2>;
	let mut v794: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v768: bool;
	let mut v871: R<2>;
	let mut v872: u32;
	let mut v873: R<2>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v815: bool;
	let mut v776: u32;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v874: bool;
	let mut v820: u32;
	let mut v821: u32;
	let mut v822: bool;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v828: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: bool;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: bool;
	let mut v876: R<2>;
	let mut v834: bool;
	let mut v835: R<2>;
	let mut v838: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v788: u32;
	let mut v884: R<2>;
	let mut v887: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: bool;
	let mut v839: R<2>;
	let mut v842: R<2>;
	let mut v844: R<2>;
	let mut v850: R<2>;
	let mut v897: u32;
	let mut v900: R<2>;
	let mut v902: R<4>;
	let mut v903: R<2>;
	let mut v851: bool;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v864: R<2>;
	let mut v866: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(61440);
	ifda0216f638d56dc(cx, fp.wrapping_add(44544), v27, v88.wrapping_sub(v89));
	v92 = fla((fp as u64).wrapping_add(7936), 176);
	v93 = (l64(v92)[first(&v27) & 7] as u64);
	core::ptr::copy((v93 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v95 = ic2c17aa8155b9af3(cx, fp.wrapping_add(44544), v27, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = ib9bd12cf59c960a7(cx, fp.wrapping_add(44544), v27, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v86) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v115 = v114.wrapping_add(360u64);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v27, v136);
			v138 = bic_r(v27, v137);
			v139 = any(&v138);
			if v139 {
				v142 = cne_r(v129, splat(0u32 as u32));
				v143 = and_r(v138, v142);
				v144 = orr_r(v137, v143);
				v145 = bic_r(v138, v144);
				v146 = any(&v145);
				if v146 {
					v149 = (fp as u64).wrapping_add(26880);
					v150 = (fp as u64).wrapping_add(59392);
					id628fe7f4a1af971(cx, fp.wrapping_add(44544), v145, v88, v106, v149.wrapping_sub(v150));
					v154 = (((v149.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v156 = (((v103.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v157 = if4efe24dd03617c6(cx, fp.wrapping_add(44544), v145, v88, v156);
					v158 = i87b0855cf99d6315(cx, fp.wrapping_add(44544), v145, v88, v106);
					v160 = (((v157.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v161 = v157.wrapping_add(504u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					(v165, v166) = (v145, 0u32);
					'l12: loop {
						'b17: {
							v167 = any(&v165);
							if v167 {
								v170 = splat(if ((v166 < v158)) { u32::MAX } else { 0 });
								v171 = and_r(v165, v170);
								v172 = any(&v171);
								if v172 {
									'b22: {
										v176 = 2784u32.wrapping_add(16u32.wrapping_mul(v166));
										v179 = (((v157.wrapping_add(((v176 as u64))) as u64)) as *const u32).read_unaligned();
										v183 = (((v157.wrapping_add(((v176.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v187 = (((v157.wrapping_add(((v176.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v188 = (v187 == 0u32);
										if v188 {
											v192 = bsl_r(v171, splat(if ((v183 > 0u32)) { u32::MAX } else { 0 }), splat(if v188 { u32::MAX } else { 0 }));
											v195 = v192;
											break 'b22;
										} else {
											v195 = splat(if v188 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									'b34: {
										v196 = v195;
										v197 = and_r(v171, v196);
										v198 = any(&v197);
										if v198 {
											'b39: {
												v204 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v179)) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (((v157.wrapping_add(((v204.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v209 = (v208 != 0u32);
												v210 = splat(if v209 { u32::MAX } else { 0 });
												v211 = and_r(v197, v210);
												v212 = any(&v211);
												if v212 {
													v227 = i1b29bb8c80bf4452(cx, fp.wrapping_add(44544), v211, v157, v204);
													v228 = bsl_r(v211, splat(if v227 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
													v231 = v228;
													break 'b39;
												} else {
													v231 = splat(if v209 { u32::MAX } else { 0 });
													break 'b39;
												}
											}
											v232 = bsl_r(v197, v231, splat(if false { u32::MAX } else { 0 }));
											v215 = v232;
											break 'b34;
										} else {
											v215 = splat(if false { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v218 = v157.wrapping_add(((v176.wrapping_add(8u32) as u64)));
									v219 = v215;
									v220 = bic_r(v171, v219);
									v222 = (words2(bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32)))[first(&v171) & 7] as u32);
									(((v218 as u64)) as *mut u32).write_unaligned(v222);
									v224 = bic_r(v171, v144);
									v225 = any(&v224);
									if v225 {
										v234 = v166.wrapping_add(1u32);
										(v165, v166) = (v224, v234);
										continue 'l12;
									} else {
										(v237, v238) = (v145, 0u32);
										break 'b17;
									}
								} else {
									(v237, v238) = (v145, 0u32);
									break 'b17;
								}
							} else {
								(v237, v238) = (v145, 0u32);
								break 'b17;
							}
						}
						'l17: loop {
							'b25: {
								v239 = any(&v237);
								if v239 {
									v242 = splat(if ((v238 < v158)) { u32::MAX } else { 0 });
									v243 = and_r(v237, v242);
									v244 = any(&v243);
									if v244 {
										'b35: {
											v248 = 2784u32.wrapping_add(16u32.wrapping_mul(v238));
											v251 = v157.wrapping_add(((v248.wrapping_add(8u32) as u64)));
											v252 = (((v251 as u64)) as *const u32).read_unaligned();
											v254 = (((v252 & 1u32)) != 0u32);
											if v254 {
												v259 = (((v157.wrapping_add(((v248 as u64))) as u64)) as *const u32).read_unaligned();
												v264 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v259)) as u64))) as u64)) as *const u32).read_unaligned();
												v268 = (((v157.wrapping_add(((v264.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v269 = i8a0e8dc400584b63(cx, fp.wrapping_add(46592), v243, v157, v158, v160, v268, v268);
												v270 = bsl_r(v243, splat(if v269 { u32::MAX } else { 0 }), splat(if v254 { u32::MAX } else { 0 }));
												v273 = v270;
												break 'b35;
											} else {
												v273 = splat(if v254 { u32::MAX } else { 0 });
												break 'b35;
											}
										}
										'b48: {
											v274 = v273;
											v275 = and_r(v243, v274);
											v276 = any(&v275);
											if v276 {
												v278 = (((v251 as u64)) as *const u32).read_unaligned();
												(((v251 as u64)) as *mut u32).write_unaligned(((v278 | 2u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v283 = bic_r(v243, v144);
										v284 = any(&v283);
										if v284 {
											v286 = v238.wrapping_add(1u32);
											(v237, v238) = (v283, v286);
											continue 'l17;
										} else {
											(v289, v290) = (v145, 0u32);
											break 'b25;
										}
									} else {
										(v289, v290) = (v145, 0u32);
										break 'b25;
									}
								} else {
									(v289, v290) = (v145, 0u32);
									break 'b25;
								}
							}
							'l25: loop {
								'b38: {
									v291 = any(&v289);
									if v291 {
										v294 = splat(if ((v290 < v158)) { u32::MAX } else { 0 });
										v295 = and_r(v289, v294);
										v296 = any(&v295);
										if v296 {
											'b49: {
												v300 = 2784u32.wrapping_add(16u32.wrapping_mul(v290));
												v304 = (((v157.wrapping_add(((v300.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v305 = (v304 == 0u32);
												v306 = splat(if v305 { u32::MAX } else { 0 });
												v307 = and_r(v295, v306);
												v311 = (((base_on(&v307, (v157.wrapping_add(((v300.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v313 = (v305 & ((v311 > 0u32)));
												if v313 {
													v316 = i098f858d9f5c66ad(cx, fp.wrapping_add(44544), v295, v157, v158, v160, v290);
													v317 = bsl_r(v295, splat(if v316 { u32::MAX } else { 0 }), splat(if v313 { u32::MAX } else { 0 }));
													v320 = v317;
													break 'b49;
												} else {
													v320 = splat(if v313 { u32::MAX } else { 0 });
													break 'b49;
												}
											}
											'b61: {
												v321 = v320;
												v322 = and_r(v295, v321);
												v323 = any(&v322);
												if v323 {
													v327 = v157.wrapping_add(((v300.wrapping_add(8u32) as u64)));
													v328 = (((v327 as u64)) as *const u32).read_unaligned();
													(((v327 as u64)) as *mut u32).write_unaligned(((v328 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v333 = bic_r(v295, v144);
											v334 = any(&v333);
											if v334 {
												v336 = v290.wrapping_add(1u32);
												(v289, v290) = (v333, v336);
												continue 'l25;
											} else {
												(v339, v340) = (v145, 0u32);
												break 'b38;
											}
										} else {
											(v339, v340) = (v145, 0u32);
											break 'b38;
										}
									} else {
										(v339, v340) = (v145, 0u32);
										break 'b38;
									}
								}
								'l38: loop {
									'b52: {
										v341 = any(&v339);
										if v341 {
											v344 = splat(if ((v340 < v158)) { u32::MAX } else { 0 });
											v345 = and_r(v339, v344);
											v346 = any(&v345);
											if v346 {
												'b62: {
													v350 = 2784u32.wrapping_add(16u32.wrapping_mul(v340));
													v354 = (((v157.wrapping_add(((v350.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v357 = splat(if ((((v354 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v358 = and_r(v345, v357);
													v359 = any(&v358);
													if v359 {
														(((v157.wrapping_add(((v350.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v368 = bic_r(v345, v144);
												v369 = any(&v368);
												if v369 {
													v371 = v340.wrapping_add(1u32);
													(v339, v340) = (v368, v371);
													continue 'l38;
												} else {
													(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v381 = any(&v374);
											if v381 {
												v390 = splat(if ((v375 < v158)) { u32::MAX } else { 0 });
												v391 = and_r(v374, v390);
												v392 = any(&v391);
												if v392 {
													'b75: {
														v396 = 2784u32.wrapping_add(16u32.wrapping_mul(v375));
														v399 = (((v157.wrapping_add(((v396 as u64))) as u64)) as *const u32).read_unaligned();
														v403 = (((v157.wrapping_add(((v396.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v407 = (((v157.wrapping_add(((v396.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v409 = splat(if ((v407 != 0u32)) { u32::MAX } else { 0 });
														v410 = and_r(v391, v409);
														v411 = bic_r(v391, v410);
														v412 = bic_r(v411, v144);
														v413 = any(&v412);
														if v413 {
															v416 = i0d162356438211de(cx, fp.wrapping_add(44544), v412, v157, v158, v160, v375);
															(v427, v428, v429, v430, v431, v432, v433) = (v412, 0u32, v376, v377, v378, v379, v380);
															'l74: loop {
																v434 = any(&v427);
																if v434 {
																	v437 = splat(if ((v428 < v403)) { u32::MAX } else { 0 });
																	v438 = and_r(v427, v437);
																	v439 = any(&v438);
																	if v439 {
																		'b100: {
																			'b96: {
																				v447 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v399.wrapping_add(v428))) as u64))) as u64)) as *const u32).read_unaligned();
																				v451 = (((v157.wrapping_add(((v447.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v453 = splat(if ((v451 == 0u32)) { u32::MAX } else { 0 });
																				v454 = and_r(v438, v453);
																				v455 = bic_r(v438, v454);
																				v457 = splat(if ((v451 == 2u32)) { u32::MAX } else { 0 });
																				v458 = and_r(v455, v457);
																				v459 = bsl_r(v458, splat(3u32 as u32), splat(0u32 as u32));
																				v460 = orr_r(v454, v458);
																				v461 = bic_r(v455, v460);
																				v465 = (((base_on(&v461, (v157.wrapping_add(((v447.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v467 = splat(if ((v465 == 4294967295u32)) { u32::MAX } else { 0 });
																				v468 = bic_r(v461, v467);
																				v471 = (words2(bsl_r(v461, bsl_r(v468, splat(2u32 as u32), splat(1u32 as u32)), v459))[first(&v438) & 7] as u32);
																				if v416 {
																					if ((v471 == 3u32)) {
																						(v480, v481, v482, v483, v484) = (v429, v430, v431, v432, v433);
																						break 'b100;
																					} else {
																						break 'b96;
																					}
																				} else {
																					break 'b96;
																				}
																			}
																			if v439 {
																				'b114: {
																					if ((v471 == 0u32)) {
																						v492 = bsl_r(v438, add_r(v429, splat(1u32 as u32)), v429);
																						(v496, v497, v498, v499) = (v492, v430, v431, v432);
																						break 'b114;
																					} else {
																						if ((v471 == 1u32)) {
																							v503 = bsl_r(v438, add_r(v430, splat(1u32 as u32)), v430);
																							(v496, v497, v498, v499) = (v429, v503, v431, v432);
																							break 'b114;
																						} else {
																							if ((v471 == 2u32)) {
																								v508 = bsl_r(v438, add_r(v431, splat(1u32 as u32)), v431);
																								(v496, v497, v498, v499) = (v429, v430, v508, v432);
																								break 'b114;
																							} else {
																								v511 = bsl_r(v438, add_r(v432, splat(1u32 as u32)), v432);
																								(v496, v497, v498, v499) = (v429, v430, v431, v511);
																								break 'b114;
																							}
																						}
																					}
																				}
																				'b129: {
																					v500 = (v471 == 2u32);
																					if v500 {
																						'b132: {
																							v517 = (((v157.wrapping_add(((v447.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v521 = (((v157.wrapping_add(((v447.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v522 = (v517 == v521);
																							v523 = splat(if v522 { u32::MAX } else { 0 });
																							v524 = bic_r(v438, v523);
																							v525 = any(&v524);
																							if v525 {
																								v534 = i8a0e8dc400584b63(cx, fp.wrapping_add(46592), v524, v157, v158, v160, v517, v521);
																								v535 = bsl_r(v524, splat(if v534 { u32::MAX } else { 0 }), splat(if v522 { u32::MAX } else { 0 }));
																								v538 = v535;
																								break 'b132;
																							} else {
																								v538 = splat(if v522 { u32::MAX } else { 0 });
																								break 'b132;
																							}
																						}
																						v539 = bsl_r(v438, v538, splat(if v500 { u32::MAX } else { 0 }));
																						v528 = v539;
																						break 'b129;
																					} else {
																						v528 = splat(if v500 { u32::MAX } else { 0 });
																						break 'b129;
																					}
																				}
																				v529 = v528;
																				v530 = and_r(v438, v529);
																				v532 = bsl_r(v530, add_r(v433, splat(1u32 as u32)), v433);
																				(v480, v481, v482, v483, v484) = (v496, v497, v498, v499, v532);
																				break 'b100;
																			} else {
																				(v480, v481, v482, v483, v484) = (v429, v430, v431, v432, v433);
																				break 'b100;
																			}
																		}
																		v485 = bic_r(v438, v144);
																		v486 = any(&v485);
																		if v486 {
																			v541 = v428.wrapping_add(1u32);
																			(v427, v428, v429, v430, v431, v432, v433) = (v485, v541, v480, v481, v482, v483, v484);
																			continue 'l74;
																		} else {
																			(v419, v420, v421, v422, v423) = (v480, v481, v482, v483, v484);
																			break 'b75;
																		}
																	} else {
																		(v419, v420, v421, v422, v423) = (v429, v430, v431, v432, v433);
																		break 'b75;
																	}
																} else {
																	(v419, v420, v421, v422, v423) = (v429, v430, v431, v432, v433);
																	break 'b75;
																}
															}
														} else {
															(v419, v420, v421, v422, v423) = (v376, v377, v378, v379, v380);
															break 'b75;
														}
													}
													v424 = bic_r(v391, v144);
													v425 = any(&v424);
													if v425 {
														v544 = v375.wrapping_add(1u32);
														(v374, v375, v376, v377, v378, v379, v380) = (v424, v544, v419, v420, v421, v422, v423);
														continue 'l52;
													} else {
														(v383, v384, v385, v386, v387) = (v419, v420, v421, v423, v422);
														break 'b65;
													}
												} else {
													(v383, v384, v385, v386, v387) = (v376, v377, v378, v380, v379);
													break 'b65;
												}
											} else {
												(v383, v384, v385, v386, v387) = (v376, v377, v378, v380, v379);
												break 'b65;
											}
										}
										if v146 {
											v548 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v383));
											v550 = add_r(v548, mul_r(splat(4u32 as u32), v384));
											v552 = add_r(v550, mul_r(splat(4u32 as u32), v385));
											(v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v386, splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v569 = any(&v555);
													if v569 {
														v580 = splat(if ((v556 < v158)) { u32::MAX } else { 0 });
														v581 = and_r(v555, v580);
														v582 = any(&v581);
														if v582 {
															'b97: {
																v586 = 2784u32.wrapping_add(16u32.wrapping_mul(v556));
																v589 = (((v157.wrapping_add(((v586 as u64))) as u64)) as *const u32).read_unaligned();
																v593 = (((v157.wrapping_add(((v586.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v597 = (((v157.wrapping_add(((v586.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v599 = splat(if ((v597 != 0u32)) { u32::MAX } else { 0 });
																v600 = and_r(v581, v599);
																v601 = any(&v600);
																if v601 {
																	v605 = bsl_r(v600, add_r(v557, splat(1u32 as u32)), v557);
																	v606 = ifdf37fcf6310afd1(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 0u32);
																	v607 = (v606 as i32);
																	v608 = ifdf37fcf6310afd1(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 1u32);
																	v609 = (v608 as u32);
																	v610 = ceq_r(v558, splat(0u32 as u32));
																	v612 = orr_r(v610, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v607 as u32).0[r]), vreinterpretq_s32_u32(v559.0[r])))));
																	v613 = ceq_r(splat(v607 as u32), v559);
																	v617 = orr_r(v612, and_r(v613, clt_r(splat(v609 as u32), v560)));
																	v618 = and_r(v600, v617);
																	v619 = bsl_r(v618, splat(v607 as u32), v559);
																	v620 = bsl_r(v618, splat(v609 as u32), v560);
																	v621 = bsl_r(v618, splat(v597 as u32), v558);
																	(v624, v625, v626, v627, v628) = (v600, v605, v621, v619, v620);
																	break 'b97;
																} else {
																	(v624, v625, v626, v627, v628) = (v58, v557, v558, v559, v560);
																	break 'b97;
																}
															}
															'b111: {
																v629 = bic_r(v581, v624);
																v630 = bic_r(v629, v144);
																v631 = any(&v630);
																if v631 {
																	v633 = i0d162356438211de(cx, fp.wrapping_add(44544), v630, v157, v158, v160, v556);
																	(v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v630, 0u32, v561, v562, v563, v564, v565, v566, v567, v568);
																	'l110: loop {
																		v657 = any(&v647);
																		if v657 {
																			v660 = splat(if ((v648 < v593)) { u32::MAX } else { 0 });
																			v661 = and_r(v647, v660);
																			v662 = any(&v661);
																			if v662 {
																				'b136: {
																					'b135: {
																						v665 = v589.wrapping_add(v648);
																						v670 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v665)) as u64))) as u64)) as *const u32).read_unaligned();
																						v674 = (((v157.wrapping_add(((v670.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v675 = v670.wrapping_add(48u32);
																						v679 = (((v157.wrapping_add(((v670.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v681 = splat(if ((v679 == 0u32)) { u32::MAX } else { 0 });
																						v682 = and_r(v661, v681);
																						v683 = bic_r(v661, v682);
																						v685 = splat(if ((v679 == 2u32)) { u32::MAX } else { 0 });
																						v686 = and_r(v683, v685);
																						v687 = bsl_r(v686, splat(3u32 as u32), splat(0u32 as u32));
																						v688 = orr_r(v682, v686);
																						v689 = bic_r(v683, v688);
																						v693 = (((base_on(&v689, (v157.wrapping_add(((v670.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v695 = splat(if ((v693 == 4294967295u32)) { u32::MAX } else { 0 });
																						v696 = bic_r(v689, v695);
																						v699 = (words2(bsl_r(v689, bsl_r(v696, splat(2u32 as u32), splat(1u32 as u32)), v687))[first(&v661) & 7] as u32);
																						if v633 {
																							if ((v699 == 3u32)) {
																								(v708, v709, v710, v711, v712, v713, v714, v715) = (v649, v650, v651, v652, v653, v654, v655, v656);
																								break 'b136;
																							} else {
																								break 'b135;
																							}
																						} else {
																							break 'b135;
																						}
																					}
																					if v662 {
																						v721 = v157.wrapping_add(((v670.wrapping_add(8u32) as u64)));
																						v722 = (((v721 as u64)) as *const u32).read_unaligned();
																						(v725, v726, v727) = (v661, 0u32, splat(4294967295u32 as u32));
																						'l141: loop {
																							'b146: {
																								v728 = any(&v725);
																								if v728 {
																									'b147: {
																										v756 = (v726 < 8u32);
																										if v756 {
																											v760 = bsl_r(v725, ceq_r(v727, splat(4294967295u32 as u32)), splat(if v756 { u32::MAX } else { 0 }));
																											v763 = v760;
																											break 'b147;
																										} else {
																											v763 = splat(if v756 { u32::MAX } else { 0 });
																											break 'b147;
																										}
																									}
																									v764 = v763;
																									v765 = and_r(v725, v764);
																									v766 = any(&v765);
																									if v766 {
																										'b160: {
																											v768 = (v722 != 0u32);
																											if v768 {
																												v776 = (((v157.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v726))) as u64))) as u64)) as *const u32).read_unaligned();
																												v778 = bsl_r(v765, splat(if ((v776 == v722)) { u32::MAX } else { 0 }), splat(if v768 { u32::MAX } else { 0 }));
																												v781 = v778;
																												break 'b160;
																											} else {
																												v781 = splat(if v768 { u32::MAX } else { 0 });
																												break 'b160;
																											}
																										}
																										v782 = v781;
																										v783 = and_r(v765, v782);
																										v784 = bsl_r(v783, splat(v726 as u32), v727);
																										v785 = bic_r(v765, v144);
																										v786 = any(&v785);
																										if v786 {
																											v788 = v726.wrapping_add(1u32);
																											(v725, v726, v727) = (v785, v788, v784);
																											continue 'l141;
																										} else {
																											v730 = v784;
																											break 'b146;
																										}
																									} else {
																										v730 = v727;
																										break 'b146;
																									}
																								} else {
																									v730 = v727;
																									break 'b146;
																								}
																							}
																							'b152: {
																								v731 = bic_r(v661, v144);
																								if any(&v731) { (((v157.wrapping_add(((v670.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v730)[last(&v731)] as u32)); }
																								v736 = ceq_r(v730, splat(4294967295u32 as u32));
																								v737 = (v699 == 0u32);
																								v739 = and_r(v736, splat(if v737 { u32::MAX } else { 0 }));
																								v740 = and_r(v731, v739);
																								v742 = bsl_r(v740, add_r(v649, splat(1u32 as u32)), v649);
																								v745 = v157.wrapping_add(((v670.wrapping_add(28u32) as u64)));
																								v746 = (((base_on(&v731, (v745 as u64)) as u64)) as *const u32).read_unaligned();
																								v748 = cgt_r(splat(v746 as u32), v650);
																								v749 = and_r(v731, v748);
																								v750 = (((base_on(&v749, (v745 as u64)) as u64)) as *const u32).read_unaligned();
																								v751 = bsl_r(v749, splat(v750 as u32), v650);
																								v752 = i59ea1f512f47d581(cx, fp.wrapping_add(44544), v731, v157, v670);
																								v754 = bsl_r(v731, add_r(v651, splat(v752 as u32)), v651);
																								if v737 {
																									v792 = bsl_r(v731, add_r(v652, splat(1u32 as u32)), v652);
																									v794 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v652));
																									{ let i = words2(v794); stj_u32(v731, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v801, v802, v803, v804, v805) = (v792, v653, v654, v655, v656);
																									break 'b152;
																								} else {
																									if ((v699 == 1u32)) {
																										v808 = bsl_r(v731, add_r(v653, splat(1u32 as u32)), v653);
																										v810 = add_r(v548, mul_r(splat(4u32 as u32), v653));
																										{ let i = words2(v810); stj_u32(v731, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v801, v802, v803, v804, v805) = (v652, v808, v654, v655, v656);
																										break 'b152;
																									} else {
																										'b165: {
																											v815 = (v699 == 2u32);
																											if v815 {
																												'b171: {
																													v820 = (((base_on(&v731, (v157.wrapping_add(((v675.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																													v821 = (((base_on(&v731, (v721 as u64)) as u64)) as *const u32).read_unaligned();
																													v822 = (v820 == v821);
																													v823 = splat(if v822 { u32::MAX } else { 0 });
																													v824 = bic_r(v731, v823);
																													v825 = any(&v824);
																													if v825 {
																														v834 = i8a0e8dc400584b63(cx, fp.wrapping_add(46592), v824, v157, v158, v160, v820, v821);
																														v835 = bsl_r(v824, splat(if v834 { u32::MAX } else { 0 }), splat(if v822 { u32::MAX } else { 0 }));
																														v838 = v835;
																														break 'b171;
																													} else {
																														v838 = splat(if v822 { u32::MAX } else { 0 });
																														break 'b171;
																													}
																												}
																												v839 = bsl_r(v731, v838, splat(if v815 { u32::MAX } else { 0 }));
																												v828 = v839;
																												break 'b165;
																											} else {
																												v828 = splat(if v815 { u32::MAX } else { 0 });
																												break 'b165;
																											}
																										}
																										'b178: {
																											v829 = v828;
																											v830 = and_r(v731, v829);
																											v831 = bic_r(v731, v829);
																											v832 = any(&v830);
																											if v832 {
																												v842 = bsl_r(v830, add_r(v654, splat(1u32 as u32)), v654);
																												v844 = add_r(v550, mul_r(splat(4u32 as u32), v654));
																												{ let i = words2(v844); stj_u32(v830, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v850 = v842;
																												break 'b178;
																											} else {
																												v850 = v654;
																												break 'b178;
																											}
																										}
																										v851 = any(&v831);
																										if v851 {
																											if v815 {
																												v856 = bsl_r(v831, add_r(v655, splat(1u32 as u32)), v655);
																												v858 = add_r(v550, mul_r(splat(4u32 as u32), v655));
																												{ let i = words2(v858); stj_u32(v831, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v801, v802, v803, v804, v805) = (v652, v653, v850, v856, v656);
																												break 'b152;
																											} else {
																												v864 = bsl_r(v831, add_r(v656, splat(1u32 as u32)), v656);
																												v866 = add_r(v552, mul_r(splat(4u32 as u32), v656));
																												{ let i = words2(v866); stj_u32(v831, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v801, v802, v803, v804, v805) = (v652, v653, v850, v655, v864);
																												break 'b152;
																											}
																										} else {
																											(v801, v802, v803, v804, v805) = (v652, v653, v850, v655, v656);
																											break 'b152;
																										}
																									}
																								}
																							}
																							(v871, v872, v873) = (v731, 0u32, splat(v675 as u32));
																							'l157: loop {
																								'b170: {
																									v874 = any(&v871);
																									if v874 {
																										v879 = splat(if ((v872 < v674)) { u32::MAX } else { 0 });
																										v880 = and_r(v871, v879);
																										v881 = any(&v880);
																										if v881 {
																											v884 = add_r(v873, splat(8u32 as u32));
																											v887 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v880, v884), 1);
																											v892 = bsl_r(v880, add_r(v873, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v887)))), v873);
																											v893 = bic_r(v880, v144);
																											v894 = any(&v893);
																											if v894 {
																												v897 = v872.wrapping_add(1u32);
																												(v871, v872, v873) = (v893, v897, v892);
																												continue 'l157;
																											} else {
																												v876 = v892;
																												break 'b170;
																											}
																										} else {
																											v876 = v873;
																											break 'b170;
																										}
																									} else {
																										v876 = v873;
																										break 'b170;
																									}
																								}
																								if v633 {
																									v900 = add_r(v876, splat(12u32 as u32));
																									v902 = add64(splat64(v157 as u64), cat_w(v900, R([vdupq_n_u32(0); 2])));
																									v903 = ld_u32(base_on(&v731, 0u64.wrapping_add((v157 as u64))), ix_on(v731, v900), 1);
																									{ let i = words2(v900); stj_u32(v731, orr_r(v903, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v708, v709, v710, v711, v712, v713, v714, v715) = (v742, v751, v754, v801, v802, v803, v804, v805);
																									break 'b136;
																								} else {
																									(v708, v709, v710, v711, v712, v713, v714, v715) = (v742, v751, v754, v801, v802, v803, v804, v805);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v708, v709, v710, v711, v712, v713, v714, v715) = (v649, v650, v651, v652, v653, v654, v655, v656);
																						break 'b136;
																					}
																				}
																				v716 = bic_r(v661, v144);
																				v717 = any(&v716);
																				if v717 {
																					v908 = v648.wrapping_add(1u32);
																					(v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v716, v908, v708, v709, v710, v711, v712, v713, v714, v715);
																					continue 'l110;
																				} else {
																					(v636, v637, v638, v639, v640, v641, v642, v643) = (v708, v709, v710, v711, v712, v713, v714, v715);
																					break 'b111;
																				}
																			} else {
																				(v636, v637, v638, v639, v640, v641, v642, v643) = (v649, v650, v651, v652, v653, v654, v655, v656);
																				break 'b111;
																			}
																		} else {
																			(v636, v637, v638, v639, v640, v641, v642, v643) = (v649, v650, v651, v652, v653, v654, v655, v656);
																			break 'b111;
																		}
																	}
																} else {
																	(v636, v637, v638, v639, v640, v641, v642, v643) = (v561, v562, v563, v564, v565, v566, v567, v568);
																	break 'b111;
																}
															}
															v644 = bic_r(v581, v144);
															v645 = any(&v644);
															if v645 {
																v911 = v556.wrapping_add(1u32);
																(v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568) = (v644, v911, v625, v626, v627, v628, v636, v637, v638, v639, v640, v641, v642, v643);
																continue 'l76;
															} else {
																(v571, v572, v573, v574, v575, v576, v577) = (v625, v637, v636, v638, v626, v627, v628);
																break 'b87;
															}
														} else {
															(v571, v572, v573, v574, v575, v576, v577) = (v557, v562, v561, v563, v558, v559, v560);
															break 'b87;
														}
													} else {
														(v571, v572, v573, v574, v575, v576, v577) = (v557, v562, v561, v563, v558, v559, v560);
														break 'b87;
													}
												}
												if v146 {
													'b105: {
														v914 = v157.wrapping_add(476u64);
														v915 = id9f3ae0ad6bbe324(cx, fp.wrapping_add(44544), v145, v157, v158);
														(((v914 as u64)) as *mut u32).write_unaligned(v915);
														(((v157.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v571)[last(&v145)] as u32));
														(((v157.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v572)[last(&v145)] as u32));
														(((v157.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v383)[last(&v145)] as u32));
														(((v161 as u64)) as *mut u32).write_unaligned(v162);
														(((v157.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v384)[last(&v145)] as u32));
														(((v157.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v548)[last(&v145)] as u32));
														(((v157.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v385)[last(&v145)] as u32));
														(((v157.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v550)[last(&v145)] as u32));
														(((v157.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v145)] as u32));
														(((v157.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v552)[last(&v145)] as u32));
														(((v157.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v573)[last(&v145)] as u32));
														(((v157.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v145)] as u32));
														(((v157.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v574)[last(&v145)] as u32));
														v943 = cne_r(v575, splat(0u32 as u32));
														v944 = and_r(v145, v943);
														v945 = any(&v944);
														if v945 {
															(((v157.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v575)[last(&v944)] as u32));
															(((v157.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v576)[last(&v944)] as i32));
															(((v157.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v577)[last(&v944)] as u32));
															break 'b105;
														} else {
															break 'b105;
														}
													}
													v956 = v114.wrapping_add(412u64);
													v958 = (((v157.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
													(((v956 as u64)) as *mut u32).write_unaligned(v958.wrapping_sub(320u32));
													v962 = cne_r(v571, splat(0u32 as u32));
													v963 = and_r(v145, v962);
													v964 = any(&v963);
													if v964 {
														(((v115 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v575))[last(&v963)] as u32));
														return ;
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
					}
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `probe_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i858aa33352350719(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v69: R<4>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v89: R<4>;
	v3 = k;
	v17 = 0u64;
	v18 = 0u32;
	v19 = false;
	(v21, v22, v23, v24, v25, v26, v27, v28) = (v3, a1, splat64(v17 as u64), splat(v18 as u32), splat(v18 as u32), splat(v18 as u32), splat(if v19 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		v29 = any(&v21);
		if v29 {
			v32 = cne_r(v22, splat(4294967295u32 as u32));
			v33 = and_r(v21, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v37 = fla((fp as u64).wrapping_add(6912), 80);
					v38 = (fp as u64).wrapping_add(6912);
					v39 = (fp as u64).wrapping_add(22016);
					i561c043f70141061(cx, fp.wrapping_add(13312), v33, a0, v22, v38.wrapping_sub(v39));
					v43 = ld_u64(((fp as u64).wrapping_add(6912).wrapping_add(0u64)) as *const u8, iota(0), 80);
					v45 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v47 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v49 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v51 = cne_r(ld_u8(((fp as u64).wrapping_add(6912).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v33, v43, v23);
					v53 = bsl_r(v33, v45, v24);
					v54 = bsl_r(v33, v47, v25);
					v55 = bsl_r(v33, v49, v26);
					v56 = bsl_r(v33, v51, v27);
					v58 = and_r((lo::<2, 4>(a2)), splat(15u32 as u32));
					v59 = v56;
					v60 = and_r(v33, v59);
					v61 = bic_r(v33, v59);
					v62 = cgt_r(a3, splat(0u32 as u32));
					v63 = v62;
					v64 = and_r(v60, v63);
					v69 = lda_u64(add64(v52, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 2]))), v64);
					v72 = and_r(and_r(v62, ne64(v69, splat64(0u64 as u64))), splat(1));
					v73 = any(&v61);
					if v73 {
						v76 = i6275eda2b9a027f2(cx, fp.wrapping_add(13312), v61, v37, a2, a3);
						v78 = bsl_r(v61, and_r(v76, splat(1)), v72);
						v81 = v78;
						break 'b8;
					} else {
						v81 = v72;
						break 'b8;
					}
				}
				v83 = cne_r(v81, R([vdupq_n_u32(0); 2]));
				v84 = bic_r(v33, v83);
				v89 = bsl_w(v33, add64(v28, bsl_w(v84, cat_w(sub_r(v54, v53), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v28);
				(v21, v22, v23, v24, v25, v26, v27, v28) = (v33, v55, v52, v53, v54, v55, v56, v89);
				continue 'l1;
			} else {
				return v28;
			}
		} else {
			return v28;
		}
	}
}

/// `rx_group_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i858e17ac00f20b86(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v54: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v63: R<2>;
	let mut v75: R<2>;
	v0 = k;
	v13 = fla((fp as u64).wrapping_add(1536), 64);
	v14 = fla((fp as u64).wrapping_add(8960), 40);
	cpy(at((fp as u64).wrapping_add(8960), iota(0), 40), l64(a1), &v0, 24);
	v17 = lda_u32_o(add64(a1, splat64(8u64 as u64)), v0);
	v18 = fla((fp as u64).wrapping_add(10240), 40);
	v19 = add64(v18, splat64(0u64 as u64));
	v20 = add64(v14, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(10240).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8960).wrapping_add(0u64), iota(0), 40), &v0, 24);
	v22 = add64(v18, splat64(24u64 as u64));
	stj_u32(v0, v17, |j| (((fp as u64).wrapping_add(10240).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v24 = add64(v18, splat64(28u64 as u64));
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v26 = add64(v18, splat64(32u64 as u64));
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v28 = add64(v18, splat64(36u64 as u64));
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v30 = fla((fp as u64).wrapping_add(3584), 4);
	cpy(at((fp as u64).wrapping_add(1536), iota(0), 64), at((fp as u64).wrapping_add(10240), iota(0), 40), &v0, 40);
	v33 = fla((fp as u64).wrapping_add(1576), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1576)).wrapping_add(j as u64 * 64)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(1580), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1580)).wrapping_add(j as u64 * 64)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(1584), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1584)).wrapping_add(j as u64 * 64)) as *mut u8);
	v39 = fla((fp as u64).wrapping_add(1588), 64);
	stj_u32(v0, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(1588)).wrapping_add(j as u64 * 64)) as *mut u8);
	v41 = fla((fp as u64).wrapping_add(1596), 64);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(1596)).wrapping_add(j as u64 * 64)) as *mut u8);
	v43 = fla((fp as u64).wrapping_add(1592), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1592)).wrapping_add(j as u64 * 64)) as *mut u8);
	v45 = fla((fp as u64).wrapping_add(4864), 40);
	cpy(at((fp as u64).wrapping_add(8960), iota(0), 40), l64(a0), &v0, 24);
	v48 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v0);
	cpy(at((fp as u64).wrapping_add(10240).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8960).wrapping_add(0u64), iota(0), 40), &v0, 24);
	stj_u32(v0, v48, |j| (((fp as u64).wrapping_add(10240).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(10240).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v54 = fla((fp as u64).wrapping_add(6144), 4);
	cpyb((fp as u64).wrapping_add(4864), (fp as u64).wrapping_add(10240), &v0, 40);
	v57 = ib1c5a5b3b53fc435(cx, fp.wrapping_add(8192), v0, v45);
	(v59, v60) = (v0, v57);
	'l1: loop {
		'b6: {
			v61 = any(&v59);
			if v61 {
				v66 = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v60.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v67 = and_r(v59, v66);
				v68 = any(&v67);
				if v68 {
					i001ff1dfc3ceea4a(cx, fp.wrapping_add(8192), v67, v13, v60, a1);
					if v68 {
						v75 = ib1c5a5b3b53fc435(cx, fp.wrapping_add(8192), v67, v45);
						(v59, v60) = (v67, v75);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v63 = ld_u32(((fp as u64).wrapping_add(1588)) as *const u8, iota(0), 64);
		return v63;
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i85d03ec667b78e91(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v5 = i8b4f1321ef4991f3(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			v9 = (fp as u64).wrapping_add(18432);
			i9beb6ed61c631ff2(cx, fp.wrapping_add(9728), v0, a0, v5, v8.wrapping_sub(v9));
			v12 = fla((fp as u64).wrapping_add(6400), 80);
			v13 = (l64(v12)[first(&v0) & 7] as u64);
			core::ptr::copy((v13 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v15 = i127a39bea42d0bf9(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i860dd496178494de(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((fp as u64).wrapping_add(8960), 80);
					v30 = (fp as u64).wrapping_add(8960);
					v31 = (fp as u64).wrapping_add(20992);
					i561c043f70141061(cx, fp.wrapping_add(12288), v25, a0, v12, v30.wrapping_sub(v31));
					v35 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v37 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v39 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v40 = bsl_r(v25, v35, v13);
					v41 = bsl_r(v25, v37, v14);
					v42 = bsl_r(v25, v39, v15);
					v44 = cge_r(a2, v40);
					v45 = and_r(v25, v44);
					v47 = clt_r(a2, v41);
					v48 = bic_r(v45, v47);
					v50 = bsl_r(v45, bsl_r(v48, splat(4294967295u32 as u32), v12), v16);
					v51 = orr_r(v17, v45);
					v52 = bic_r(v25, v51);
					v53 = bsl_r(v52, v42, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v52, v53, v40, v41, v42, v50, v51);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i862b25e7a9f8f905(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(40u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = i92e337a478ba7191(cx, fp.wrapping_add(1536), v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = i92e337a478ba7191(cx, fp.wrapping_add(1536), v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i4cbbf40e2258fb44(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86768c97d11c7bc3(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i4addcebe1e37fc9b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i868f1b1b7e43a2ac(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: bool, a5: u64, a6: u32, a7: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v59: R<2>;
	let mut v50: R<4>;
	let mut v191: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v126: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	'b3: {
		v3 = k;
		v25 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v28 = a0.wrapping_add(200u64);
		v29 = (fp as u64).wrapping_add(13824);
		core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
		v31 = (fp as u64).wrapping_add(13876);
		v32 = (((v31 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 2u32);
		if v33 {
			v35 = (fp as u64).wrapping_add(13868);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 1u32);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v33;
			break 'b3;
		}
	}
	'b6: {
		if v40 {
			v42 = (fp as u64).wrapping_add(13864);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (v43 != 0u32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v40;
			break 'b6;
		}
	}
	'b9: {
		if v47 {
			v59 = splat(a7 as u32);
			break 'b9;
		} else {
			v50 = fla((fp as u64).wrapping_add(10752), 4);
			v191 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v52 = i0aeed321d695a4b8(cx, fp.wrapping_add(13824), v3, splat64(a0 as u64), a1, a2, a3, v191);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v3, v54);
			v56 = bic_r(v3, v55);
			v57 = any(&v56);
			if v57 {
				v61 = (fp as u64).wrapping_add(19456);
				core::ptr::copy((v28 as u64) as *const u8, (v61 as u64) as *mut u8, 56);
				v63 = (((v61 as u64)) as *const u64).read_unaligned();
				v64 = (fp as u64).wrapping_add(19488);
				v65 = (((v64 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(v65 as u32), a3);
				v70 = ldg_u32_o((0u64.wrapping_add((v63 as u64))) as *const u8, ix_on(v56, v66), 4);
				v71 = i874e2f824ac30ba5(cx, fp.wrapping_add(22016), v56, a0, v70);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v56);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = i4405edcdb8ec60ea(cx, fp.wrapping_add(13824), v56, a0);
				v78 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v56, v52), 1);
				(v81, v82, v83, v84, v85) = (v56, v78, v55, splat(a7 as u32), splat(a7 as u32));
				'l12: loop {
					'b17: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b22: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = i6ec739eb25d9d907(cx, fp.wrapping_add(13824), v96, splat64(a0 as u64), a1, a2, v71, v100);
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										if ((v75 != 0u64)) {
											{ let b = bits(&v103); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v75.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v111 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v112 = mul_r(splat(4u32 as u32), v100);
									v117 = lda_u32(add64(v71, add64(v111, cat_w(v112, R([vdupq_n_u32(0); 2])))), v96);
									v119 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v117.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v120 = and_r(v96, v119);
									v121 = bic_r(v96, v120);
									v122 = bic_r(v121, v83);
									v123 = any(&v122);
									if v123 {
										'b28: {
											core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
											v130 = (((v31 as u64)) as *const u32).read_unaligned();
											v131 = (v130 == 4u32);
											if v131 {
												v140 = (fp as u64).wrapping_add(13868);
												v141 = (((v140 as u64)) as *const u32).read_unaligned();
												v143 = bsl_r(v122, splat(if ((v141 == 1u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
												v146 = v143;
												break 'b28;
											} else {
												v146 = splat(if v131 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v147 = v146;
											v148 = and_r(v122, v147);
											v149 = any(&v148);
											if v149 {
												v151 = ic8c47fa31c466659(cx, fp.wrapping_add(13824), v148, v71, v100, v74);
												v154 = bsl_r(v148, lt64s(splat64(((v27 as i64)) as u64), v151), v146);
												v157 = v154;
												break 'b33;
											} else {
												v157 = v146;
												break 'b33;
											}
										}
										v158 = v157;
										v159 = and_r(v122, v158);
										v160 = orr_r(v120, v159);
										v161 = bic_r(v122, v160);
										v162 = bic_r(v161, v83);
										v163 = any(&v162);
										if v163 {
											v165 = i388e886ad99f37a2(cx, fp.wrapping_add(13824), v162, splat64(a0 as u64), a1, a2, v71, v100);
											v167 = ceq_r(v165, R([vdupq_n_u32(0); 2]));
											v168 = and_r(v162, v167);
											v169 = orr_r(v160, v168);
											v170 = bic_r(v162, v169);
											v171 = bic_r(v170, v83);
											v172 = any(&v171);
											if v172 {
												v176 = i2381d96141d03433(cx, fp.wrapping_add(13824), v171, a0, a1, a2, orr_r(v100, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a5, a6, v84);
												v177 = bsl_r(v171, v176, v84);
												if a4 {
													v180 = bsl_r(v171, v176, v85);
													v181 = orr_r(v83, v171);
													(v134, v135, v136) = (v181, v177, v180);
													break 'b27;
												} else {
													(v134, v135, v136) = (v83, v177, v85);
													break 'b27;
												}
											} else {
												(v134, v135, v136) = (v83, v84, v85);
												break 'b27;
											}
										} else {
											(v134, v135, v136) = (v83, v84, v85);
											break 'b27;
										}
									} else {
										(v134, v135, v136) = (v83, v84, v85);
										break 'b27;
									}
								}
								v137 = bic_r(v96, v134);
								v138 = any(&v137);
								if v138 {
									v184 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
									v185 = add_r(v184, v112);
									v188 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v137, v185), 1);
									(v81, v82, v83, v84, v85) = (v137, v188, v134, v135, v136);
									continue 'l12;
								} else {
									(v88, v89, v90) = (v134, v135, v136);
									break 'b17;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b17;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b17;
						}
					}
					v91 = bic_r(v56, v88);
					v92 = bsl_r(v91, v89, v90);
					v59 = v92;
					break 'b9;
				}
			} else {
				v59 = splat(a7 as u32);
				break 'b9;
			}
		}
	}
	return v59;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86c0cc4ca36c71d4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v38: u32;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v38 = (((a0.wrapping_add(((v33.wrapping_add(a3.wrapping_mul(4u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v38;
}

/// `enc_sample`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86ec31fde4dd3789(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u64) {
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v38: i64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v68: i64;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v115: u32;
	let mut v84: u32;
	let mut v85: i64;
	let mut v86: i64;
	let mut v87: i64;
	let mut v88: u32;
	let mut v89: u64;
	let mut v106: i64;
	let mut v107: i64;
	let mut v108: i64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v111: bool;
	let mut v122: u32;
	let mut v214: u32;
	let mut v125: i64;
	let mut v129: i64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v140: i64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: i64;
	let mut v158: i64;
	let mut v164: i64;
	let mut v170: i64;
	let mut v172: u64;
	let mut v173: u64;
	let mut v177: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v197: u64;
	let mut v199: bool;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	'b4: {
		v2 = k;
		v30 = a0.wrapping_add(248u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (fp as u64).wrapping_add(12800);
		v33 = (fp as u64).wrapping_add(29696);
		ib87985ef3efc3eef(cx, fp.wrapping_add(26112), v2, v31, a4, v32.wrapping_sub(v33));
		(((v32 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v37 = (fp as u64).wrapping_add(12808);
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v37 as u64)) as *mut i64).write_unaligned(v38);
		v40 = (fp as u64).wrapping_add(12816);
		(((v40 as u64)) as *mut i64).write_unaligned(v38);
		v42 = v32.wrapping_add(40u64);
		v43 = (!0u64);
		v44 = (fp as u64).wrapping_add(26624);
		v45 = v44.wrapping_add(0u64);
		(((v45 as u64)) as *mut u64).write_unaligned(v43);
		v47 = v44.wrapping_add(8u64);
		(((v47 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v49 = (fp as u64).wrapping_add(18432);
		core::ptr::copy((v44 as u64) as *const u8, (v42 as u64) as *mut u8, 16);
		v52 = v32.wrapping_add(56u64);
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		(((v47 as u64)) as *mut i64).write_unaligned(v38);
		v55 = (fp as u64).wrapping_add(18944);
		core::ptr::copy((v44 as u64) as *const u8, (v52 as u64) as *mut u8, 16);
		v58 = (fp as u64).wrapping_add(12872);
		(((v58 as u64)) as *mut u64).write_unaligned(0u64);
		v60 = (fp as u64).wrapping_add(12880);
		(((v60 as u64)) as *mut u32).write_unaligned(0u32);
		v62 = (fp as u64).wrapping_add(12884);
		v63 = id01a17b41e26b4b4(cx, fp.wrapping_add(26112), v2, a3);
		(((v62 as u64)) as *mut u32).write_unaligned(v63);
		if ((0u32 < a3)) {
			(v67, v68, v69, v70, v71, v72) = (0u32, (9223372036854775807i64 as i64), v38, v38, 0u32, 0u64);
			'l3: loop {
				'b7: {
					v73 = v67.checked_div(128u32).unwrap_or(0);
					v74 = v73.wrapping_mul(128u32);
					v75 = v67.wrapping_add(256u32);
					v76 = (v75 < a3);
					if v76 {
						v115 = v75;
						break 'b7;
					} else {
						v115 = a3;
						break 'b7;
					}
				}
				'b11: {
					if ((v74 < v115)) {
						(v84, v85, v86, v87, v88, v89) = (v73, v68, v69, v70, v71, v72);
						'l10: loop {
							'b16: {
								v90 = (fp as u64).wrapping_add(26112);
								core::ptr::copy((v30 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
								v92 = (fp as u64).wrapping_add(26148);
								v93 = (((v92 as u64)) as *const u32).read_unaligned();
								v94 = (fp as u64).wrapping_add(26200);
								v95 = (((v94 as u64)) as *const u32).read_unaligned();
								v101 = v93.wrapping_add(a1.wrapping_mul(v95).wrapping_add(v84).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
								v103 = a3.wrapping_sub(v84.wrapping_mul(128u32));
								if ((128u32 < v103)) {
									v122 = 128u32;
									break 'b16;
								} else {
									v122 = v103;
									break 'b16;
								}
							}
							'b23: {
								v125 = (((v31.wrapping_add(((v101 as u64))) as u64)) as *const i64).read_unaligned();
								v129 = (((v31.wrapping_add(((v101.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v130 = (fp as u64).wrapping_add(20992);
								v134 = (((v31.wrapping_add(((v101.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v130 as u64)) as *mut u64).write_unaligned(v134);
								v136 = (fp as u64).wrapping_add(21000);
								v140 = (((v31.wrapping_add(((v101.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v136 as u64)) as *mut i64).write_unaligned(v140);
								v142 = (fp as u64).wrapping_add(21504);
								v146 = (((v31.wrapping_add(((v101.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v146);
								v148 = (fp as u64).wrapping_add(21512);
								v152 = (((v31.wrapping_add(((v101.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v148 as u64)) as *mut i64).write_unaligned(v152);
								if ((v125 < v85)) {
									v158 = v125;
									break 'b23;
								} else {
									v158 = v85;
									break 'b23;
								}
							}
							'b26: {
								(((v32 as u64)) as *mut i64).write_unaligned(v158);
								if ((v129 > v86)) {
									v164 = v129;
									break 'b26;
								} else {
									v164 = v86;
									break 'b26;
								}
							}
							'b29: {
								(((v37 as u64)) as *mut i64).write_unaligned(v164);
								if ((v125 > v87)) {
									v170 = v125;
									break 'b29;
								} else {
									v170 = v87;
									break 'b29;
								}
							}
							(((v40 as u64)) as *mut i64).write_unaligned(v170);
							v172 = (fp as u64).wrapping_add(22016);
							v173 = (fp as u64).wrapping_add(27648);
							id4cc74fa7fab5f8c(cx, fp.wrapping_add(26112), v2, v42, v130, v172.wrapping_sub(v173));
							core::ptr::copy((v172 as u64) as *const u8, (v42 as u64) as *mut u8, 16);
							v177 = (fp as u64).wrapping_add(22528);
							ic4fd25340460a74c(cx, fp.wrapping_add(26112), v2, v52, v142, v177.wrapping_sub(v173));
							core::ptr::copy((v177 as u64) as *const u8, (v52 as u64) as *mut u8, 16);
							v184 = (((v31.wrapping_add(((v101.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
							v186 = v88.wrapping_add(((v184 & 65535u32)));
							(((v60 as u64)) as *mut u32).write_unaligned(v186);
							v188 = (v122 as u64);
							v189 = (v129 as u64);
							v192 = (v189.wrapping_sub(((v125 as u64))).leading_zeros() as u64);
							v197 = v89.wrapping_add(v188.wrapping_mul(((64u32.wrapping_sub(((v192 as u32))) as u64))));
							(((v58 as u64)) as *mut u64).write_unaligned(v197);
							v199 = any(&v2);
							if v199 {
								v201 = v84.wrapping_add(1u32);
								if v199 {
									'b36: {
										v204 = v201.wrapping_mul(128u32);
										if v76 {
											v209 = v75;
											break 'b36;
										} else {
											v209 = a3;
											break 'b36;
										}
									}
									if ((v204 < v209)) {
										(v84, v85, v86, v87, v88, v89) = (v201, v158, v164, v170, v186, v197);
										continue 'l10;
									} else {
										(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
										break 'b11;
									}
								} else {
									(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
									break 'b11;
								}
							} else {
								(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
								break 'b11;
							}
						}
					} else {
						(v106, v107, v108, v109, v110) = (v68, v69, v70, v71, v72);
						break 'b11;
					}
				}
				v111 = any(&v2);
				if v111 {
					v214 = v67.wrapping_add(2048u32);
					if v111 {
						if ((v214 < a3)) {
							(v67, v68, v69, v70, v71, v72) = (v214, v106, v107, v108, v109, v110);
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = (fp as u64).wrapping_add(23040);
	v79 = a5.wrapping_add(v78);
	core::ptr::copy((v32 as u64) as *const u8, (v79 as u64) as *mut u8, 88);
	return ;
}

/// `sk_page_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86ec611f0b80de44(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<2, 4>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
				v41 = cat_w(v40, R([vdupq_n_u32(0); 2]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
			{ let i = words2(v29); stj_u32(v33, add_r(v65, splat(v64 as u32)), |j| ((0u64.wrapping_add((v36 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}


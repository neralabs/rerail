//! `wide_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<16>) -> [u64; 32] {
	let x = words16(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 32] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	regs16(core::array::from_fn(|j| if j < 32 { a[j] as u32 } else { (a[j - 32] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<8>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}

/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the
/// group's threadgroup memory, the kernel's arguments.
#[derive(Clone, Copy)]
struct Cx<'a> {
	l: &'a Launch,
	lid0: u32,
	fp: *mut u8,
	tg: *mut u8,
	argv: *const *const u8,
}

/// `wide_lanes`'s chunk of some lanes.
unsafe fn b0_wide_lanes_p(cx: Cx, k: R<8>) {
	let mut v0: u64;
	let mut v1: u64;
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
	let mut v12: i64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: R<8>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: bool;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v100: R<16>;
	let mut v101: R<16>;
	let mut v102: R<16>;
	let mut v103: R<16>;
	let mut v104: R<16>;
	let mut v105: R<16>;
	let mut v106: R<16>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v110: u32;
	let mut v111: R<8>;
	let mut v112: R<16>;
	let mut v113: R<16>;
	let mut v114: R<16>;
	let mut v115: R<16>;
	let mut v117: u32;
	let mut v118: R<8>;
	let mut v119: R<16>;
	let mut v120: R<16>;
	let mut v121: R<16>;
	let mut v122: R<16>;
	let mut v124: u32;
	let mut v125: R<8>;
	let mut v126: R<16>;
	let mut v127: R<16>;
	let mut v128: R<16>;
	let mut v129: R<16>;
	let mut v130: R<16>;
	let mut v132: u32;
	let mut v133: R<8>;
	let mut v134: R<16>;
	let mut v135: R<16>;
	let mut v136: R<16>;
	let mut v137: R<16>;
	let mut v139: u32;
	let mut v140: R<8>;
	let mut v141: R<16>;
	let mut v142: R<16>;
	let mut v143: R<16>;
	let mut v144: R<16>;
	let mut v145: R<16>;
	let mut v146: R<16>;
	let mut v147: R<16>;
	let mut v149: u32;
	let mut v150: R<8>;
	let mut v151: R<16>;
	let mut v152: R<16>;
	let mut v153: R<16>;
	let mut v154: R<16>;
	let mut v155: R<16>;
	let mut v156: R<16>;
	let mut v158: u32;
	let mut v159: R<8>;
	let mut v160: R<16>;
	let mut v161: R<16>;
	let mut v162: R<16>;
	let mut v163: R<16>;
	let mut v165: u32;
	let mut v166: R<8>;
	let mut v167: R<16>;
	let mut v168: R<16>;
	let mut v169: R<16>;
	let mut v170: R<16>;
	let mut v172: u32;
	let mut v173: R<8>;
	let mut v174: R<16>;
	let mut v175: R<16>;
	let mut v176: R<16>;
	let mut v177: R<16>;
	let mut v178: R<16>;
	let mut v180: u32;
	let mut v181: R<8>;
	let mut v182: R<16>;
	let mut v183: R<16>;
	let mut v184: R<16>;
	let mut v185: R<16>;
	let mut v187: u32;
	let mut v188: R<8>;
	let mut v189: R<16>;
	let mut v190: R<16>;
	let mut v191: R<16>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: bool;
	let mut v199: R<16>;
	let mut v202: R<16>;
	let mut v203: R<16>;
	let mut v205: u32;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<16>;
	let mut v210: R<8>;
	let mut v211: R<16>;
	let mut v212: R<8>;
	let mut v213: R<16>;
	let mut v214: R<16>;
	let mut v215: R<16>;
	let mut v216: R<8>;
	let mut v217: R<16>;
	let mut v218: R<16>;
	let mut v219: R<16>;
	let mut v220: R<8>;
	let mut v221: R<16>;
	let mut v222: R<16>;
	let mut v223: R<16>;
	let mut v224: R<16>;
	let mut v225: R<8>;
	let mut v226: R<16>;
	let mut v227: R<16>;
	let mut v228: R<16>;
	let mut v229: R<8>;
	let mut v230: R<16>;
	let mut v231: R<16>;
	let mut v232: R<16>;
	let mut v233: R<8>;
	let mut v234: R<16>;
	let mut v235: R<16>;
	let mut v236: R<16>;
	let mut v238: u32;
	let mut v239: R<8>;
	let mut v240: R<16>;
	let mut v241: R<16>;
	let mut v242: R<16>;
	let mut v243: R<16>;
	let mut v244: R<16>;
	let mut v246: u32;
	let mut v247: R<8>;
	let mut v248: R<16>;
	let mut v249: R<16>;
	let mut v250: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v254: u32;
	let mut v255: R<8>;
	let mut v256: R<16>;
	let mut v257: R<16>;
	let mut v258: R<16>;
	let mut v259: R<16>;
	let mut v260: R<8>;
	let mut v261: R<16>;
	let mut v263: R<16>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: R<16>;
	let mut v268: R<16>;
	let mut v269: R<16>;
	let mut v270: u32;
	let mut v271: R<8>;
	let mut v272: R<16>;
	let mut v273: R<16>;
	let mut v274: R<16>;
	let mut v276: u32;
	let mut v277: R<8>;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v280: R<16>;
	let mut v281: R<16>;
	let mut v282: R<8>;
	let mut v283: R<16>;
	let mut v284: R<16>;
	let mut v285: R<8>;
	let mut v286: R<16>;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v290: u32;
	let mut v291: R<8>;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v294: R<16>;
	let mut v295: R<8>;
	let mut v296: R<16>;
	let mut v297: R<16>;
	let mut v298: R<16>;
	let mut v299: R<16>;
	let mut v301: u32;
	let mut v302: R<8>;
	let mut v303: R<16>;
	let mut v304: R<16>;
	let mut v305: R<16>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: bool;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v317: R<8>;
	let mut v318: u64;
	let mut v319: R<16>;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: R<16>;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v325: R<8>;
	let mut v326: R<8>;
	let mut v327: R<16>;
	let mut v328: R<16>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v331: u64;
	let mut v332: R<16>;
	let mut v333: R<16>;
	let mut v336: R<16>;
	let mut v339: R<8>;
	let mut v340: R<8>;
	let mut v341: R<16>;
	let mut v342: bool;
	let mut v395: R<8>;
	let mut v396: R<8>;
	let mut v397: R<8>;
	let mut v398: R<8>;
	let mut v399: bool;
	let mut v344: R<16>;
	let mut v402: R<16>;
	let mut v403: R<16>;
	let mut v404: R<16>;
	let mut v405: R<8>;
	let mut v406: bool;
	let mut v345: u32;
	let mut v346: R<8>;
	let mut v347: R<16>;
	let mut v348: R<16>;
	let mut v349: R<16>;
	let mut v351: u32;
	let mut v352: R<8>;
	let mut v353: R<16>;
	let mut v354: R<16>;
	let mut v355: R<16>;
	let mut v356: R<16>;
	let mut v357: u64;
	let mut v358: R<16>;
	let mut v360: u32;
	let mut v361: R<8>;
	let mut v362: R<16>;
	let mut v363: R<16>;
	let mut v364: R<16>;
	let mut v365: u64;
	let mut v366: R<16>;
	let mut v367: R<16>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v370: R<8>;
	let mut v371: R<8>;
	let mut v372: R<16>;
	let mut v374: u32;
	let mut v375: R<8>;
	let mut v376: R<16>;
	let mut v377: R<16>;
	let mut v378: R<16>;
	let mut v379: R<8>;
	let mut v380: R<8>;
	let mut v381: R<8>;
	let mut v382: R<8>;
	let mut v383: R<16>;
	let mut v385: u32;
	let mut v386: R<8>;
	let mut v387: R<16>;
	let mut v388: R<16>;
	let mut v389: R<16>;
	let mut v390: R<16>;
	let mut v392: u64;
	let mut v393: bool;
	let mut v409: R<8>;
	let mut v410: R<8>;
	let mut v415: u32;
	let mut v416: u32;
	let mut v417: R<8>;
	let mut v418: R<16>;
	let mut v419: R<16>;
	let mut v420: R<16>;
	let mut v421: R<8>;
	let mut v422: u64;
	let mut v423: u64;
	let mut v424: R<16>;
	let mut v425: R<16>;
	let mut v426: R<16>;
	let mut v428: u32;
	let mut v429: R<8>;
	let mut v430: R<16>;
	let mut v431: R<16>;
	let mut v432: R<16>;
	let mut v433: R<8>;
	let mut v434: R<8>;
	let mut v435: R<16>;
	let mut v436: R<16>;
	let mut v437: R<8>;
	let mut v438: R<16>;
	let mut v439: R<16>;
	let mut v441: u32;
	let mut v442: R<8>;
	let mut v443: R<16>;
	let mut v444: R<16>;
	let mut v445: R<16>;
	let mut v446: R<16>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: bool;
	let mut v469: R<8>;
	let mut v470: R<8>;
	let mut v471: R<16>;
	let mut v455: R<16>;
	let mut v472: bool;
	let mut v456: R<16>;
	let mut v458: u64;
	let mut v459: u32;
	let mut v460: u32;
	let mut v461: u32;
	let mut v462: R<8>;
	let mut v463: R<16>;
	let mut v464: R<16>;
	let mut v465: R<16>;
	let mut v466: R<8>;
	let mut v467: bool;
	let mut v474: R<8>;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v477: R<8>;
	let mut v478: bool;
	let mut v491: R<16>;
	let mut v492: R<16>;
	let mut v493: R<16>;
	let mut v496: R<16>;
	let mut v481: R<16>;
	let mut v482: R<16>;
	let mut v483: R<16>;
	let mut v484: R<16>;
	let mut v497: u32;
	let mut v498: bool;
	let mut v500: bool;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v557: u64;
	let mut v563: u64;
	let mut v559: u64;
	let mut v560: u64;
	let mut v561: u64;
	let mut v503: R<16>;
	let mut v504: R<16>;
	let mut v505: R<8>;
	let mut v506: R<16>;
	let mut v564: R<16>;
	let mut v509: bool;
	let mut v512: R<16>;
	let mut v513: R<16>;
	let mut v514: R<8>;
	let mut v515: R<16>;
	let mut v518: bool;
	let mut v521: R<16>;
	let mut v522: R<16>;
	let mut v523: R<8>;
	let mut v524: R<16>;
	let mut v527: R<16>;
	let mut v528: R<16>;
	let mut v529: u64;
	let mut v530: R<16>;
	let mut v531: R<16>;
	let mut v532: R<16>;
	let mut v533: R<8>;
	let mut v534: R<16>;
	let mut v535: R<16>;
	let mut v536: R<8>;
	let mut v537: R<16>;
	let mut v538: R<16>;
	let mut v539: R<16>;
	let mut v540: R<8>;
	let mut v541: u32;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v548: R<16>;
	let mut v549: R<16>;
	let mut v550: R<8>;
	let mut v551: R<16>;
	let mut v552: R<16>;
	let mut v553: R<16>;
	let mut v554: R<16>;
	'b5: {
		v0 = 31u64;
		v1 = 1000u64;
		v2 = 32u64;
		v3 = 8u64;
		v4 = 6u64;
		v5 = 5u64;
		v6 = 4u64;
		v7 = 3u64;
		v8 = 2u64;
		v9 = 1u64;
		v10 = 7u64;
		v11 = 0u64;
		v12 = (40i64 as i64);
		v13 = 35u64;
		v14 = 40u64;
		v15 = 51u64;
		v16 = 13u64;
		v17 = k;
		v18 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as u64);
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v25 = 4u64;
		v26 = 1u32;
		v27 = 2u32;
		v28 = 8u64;
		v29 = 0u64;
		v30 = 63u32;
		v31 = 0u32;
		v32 = 3u32;
		v33 = 4u32;
		v34 = 5u32;
		v35 = 6u32;
		v36 = 7u32;
		v37 = 8u32;
		v38 = 9u32;
		v39 = 10u32;
		v40 = 11u32;
		v41 = 12u32;
		v42 = 13u32;
		v43 = 14u32;
		v44 = 15u32;
		v45 = 16u32;
		v46 = 17u32;
		v47 = 18u32;
		v48 = 4294967295u32;
		v49 = 19u32;
		v50 = 20u32;
		v51 = 21u32;
		v52 = 22u32;
		v53 = 23u32;
		v54 = 24u32;
		v55 = 64u32;
		v56 = 25u32;
		v57 = 255u32;
		v58 = 26u32;
		v59 = 27u32;
		v60 = (((v22 as u64)) as *const u32).read_unaligned();
		v61 = v22.wrapping_add(v28);
		v62 = (((v61 as u64)) as *const u64).read_unaligned();
		v63 = (v23 != 0);
		if v63 {
			v65 = (if (v31 as usize) < 3 { cx.l.group[(v31 as usize)] } else { 0 }) as u32;
			v66 = (v24 as u64);
			v67 = v66.wrapping_mul(v25);
			v68 = v23.wrapping_add(v67);
			v69 = (((v68 as u64)) as *const u32).read_unaligned();
			v70 = (v65 >= v69);
			if v70 {
				return;
			} else {
				v74 = (if (v26 as usize) < 3 { cx.l.group[(v26 as usize)] } else { 0 }) as u32;
				v75 = v24.wrapping_add(v26);
				v76 = (v75 as u64);
				v77 = v76.wrapping_mul(v25);
				v78 = v23.wrapping_add(v77);
				v79 = (((v78 as u64)) as *const u32).read_unaligned();
				v80 = (v74 >= v79);
				if v80 {
					return;
				} else {
					v83 = (if (v27 as usize) < 3 { cx.l.group[(v27 as usize)] } else { 0 }) as u32;
					v84 = v24.wrapping_add(v27);
					v85 = (v84 as u64);
					v86 = v85.wrapping_mul(v25);
					v87 = v23.wrapping_add(v86);
					v88 = (((v87 as u64)) as *const u32).read_unaligned();
					v89 = (v83 >= v88);
					if v89 {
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
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v94 = cge_r(v93, splat(v60 as u32));
	v95 = v94;
	v96 = and_r(v17, v95);
	v97 = bic_r(v17, v96);
	v98 = any(&v97);
	if v98 {
		'b14: {
			v100 = cat_w(v93, R([vdupq_n_u32(0); 8]));
			v101 = mul64(v100, splat64(v28 as u64));
			v102 = add64(splat64(v18 as u64), v101);
			v103 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v93), 8);
			v104 = add64(splat64(v19 as u64), v101);
			v105 = ld_u64((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v97, v93), 8);
			v106 = mul64(v100, splat64(v25 as u64));
			v107 = add64(splat64(v20 as u64), v106);
			v108 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v97, v93), 4);
			v109 = and_r(v108, splat(v30 as u32));
			v110 = v31.wrapping_mul(v60);
			v111 = add_r(splat(v110 as u32), v93);
			v112 = cat_w(v111, R([vdupq_n_u32(0); 8]));
			v113 = mul64(v112, splat64(v28 as u64));
			v114 = add64(splat64(v21 as u64), v113);
			v115 = add64(v103, v105);
			{ let i = words8(v111); stj_u64(v97, v115, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v117 = v26.wrapping_mul(v60);
			v118 = add_r(splat(v117 as u32), v93);
			v119 = cat_w(v118, R([vdupq_n_u32(0); 8]));
			v120 = mul64(v119, splat64(v28 as u64));
			v121 = add64(splat64(v21 as u64), v120);
			v122 = sub64(v103, v105);
			{ let i = words8(v118); stj_u64(v97, v122, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v124 = v27.wrapping_mul(v60);
			v125 = add_r(splat(v124 as u32), v93);
			v126 = cat_w(v125, R([vdupq_n_u32(0); 8]));
			v127 = mul64(v126, splat64(v28 as u64));
			v128 = add64(splat64(v21 as u64), v127);
			v129 = cat_w(v109, R([vdupq_n_u32(0); 8]));
			v130 = shlv64(v103, and_r(lo::<8, 16>(v129), splat(63)));
			{ let i = words8(v125); stj_u64(v97, v130, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v132 = v32.wrapping_mul(v60);
			v133 = add_r(splat(v132 as u32), v93);
			v134 = cat_w(v133, R([vdupq_n_u32(0); 8]));
			v135 = mul64(v134, splat64(v28 as u64));
			v136 = add64(splat64(v21 as u64), v135);
			v137 = shrv64(v103, and_r(lo::<8, 16>(v129), splat(63)));
			{ let i = words8(v133); stj_u64(v97, v137, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v139 = v33.wrapping_mul(v60);
			v140 = add_r(splat(v139 as u32), v93);
			v141 = cat_w(v140, R([vdupq_n_u32(0); 8]));
			v142 = mul64(v141, splat64(v28 as u64));
			v143 = add64(splat64(v21 as u64), v142);
			v144 = v103;
			v145 = cat_w(v109, R([vdupq_n_u32(0); 8]));
			v146 = sarv64(v144, and_r(lo::<8, 16>(v145), splat(63)));
			v147 = v146;
			{ let i = words8(v140); stj_u64(v97, v147, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v149 = v34.wrapping_mul(v60);
			v150 = add_r(splat(v149 as u32), v93);
			v151 = cat_w(v150, R([vdupq_n_u32(0); 8]));
			v152 = mul64(v151, splat64(v28 as u64));
			v153 = add64(splat64(v21 as u64), v152);
			v154 = shl64(v103, (v16 as u32) % 64);
			v155 = shr64(v105, (v15 as u32) % 64);
			v156 = orr_r(v154, v155);
			{ let i = words8(v150); stj_u64(v97, v156, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v158 = v35.wrapping_mul(v60);
			v159 = add_r(splat(v158 as u32), v93);
			v160 = cat_w(v159, R([vdupq_n_u32(0); 8]));
			v161 = mul64(v160, splat64(v28 as u64));
			v162 = add64(splat64(v21 as u64), v161);
			v163 = shl64(v103, (v14 as u32) % 64);
			{ let i = words8(v159); stj_u64(v97, v163, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v165 = v36.wrapping_mul(v60);
			v166 = add_r(splat(v165 as u32), v93);
			v167 = cat_w(v166, R([vdupq_n_u32(0); 8]));
			v168 = mul64(v167, splat64(v28 as u64));
			v169 = add64(splat64(v21 as u64), v168);
			v170 = shr64(v103, (v13 as u32) % 64);
			{ let i = words8(v166); stj_u64(v97, v170, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v172 = v37.wrapping_mul(v60);
			v173 = add_r(splat(v172 as u32), v93);
			v174 = cat_w(v173, R([vdupq_n_u32(0); 8]));
			v175 = mul64(v174, splat64(v28 as u64));
			v176 = add64(splat64(v21 as u64), v175);
			v177 = sar64(v144, (v12 as u32) % 64);
			v178 = v177;
			{ let i = words8(v173); stj_u64(v97, v178, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v180 = v38.wrapping_mul(v60);
			v181 = add_r(splat(v180 as u32), v93);
			v182 = cat_w(v181, R([vdupq_n_u32(0); 8]));
			v183 = mul64(v182, splat64(v28 as u64));
			v184 = add64(splat64(v21 as u64), v183);
			v185 = mul64(v103, v105);
			{ let i = words8(v181); stj_u64(v97, v185, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v187 = v39.wrapping_mul(v60);
			v188 = add_r(splat(v187 as u32), v93);
			v189 = cat_w(v188, R([vdupq_n_u32(0); 8]));
			v190 = mul64(v189, splat64(v28 as u64));
			v191 = add64(splat64(v21 as u64), v190);
			v192 = ne64(v105, splat64(v11 as u64));
			v193 = v192;
			v194 = and_r(v97, v193);
			v195 = bic_r(v97, v193);
			v196 = any(&v194);
			if v196 {
				v199 = bsl_w(v194, { let w0 = l64(v103); let w1 = l64(v105); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 16]));
				v202 = v199;
				break 'b14;
			} else {
				v202 = splat64(v29 as u64);
				break 'b14;
			}
		}
		'b17: {
			v203 = bsl_w(v195, splat64(v10 as u64), v202);
			{ let i = words8(v188); stj_u64(v97, v203, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v205 = v40.wrapping_mul(v60);
			v206 = add_r(splat(v205 as u32), v93);
			v207 = cat_w(v206, R([vdupq_n_u32(0); 8]));
			v208 = mul64(v207, splat64(v28 as u64));
			v209 = add64(splat64(v21 as u64), v208);
			v210 = lt64(v103, v105);
			v211 = cat_w(and_r(v210, splat(1)), R([vdupq_n_u32(0); 8]));
			v212 = ge64(v105, v103);
			v213 = cat_w(and_r(v212, splat(1)), R([vdupq_n_u32(0); 8]));
			v214 = shl64(v213, (v9 as u32) % 64);
			v215 = orr_r(v211, v214);
			v216 = eq64(v103, v105);
			v217 = cat_w(and_r(v216, splat(1)), R([vdupq_n_u32(0); 8]));
			v218 = shl64(v217, (v8 as u32) % 64);
			v219 = orr_r(v215, v218);
			v220 = ne64(v103, v105);
			v221 = cat_w(and_r(v220, splat(1)), R([vdupq_n_u32(0); 8]));
			v222 = shl64(v221, (v7 as u32) % 64);
			v223 = orr_r(v219, v222);
			v224 = v105;
			v225 = lt64s(v144, v224);
			v226 = cat_w(and_r(v225, splat(1)), R([vdupq_n_u32(0); 8]));
			v227 = shl64(v226, (v6 as u32) % 64);
			v228 = orr_r(v223, v227);
			v229 = ge64s(v144, v224);
			v230 = cat_w(and_r(v229, splat(1)), R([vdupq_n_u32(0); 8]));
			v231 = shl64(v230, (v5 as u32) % 64);
			v232 = orr_r(v228, v231);
			v233 = lt64(v105, v103);
			v234 = cat_w(and_r(v233, splat(1)), R([vdupq_n_u32(0); 8]));
			v235 = shl64(v234, (v4 as u32) % 64);
			v236 = orr_r(v232, v235);
			{ let i = words8(v206); stj_u64(v97, v236, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v238 = v41.wrapping_mul(v60);
			v239 = add_r(splat(v238 as u32), v93);
			v240 = cat_w(v239, R([vdupq_n_u32(0); 8]));
			v241 = mul64(v240, splat64(v28 as u64));
			v242 = add64(splat64(v21 as u64), v241);
			v243 = cat_w(v108, R([vdupq_n_u32(0); 8]));
			v244 = add64(v243, v103);
			{ let i = words8(v239); stj_u64(v97, v244, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v246 = v42.wrapping_mul(v60);
			v247 = add_r(splat(v246 as u32), v93);
			v248 = cat_w(v247, R([vdupq_n_u32(0); 8]));
			v249 = mul64(v248, splat64(v28 as u64));
			v250 = add64(splat64(v21 as u64), v249);
			v251 = v108;
			v252 = sx64(v251);
			{ let i = words8(v247); stj_u64(v97, v252, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v254 = v43.wrapping_mul(v60);
			v255 = add_r(splat(v254 as u32), v93);
			v256 = cat_w(v255, R([vdupq_n_u32(0); 8]));
			v257 = mul64(v256, splat64(v28 as u64));
			v258 = add64(splat64(v21 as u64), v257);
			v259 = shr64(v103, (v7 as u32) % 64);
			v260 = lo::<8, 16>(v259);
			v261 = cat_w(v260, R([vdupq_n_u32(0); 8]));
			{ let i = words8(v255); stj_u64(v97, v261, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v263 = and_r(v103, splat64(v9 as u64));
			v264 = ne64(v263, R([vdupq_n_u32(0); 16]));
			v265 = v264;
			v266 = bic_r(v97, v265);
			v267 = eor_r(v103, v105);
			v268 = add64(v103, v243);
			v269 = bsl_w(v266, v268, v267);
			v270 = v44.wrapping_mul(v60);
			v271 = add_r(splat(v270 as u32), v93);
			v272 = cat_w(v271, R([vdupq_n_u32(0); 8]));
			v273 = mul64(v272, splat64(v28 as u64));
			v274 = add64(splat64(v21 as u64), v273);
			{ let i = words8(v271); stj_u64(v97, v269, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v276 = v45.wrapping_mul(v60);
			v277 = add_r(splat(v276 as u32), v93);
			v278 = cat_w(v277, R([vdupq_n_u32(0); 8]));
			v279 = mul64(v278, splat64(v28 as u64));
			v280 = add64(splat64(v21 as u64), v279);
			v281 = { let w0 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
			v282 = lo::<8, 16>(v281);
			v283 = cat_w(v282, R([vdupq_n_u32(0); 8]));
			v284 = { let w0 = l64(v105); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v285 = lo::<8, 16>(v284);
			v286 = cat_w(v285, R([vdupq_n_u32(0); 8]));
			v287 = shl64(v286, (v3 as u32) % 64);
			v288 = add64(v283, v287);
			{ let i = words8(v277); stj_u64(v97, v288, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v290 = v46.wrapping_mul(v60);
			v291 = add_r(splat(v290 as u32), v93);
			v292 = cat_w(v291, R([vdupq_n_u32(0); 8]));
			v293 = mul64(v292, splat64(v28 as u64));
			v294 = add64(splat64(v21 as u64), v293);
			v295 = bsl_r(v97, { let w0 = words8(v108); let w1 = words8(splat(v60 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 8]));
			v296 = cat_w(v295, R([vdupq_n_u32(0); 8]));
			v297 = mul64(v296, splat64(v28 as u64));
			v298 = add64(splat64(v18 as u64), v297);
			v299 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v295), 8);
			{ let i = words8(v291); stj_u64(v97, v299, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v301 = v47.wrapping_mul(v60);
			v302 = add_r(splat(v301 as u32), v93);
			v303 = cat_w(v302, R([vdupq_n_u32(0); 8]));
			v304 = mul64(v303, splat64(v28 as u64));
			v305 = add64(splat64(v21 as u64), v304);
			v306 = eq64(v263, splat64(v11 as u64));
			v307 = v306;
			v308 = and_r(v97, v307);
			v309 = bic_r(v97, v308);
			v310 = any(&v309);
			if v310 {
				v312 = shr64(v103, (v8 as u32) % 64);
				v313 = lo::<8, 16>(v312);
				v314 = sub_r(v313, splat(v26 as u32));
				v315 = cge_r(v314, v108);
				v316 = v315;
				v317 = and_r(v309, v316);
				v318 = (v48 as u64);
				v319 = bsl_w(v317, splat64(v318 as u64), v243);
				v320 = orr_r(v308, v317);
				v321 = bic_r(v309, v320);
				v322 = and_r(v103, splat64(v8 as u64));
				v323 = ne64(v322, splat64(v11 as u64));
				v324 = v323;
				v325 = and_r(v321, v324);
				v326 = sub_r(v108, v313);
				v327 = cat_w(v326, R([vdupq_n_u32(0); 8]));
				v328 = bsl_w(v325, v327, v319);
				v329 = orr_r(v320, v325);
				v330 = bic_r(v321, v329);
				v331 = v9.wrapping_shl(v2 as u32);
				v332 = orr_r(splat64(v331 as u64), v327);
				v333 = bsl_w(v330, v332, v328);
				v336 = v333;
				break 'b17;
			} else {
				v336 = v243;
				break 'b17;
			}
		}
		{ let i = words8(v302); stj_u64(v97, v336, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		(v339, v340, v341) = (v97, splat(v31 as u32), v103);
		'l18: loop {
			'b23: {
				v342 = any(&v339);
				if v342 {
					v395 = and_r(v108, splat(v36 as u32));
					v396 = clt_r(v340, v395);
					v397 = v396;
					v398 = and_r(v339, v397);
					v399 = any(&v398);
					if v399 {
						v402 = mul64(v341, splat64(v7 as u64));
						v403 = add64(v402, v105);
						v404 = bsl_w(v398, v403, v341);
						v405 = bic_r(v398, v96);
						v406 = any(&v405);
						if v406 {
							v409 = add_r(v340, splat(v26 as u32));
							v410 = bsl_r(v405, v409, v340);
							(v339, v340, v341) = (v405, v410, v404);
							continue 'l18;
						} else {
							v344 = v404;
							break 'b23;
						}
					} else {
						v344 = v341;
						break 'b23;
					}
				} else {
					v344 = v341;
					break 'b23;
				}
			}
			'b28: {
				v345 = v49.wrapping_mul(v60);
				v346 = add_r(splat(v345 as u32), v93);
				v347 = cat_w(v346, R([vdupq_n_u32(0); 8]));
				v348 = mul64(v347, splat64(v28 as u64));
				v349 = add64(splat64(v21 as u64), v348);
				{ let i = words8(v346); stj_u64(v97, v344, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v351 = v50.wrapping_mul(v60);
				v352 = add_r(splat(v351 as u32), v93);
				v353 = cat_w(v352, R([vdupq_n_u32(0); 8]));
				v354 = mul64(v353, splat64(v28 as u64));
				v355 = add64(splat64(v21 as u64), v354);
				v356 = add64(v103, splat64(v62 as u64));
				v357 = v62.wrapping_shl(v7 as u32);
				v358 = add64(v356, splat64(v357 as u64));
				{ let i = words8(v352); stj_u64(v97, v358, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v360 = v51.wrapping_mul(v60);
				v361 = add_r(splat(v360 as u32), v93);
				v362 = cat_w(v361, R([vdupq_n_u32(0); 8]));
				v363 = mul64(v362, splat64(v28 as u64));
				v364 = add64(splat64(v21 as u64), v363);
				v365 = (v48 as u64);
				v366 = and_r(v103, splat64(v365 as u64));
				v367 = and_r(v105, splat64(v365 as u64));
				v368 = eq64(v366, v367);
				v369 = v368;
				v370 = bic_r(v97, v369);
				v371 = bsl_r(v370, splat(v27 as u32), splat(v26 as u32));
				v372 = cat_w(v371, R([vdupq_n_u32(0); 8]));
				{ let i = words8(v361); stj_u64(v97, v372, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v374 = v52.wrapping_mul(v60);
				v375 = add_r(splat(v374 as u32), v93);
				v376 = cat_w(v375, R([vdupq_n_u32(0); 8]));
				v377 = mul64(v376, splat64(v28 as u64));
				v378 = add64(splat64(v21 as u64), v377);
				v379 = ne64(v103, R([vdupq_n_u32(0); 16]));
				v380 = v379;
				v381 = bic_r(v97, v380);
				v382 = bsl_r(v381, splat(v35 as u32), splat(v34 as u32));
				v383 = cat_w(v382, R([vdupq_n_u32(0); 8]));
				{ let i = words8(v375); stj_u64(v97, v383, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v385 = v53.wrapping_mul(v60);
				v386 = add_r(splat(v385 as u32), v93);
				v387 = cat_w(v386, R([vdupq_n_u32(0); 8]));
				v388 = mul64(v387, splat64(v28 as u64));
				v389 = add64(splat64(v21 as u64), v388);
				v390 = { let w0 = l64(v103); let w1 = l64(v105); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
				{ let i = words8(v386); stj_u64(v97, v390, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v392 = (v62 & v9);
				v393 = (v392 != v11);
				if v393 {
					v415 = v37;
					break 'b28;
				} else {
					v415 = v33;
					break 'b28;
				}
			}
			'b32: {
				v416 = v54.wrapping_mul(v60);
				v417 = add_r(splat(v416 as u32), v93);
				v418 = cat_w(v417, R([vdupq_n_u32(0); 8]));
				v419 = mul64(v418, splat64(v28 as u64));
				v420 = add64(splat64(v21 as u64), v419);
				v421 = mul_r(v93, splat(v415 as u32));
				v422 = (v18 as u64);
				v423 = (v422 as u64);
				v424 = cat_w(v421, R([vdupq_n_u32(0); 8]));
				v425 = add64(splat64(v423 as u64), v424);
				v426 = ld_u64((0u64.wrapping_add((v423 as u64))) as *const u8, ix_on(v97, v421), 1);
				{ let i = words8(v417); stj_u64(v97, v426, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v428 = v56.wrapping_mul(v60);
				v429 = add_r(splat(v428 as u32), v93);
				v430 = cat_w(v429, R([vdupq_n_u32(0); 8]));
				v431 = mul64(v430, splat64(v28 as u64));
				v432 = add64(splat64(v21 as u64), v431);
				v433 = add_r(v93, splat(v32 as u32));
				v434 = R(core::array::from_fn(|r| vshlq_u32(v433.0[r], vdupq_n_s32(-(((v37 as u32) % 32) as i32)))));
				v435 = cat_w(v434, R([vdupq_n_u32(0); 8]));
				v436 = mul64(v435, splat64(v1 as u64));
				v437 = and_r(v433, splat(v57 as u32));
				v438 = cat_w(v437, R([vdupq_n_u32(0); 8]));
				v439 = add64(v436, v438);
				{ let i = words8(v429); stj_u64(v97, v439, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v441 = v58.wrapping_mul(v60);
				v442 = add_r(splat(v441 as u32), v93);
				v443 = cat_w(v442, R([vdupq_n_u32(0); 8]));
				v444 = mul64(v443, splat64(v28 as u64));
				v445 = add64(splat64(v21 as u64), v444);
				v446 = and_r(v103, splat64(v7 as u64));
				v447 = eq64(v446, splat64(v11 as u64));
				v448 = v447;
				v449 = and_r(v97, v448);
				v450 = bic_r(v97, v448);
				v451 = any(&v449);
				if v451 {
					(v469, v470, v471) = (v449, splat(v31 as u32), v105);
					'l31: loop {
						v472 = any(&v469);
						if v472 {
							v474 = and_r(v108, splat(v44 as u32));
							v475 = clt_r(v470, v474);
							v476 = v475;
							v477 = and_r(v469, v476);
							v478 = any(&v477);
							if v478 {
								v481 = mul64(v471, splat64(v0 as u64));
								v482 = cat_w(v470, R([vdupq_n_u32(0); 8]));
								v483 = add64(v481, v482);
								v484 = bsl_w(v477, v483, v471);
								if v478 {
									v487 = add_r(v470, splat(v27 as u32));
									v488 = bsl_r(v477, v487, v470);
									(v469, v470, v471) = (v477, v488, v484);
									continue 'l31;
								} else {
									v455 = v484;
									break 'b32;
								}
							} else {
								v455 = v471;
								break 'b32;
							}
						} else {
							v455 = v471;
							break 'b32;
						}
					}
				} else {
					v455 = splat64(v29 as u64);
					break 'b32;
				}
			}
			'b39: {
				v456 = bsl_w(v450, v103, v455);
				{ let i = words8(v442); stj_u64(v97, v456, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v458 = (v62 & v10);
				v459 = (v458 as u32);
				v460 = v459.wrapping_add(v26);
				v461 = v59.wrapping_mul(v60);
				v462 = add_r(splat(v461 as u32), v93);
				v463 = cat_w(v462, R([vdupq_n_u32(0); 8]));
				v464 = mul64(v463, splat64(v28 as u64));
				v465 = add64(splat64(v21 as u64), v464);
				v466 = mul_r(v93, splat(v460 as u32));
				v467 = (v460 == v37);
				if v467 {
					v491 = cat_w(v466, R([vdupq_n_u32(0); 8]));
					v492 = add64(splat64(v423 as u64), v491);
					v493 = ld_u64((0u64.wrapping_add((v423 as u64))) as *const u8, ix_on(v97, v466), 1);
					v496 = v493;
					break 'b39;
				} else {
					if v98 {
						v500 = (v460 == v33);
						if v500 {
							v503 = cat_w(v466, R([vdupq_n_u32(0); 8]));
							v504 = add64(splat64(v423 as u64), v503);
							v505 = ld_u32((0u64.wrapping_add((v423 as u64))) as *const u8, ix_on(v97, v466), 1);
							v506 = cat_w(v505, R([vdupq_n_u32(0); 8]));
							v496 = v506;
							break 'b39;
						} else {
							if v98 {
								v509 = (v460 == v27);
								if v509 {
									v512 = cat_w(v466, R([vdupq_n_u32(0); 8]));
									v513 = add64(splat64(v423 as u64), v512);
									v514 = ld_u16((0u64.wrapping_add((v423 as u64))) as *const u8, ix_on(v97, v466), 1);
									v515 = cat_w(v514, R([vdupq_n_u32(0); 8]));
									v496 = v515;
									break 'b39;
								} else {
									if v98 {
										v518 = (v460 == v26);
										if v518 {
											v521 = cat_w(v466, R([vdupq_n_u32(0); 8]));
											v522 = add64(splat64(v423 as u64), v521);
											v523 = ld_u8((0u64.wrapping_add((v423 as u64))) as *const u8, ix_on(v97, v466), 1);
											v524 = cat_w(v523, R([vdupq_n_u32(0); 8]));
											v496 = v524;
											break 'b39;
										} else {
											if v98 {
												v527 = cat_w(v466, R([vdupq_n_u32(0); 8]));
												v528 = add64(splat64(v423 as u64), v527);
												v529 = (v423 as u64);
												v530 = cat_w(v466, R([vdupq_n_u32(0); 8]));
												v531 = add64(splat64(v529 as u64), v530);
												v532 = and_r(v531, splat64(v10 as u64));
												v533 = lo::<8, 16>(v532);
												v534 = cat_w(v533, R([vdupq_n_u32(0); 8]));
												v535 = sub64(v528, v534);
												v536 = mul_r(v533, splat(v37 as u32));
												v537 = lda_u64(v535, v97);
												v538 = cat_w(v536, R([vdupq_n_u32(0); 8]));
												v539 = shrv64(v537, and_r(lo::<8, 16>(v538), splat(63)));
												v540 = cne_r(v536, splat(v31 as u32));
												v541 = v460.wrapping_mul(v37);
												v542 = add_r(v536, splat(v541 as u32));
												v543 = cgt_r(v542, splat(v55 as u32));
												v544 = and_r(v540, v543);
												v545 = v544;
												v546 = and_r(v97, v545);
												v547 = bic_r(v97, v545);
												v548 = add64(v535, splat64(v28 as u64));
												v549 = lda_u64(v548, v546);
												v550 = sub_r(splat(v55 as u32), v536);
												v551 = cat_w(v550, R([vdupq_n_u32(0); 8]));
												v552 = shlv64(v549, and_r(lo::<8, 16>(v551), splat(63)));
												v553 = orr_r(v539, v552);
												v554 = bsl_w(v547, v539, v553);
												v496 = v554;
												break 'b39;
											} else {
												v496 = splat64(v29 as u64);
												break 'b39;
											}
										}
									} else {
										v496 = splat64(v29 as u64);
										break 'b39;
									}
								}
							} else {
								v496 = splat64(v29 as u64);
								break 'b39;
							}
						}
					} else {
						v496 = splat64(v29 as u64);
						break 'b39;
					}
				}
			}
			'b48: {
				v497 = v37.wrapping_mul(v460);
				v498 = (v497 >= v55);
				if v498 {
					v557 = (!v11);
					v563 = v557;
					break 'b48;
				} else {
					v559 = (v497 as u64);
					v560 = v9.wrapping_shl(v559 as u32);
					v561 = v560.wrapping_sub(v9);
					v563 = v561;
					break 'b48;
				}
			}
			v564 = and_r(v496, splat64(v563 as u64));
			{ let i = words8(v462); stj_u64(v97, v564, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return;
		}
	} else {
		return;
	}
}

/// `wide_lanes`'s chunk of every lane.
unsafe fn b0_wide_lanes_f(cx: Cx) {
	let mut v0: u64;
	let mut v1: u64;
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
	let mut v12: i64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: R<8>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: bool;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: bool;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v99: R<16>;
	let mut v100: R<16>;
	let mut v101: R<16>;
	let mut v102: R<16>;
	let mut v103: R<16>;
	let mut v104: R<16>;
	let mut v105: R<16>;
	let mut v106: R<16>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: u32;
	let mut v110: R<8>;
	let mut v111: R<16>;
	let mut v112: R<16>;
	let mut v113: R<16>;
	let mut v114: R<16>;
	let mut v116: u32;
	let mut v117: R<8>;
	let mut v118: R<16>;
	let mut v119: R<16>;
	let mut v120: R<16>;
	let mut v121: R<16>;
	let mut v123: u32;
	let mut v124: R<8>;
	let mut v125: R<16>;
	let mut v126: R<16>;
	let mut v127: R<16>;
	let mut v128: R<16>;
	let mut v129: R<16>;
	let mut v131: u32;
	let mut v132: R<8>;
	let mut v133: R<16>;
	let mut v134: R<16>;
	let mut v135: R<16>;
	let mut v136: R<16>;
	let mut v138: u32;
	let mut v139: R<8>;
	let mut v140: R<16>;
	let mut v141: R<16>;
	let mut v142: R<16>;
	let mut v143: R<16>;
	let mut v144: R<16>;
	let mut v145: R<16>;
	let mut v146: R<16>;
	let mut v148: u32;
	let mut v149: R<8>;
	let mut v150: R<16>;
	let mut v151: R<16>;
	let mut v152: R<16>;
	let mut v153: R<16>;
	let mut v154: R<16>;
	let mut v155: R<16>;
	let mut v157: u32;
	let mut v158: R<8>;
	let mut v159: R<16>;
	let mut v160: R<16>;
	let mut v161: R<16>;
	let mut v162: R<16>;
	let mut v164: u32;
	let mut v165: R<8>;
	let mut v166: R<16>;
	let mut v167: R<16>;
	let mut v168: R<16>;
	let mut v169: R<16>;
	let mut v171: u32;
	let mut v172: R<8>;
	let mut v173: R<16>;
	let mut v174: R<16>;
	let mut v175: R<16>;
	let mut v176: R<16>;
	let mut v177: R<16>;
	let mut v179: u32;
	let mut v180: R<8>;
	let mut v181: R<16>;
	let mut v182: R<16>;
	let mut v183: R<16>;
	let mut v184: R<16>;
	let mut v186: u32;
	let mut v187: R<8>;
	let mut v188: R<16>;
	let mut v189: R<16>;
	let mut v190: R<16>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: bool;
	let mut v198: R<16>;
	let mut v201: R<16>;
	let mut v202: R<16>;
	let mut v204: u32;
	let mut v205: R<8>;
	let mut v206: R<16>;
	let mut v207: R<16>;
	let mut v208: R<16>;
	let mut v209: R<8>;
	let mut v210: R<16>;
	let mut v211: R<8>;
	let mut v212: R<16>;
	let mut v213: R<16>;
	let mut v214: R<16>;
	let mut v215: R<8>;
	let mut v216: R<16>;
	let mut v217: R<16>;
	let mut v218: R<16>;
	let mut v219: R<8>;
	let mut v220: R<16>;
	let mut v221: R<16>;
	let mut v222: R<16>;
	let mut v223: R<16>;
	let mut v224: R<8>;
	let mut v225: R<16>;
	let mut v226: R<16>;
	let mut v227: R<16>;
	let mut v228: R<8>;
	let mut v229: R<16>;
	let mut v230: R<16>;
	let mut v231: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v234: R<16>;
	let mut v235: R<16>;
	let mut v237: u32;
	let mut v238: R<8>;
	let mut v239: R<16>;
	let mut v240: R<16>;
	let mut v241: R<16>;
	let mut v242: R<16>;
	let mut v243: R<16>;
	let mut v245: u32;
	let mut v246: R<8>;
	let mut v247: R<16>;
	let mut v248: R<16>;
	let mut v249: R<16>;
	let mut v250: R<8>;
	let mut v251: R<16>;
	let mut v253: u32;
	let mut v254: R<8>;
	let mut v255: R<16>;
	let mut v256: R<16>;
	let mut v257: R<16>;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v260: R<16>;
	let mut v262: R<16>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v266: R<16>;
	let mut v267: R<16>;
	let mut v268: R<16>;
	let mut v269: u32;
	let mut v270: R<8>;
	let mut v271: R<16>;
	let mut v272: R<16>;
	let mut v273: R<16>;
	let mut v275: u32;
	let mut v276: R<8>;
	let mut v277: R<16>;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v280: R<16>;
	let mut v281: R<8>;
	let mut v282: R<16>;
	let mut v283: R<16>;
	let mut v284: R<8>;
	let mut v285: R<16>;
	let mut v286: R<16>;
	let mut v287: R<16>;
	let mut v289: u32;
	let mut v290: R<8>;
	let mut v291: R<16>;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v294: R<8>;
	let mut v295: R<16>;
	let mut v296: R<16>;
	let mut v297: R<16>;
	let mut v298: R<16>;
	let mut v300: u32;
	let mut v301: R<8>;
	let mut v302: R<16>;
	let mut v303: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: bool;
	let mut v311: R<16>;
	let mut v312: R<8>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v317: u64;
	let mut v318: R<16>;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: R<16>;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v325: R<8>;
	let mut v326: R<16>;
	let mut v327: R<16>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v330: u64;
	let mut v331: R<16>;
	let mut v332: R<16>;
	let mut v335: R<16>;
	let mut v338: R<8>;
	let mut v339: R<8>;
	let mut v340: R<16>;
	let mut v341: bool;
	let mut v394: R<8>;
	let mut v395: R<8>;
	let mut v396: R<8>;
	let mut v397: R<8>;
	let mut v398: bool;
	let mut v343: R<16>;
	let mut v401: R<16>;
	let mut v402: R<16>;
	let mut v403: R<16>;
	let mut v404: R<8>;
	let mut v405: bool;
	let mut v344: u32;
	let mut v345: R<8>;
	let mut v346: R<16>;
	let mut v347: R<16>;
	let mut v348: R<16>;
	let mut v350: u32;
	let mut v351: R<8>;
	let mut v352: R<16>;
	let mut v353: R<16>;
	let mut v354: R<16>;
	let mut v355: R<16>;
	let mut v356: u64;
	let mut v357: R<16>;
	let mut v359: u32;
	let mut v360: R<8>;
	let mut v361: R<16>;
	let mut v362: R<16>;
	let mut v363: R<16>;
	let mut v364: u64;
	let mut v365: R<16>;
	let mut v366: R<16>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v370: R<8>;
	let mut v371: R<16>;
	let mut v373: u32;
	let mut v374: R<8>;
	let mut v375: R<16>;
	let mut v376: R<16>;
	let mut v377: R<16>;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: R<8>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v384: u32;
	let mut v385: R<8>;
	let mut v386: R<16>;
	let mut v387: R<16>;
	let mut v388: R<16>;
	let mut v389: R<16>;
	let mut v391: u64;
	let mut v392: bool;
	let mut v408: R<8>;
	let mut v409: R<8>;
	let mut v414: u32;
	let mut v415: u32;
	let mut v416: R<8>;
	let mut v417: R<16>;
	let mut v418: R<16>;
	let mut v419: R<16>;
	let mut v420: R<8>;
	let mut v421: u64;
	let mut v422: u64;
	let mut v423: R<16>;
	let mut v424: R<16>;
	let mut v425: R<16>;
	let mut v427: u32;
	let mut v428: R<8>;
	let mut v429: R<16>;
	let mut v430: R<16>;
	let mut v431: R<16>;
	let mut v432: R<8>;
	let mut v433: R<8>;
	let mut v434: R<16>;
	let mut v435: R<16>;
	let mut v436: R<8>;
	let mut v437: R<16>;
	let mut v438: R<16>;
	let mut v440: u32;
	let mut v441: R<8>;
	let mut v442: R<16>;
	let mut v443: R<16>;
	let mut v444: R<16>;
	let mut v445: R<16>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: bool;
	let mut v468: R<8>;
	let mut v469: R<8>;
	let mut v470: R<16>;
	let mut v454: R<16>;
	let mut v471: bool;
	let mut v455: R<16>;
	let mut v457: u64;
	let mut v458: u32;
	let mut v459: u32;
	let mut v460: u32;
	let mut v461: R<8>;
	let mut v462: R<16>;
	let mut v463: R<16>;
	let mut v464: R<16>;
	let mut v465: R<8>;
	let mut v466: bool;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v477: bool;
	let mut v490: R<16>;
	let mut v491: R<16>;
	let mut v492: R<16>;
	let mut v495: R<16>;
	let mut v480: R<16>;
	let mut v481: R<16>;
	let mut v482: R<16>;
	let mut v483: R<16>;
	let mut v496: u32;
	let mut v497: bool;
	let mut v499: bool;
	let mut v486: R<8>;
	let mut v487: R<8>;
	let mut v556: u64;
	let mut v562: u64;
	let mut v558: u64;
	let mut v559: u64;
	let mut v560: u64;
	let mut v502: R<16>;
	let mut v503: R<16>;
	let mut v504: R<8>;
	let mut v505: R<16>;
	let mut v563: R<16>;
	let mut v508: bool;
	let mut v511: R<16>;
	let mut v512: R<16>;
	let mut v513: R<8>;
	let mut v514: R<16>;
	let mut v517: bool;
	let mut v520: R<16>;
	let mut v521: R<16>;
	let mut v522: R<8>;
	let mut v523: R<16>;
	let mut v526: R<16>;
	let mut v527: R<16>;
	let mut v528: u64;
	let mut v529: R<16>;
	let mut v530: R<16>;
	let mut v531: R<16>;
	let mut v532: R<8>;
	let mut v533: R<16>;
	let mut v534: R<16>;
	let mut v535: R<8>;
	let mut v536: R<16>;
	let mut v537: R<16>;
	let mut v538: R<16>;
	let mut v539: R<8>;
	let mut v540: u32;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v547: R<16>;
	let mut v548: R<16>;
	let mut v549: R<8>;
	let mut v550: R<16>;
	let mut v551: R<16>;
	let mut v552: R<16>;
	let mut v553: R<16>;
	'b5: {
		v0 = 31u64;
		v1 = 1000u64;
		v2 = 32u64;
		v3 = 8u64;
		v4 = 6u64;
		v5 = 5u64;
		v6 = 4u64;
		v7 = 3u64;
		v8 = 2u64;
		v9 = 1u64;
		v10 = 7u64;
		v11 = 0u64;
		v12 = (40i64 as i64);
		v13 = 35u64;
		v14 = 40u64;
		v15 = 51u64;
		v16 = 13u64;
		v17 = R([vdupq_n_u32(u32::MAX); 8]);
		v18 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as u64);
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v25 = 4u64;
		v26 = 1u32;
		v27 = 2u32;
		v28 = 8u64;
		v29 = 0u64;
		v30 = 63u32;
		v31 = 0u32;
		v32 = 3u32;
		v33 = 4u32;
		v34 = 5u32;
		v35 = 6u32;
		v36 = 7u32;
		v37 = 8u32;
		v38 = 9u32;
		v39 = 10u32;
		v40 = 11u32;
		v41 = 12u32;
		v42 = 13u32;
		v43 = 14u32;
		v44 = 15u32;
		v45 = 16u32;
		v46 = 17u32;
		v47 = 18u32;
		v48 = 4294967295u32;
		v49 = 19u32;
		v50 = 20u32;
		v51 = 21u32;
		v52 = 22u32;
		v53 = 23u32;
		v54 = 24u32;
		v55 = 64u32;
		v56 = 25u32;
		v57 = 255u32;
		v58 = 26u32;
		v59 = 27u32;
		v60 = (((v22 as u64)) as *const u32).read_unaligned();
		v61 = v22.wrapping_add(v28);
		v62 = (((v61 as u64)) as *const u64).read_unaligned();
		v63 = (v23 != 0);
		if v63 {
			v65 = (if (v31 as usize) < 3 { cx.l.group[(v31 as usize)] } else { 0 }) as u32;
			v66 = (v24 as u64);
			v67 = v66.wrapping_mul(v25);
			v68 = v23.wrapping_add(v67);
			v69 = (((v68 as u64)) as *const u32).read_unaligned();
			v70 = (v65 >= v69);
			if v70 {
				return;
			} else {
				v74 = (if (v26 as usize) < 3 { cx.l.group[(v26 as usize)] } else { 0 }) as u32;
				v75 = v24.wrapping_add(v26);
				v76 = (v75 as u64);
				v77 = v76.wrapping_mul(v25);
				v78 = v23.wrapping_add(v77);
				v79 = (((v78 as u64)) as *const u32).read_unaligned();
				v80 = (v74 >= v79);
				if v80 {
					return;
				} else {
					v83 = (if (v27 as usize) < 3 { cx.l.group[(v27 as usize)] } else { 0 }) as u32;
					v84 = v24.wrapping_add(v27);
					v85 = (v84 as u64);
					v86 = v85.wrapping_mul(v25);
					v87 = v23.wrapping_add(v86);
					v88 = (((v87 as u64)) as *const u32).read_unaligned();
					v89 = (v83 >= v88);
					if v89 {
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
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v94 = cge_r(v93, splat(v60 as u32));
	v95 = v94;
	v96 = bic_r(v17, v95);
	v97 = any(&v96);
	if v97 {
		'b14: {
			v99 = cat_w(v93, R([vdupq_n_u32(0); 8]));
			v100 = mul64(v99, splat64(v28 as u64));
			v101 = add64(splat64(v18 as u64), v100);
			v102 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v93), 8);
			v103 = add64(splat64(v19 as u64), v100);
			v104 = ld_u64((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v96, v93), 8);
			v105 = mul64(v99, splat64(v25 as u64));
			v106 = add64(splat64(v20 as u64), v105);
			v107 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v96, v93), 4);
			v108 = and_r(v107, splat(v30 as u32));
			v109 = v31.wrapping_mul(v60);
			v110 = add_r(splat(v109 as u32), v93);
			v111 = cat_w(v110, R([vdupq_n_u32(0); 8]));
			v112 = mul64(v111, splat64(v28 as u64));
			v113 = add64(splat64(v21 as u64), v112);
			v114 = add64(v102, v104);
			{ let i = words8(v110); stj_u64(v96, v114, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v116 = v26.wrapping_mul(v60);
			v117 = add_r(splat(v116 as u32), v93);
			v118 = cat_w(v117, R([vdupq_n_u32(0); 8]));
			v119 = mul64(v118, splat64(v28 as u64));
			v120 = add64(splat64(v21 as u64), v119);
			v121 = sub64(v102, v104);
			{ let i = words8(v117); stj_u64(v96, v121, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v123 = v27.wrapping_mul(v60);
			v124 = add_r(splat(v123 as u32), v93);
			v125 = cat_w(v124, R([vdupq_n_u32(0); 8]));
			v126 = mul64(v125, splat64(v28 as u64));
			v127 = add64(splat64(v21 as u64), v126);
			v128 = cat_w(v108, R([vdupq_n_u32(0); 8]));
			v129 = shlv64(v102, and_r(lo::<8, 16>(v128), splat(63)));
			{ let i = words8(v124); stj_u64(v96, v129, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v131 = v32.wrapping_mul(v60);
			v132 = add_r(splat(v131 as u32), v93);
			v133 = cat_w(v132, R([vdupq_n_u32(0); 8]));
			v134 = mul64(v133, splat64(v28 as u64));
			v135 = add64(splat64(v21 as u64), v134);
			v136 = shrv64(v102, and_r(lo::<8, 16>(v128), splat(63)));
			{ let i = words8(v132); stj_u64(v96, v136, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v138 = v33.wrapping_mul(v60);
			v139 = add_r(splat(v138 as u32), v93);
			v140 = cat_w(v139, R([vdupq_n_u32(0); 8]));
			v141 = mul64(v140, splat64(v28 as u64));
			v142 = add64(splat64(v21 as u64), v141);
			v143 = v102;
			v144 = cat_w(v108, R([vdupq_n_u32(0); 8]));
			v145 = sarv64(v143, and_r(lo::<8, 16>(v144), splat(63)));
			v146 = v145;
			{ let i = words8(v139); stj_u64(v96, v146, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v148 = v34.wrapping_mul(v60);
			v149 = add_r(splat(v148 as u32), v93);
			v150 = cat_w(v149, R([vdupq_n_u32(0); 8]));
			v151 = mul64(v150, splat64(v28 as u64));
			v152 = add64(splat64(v21 as u64), v151);
			v153 = shl64(v102, (v16 as u32) % 64);
			v154 = shr64(v104, (v15 as u32) % 64);
			v155 = orr_r(v153, v154);
			{ let i = words8(v149); stj_u64(v96, v155, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v157 = v35.wrapping_mul(v60);
			v158 = add_r(splat(v157 as u32), v93);
			v159 = cat_w(v158, R([vdupq_n_u32(0); 8]));
			v160 = mul64(v159, splat64(v28 as u64));
			v161 = add64(splat64(v21 as u64), v160);
			v162 = shl64(v102, (v14 as u32) % 64);
			{ let i = words8(v158); stj_u64(v96, v162, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v164 = v36.wrapping_mul(v60);
			v165 = add_r(splat(v164 as u32), v93);
			v166 = cat_w(v165, R([vdupq_n_u32(0); 8]));
			v167 = mul64(v166, splat64(v28 as u64));
			v168 = add64(splat64(v21 as u64), v167);
			v169 = shr64(v102, (v13 as u32) % 64);
			{ let i = words8(v165); stj_u64(v96, v169, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v171 = v37.wrapping_mul(v60);
			v172 = add_r(splat(v171 as u32), v93);
			v173 = cat_w(v172, R([vdupq_n_u32(0); 8]));
			v174 = mul64(v173, splat64(v28 as u64));
			v175 = add64(splat64(v21 as u64), v174);
			v176 = sar64(v143, (v12 as u32) % 64);
			v177 = v176;
			{ let i = words8(v172); stj_u64(v96, v177, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v179 = v38.wrapping_mul(v60);
			v180 = add_r(splat(v179 as u32), v93);
			v181 = cat_w(v180, R([vdupq_n_u32(0); 8]));
			v182 = mul64(v181, splat64(v28 as u64));
			v183 = add64(splat64(v21 as u64), v182);
			v184 = mul64(v102, v104);
			{ let i = words8(v180); stj_u64(v96, v184, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v186 = v39.wrapping_mul(v60);
			v187 = add_r(splat(v186 as u32), v93);
			v188 = cat_w(v187, R([vdupq_n_u32(0); 8]));
			v189 = mul64(v188, splat64(v28 as u64));
			v190 = add64(splat64(v21 as u64), v189);
			v191 = ne64(v104, splat64(v11 as u64));
			v192 = v191;
			v193 = and_r(v96, v192);
			v194 = bic_r(v96, v192);
			v195 = any(&v193);
			if v195 {
				v198 = bsl_w(v193, { let w0 = l64(v102); let w1 = l64(v104); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 16]));
				v201 = v198;
				break 'b14;
			} else {
				v201 = splat64(v29 as u64);
				break 'b14;
			}
		}
		'b17: {
			v202 = bsl_w(v194, splat64(v10 as u64), v201);
			{ let i = words8(v187); stj_u64(v96, v202, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v204 = v40.wrapping_mul(v60);
			v205 = add_r(splat(v204 as u32), v93);
			v206 = cat_w(v205, R([vdupq_n_u32(0); 8]));
			v207 = mul64(v206, splat64(v28 as u64));
			v208 = add64(splat64(v21 as u64), v207);
			v209 = lt64(v102, v104);
			v210 = cat_w(and_r(v209, splat(1)), R([vdupq_n_u32(0); 8]));
			v211 = ge64(v104, v102);
			v212 = cat_w(and_r(v211, splat(1)), R([vdupq_n_u32(0); 8]));
			v213 = shl64(v212, (v9 as u32) % 64);
			v214 = orr_r(v210, v213);
			v215 = eq64(v102, v104);
			v216 = cat_w(and_r(v215, splat(1)), R([vdupq_n_u32(0); 8]));
			v217 = shl64(v216, (v8 as u32) % 64);
			v218 = orr_r(v214, v217);
			v219 = ne64(v102, v104);
			v220 = cat_w(and_r(v219, splat(1)), R([vdupq_n_u32(0); 8]));
			v221 = shl64(v220, (v7 as u32) % 64);
			v222 = orr_r(v218, v221);
			v223 = v104;
			v224 = lt64s(v143, v223);
			v225 = cat_w(and_r(v224, splat(1)), R([vdupq_n_u32(0); 8]));
			v226 = shl64(v225, (v6 as u32) % 64);
			v227 = orr_r(v222, v226);
			v228 = ge64s(v143, v223);
			v229 = cat_w(and_r(v228, splat(1)), R([vdupq_n_u32(0); 8]));
			v230 = shl64(v229, (v5 as u32) % 64);
			v231 = orr_r(v227, v230);
			v232 = lt64(v104, v102);
			v233 = cat_w(and_r(v232, splat(1)), R([vdupq_n_u32(0); 8]));
			v234 = shl64(v233, (v4 as u32) % 64);
			v235 = orr_r(v231, v234);
			{ let i = words8(v205); stj_u64(v96, v235, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v237 = v41.wrapping_mul(v60);
			v238 = add_r(splat(v237 as u32), v93);
			v239 = cat_w(v238, R([vdupq_n_u32(0); 8]));
			v240 = mul64(v239, splat64(v28 as u64));
			v241 = add64(splat64(v21 as u64), v240);
			v242 = cat_w(v107, R([vdupq_n_u32(0); 8]));
			v243 = add64(v242, v102);
			{ let i = words8(v238); stj_u64(v96, v243, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v245 = v42.wrapping_mul(v60);
			v246 = add_r(splat(v245 as u32), v93);
			v247 = cat_w(v246, R([vdupq_n_u32(0); 8]));
			v248 = mul64(v247, splat64(v28 as u64));
			v249 = add64(splat64(v21 as u64), v248);
			v250 = v107;
			v251 = sx64(v250);
			{ let i = words8(v246); stj_u64(v96, v251, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v253 = v43.wrapping_mul(v60);
			v254 = add_r(splat(v253 as u32), v93);
			v255 = cat_w(v254, R([vdupq_n_u32(0); 8]));
			v256 = mul64(v255, splat64(v28 as u64));
			v257 = add64(splat64(v21 as u64), v256);
			v258 = shr64(v102, (v7 as u32) % 64);
			v259 = lo::<8, 16>(v258);
			v260 = cat_w(v259, R([vdupq_n_u32(0); 8]));
			{ let i = words8(v254); stj_u64(v96, v260, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v262 = and_r(v102, splat64(v9 as u64));
			v263 = ne64(v262, R([vdupq_n_u32(0); 16]));
			v264 = v263;
			v265 = bic_r(v96, v264);
			v266 = eor_r(v102, v104);
			v267 = add64(v102, v242);
			v268 = bsl_w(v265, v267, v266);
			v269 = v44.wrapping_mul(v60);
			v270 = add_r(splat(v269 as u32), v93);
			v271 = cat_w(v270, R([vdupq_n_u32(0); 8]));
			v272 = mul64(v271, splat64(v28 as u64));
			v273 = add64(splat64(v21 as u64), v272);
			{ let i = words8(v270); stj_u64(v96, v268, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v275 = v45.wrapping_mul(v60);
			v276 = add_r(splat(v275 as u32), v93);
			v277 = cat_w(v276, R([vdupq_n_u32(0); 8]));
			v278 = mul64(v277, splat64(v28 as u64));
			v279 = add64(splat64(v21 as u64), v278);
			v280 = { let w0 = l64(v102); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
			v281 = lo::<8, 16>(v280);
			v282 = cat_w(v281, R([vdupq_n_u32(0); 8]));
			v283 = { let w0 = l64(v104); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v284 = lo::<8, 16>(v283);
			v285 = cat_w(v284, R([vdupq_n_u32(0); 8]));
			v286 = shl64(v285, (v3 as u32) % 64);
			v287 = add64(v282, v286);
			{ let i = words8(v276); stj_u64(v96, v287, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v289 = v46.wrapping_mul(v60);
			v290 = add_r(splat(v289 as u32), v93);
			v291 = cat_w(v290, R([vdupq_n_u32(0); 8]));
			v292 = mul64(v291, splat64(v28 as u64));
			v293 = add64(splat64(v21 as u64), v292);
			v294 = bsl_r(v96, { let w0 = words8(v107); let w1 = words8(splat(v60 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 8]));
			v295 = cat_w(v294, R([vdupq_n_u32(0); 8]));
			v296 = mul64(v295, splat64(v28 as u64));
			v297 = add64(splat64(v18 as u64), v296);
			v298 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v294), 8);
			{ let i = words8(v290); stj_u64(v96, v298, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v300 = v47.wrapping_mul(v60);
			v301 = add_r(splat(v300 as u32), v93);
			v302 = cat_w(v301, R([vdupq_n_u32(0); 8]));
			v303 = mul64(v302, splat64(v28 as u64));
			v304 = add64(splat64(v21 as u64), v303);
			v305 = eq64(v262, splat64(v11 as u64));
			v306 = v305;
			v307 = and_r(v96, v306);
			v308 = bic_r(v96, v307);
			v309 = any(&v308);
			if v309 {
				v311 = shr64(v102, (v8 as u32) % 64);
				v312 = lo::<8, 16>(v311);
				v313 = sub_r(v312, splat(v26 as u32));
				v314 = cge_r(v313, v107);
				v315 = v314;
				v316 = and_r(v308, v315);
				v317 = (v48 as u64);
				v318 = bsl_w(v316, splat64(v317 as u64), v242);
				v319 = orr_r(v307, v316);
				v320 = bic_r(v308, v319);
				v321 = and_r(v102, splat64(v8 as u64));
				v322 = ne64(v321, splat64(v11 as u64));
				v323 = v322;
				v324 = and_r(v320, v323);
				v325 = sub_r(v107, v312);
				v326 = cat_w(v325, R([vdupq_n_u32(0); 8]));
				v327 = bsl_w(v324, v326, v318);
				v328 = orr_r(v319, v324);
				v329 = bic_r(v320, v328);
				v330 = v9.wrapping_shl(v2 as u32);
				v331 = orr_r(splat64(v330 as u64), v326);
				v332 = bsl_w(v329, v331, v327);
				v335 = v332;
				break 'b17;
			} else {
				v335 = v242;
				break 'b17;
			}
		}
		{ let i = words8(v301); stj_u64(v96, v335, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		(v338, v339, v340) = (v96, splat(v31 as u32), v102);
		'l18: loop {
			'b23: {
				v341 = any(&v338);
				if v341 {
					v394 = and_r(v107, splat(v36 as u32));
					v395 = clt_r(v339, v394);
					v396 = v395;
					v397 = and_r(v338, v396);
					v398 = any(&v397);
					if v398 {
						v401 = mul64(v340, splat64(v7 as u64));
						v402 = add64(v401, v104);
						v403 = bsl_w(v397, v402, v340);
						v404 = bic_r(v397, v95);
						v405 = any(&v404);
						if v405 {
							v408 = add_r(v339, splat(v26 as u32));
							v409 = bsl_r(v404, v408, v339);
							(v338, v339, v340) = (v404, v409, v403);
							continue 'l18;
						} else {
							v343 = v403;
							break 'b23;
						}
					} else {
						v343 = v340;
						break 'b23;
					}
				} else {
					v343 = v340;
					break 'b23;
				}
			}
			'b28: {
				v344 = v49.wrapping_mul(v60);
				v345 = add_r(splat(v344 as u32), v93);
				v346 = cat_w(v345, R([vdupq_n_u32(0); 8]));
				v347 = mul64(v346, splat64(v28 as u64));
				v348 = add64(splat64(v21 as u64), v347);
				{ let i = words8(v345); stj_u64(v96, v343, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v350 = v50.wrapping_mul(v60);
				v351 = add_r(splat(v350 as u32), v93);
				v352 = cat_w(v351, R([vdupq_n_u32(0); 8]));
				v353 = mul64(v352, splat64(v28 as u64));
				v354 = add64(splat64(v21 as u64), v353);
				v355 = add64(v102, splat64(v62 as u64));
				v356 = v62.wrapping_shl(v7 as u32);
				v357 = add64(v355, splat64(v356 as u64));
				{ let i = words8(v351); stj_u64(v96, v357, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v359 = v51.wrapping_mul(v60);
				v360 = add_r(splat(v359 as u32), v93);
				v361 = cat_w(v360, R([vdupq_n_u32(0); 8]));
				v362 = mul64(v361, splat64(v28 as u64));
				v363 = add64(splat64(v21 as u64), v362);
				v364 = (v48 as u64);
				v365 = and_r(v102, splat64(v364 as u64));
				v366 = and_r(v104, splat64(v364 as u64));
				v367 = eq64(v365, v366);
				v368 = v367;
				v369 = bic_r(v96, v368);
				v370 = bsl_r(v369, splat(v27 as u32), splat(v26 as u32));
				v371 = cat_w(v370, R([vdupq_n_u32(0); 8]));
				{ let i = words8(v360); stj_u64(v96, v371, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v373 = v52.wrapping_mul(v60);
				v374 = add_r(splat(v373 as u32), v93);
				v375 = cat_w(v374, R([vdupq_n_u32(0); 8]));
				v376 = mul64(v375, splat64(v28 as u64));
				v377 = add64(splat64(v21 as u64), v376);
				v378 = ne64(v102, R([vdupq_n_u32(0); 16]));
				v379 = v378;
				v380 = bic_r(v96, v379);
				v381 = bsl_r(v380, splat(v35 as u32), splat(v34 as u32));
				v382 = cat_w(v381, R([vdupq_n_u32(0); 8]));
				{ let i = words8(v374); stj_u64(v96, v382, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v384 = v53.wrapping_mul(v60);
				v385 = add_r(splat(v384 as u32), v93);
				v386 = cat_w(v385, R([vdupq_n_u32(0); 8]));
				v387 = mul64(v386, splat64(v28 as u64));
				v388 = add64(splat64(v21 as u64), v387);
				v389 = { let w0 = l64(v102); let w1 = l64(v104); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
				{ let i = words8(v385); stj_u64(v96, v389, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v391 = (v62 & v9);
				v392 = (v391 != v11);
				if v392 {
					v414 = v37;
					break 'b28;
				} else {
					v414 = v33;
					break 'b28;
				}
			}
			'b32: {
				v415 = v54.wrapping_mul(v60);
				v416 = add_r(splat(v415 as u32), v93);
				v417 = cat_w(v416, R([vdupq_n_u32(0); 8]));
				v418 = mul64(v417, splat64(v28 as u64));
				v419 = add64(splat64(v21 as u64), v418);
				v420 = mul_r(v93, splat(v414 as u32));
				v421 = (v18 as u64);
				v422 = (v421 as u64);
				v423 = cat_w(v420, R([vdupq_n_u32(0); 8]));
				v424 = add64(splat64(v422 as u64), v423);
				v425 = ld_u64((0u64.wrapping_add((v422 as u64))) as *const u8, ix_on(v96, v420), 1);
				{ let i = words8(v416); stj_u64(v96, v425, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v427 = v56.wrapping_mul(v60);
				v428 = add_r(splat(v427 as u32), v93);
				v429 = cat_w(v428, R([vdupq_n_u32(0); 8]));
				v430 = mul64(v429, splat64(v28 as u64));
				v431 = add64(splat64(v21 as u64), v430);
				v432 = add_r(v93, splat(v32 as u32));
				v433 = R(core::array::from_fn(|r| vshlq_u32(v432.0[r], vdupq_n_s32(-(((v37 as u32) % 32) as i32)))));
				v434 = cat_w(v433, R([vdupq_n_u32(0); 8]));
				v435 = mul64(v434, splat64(v1 as u64));
				v436 = and_r(v432, splat(v57 as u32));
				v437 = cat_w(v436, R([vdupq_n_u32(0); 8]));
				v438 = add64(v435, v437);
				{ let i = words8(v428); stj_u64(v96, v438, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v440 = v58.wrapping_mul(v60);
				v441 = add_r(splat(v440 as u32), v93);
				v442 = cat_w(v441, R([vdupq_n_u32(0); 8]));
				v443 = mul64(v442, splat64(v28 as u64));
				v444 = add64(splat64(v21 as u64), v443);
				v445 = and_r(v102, splat64(v7 as u64));
				v446 = eq64(v445, splat64(v11 as u64));
				v447 = v446;
				v448 = and_r(v96, v447);
				v449 = bic_r(v96, v447);
				v450 = any(&v448);
				if v450 {
					(v468, v469, v470) = (v448, splat(v31 as u32), v104);
					'l31: loop {
						v471 = any(&v468);
						if v471 {
							v473 = and_r(v107, splat(v44 as u32));
							v474 = clt_r(v469, v473);
							v475 = v474;
							v476 = and_r(v468, v475);
							v477 = any(&v476);
							if v477 {
								v480 = mul64(v470, splat64(v0 as u64));
								v481 = cat_w(v469, R([vdupq_n_u32(0); 8]));
								v482 = add64(v480, v481);
								v483 = bsl_w(v476, v482, v470);
								if v477 {
									v486 = add_r(v469, splat(v27 as u32));
									v487 = bsl_r(v476, v486, v469);
									(v468, v469, v470) = (v476, v487, v483);
									continue 'l31;
								} else {
									v454 = v483;
									break 'b32;
								}
							} else {
								v454 = v470;
								break 'b32;
							}
						} else {
							v454 = v470;
							break 'b32;
						}
					}
				} else {
					v454 = splat64(v29 as u64);
					break 'b32;
				}
			}
			'b39: {
				v455 = bsl_w(v449, v102, v454);
				{ let i = words8(v441); stj_u64(v96, v455, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v457 = (v62 & v10);
				v458 = (v457 as u32);
				v459 = v458.wrapping_add(v26);
				v460 = v59.wrapping_mul(v60);
				v461 = add_r(splat(v460 as u32), v93);
				v462 = cat_w(v461, R([vdupq_n_u32(0); 8]));
				v463 = mul64(v462, splat64(v28 as u64));
				v464 = add64(splat64(v21 as u64), v463);
				v465 = mul_r(v93, splat(v459 as u32));
				v466 = (v459 == v37);
				if v466 {
					v490 = cat_w(v465, R([vdupq_n_u32(0); 8]));
					v491 = add64(splat64(v422 as u64), v490);
					v492 = ld_u64((0u64.wrapping_add((v422 as u64))) as *const u8, ix_on(v96, v465), 1);
					v495 = v492;
					break 'b39;
				} else {
					if v97 {
						v499 = (v459 == v33);
						if v499 {
							v502 = cat_w(v465, R([vdupq_n_u32(0); 8]));
							v503 = add64(splat64(v422 as u64), v502);
							v504 = ld_u32((0u64.wrapping_add((v422 as u64))) as *const u8, ix_on(v96, v465), 1);
							v505 = cat_w(v504, R([vdupq_n_u32(0); 8]));
							v495 = v505;
							break 'b39;
						} else {
							if v97 {
								v508 = (v459 == v27);
								if v508 {
									v511 = cat_w(v465, R([vdupq_n_u32(0); 8]));
									v512 = add64(splat64(v422 as u64), v511);
									v513 = ld_u16((0u64.wrapping_add((v422 as u64))) as *const u8, ix_on(v96, v465), 1);
									v514 = cat_w(v513, R([vdupq_n_u32(0); 8]));
									v495 = v514;
									break 'b39;
								} else {
									if v97 {
										v517 = (v459 == v26);
										if v517 {
											v520 = cat_w(v465, R([vdupq_n_u32(0); 8]));
											v521 = add64(splat64(v422 as u64), v520);
											v522 = ld_u8((0u64.wrapping_add((v422 as u64))) as *const u8, ix_on(v96, v465), 1);
											v523 = cat_w(v522, R([vdupq_n_u32(0); 8]));
											v495 = v523;
											break 'b39;
										} else {
											if v97 {
												v526 = cat_w(v465, R([vdupq_n_u32(0); 8]));
												v527 = add64(splat64(v422 as u64), v526);
												v528 = (v422 as u64);
												v529 = cat_w(v465, R([vdupq_n_u32(0); 8]));
												v530 = add64(splat64(v528 as u64), v529);
												v531 = and_r(v530, splat64(v10 as u64));
												v532 = lo::<8, 16>(v531);
												v533 = cat_w(v532, R([vdupq_n_u32(0); 8]));
												v534 = sub64(v527, v533);
												v535 = mul_r(v532, splat(v37 as u32));
												v536 = lda_u64(v534, v96);
												v537 = cat_w(v535, R([vdupq_n_u32(0); 8]));
												v538 = shrv64(v536, and_r(lo::<8, 16>(v537), splat(63)));
												v539 = cne_r(v535, splat(v31 as u32));
												v540 = v459.wrapping_mul(v37);
												v541 = add_r(v535, splat(v540 as u32));
												v542 = cgt_r(v541, splat(v55 as u32));
												v543 = and_r(v539, v542);
												v544 = v543;
												v545 = and_r(v96, v544);
												v546 = bic_r(v96, v544);
												v547 = add64(v534, splat64(v28 as u64));
												v548 = lda_u64(v547, v545);
												v549 = sub_r(splat(v55 as u32), v535);
												v550 = cat_w(v549, R([vdupq_n_u32(0); 8]));
												v551 = shlv64(v548, and_r(lo::<8, 16>(v550), splat(63)));
												v552 = orr_r(v538, v551);
												v553 = bsl_w(v546, v538, v552);
												v495 = v553;
												break 'b39;
											} else {
												v495 = splat64(v29 as u64);
												break 'b39;
											}
										}
									} else {
										v495 = splat64(v29 as u64);
										break 'b39;
									}
								}
							} else {
								v495 = splat64(v29 as u64);
								break 'b39;
							}
						}
					} else {
						v495 = splat64(v29 as u64);
						break 'b39;
					}
				}
			}
			'b48: {
				v496 = v37.wrapping_mul(v459);
				v497 = (v496 >= v55);
				if v497 {
					v556 = (!v11);
					v562 = v556;
					break 'b48;
				} else {
					v558 = (v496 as u64);
					v559 = v9.wrapping_shl(v558 as u32);
					v560 = v559.wrapping_sub(v9);
					v562 = v560;
					break 'b48;
				}
			}
			v563 = and_r(v495, splat64(v562 as u64));
			{ let i = words8(v461); stj_u64(v96, v563, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return;
		}
	} else {
		return;
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn wide_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 0 + 8704;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_wide_lanes_f(cx);
		} else {
			b0_wide_lanes_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}

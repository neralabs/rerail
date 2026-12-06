//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_encplan`'s chunk of every lane.
pub(super) unsafe fn i284dde94b58a10f6(cx: Cx) {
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
	i0fd08a6ecbcf4042(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_xwalk`, called.
pub(super) unsafe extern "C" fn i286c9b9b6f73b5b2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: bool, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v307: u64;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v315: u64;
	let mut v317: u64;
	let mut v318: u64;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v340: u64;
	let mut v342: u64;
	let mut v343: u64;
	let mut v344: u32;
	let mut v345: R<2>;
	let mut v349: R<2>;
	let mut v350: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v358: bool;
	let mut v414: u64;
	let mut v416: u64;
	let mut v417: u32;
	let mut v418: bool;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v426: bool;
	let mut v422: u64;
	let mut v423: u32;
	let mut v424: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v373: u64;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v378: R<2>;
	let mut v429: R<2>;
	let mut v193: bool;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v390: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v451: R<4>;
	let mut v453: R<4>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v461: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v411: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v498: R<4>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v234: R<4>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v232: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v509: bool;
	let mut v560: u64;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v244: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v567: R<2>;
	let mut v568: bool;
	let mut v571: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v289: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v574: R<4>;
	let mut v576: R<4>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v572: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v588: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v606: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: bool;
	let mut v557: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: bool;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v615: R<4>;
	let mut v617: R<4>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v623: R<2>;
	let mut v682: bool;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v689: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v697: R<4>;
	let mut v699: R<4>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v707: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v639: R<2>;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v722: bool;
	let mut v713: R<2>;
	let mut v714: bool;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v845: R<2>;
	let mut v846: u32;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v734: R<4>;
	let mut v735: R<4>;
	let mut v737: R<4>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v746: R<2>;
	let mut v747: u32;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v850: bool;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v751: bool;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v665: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v868: R<2>;
	let mut v769: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: bool;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: bool;
	let mut v877: R<4>;
	let mut v879: R<4>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v885: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v787: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: bool;
	let mut v792: R<4>;
	let mut v794: R<4>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v800: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: bool;
	let mut v898: R<2>;
	let mut v802: R<2>;
	let mut v804: R<2>;
	let mut v806: R<2>;
	let mut v809: R<2>;
	let mut v903: R<4>;
	let mut v905: R<4>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v911: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: bool;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v912: R<2>;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v919: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v819: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v924: R<2>;
	let mut v926: R<2>;
	let mut v929: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v840: u32;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v943: R<2>;
	let mut v944: bool;
	let mut v950: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i05ad92b8f2721b41(cx, fp.wrapping_add(37376), v3[0], v3[1], v33, v43[0], v43[1]);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 2])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i9118924706814222(cx, fp.wrapping_add(37376), v59[0], v59[1], a0, v44[0], v44[1], v67[0], v67[1], ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i17ca4fc5f9e6cae4(cx, fp.wrapping_add(37376), v59[0], v59[1], v33, v79, v44[0], v44[1]);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = idd57cd069a27967a(cx, fp.wrapping_add(37376), v95[0], v95[1], a0, a1[0], a1[1], v80[0], v80[1], a2, a3, a4[0], a4[1], 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((fp as u64).wrapping_add(43264), 80);
										icf939e100a32448a(cx, fp.wrapping_add(46592), v141[0], v141[1], a0, v123[0], v123[1]);
										v158 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v141, 80);
										v161 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b42: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = i17ca4fc5f9e6cae4(cx, fp.wrapping_add(37376), v130[0], v130[1], v33, v79, v44[0], v44[1]);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b42;
								} else {
									v178 = v151;
									break 'b42;
								}
							}
							v179 = fla((fp as u64).wrapping_add(12544), 368);
							v180 = fla((fp as u64).wrapping_add(24320), 368);
							ib34833f9475a9f3b(cx, fp.wrapping_add(37376), v130[0], v130[1], a0, a1[0], a1[1], v44[0], v44[1], v78[0], v78[1]);
							v182 = fla((fp as u64).wrapping_add(72192), 368);
							cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v130, 368);
							{ let c0: R<4> = splat64(a0 as u64); i6ddc4acf246c580d(cx, fp.wrapping_add(37376), v130[0], v130[1], c0[0], c0[1], c0[2], c0[3], v179[0], v179[1], v179[2], v179[3], v44[0], v44[1], v147[0], v147[1]) };
							v186 = i2d6f0d54302efa84(cx, fp.wrapping_add(37376), v130[0], v130[1], v179[0], v179[1], v179[2], v179[3]);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b59: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b74: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b82: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															'b89: {
																v224 = i9ad449ccec0f51bf(cx, fp.wrapping_add(47104), v213[0], v213[1], a0, v123[0], v123[1], v189[0], v189[1]);
																v225 = cne_r(v224, splat(4294967295u32 as u32));
																v226 = v225;
																v227 = and_r(v213, v226);
																v228 = any(&v227);
																if v228 {
																	v234 = fla((fp as u64).wrapping_add(43776), 80);
																	icf939e100a32448a(cx, fp.wrapping_add(47104), v227[0], v227[1], a0, v224[0], v224[1]);
																	v236 = fla((fp as u64).wrapping_add(55808), 80);
																	cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v227, 80);
																	v238 = { let c0: R<4> = splat64(a0 as u64); ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v227[0], v227[1], c0[0], c0[1], c0[2], c0[3], v123[0], v123[1], v224[0], v224[1], v234[0], v234[1], v234[2], v234[3], v189[0], v189[1]) };
																	v239 = bsl_r(v227, v238, v225);
																	v242 = v239;
																	break 'b89;
																} else {
																	v242 = v225;
																	break 'b89;
																}
															}
															v244 = bsl_r(v213, ceq_r(v242, R([vdupq_n_u32(0); 2])), v211);
															v231 = v244;
															break 'b82;
														} else {
															v231 = v211;
															break 'b82;
														}
													}
													v232 = bsl_r(v207, v231, v116);
													v217 = v232;
													break 'b74;
												} else {
													v217 = v116;
													break 'b74;
												}
											}
											'b92: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v246 = i68bab8595d9cef18(cx, fp.wrapping_add(37376), v221[0], v221[1], a0, a1[0], a1[1], v44[0], v44[1], v78[0], v78[1], v189[0], v189[1]);
													v248 = ceq_r(v246, R([vdupq_n_u32(0); 2]));
													v249 = and_r(v221, v248);
													v250 = orr_r(v219, v249);
													v251 = bic_r(v221, v250);
													v252 = bic_r(v251, v190);
													v253 = any(&v252);
													if v253 {
														'b107: {
															v262 = cne_r(v147, splat(4294967295u32 as u32));
															v263 = v262;
															v264 = and_r(v252, v263);
															v265 = any(&v264);
															if v265 {
																v268 = i0889a8f1ce279e9b(cx, fp.wrapping_add(37376), v264[0], v264[1], a0, v33, v79, v44[0], v44[1], v147[0], v147[1], v78[0], v78[1], v189[0], v189[1], v178[0], v178[1]);
																v270 = bsl_r(v264, ceq_r(v268, R([vdupq_n_u32(0); 2])), v262);
																v273 = v270;
																break 'b107;
															} else {
																v273 = v262;
																break 'b107;
															}
														}
														v274 = v273;
														v275 = and_r(v252, v274);
														v276 = orr_r(v250, v275);
														v277 = bic_r(v252, v276);
														v278 = bic_r(v277, v190);
														v279 = any(&v278);
														if v279 {
															v281 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat((1i64 as i32) as u32); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v278[0], v278[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v189[0], v189[1], c1[0], c1[1], a3, a4[0], a4[1], v191[0], v191[1]) };
															v282 = bsl_r(v278, v281, v191);
															if a2 {
																v285 = bsl_r(v278, v281, v192);
																v286 = orr_r(v190, v278);
																(v256, v257, v258) = (v286, v282, v285);
																break 'b92;
															} else {
																(v256, v257, v258) = (v190, v282, v192);
																break 'b92;
															}
														} else {
															(v256, v257, v258) = (v190, v191, v192);
															break 'b92;
														}
													} else {
														(v256, v257, v258) = (v190, v191, v192);
														break 'b92;
													}
												} else {
													(v256, v257, v258) = (v190, v191, v192);
													break 'b92;
												}
											}
											v259 = bic_r(v203, v256);
											v260 = any(&v259);
											if v260 {
												v289 = i2d6f0d54302efa84(cx, fp.wrapping_add(37376), v259[0], v259[1], v179[0], v179[1], v179[2], v179[3]);
												(v188, v189, v190, v191, v192) = (v259, v289, v256, v257, v258);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v256, v257, v258);
												break 'b59;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b59;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b59;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b85: {
										v293 = cne_r(v147, splat(4294967295u32 as u32));
										v294 = and_r(v198, v293);
										v295 = bic_r(v198, v293);
										v296 = any(&v294);
										if v296 {
											v299 = ia590968434119849(cx, fp.wrapping_add(37376), v294[0], v294[1], a0, a1[0], a1[1], v147[0], v147[1], a2, a3, a4[0], a4[1], v196[0], v196[1]);
											v302 = v299;
											break 'b85;
										} else {
											v302 = splat(v14 as u32);
											break 'b85;
										}
									}
									v304 = bsl_r(v198, bsl_r(v295, v196, v302), v197);
									v305 = orr_r(v195, v198);
									(v87, v88, v89) = (v305, v304, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v307 = a0.wrapping_add(208u64);
					v308 = ib8974d375d7bb127(cx, fp.wrapping_add(37376), v90[0], v90[1], v33, v307, v44[0], v44[1]);
					v310 = cne_r(v308, splat(4294967295u32 as u32));
					v311 = and_r(v90, v310);
					v312 = any(&v311);
					if v312 {
						v315 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v307 as u64) as *const u8, (v315 as u64) as *mut u8, 56);
						v317 = (fp as u64).wrapping_add(37384);
						v318 = (((v317 as u64)) as *const u64).read_unaligned();
						v320 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v308));
						v323 = ldg_u32_o((0u64.wrapping_add((v318 as u64))) as *const u8, ix_on(v311, v320), 1);
						v324 = i737ba284632ba81a(cx, fp.wrapping_add(37376), v311[0], v311[1], v307, v308[0], v308[1]);
						v326 = cge_r(v323, v324);
						v327 = and_r(v311, v326);
						v328 = bsl_r(v327, splat(0u32 as u32), v88);
						v329 = orr_r(v87, v327);
						v330 = bic_r(v311, v329);
						v331 = any(&v330);
						if v331 {
							v340 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v307 as u64) as *const u8, (v340 as u64) as *mut u8, 56);
							v342 = (((v340 as u64)) as *const u64).read_unaligned();
							v343 = (fp as u64).wrapping_add(43040);
							v344 = (((v343 as u64)) as *const u32).read_unaligned();
							v345 = add_r(splat(v344 as u32), v308);
							v349 = ldg_u32_o((0u64.wrapping_add((v342 as u64))) as *const u8, ix_on(v330, v345), 4);
							v350 = i5a732ed55de22a90(cx, fp.wrapping_add(45568), v330[0], v330[1], a0, v349[0], v349[1]);
							(v353, v354, v355, v356, v357) = (v330, v323, v329, v89, v328);
							'l26: loop {
								'b40: {
									v358 = any(&v353);
									if v358 {
										v368 = clt_r(v354, v324);
										v369 = and_r(v353, v368);
										v370 = any(&v369);
										if v370 {
											'b48: {
												v373 = i8dffbca689ed8e5f(cx, fp.wrapping_add(37376), v369[0], v369[1], a0);
												if ((v373 != 0u64)) {
													{ let b = bits(&v369); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v373.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v381 = { let c0: R<4> = splat64(a0 as u64); ib352e076128a17aa(cx, fp.wrapping_add(37376), v369[0], v369[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v350[0], v350[1], v350[2], v350[3], v354[0], v354[1]) };
												v383 = ceq_r(v381, R([vdupq_n_u32(0); 2]));
												v384 = and_r(v369, v383);
												v385 = bic_r(v369, v384);
												v386 = bic_r(v385, v355);
												v387 = any(&v386);
												if v387 {
													v390 = lda_u64(add64(v350, splat64(600u64 as u64)), v386);
													v396 = lda_u32(add64(v350, add64(v390, cat_w(mul_r(splat(4u32 as u32), v354), R([vdupq_n_u32(0); 2])))), v386);
													v397 = { let c0: R<4> = splat64(a0 as u64); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v386[0], v386[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v354[0], v354[1], v396[0], v396[1], a3, a4[0], a4[1], v356[0], v356[1]) };
													v398 = bsl_r(v386, v397, v356);
													if a2 {
														v407 = bsl_r(v386, v397, v357);
														v408 = orr_r(v355, v386);
														(v401, v402, v403) = (v408, v398, v407);
														break 'b62;
													} else {
														(v401, v402, v403) = (v355, v398, v357);
														break 'b62;
													}
												} else {
													(v401, v402, v403) = (v355, v356, v357);
													break 'b62;
												}
											}
											v404 = bic_r(v369, v401);
											v405 = any(&v404);
											if v405 {
												v411 = add_r(v354, splat(1u32 as u32));
												(v353, v354, v355, v356, v357) = (v404, v411, v401, v402, v403);
												continue 'l26;
											} else {
												(v360, v361, v362) = (v401, v402, v403);
												break 'b40;
											}
										} else {
											(v360, v361, v362) = (v355, v356, v357);
											break 'b40;
										}
									} else {
										(v360, v361, v362) = (v355, v356, v357);
										break 'b40;
									}
								}
								v363 = bic_r(v330, v360);
								v364 = bsl_r(v363, v361, v362);
								v365 = orr_r(v360, v363);
								(v334, v335, v336) = (v365, v364, v361);
								break 'b23;
							}
						} else {
							(v334, v335, v336) = (v329, v328, v89);
							break 'b23;
						}
					} else {
						(v334, v335, v336) = (v87, v88, v89);
						break 'b23;
					}
				}
				v337 = bic_r(v90, v334);
				v338 = any(&v337);
				if v338 {
					'b41: {
						v414 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v307 as u64) as *const u8, (v414 as u64) as *mut u8, 56);
						v416 = (fp as u64).wrapping_add(37416);
						v417 = (((v416 as u64)) as *const u32).read_unaligned();
						v418 = (v417 <= 1u32);
						if v418 {
							v426 = v418;
							break 'b41;
						} else {
							v422 = (fp as u64).wrapping_add(37420);
							v423 = (((v422 as u64)) as *const u32).read_unaligned();
							v424 = (v423 == 2u32);
							v426 = v424;
							break 'b41;
						}
					}
					if ((!v426)) {
						v429 = bsl_r(v337, splat(0u32 as u32), v335);
						v63 = v429;
						break 'b5;
					} else {
						if v338 {
							'b63: {
								v432 = mul_r(splat(8u32 as u32), v44);
								v435 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v432, splat(2u32 as u32))));
								v438 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v337, v435), 1);
								v441 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v432, splat(3u32 as u32))));
								v444 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v337, v441), 1);
								v445 = ceq_r(v438, splat(4294967295u32 as u32));
								v446 = v445;
								v447 = bic_r(v337, v446);
								v448 = any(&v447);
								if v448 {
									v451 = fla((fp as u64).wrapping_add(43264), 80);
									icf939e100a32448a(cx, fp.wrapping_add(46592), v447[0], v447[1], a0, v438[0], v438[1]);
									v453 = fla((fp as u64).wrapping_add(55296), 80);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v447, 80);
									v456 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v457 = bsl_r(v447, v456, splat(0u32 as u32));
									v460 = v457;
									break 'b63;
								} else {
									v460 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v461 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v337, v51), 1);
								v465 = cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v461.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v466 = bic_r(v337, v465);
								v468 = bsl_r(v466, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v469 = id6568554ac4a2a3f(cx, fp.wrapping_add(37376), v337[0], v337[1], a0);
								v470 = v468;
								v471 = i31bdfe7465b8748f(cx, fp.wrapping_add(37376), v337[0], v337[1], v307, v470[0], v470[1], v469);
								v472 = sub_r(R([vdupq_n_u32(0); 2]), v470);
								v473 = i31bdfe7465b8748f(cx, fp.wrapping_add(37376), v337[0], v337[1], v307, v472[0], v472[1], v469);
								v475 = ceq_r(v444, splat(4294967295u32 as u32));
								v476 = and_r(v337, v475);
								v477 = any(&v476);
								if v477 {
									v481 = orr_r(v445, ceq_r(v473, R([vdupq_n_u32(0); 2])));
									v482 = and_r(v476, v481);
									v483 = bsl_r(v482, splat(0u32 as u32), v335);
									v484 = orr_r(v334, v482);
									v485 = bic_r(v476, v484);
									v486 = any(&v485);
									if v486 {
										v495 = fla((fp as u64).wrapping_add(12800), 368);
										v496 = fla((fp as u64).wrapping_add(24576), 368);
										i96dfc4286e812e5a(cx, fp.wrapping_add(37376), v485[0], v485[1], a0, v438[0], v438[1]);
										v498 = fla((fp as u64).wrapping_add(55296), 368);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v485, 368);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v485, 368);
										v501 = i2d6f0d54302efa84(cx, fp.wrapping_add(37376), v485[0], v485[1], v495[0], v495[1], v495[2], v495[3]);
										(v504, v505, v506, v507, v508) = (v485, v501, v484, v336, v483);
										'l86: loop {
											'b103: {
												v509 = any(&v504);
												if v509 {
													v519 = cne_r(v505, splat(4294967295u32 as u32));
													v520 = and_r(v504, v519);
													v521 = any(&v520);
													if v521 {
														'b113: {
															v524 = i68bab8595d9cef18(cx, fp.wrapping_add(37376), v520[0], v520[1], a0, a1[0], a1[1], v44[0], v44[1], v438[0], v438[1], v505[0], v505[1]);
															v525 = ceq_r(v524, R([vdupq_n_u32(0); 2]));
															v526 = v525;
															v527 = bic_r(v520, v526);
															v528 = any(&v527);
															if v528 {
																v531 = i6242bd1b90636df7(cx, fp.wrapping_add(37376), v527[0], v527[1], a0, a1[0], a1[1], v44[0], v44[1], v505[0], v505[1], (-1i64 as i32));
																v533 = bsl_r(v527, ceq_r(v531, R([vdupq_n_u32(0); 2])), v525);
																v536 = v533;
																break 'b113;
															} else {
																v536 = v525;
																break 'b113;
															}
														}
														'b125: {
															v537 = v536;
															v538 = and_r(v520, v537);
															v539 = bic_r(v520, v538);
															v540 = bic_r(v539, v506);
															v541 = any(&v540);
															if v541 {
																v543 = { let c0: R<4> = splat64(a0 as u64); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v540[0], v540[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v505[0], v505[1], v472[0], v472[1], a3, a4[0], a4[1], v507[0], v507[1]) };
																v544 = bsl_r(v540, v543, v507);
																if a2 {
																	v553 = bsl_r(v540, v543, v508);
																	v554 = orr_r(v506, v540);
																	(v547, v548, v549) = (v554, v544, v553);
																	break 'b125;
																} else {
																	(v547, v548, v549) = (v506, v544, v508);
																	break 'b125;
																}
															} else {
																(v547, v548, v549) = (v506, v507, v508);
																break 'b125;
															}
														}
														v550 = bic_r(v520, v547);
														v551 = any(&v550);
														if v551 {
															v557 = i2d6f0d54302efa84(cx, fp.wrapping_add(37376), v550[0], v550[1], v495[0], v495[1], v495[2], v495[3]);
															(v504, v505, v506, v507, v508) = (v550, v557, v547, v548, v549);
															continue 'l86;
														} else {
															(v511, v512, v513) = (v547, v548, v549);
															break 'b103;
														}
													} else {
														(v511, v512, v513) = (v506, v507, v508);
														break 'b103;
													}
												} else {
													(v511, v512, v513) = (v506, v507, v508);
													break 'b103;
												}
											}
											v514 = bic_r(v485, v511);
											v515 = bsl_r(v514, v512, v513);
											v516 = orr_r(v511, v514);
											(v489, v490, v491) = (v516, v512, v515);
											break 'b79;
										}
									} else {
										(v489, v490, v491) = (v484, v336, v483);
										break 'b79;
									}
								} else {
									(v489, v490, v491) = (v334, v336, v335);
									break 'b79;
								}
							}
							v492 = bic_r(v337, v489);
							v493 = any(&v492);
							if v493 {
								'b106: {
									v560 = i8dffbca689ed8e5f(cx, fp.wrapping_add(37376), v492[0], v492[1], a0);
									v561 = v471;
									v562 = and_r(v492, v561);
									v563 = bic_r(v492, v561);
									v564 = any(&v562);
									if v564 {
										v567 = bic_r(v562, v475);
										v568 = any(&v567);
										if v568 {
											v574 = fla((fp as u64).wrapping_add(43264), 80);
											icf939e100a32448a(cx, fp.wrapping_add(46592), v567[0], v567[1], a0, v444[0], v444[1]);
											v576 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v567, 80);
											v579 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v580 = bsl_r(v567, v579, splat(0u32 as u32));
											v571 = v580;
											break 'b106;
										} else {
											v571 = splat(0u32 as u32);
											break 'b106;
										}
									} else {
										v571 = splat(v14 as u32);
										break 'b106;
									}
								}
								v572 = bsl_r(v563, v460, v571);
								(v583, v584, v585, v586, v587) = (v492, v460, v489, v490, v491);
								'l110: loop {
									'b122: {
										v588 = any(&v583);
										if v588 {
											v597 = clt_r(v584, v572);
											v598 = and_r(v583, v597);
											v599 = any(&v598);
											if v599 {
												'b132: {
													if ((v560 != 0u64)) {
														{ let b = bits(&v598); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v560.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														break 'b132;
													} else {
														break 'b132;
													}
												}
												'b138: {
													v609 = i9ad449ccec0f51bf(cx, fp.wrapping_add(47104), v598[0], v598[1], a0, v444[0], v444[1], v584[0], v584[1]);
													v610 = cne_r(v609, splat(4294967295u32 as u32));
													v611 = v610;
													v612 = and_r(v598, v611);
													v613 = any(&v612);
													if v613 {
														v615 = fla((fp as u64).wrapping_add(43776), 80);
														icf939e100a32448a(cx, fp.wrapping_add(47104), v612[0], v612[1], a0, v609[0], v609[1]);
														v617 = fla((fp as u64).wrapping_add(55808), 80);
														cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v612, 80);
														v619 = { let c0: R<4> = splat64(a0 as u64); ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v612[0], v612[1], c0[0], c0[1], c0[2], c0[3], v444[0], v444[1], v609[0], v609[1], v615[0], v615[1], v615[2], v615[3], v584[0], v584[1]) };
														v620 = bsl_r(v612, v619, v610);
														v623 = v620;
														break 'b138;
													} else {
														v623 = v610;
														break 'b138;
													}
												}
												'b146: {
													v624 = ceq_r(v623, R([vdupq_n_u32(0); 2]));
													v625 = v624;
													v626 = bic_r(v598, v625);
													v627 = any(&v626);
													if v627 {
														v629 = i68bab8595d9cef18(cx, fp.wrapping_add(37376), v626[0], v626[1], a0, a1[0], a1[1], v44[0], v44[1], v444[0], v444[1], v584[0], v584[1]);
														v631 = bsl_r(v626, ceq_r(v629, R([vdupq_n_u32(0); 2])), v624);
														v634 = v631;
														break 'b146;
													} else {
														v634 = v624;
														break 'b146;
													}
												}
												'b153: {
													v635 = v634;
													v636 = bic_r(v598, v635);
													v637 = any(&v636);
													if v637 {
														v639 = i6242bd1b90636df7(cx, fp.wrapping_add(37376), v636[0], v636[1], a0, a1[0], a1[1], v44[0], v44[1], v584[0], v584[1], (1i64 as i32));
														v641 = bsl_r(v636, ceq_r(v639, R([vdupq_n_u32(0); 2])), v634);
														v644 = v641;
														break 'b153;
													} else {
														v644 = v634;
														break 'b153;
													}
												}
												'b166: {
													v645 = v644;
													v646 = and_r(v598, v645);
													v647 = bic_r(v598, v646);
													v648 = bic_r(v647, v585);
													v649 = any(&v648);
													if v649 {
														v651 = { let c0: R<4> = splat64(a0 as u64); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v648[0], v648[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v584[0], v584[1], v470[0], v470[1], a3, a4[0], a4[1], v586[0], v586[1]) };
														v652 = bsl_r(v648, v651, v586);
														if a2 {
															v661 = bsl_r(v648, v651, v587);
															v662 = orr_r(v585, v648);
															(v655, v656, v657) = (v662, v652, v661);
															break 'b166;
														} else {
															(v655, v656, v657) = (v585, v652, v587);
															break 'b166;
														}
													} else {
														(v655, v656, v657) = (v585, v586, v587);
														break 'b166;
													}
												}
												v658 = bic_r(v598, v655);
												v659 = any(&v658);
												if v659 {
													v665 = add_r(v584, splat(1u32 as u32));
													(v583, v584, v585, v586, v587) = (v658, v665, v655, v656, v657);
													continue 'l110;
												} else {
													(v590, v591, v592) = (v655, v656, v657);
													break 'b122;
												}
											} else {
												(v590, v591, v592) = (v585, v586, v587);
												break 'b122;
											}
										} else {
											(v590, v591, v592) = (v585, v586, v587);
											break 'b122;
										}
									}
									v593 = bic_r(v492, v590);
									v594 = any(&v593);
									if v594 {
										v670 = orr_r(v445, ceq_r(v473, R([vdupq_n_u32(0); 2])));
										v671 = and_r(v593, v670);
										v672 = bsl_r(v671, v591, v592);
										v673 = orr_r(v590, v671);
										v674 = bic_r(v593, v673);
										v675 = any(&v674);
										if v675 {
											(v680, v681) = (v674, v444);
											'l137: loop {
												'b145: {
													v682 = any(&v680);
													if v682 {
														v689 = cne_r(v681, splat(4294967295u32 as u32));
														v692 = and_r(v689, cne_r(v681, v438));
														v693 = and_r(v680, v692);
														v694 = any(&v693);
														if v694 {
															v697 = fla((fp as u64).wrapping_add(13312), 80);
															icf939e100a32448a(cx, fp.wrapping_add(37376), v693[0], v693[1], a0, v681[0], v681[1]);
															v699 = fla((fp as u64).wrapping_add(46080), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v693, 80);
															v702 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v703 = bsl_r(v693, v702, v681);
															v704 = bic_r(v693, v673);
															(v680, v681) = (v704, v703);
															continue 'l137;
														} else {
															break 'b145;
														}
													} else {
														break 'b145;
													}
												}
												'b152: {
													v685 = ceq_r(v681, v438);
													v686 = and_r(v674, v685);
													v687 = any(&v686);
													if v687 {
														v707 = bsl_r(v686, v444, v681);
														(v716, v717, v718, v719, v720, v721) = (v686, v707, splat(v14 as u32), v673, v591, v672);
														'l151: loop {
															'b162: {
																v722 = any(&v716);
																if v722 {
																	v729 = cne_r(v717, v438);
																	v730 = and_r(v716, v729);
																	v731 = any(&v730);
																	if v731 {
																		v734 = fla((fp as u64).wrapping_add(13312), 80);
																		v735 = fla((fp as u64).wrapping_add(15872), 80);
																		icf939e100a32448a(cx, fp.wrapping_add(37376), v730[0], v730[1], a0, v717[0], v717[1]);
																		v737 = fla((fp as u64).wrapping_add(46080), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v730, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v730, 80);
																		v741 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v742 = bsl_r(v730, v741, v718);
																		v743 = ibdef143e38c1715e(cx, fp.wrapping_add(37376), v730[0], v730[1], v734[0], v734[1], v734[2], v734[3]);
																		(v746, v747, v748, v749, v750) = (v730, 0u32, v719, v720, v721);
																		'l167: loop {
																			'b179: {
																				v751 = any(&v746);
																				if v751 {
																					v760 = clt_r(splat(v747 as u32), v743);
																					v761 = and_r(v746, v760);
																					v762 = any(&v761);
																					if v762 {
																						'b185: {
																							if ((v560 != 0u64)) {
																								{ let b = bits(&v761); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v560.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																								break 'b185;
																							} else {
																								break 'b185;
																							}
																						}
																						'b193: {
																							v772 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v747 as u32); i7ab0012f2c21e408(cx, fp.wrapping_add(37376), v761[0], v761[1], c0[0], c0[1], c0[2], c0[3], v734[0], v734[1], v734[2], v734[3], c1[0], c1[1]) };
																							v773 = ceq_r(v772, splat(4294967295u32 as u32));
																							v775 = orr_r(v773, cge_r(v772, v460));
																							v776 = v775;
																							v777 = bic_r(v761, v776);
																							v778 = any(&v777);
																							if v778 {
																								'b196: {
																									v780 = i9ad449ccec0f51bf(cx, fp.wrapping_add(47104), v777[0], v777[1], a0, v742[0], v742[1], v772[0], v772[1]);
																									v781 = cne_r(v780, splat(4294967295u32 as u32));
																									v782 = v781;
																									v783 = and_r(v777, v782);
																									v784 = any(&v783);
																									if v784 {
																										v792 = fla((fp as u64).wrapping_add(43776), 80);
																										icf939e100a32448a(cx, fp.wrapping_add(47104), v783[0], v783[1], a0, v780[0], v780[1]);
																										v794 = fla((fp as u64).wrapping_add(55808), 80);
																										cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v783, 80);
																										v796 = { let c0: R<4> = splat64(a0 as u64); ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v783[0], v783[1], c0[0], c0[1], c0[2], c0[3], v742[0], v742[1], v780[0], v780[1], v792[0], v792[1], v792[2], v792[3], v772[0], v772[1]) };
																										v797 = bsl_r(v783, v796, v781);
																										v800 = v797;
																										break 'b196;
																									} else {
																										v800 = v781;
																										break 'b196;
																									}
																								}
																								v802 = bsl_r(v777, ceq_r(v800, R([vdupq_n_u32(0); 2])), v775);
																								v787 = v802;
																								break 'b193;
																							} else {
																								v787 = v775;
																								break 'b193;
																							}
																						}
																						'b202: {
																							v788 = v787;
																							v789 = bic_r(v761, v788);
																							v790 = any(&v789);
																							if v790 {
																								v804 = i68bab8595d9cef18(cx, fp.wrapping_add(37376), v789[0], v789[1], a0, a1[0], a1[1], v44[0], v44[1], v438[0], v438[1], v772[0], v772[1]);
																								v806 = bsl_r(v789, ceq_r(v804, R([vdupq_n_u32(0); 2])), v787);
																								v809 = v806;
																								break 'b202;
																							} else {
																								v809 = v787;
																								break 'b202;
																							}
																						}
																						'b209: {
																							v810 = v809;
																							v811 = bic_r(v761, v810);
																							v812 = any(&v811);
																							if v812 {
																								v814 = i6242bd1b90636df7(cx, fp.wrapping_add(37376), v811[0], v811[1], a0, a1[0], a1[1], v44[0], v44[1], v772[0], v772[1], (-1i64 as i32));
																								v816 = bsl_r(v811, ceq_r(v814, R([vdupq_n_u32(0); 2])), v809);
																								v819 = v816;
																								break 'b209;
																							} else {
																								v819 = v809;
																								break 'b209;
																							}
																						}
																						'b217: {
																							v820 = v819;
																							v821 = and_r(v761, v820);
																							v822 = bic_r(v761, v821);
																							v823 = bic_r(v822, v748);
																							v824 = any(&v823);
																							if v824 {
																								v826 = { let c0: R<4> = splat64(a0 as u64); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v823[0], v823[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v772[0], v772[1], v472[0], v472[1], a3, a4[0], a4[1], v749[0], v749[1]) };
																								v827 = bsl_r(v823, v826, v749);
																								if a2 {
																									v836 = bsl_r(v823, v826, v750);
																									v837 = orr_r(v748, v823);
																									(v830, v831, v832) = (v837, v827, v836);
																									break 'b217;
																								} else {
																									(v830, v831, v832) = (v748, v827, v750);
																									break 'b217;
																								}
																							} else {
																								(v830, v831, v832) = (v748, v749, v750);
																								break 'b217;
																							}
																						}
																						v833 = bic_r(v761, v830);
																						v834 = any(&v833);
																						if v834 {
																							v840 = v747.wrapping_add(1u32);
																							(v746, v747, v748, v749, v750) = (v833, v840, v830, v831, v832);
																							continue 'l167;
																						} else {
																							(v753, v754, v755) = (v830, v831, v832);
																							break 'b179;
																						}
																					} else {
																						(v753, v754, v755) = (v748, v749, v750);
																						break 'b179;
																					}
																				} else {
																					(v753, v754, v755) = (v748, v749, v750);
																					break 'b179;
																				}
																			}
																			v756 = bic_r(v730, v753);
																			v757 = bsl_r(v756, v742, v717);
																			(v716, v717, v718, v719, v720, v721) = (v756, v757, v742, v753, v754, v755);
																			continue 'l151;
																		}
																	} else {
																		break 'b162;
																	}
																} else {
																	break 'b162;
																}
															}
															v724 = bic_r(v686, v719);
															v725 = bsl_r(v724, v720, v721);
															v726 = orr_r(v719, v724);
															(v710, v711, v712) = (v726, v720, v725);
															break 'b152;
														}
													} else {
														(v710, v711, v712) = (v673, v591, v672);
														break 'b152;
													}
												}
												v713 = bic_r(v674, v710);
												v714 = any(&v713);
												if v714 {
													(v845, v846, v847, v848, v849) = (v713, 0u32, v710, v711, v712);
													'l163: loop {
														'b176: {
															v850 = any(&v845);
															if v850 {
																v859 = clt_r(splat(v846 as u32), v460);
																v860 = and_r(v845, v859);
																v861 = any(&v860);
																if v861 {
																	'b184: {
																		if ((v560 != 0u64)) {
																			{ let b = bits(&v860); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v560.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																			break 'b184;
																		} else {
																			break 'b184;
																		}
																	}
																	'b190: {
																		v871 = { let c0: R<2> = splat(v846 as u32); i9ad449ccec0f51bf(cx, fp.wrapping_add(47104), v860[0], v860[1], a0, v438[0], v438[1], c0[0], c0[1]) };
																		v872 = cne_r(v871, splat(4294967295u32 as u32));
																		v873 = v872;
																		v874 = and_r(v860, v873);
																		v875 = any(&v874);
																		if v875 {
																			v877 = fla((fp as u64).wrapping_add(43776), 80);
																			icf939e100a32448a(cx, fp.wrapping_add(47104), v874[0], v874[1], a0, v871[0], v871[1]);
																			v879 = fla((fp as u64).wrapping_add(55808), 80);
																			cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v874, 80);
																			v881 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v846 as u32); ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v874[0], v874[1], c0[0], c0[1], c0[2], c0[3], v438[0], v438[1], v871[0], v871[1], v877[0], v877[1], v877[2], v877[3], c1[0], c1[1]) };
																			v882 = bsl_r(v874, v881, v872);
																			v885 = v882;
																			break 'b190;
																		} else {
																			v885 = v872;
																			break 'b190;
																		}
																	}
																	'b201: {
																		v886 = ceq_r(v885, R([vdupq_n_u32(0); 2]));
																		v887 = v886;
																		v888 = bic_r(v860, v887);
																		v889 = any(&v888);
																		if v889 {
																			'b203: {
																				v891 = { let c0: R<2> = splat(v846 as u32); i9ad449ccec0f51bf(cx, fp.wrapping_add(47104), v888[0], v888[1], a0, v444[0], v444[1], c0[0], c0[1]) };
																				v892 = cne_r(v891, splat(4294967295u32 as u32));
																				v893 = v892;
																				v894 = and_r(v888, v893);
																				v895 = any(&v894);
																				if v895 {
																					v903 = fla((fp as u64).wrapping_add(43776), 80);
																					icf939e100a32448a(cx, fp.wrapping_add(47104), v894[0], v894[1], a0, v891[0], v891[1]);
																					v905 = fla((fp as u64).wrapping_add(55808), 80);
																					cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v894, 80);
																					v907 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v846 as u32); ia1f2a63c09be53da(cx, fp.wrapping_add(47104), v894[0], v894[1], c0[0], c0[1], c0[2], c0[3], v444[0], v444[1], v891[0], v891[1], v903[0], v903[1], v903[2], v903[3], c1[0], c1[1]) };
																					v908 = bsl_r(v894, v907, v892);
																					v911 = v908;
																					break 'b203;
																				} else {
																					v911 = v892;
																					break 'b203;
																				}
																			}
																			v912 = bsl_r(v888, v911, v886);
																			v898 = v912;
																			break 'b201;
																		} else {
																			v898 = v886;
																			break 'b201;
																		}
																	}
																	'b208: {
																		v899 = v898;
																		v900 = bic_r(v860, v899);
																		v901 = any(&v900);
																		if v901 {
																			v914 = i128a2fe8e843d093(cx, fp.wrapping_add(37376), v900[0], v900[1], a0, a1[0], a1[1], v44[0], v44[1], v438[0], v438[1], v846);
																			v916 = bsl_r(v900, ceq_r(v914, R([vdupq_n_u32(0); 2])), v898);
																			v919 = v916;
																			break 'b208;
																		} else {
																			v919 = v898;
																			break 'b208;
																		}
																	}
																	'b214: {
																		v920 = v919;
																		v921 = bic_r(v860, v920);
																		v922 = any(&v921);
																		if v922 {
																			v924 = i4dbc23411e7e2b4f(cx, fp.wrapping_add(37376), v921[0], v921[1], a0, a1[0], a1[1], v44[0], v44[1], v846, (-1i64 as i32));
																			v926 = bsl_r(v921, ceq_r(v924, R([vdupq_n_u32(0); 2])), v919);
																			v929 = v926;
																			break 'b214;
																		} else {
																			v929 = v919;
																			break 'b214;
																		}
																	}
																	'b224: {
																		v930 = v929;
																		v931 = and_r(v860, v930);
																		v932 = bic_r(v860, v931);
																		v933 = bic_r(v932, v847);
																		v934 = any(&v933);
																		if v934 {
																			v936 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v846 as u32); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v933[0], v933[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], c1[0], c1[1], v472[0], v472[1], a3, a4[0], a4[1], v848[0], v848[1]) };
																			v937 = bsl_r(v933, v936, v848);
																			if a2 {
																				v946 = bsl_r(v933, v936, v849);
																				v947 = orr_r(v847, v933);
																				(v940, v941, v942) = (v947, v937, v946);
																				break 'b224;
																			} else {
																				(v940, v941, v942) = (v847, v937, v849);
																				break 'b224;
																			}
																		} else {
																			(v940, v941, v942) = (v847, v848, v849);
																			break 'b224;
																		}
																	}
																	v943 = bic_r(v860, v940);
																	v944 = any(&v943);
																	if v944 {
																		v950 = v846.wrapping_add(1u32);
																		(v845, v846, v847, v848, v849) = (v943, v950, v940, v941, v942);
																		continue 'l163;
																	} else {
																		(v852, v853, v854) = (v940, v941, v942);
																		break 'b176;
																	}
																} else {
																	(v852, v853, v854) = (v847, v848, v849);
																	break 'b176;
																}
															} else {
																(v852, v853, v854) = (v847, v848, v849);
																break 'b176;
															}
														}
														v855 = bic_r(v713, v852);
														v856 = bsl_r(v855, v853, v854);
														v63 = v856;
														break 'b5;
													}
												} else {
													v63 = v712;
													break 'b5;
												}
											}
										} else {
											v63 = v672;
											break 'b5;
										}
									} else {
										v63 = v592;
										break 'b5;
									}
								}
							} else {
								v63 = v491;
								break 'b5;
							}
						} else {
							v63 = v335;
							break 'b5;
						}
					}
				} else {
					v63 = v335;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `wv_run_key`, called.
pub(super) unsafe extern "C" fn i289c0dbe32dcd759(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: u32;
	v1 = k;
	v11 = add64(a0, splat64(176u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = i0ef3aa13171e07c3(cx, fp.wrapping_add(11264), v1[0], v1[1], v12[0], v12[1], v12[2], v12[3], a1[0], a1[1]);
	(v15, v16, v17) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = lda_u64(v11, v15);
				v26 = lda_u32(add64(v22, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v29 = and_r(clt_r(splat(v16 as u32), v26), v17);
				v30 = and_r(v15, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v37 = cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v38 = and_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = { let c0: R<2> = splat(v16 as u32); i6df3337434839141(cx, fp.wrapping_add(11264), v38[0], v38[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], c0[0], c0[1]) };
							v47 = { let c0: R<2> = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v16))) as u32)); ic5d03b6de99b875d(cx, fp.wrapping_add(11264), v38[0], v38[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1]) };
							v49 = bsl_r(v38, eq64(v42, v47), v17);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v17;
							break 'b9;
						}
					}
					if v31 {
						v54 = v16.wrapping_add(1u32);
						(v15, v16, v17) = (v30, v54, v52);
						continue 'l1;
					} else {
						v20 = v52;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `wv_index`, called.
pub(super) unsafe extern "C" fn i28aeab2be4f23bf8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i6848b2208a78039e(cx, fp.wrapping_add(3072), v1[0], v1[1], v11, v12, v13, a1[0], a1[1]);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = idf5647fe7b3ed92d(cx, fp.wrapping_add(2048), v34[0], v34[1], a0, v17[0], v17[1]);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i8418cb70d14d70d3(cx, fp.wrapping_add(2048), v34[0], v34[1], a0, a1[0], a1[1], v17[0], v17[1]);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `text_utf8`, called.
pub(super) unsafe extern "C" fn i290cc3e9230d4ae8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v12: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words2(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v44, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v71, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v97, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `consolidate_places_items`'s chunk of every lane.
pub(super) unsafe fn i291738a60657aa6f(cx: Cx) {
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
	ia4f61a51b4c7455b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `square_map`'s chunk of every lane.
pub(super) unsafe fn i29315657feaca3e8(cx: Cx) {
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
	i795d17ffb53c56a6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn i295c02ac955b880b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = { let c0: R<2> = add_r(v101, splat(40u32 as u32)); i01cb46412d3f191d(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, c0[0], c0[1], v108[0], v108[1], a3[0], a3[1]) };
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i19a1a1ee4ec9dbc9(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, a1.wrapping_add(40u32), v31[0], v31[1], a3[0], a3[1]);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `probe_none`, called.
pub(super) unsafe extern "C" fn i297acb71bf87cbcb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	v2 = k;
	v29 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v31 = (fp as u64).wrapping_add(17920);
	v32 = v31.wrapping_add(0u64);
	v33 = v29.wrapping_add(0u64);
	core::ptr::copy((v33 as u64) as *const u8, (v32 as u64) as *mut u8, 176);
	(((v31.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(264u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v31.wrapping_add(272u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v31.wrapping_add(280u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(288u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(296u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(300u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v31.wrapping_add(304u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v31.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v31.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v31.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(2u32);
	(((v31.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v31.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v31.wrapping_add(360u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	return ;
}

/// `sk_label_add`, called.
pub(super) unsafe extern "C" fn i297f2311c9fba0d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v6: R<2>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v101: R<2>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i72310b1a7cc462c5(cx, fp.wrapping_add(2048), v26[0], v26[1], a0, a1[0], a1[1], a1[2], a1[3]);
					v42 = ldg_u64_o((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					idc9c8c7917124dfa(cx, fp.wrapping_add(2048), v50[0], v50[1], a0);
					v54 = i72310b1a7cc462c5(cx, fp.wrapping_add(2048), v50[0], v50[1], a0, a1[0], a1[1], a1[2], a1[3]);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words2(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words2(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words2(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `killed_above`, called.
pub(super) unsafe extern "C" fn i2996ab6adbdd1782(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v23: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: R<4>;
	let mut v49: u64;
	let mut v50: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u32;
	'b4: {
		v2 = k;
		v13 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v14 = ife8bd087dbbf893f(cx, fp.wrapping_add(2048), v2[0], v2[1], v13[0], v13[1], v13[2], v13[3], a3[0], a3[1]);
		v16 = ceq_r(v14, R([vdupq_n_u32(0); 2]));
		v17 = and_r(v2, v16);
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(v25, v26, v27, v28) = (v18, 0u32, splat(if true { u32::MAX } else { 0 }), v17);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v37 = clt_r(splat(v26 as u32), a1);
						v38 = and_r(v25, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v44 = a0.wrapping_add((((v26 as u64)).wrapping_mul(80u64)));
								v45 = (fp as u64).wrapping_add(2048);
								core::ptr::copy((v44 as u64) as *const u8, (v45 as u64) as *mut u8, 80);
								v47 = fla((fp as u64).wrapping_add(4608), 80);
								cpy(at((fp as u64).wrapping_add(4608), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), a1, 80), &v38, 80);
								v49 = (fp as u64).wrapping_add(2112);
								v50 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
								if v50 {
									v53 = { let c0: R<4> = splat64(v45 as u64); i30e80a45bac82509(cx, fp.wrapping_add(8192), v38[0], v38[1], c0[0], c0[1], c0[2], c0[3], v47[0], v47[1], v47[2], v47[3], a3[0], a3[1]) };
									v55 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v53.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v60 = v55;
									break 'b12;
								} else {
									v57 = ib6a7d2f54ad14742(cx, fp.wrapping_add(8192), v38[0], v38[1], v45, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
									v58 = and_r(v57, splat(1));
									v60 = v58;
									break 'b12;
								}
							}
							v62 = cne_r(v60, R([vdupq_n_u32(0); 2]));
							v63 = and_r(v38, v62);
							v64 = bsl_r(v63, splat(if true { u32::MAX } else { 0 }), v27);
							v65 = orr_r(v28, v63);
							v66 = bic_r(v38, v65);
							v67 = any(&v66);
							if v67 {
								v69 = v26.wrapping_add(1u32);
								(v25, v26, v27, v28) = (v66, v69, v64, v65);
								continue 'l3;
							} else {
								(v31, v32) = (v65, v64);
								break 'b9;
							}
						} else {
							(v31, v32) = (v28, v27);
							break 'b9;
						}
					} else {
						(v31, v32) = (v28, v27);
						break 'b9;
					}
				}
				v33 = bic_r(v18, v31);
				v34 = bsl_r(v33, splat(if false { u32::MAX } else { 0 }), v32);
				v23 = v34;
				break 'b4;
			}
		} else {
			v23 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v23;
}

/// `ord_a1`, called.
pub(super) unsafe extern "C" fn i29a55562084e16d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `consolidate_enc`'s chunk of every lane.
pub(super) unsafe fn i29e25a7580b05d60(cx: Cx) {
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
	i4945bc58d3f16868(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `merge_places_inner`, called.
pub(super) unsafe extern "C" fn i29f1feae791dfb52(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v214: R<4>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(128000), v6[0], v6[1]);
	v59 = (fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(128000), v6[0], v6[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(128000), v6[0], v6[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = fla((fp as u64).wrapping_add(26880), 216);
					i1feb2da086cea5a7(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v70, v73, false);
					v111 = fla((fp as u64).wrapping_add(147968), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(147968), &v105, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v105, 216);
					v115 = ld_u64(((fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = ie1a04c412fb097b9(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v120);
					v122 = fla((fp as u64).wrapping_add(35840), 64);
					i2ce91dbc5485a937(cx, fp.wrapping_add(128000), v105[0], v105[1], v121, v117[0], v117[1]);
					v124 = fla((fp as u64).wrapping_add(131072), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(131072), &v105, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v105, 64);
					v128 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = ie1a04c412fb097b9(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v129);
					v131 = fla((fp as u64).wrapping_add(38144), 104);
					v133 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = ie1a04c412fb097b9(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v133);
					v135 = fla((fp as u64).wrapping_add(128000), 64);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v137 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v139 = lda_u32_o(add64(v137, splat64(4u64 as u64)), v105);
					v140 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v134 as u64); i3eb6b9a96c79df94(cx, fp.wrapping_add(128000), v105[0], v105[1], c0[0], c0[1], c0[2], c0[3], v108[0], v108[1], v108[2], v108[3], v139[0], v139[1]) };
					v142 = fla((fp as u64).wrapping_add(154112), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(154112), &v105, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v105, 104);
					v146 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v148 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v150 = lda_u32_o(add64(v128, splat64(36u64 as u64)), v105);
					v152 = cne_r(v150, splat(0u32 as u32));
					v153 = bic_r(v105, v152);
					v154 = bsl_r(v153, v146, v148);
					v155 = i0a29032f14c1f890(cx, fp.wrapping_add(128000), v105[0], v105[1], v115[0], v115[1], v115[2], v115[3]);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v157 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v159 = lda_u32_o(add64(v157, splat64(4u64 as u64)), v105);
					v162 = clt_r(v96, mul_r(v155, v159));
					v163 = and_r(v105, v162);
					v164 = any(&v163);
					if v164 {
						v167 = fla((fp as u64).wrapping_add(45056), 480);
						{ let c0: R<4> = splat64(v130 as u64); i96f6b10470755b5d(cx, fp.wrapping_add(128000), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
						v169 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(165376), &v163, 480);
						{ let c0: R<4> = splat64(v130 as u64); i34ba32b1de020af6(cx, fp.wrapping_add(128000), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v167[0], v167[1], v167[2], v167[3], v96[0], v96[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v175 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v177 = lda_u32_o(add64(v175, splat64(0u64 as u64)), v105);
					v179 = clt_r(v96, v177);
					v180 = and_r(v105, v179);
					v181 = any(&v180);
					if v181 {
						{ let c0: R<4> = splat64(v130 as u64); i7ee3f2bb6cbf91c5(cx, fp.wrapping_add(128000), v180[0], v180[1], v108[0], v108[1], v108[2], v108[3], v118[0], v118[1], v118[2], v118[3], c0[0], c0[1], c0[2], c0[3], v96[0], v96[1]) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v186 = fla((fp as u64).wrapping_add(60416), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
					v188 = fla((fp as u64).wrapping_add(143872), 216);
					cpyb((fp as u64).wrapping_add(60416), (fp as u64).wrapping_add(143872), &v105, 216);
					v190 = ld_u32(((fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
					v191 = fla((fp as u64).wrapping_add(67328), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
					cpyb((fp as u64).wrapping_add(67328), (fp as u64).wrapping_add(143872), &v105, 216);
					v195 = ld_u32(((fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v196 = add_r(v190, v195);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v198 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v200 = lda_u32_o(add64(v198, splat64(4u64 as u64)), v105);
					v203 = clt_r(v96, mul_r(v196, v200));
					v204 = and_r(v105, v203);
					v205 = any(&v204);
					if v205 {
						v207 = fla((fp as u64).wrapping_add(74240), 480);
						{ let c0: R<4> = splat64(v130 as u64); i96f6b10470755b5d(cx, fp.wrapping_add(128000), v204[0], v204[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
						v209 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(74240), (fp as u64).wrapping_add(165376), &v204, 480);
						{ let c0: R<4> = splat64(v130 as u64); idfa18cfd0d9aed3d(cx, fp.wrapping_add(128000), v204[0], v204[1], c0[0], c0[1], c0[2], c0[3], v131[0], v131[1], v131[2], v131[3], v207[0], v207[1], v207[2], v207[3], v154[0], v154[1], v96[0], v96[1]) };
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v214 = fla((fp as u64).wrapping_add(89600), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
				cpyb((fp as u64).wrapping_add(89600), (fp as u64).wrapping_add(143872), &v105, 216);
				v217 = ld_u32(((fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
				v218 = fla((fp as u64).wrapping_add(96512), 480);
				{ let c0: R<4> = splat64(v130 as u64); i96f6b10470755b5d(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
				v220 = fla((fp as u64).wrapping_add(165376), 480);
				cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(165376), &v105, 480);
				v223 = ld_u32(((fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v227 = clt_r(v96, mul_r(v217, add_r(v223, splat(1u32 as u32))));
				v228 = and_r(v105, v227);
				v229 = any(&v228);
				if v229 {
					v231 = fla((fp as u64).wrapping_add(111872), 480);
					{ let c0: R<4> = splat64(v130 as u64); i96f6b10470755b5d(cx, fp.wrapping_add(128000), v228[0], v228[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
					cpyb((fp as u64).wrapping_add(111872), (fp as u64).wrapping_add(165376), &v228, 480);
					{ let c0: R<4> = splat64(v130 as u64); ia520889b8eda2bcc(cx, fp.wrapping_add(128000), v228[0], v228[1], c0[0], c0[1], c0[2], c0[3], v131[0], v131[1], v131[2], v131[3], v231[0], v231[1], v231[2], v231[3], v154[0], v154[1], v96[0], v96[1]) };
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

/// `clif_f17_number`, called.
pub(super) unsafe extern "C" fn i2a22f6b47aae61e9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v38: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = ia8e0026196548ce1(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v38 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = ibdfec9902d14ba94(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, 0u32, a3);
			v36 = v34.wrapping_add(v35);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `wv_put`, called.
pub(super) unsafe extern "C" fn i2a47b25f05f615a4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6_0: uint32x4_t, a6_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v63: R<2>;
	let mut v54: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v63, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v77, 1, v2, a6);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_end_of`, called.
pub(super) unsafe extern "C" fn i2a71b28cd5f9b4cc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i3584577ad398e280(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v22 = i6b198edce0723fe2(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], v21[0], v21[1]);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i1113422de37b3817(cx, fp.wrapping_add(0), v0[0], v0[1], v5, v9, v14, a3[0], a3[1]);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}


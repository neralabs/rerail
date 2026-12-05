//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `text_unicode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i834651eda93b4faf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: u32;
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v48: bool;
	let mut v44: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v76: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	'b4: {
		v1 = k;
		v4 = 0u32;
		v6 = R([vdupq_n_u32(0); 1]);
		v20 = lda_u32(a1, v1);
		v21 = add64(a0, splat64(12u64 as u64));
		v22 = lda_u32(v21, v1);
		v23 = clt_r(v20, v22);
		v24 = v23;
		v25 = and_r(v1, v24);
		v26 = lda_u64(a0, v25);
		v29 = lda_u8(add64(v26, cat_w(v20, R([vdupq_n_u32(0); 1]))), v25);
		v33 = and_r(v23, ceq_r(v29, splat((123i64 as i32) as u32)));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v33);
		v36 = any(&v34);
		if v36 {
			v38 = add_r(v20, splat(1u32 as u32));
			(v46, v47) = (v34, v38);
			'l3: loop {
				'b11: {
					v48 = any(&v46);
					if v48 {
						v57 = lda_u32(v21, v46);
						v58 = clt_r(v47, v57);
						v59 = v58;
						v60 = and_r(v46, v59);
						v61 = lda_u64(a0, v60);
						v64 = lda_u8(add64(v61, cat_w(v47, R([vdupq_n_u32(0); 1]))), v60);
						v68 = and_r(v58, cne_r(v64, splat((125i64 as i32) as u32)));
						v69 = and_r(v46, v68);
						v70 = any(&v69);
						if v70 {
							if v70 {
								v76 = bsl_r(v69, add_r(v47, splat(1u32 as u32)), v47);
								(v46, v47) = (v69, v76);
								continue 'l3;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v50 = lda_u32(v21, v34);
				v52 = clt_r(v47, v50);
				v53 = bic_r(v34, v52);
				v55 = bsl_r(v53, v47, add_r(v47, splat(1u32 as u32)));
				(v41, v42, v43) = (v38, v55, v47);
				break 'b4;
			}
		} else {
			(v41, v42, v43) = (splat(v4 as u32), splat(v4 as u32), splat(v4 as u32));
			break 'b4;
		}
	}
	'b12: {
		v44 = any(&v35);
		if v44 {
			v79 = bsl_r(v35, v20, v41);
			v80 = lda_u64(a0, v35);
			v81 = lda_u32(v21, v35);
			v82 = idc19905bfd340039(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v35, v80, v20, v81, 4u32);
			v83 = bsl_r(v35, v82, v42);
			v84 = bsl_r(v35, v82, v43);
			v86 = ceq_r(v84, splat(4294967295u32 as u32));
			v87 = and_r(v35, v86);
			(v90, v91, v92, v93, v94) = (v87, v79, v84, v83, 4294967295u32);
			break 'b12;
		} else {
			(v90, v91, v92, v93, v94) = (v6, v41, v43, v42, v4);
			break 'b12;
		}
	}
	'b19: {
		v95 = bic_r(v1, v90);
		v96 = any(&v95);
		if v96 {
			v98 = lda_u64(a0, v95);
			v99 = i42fc00e0725d1982(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v95, v98, v91, v92);
			sta_u32(a1, v95, v93);
			v102 = ceq_r(v99, splat(4294967295u32 as u32));
			v103 = and_r(v95, v102);
			v104 = bsl_r(v103, splat(4294967295u32 as u32), splat(v94 as u32));
			v105 = orr_r(v90, v103);
			v106 = bic_r(v95, v105);
			v107 = any(&v106);
			if v107 {
				'b24: {
					v112 = cge_r(v99, splat(55296u32 as u32));
					v114 = and_r(v112, clt_r(v99, splat(56320u32 as u32)));
					v115 = v114;
					v116 = and_r(v106, v115);
					v117 = add_r(v93, splat(1u32 as u32));
					v118 = lda_u32(v21, v116);
					v120 = and_r(v114, clt_r(v117, v118));
					v121 = v120;
					v122 = and_r(v106, v121);
					v123 = lda_u64(a0, v122);
					v126 = lda_u8(add64(v123, cat_w(v93, R([vdupq_n_u32(0); 1]))), v122);
					v129 = and_r(v120, ceq_r(v126, splat((92i64 as i32) as u32)));
					v130 = v129;
					v131 = and_r(v106, v130);
					v132 = lda_u64(a0, v131);
					v135 = lda_u8(add64(v132, cat_w(v117, R([vdupq_n_u32(0); 1]))), v131);
					v139 = and_r(v129, ceq_r(v135, splat((117i64 as i32) as u32)));
					v140 = and_r(v106, v139);
					v141 = any(&v140);
					if v141 {
						'b25: {
							v144 = lda_u64(a0, v140);
							v145 = add_r(v93, splat(2u32 as u32));
							v146 = lda_u32(v21, v140);
							v147 = idc19905bfd340039(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v140, v144, v145, v146, 4u32);
							v149 = ceq_r(v147, splat(4294967295u32 as u32));
							v150 = bic_r(v140, v149);
							v151 = any(&v150);
							if v151 {
								v159 = lda_u64(a0, v150);
								v160 = i42fc00e0725d1982(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v150, v159, v145, v147);
								v161 = bsl_r(v150, v160, splat(4294967295u32 as u32));
								v164 = v161;
								break 'b25;
							} else {
								v164 = splat(4294967295u32 as u32);
								break 'b25;
							}
						}
						v165 = cge_r(v164, splat(56320u32 as u32));
						v168 = and_r(v165, clt_r(v164, splat(57344u32 as u32)));
						v169 = and_r(v140, v168);
						v170 = any(&v169);
						if v170 {
							sta_u32(a1, v169, v147);
							v175 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v99, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
							v178 = bsl_r(v169, add_r(v175, sub_r(v164, splat(56320u32 as u32))), v104);
							v179 = orr_r(v105, v169);
							(v154, v155) = (v179, v178);
							break 'b24;
						} else {
							(v154, v155) = (v105, v104);
							break 'b24;
						}
					} else {
						(v154, v155) = (v105, v104);
						break 'b24;
					}
				}
				v156 = bic_r(v106, v154);
				v157 = any(&v156);
				if v157 {
					v182 = clt_r(v99, splat(55296u32 as u32));
					v183 = cge_r(v99, splat(57344u32 as u32));
					v187 = orr_r(v182, and_r(v183, cle_r(v99, splat(1114111u32 as u32))));
					v188 = bic_r(v156, v187);
					v190 = bsl_r(v156, bsl_r(v188, splat(4294967295u32 as u32), v99), v155);
					v110 = v190;
					break 'b19;
				} else {
					v110 = v155;
					break 'b19;
				}
			} else {
				v110 = v104;
				break 'b19;
			}
		} else {
			v110 = splat(v94 as u32);
			break 'b19;
		}
	}
	return v110;
}

/// `blk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i834c34a4ef6d9443(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<2>;
	let mut v131: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v135: u32;
	let mut v137: u64;
	let mut v140: u64;
	let mut v141: bool;
	let mut v143: u32;
	let mut v156: R<2>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v160: u32;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: bool;
	let mut v168: u32;
	let mut v181: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v193: u32;
	let mut v206: R<2>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: u32;
	let mut v231: R<2>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: bool;
	let mut v243: u32;
	let mut v256: R<2>;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: u32;
	let mut v281: R<2>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v285: u32;
	let mut v287: u64;
	let mut v290: u64;
	let mut v291: bool;
	let mut v293: u32;
	let mut v306: R<2>;
	let mut v298: u64;
	let mut v299: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v315: u64;
	let mut v316: bool;
	let mut v318: u32;
	let mut v331: R<2>;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<2>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v343: u32;
	let mut v356: R<2>;
	let mut v348: u64;
	let mut v349: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<2>;
	let mut v360: u32;
	let mut v362: u64;
	let mut v365: u64;
	let mut v366: bool;
	let mut v368: u32;
	let mut v381: R<2>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v382: R<2>;
	let mut v385: u32;
	let mut v387: u64;
	let mut v390: u64;
	let mut v391: bool;
	let mut v393: u32;
	let mut v406: R<2>;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v407: R<2>;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: bool;
	let mut v418: u32;
	let mut v431: R<2>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v432: R<2>;
	let mut v435: u32;
	let mut v437: u64;
	let mut v440: u64;
	let mut v441: bool;
	let mut v443: u32;
	let mut v456: R<2>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v460: u32;
	let mut v462: u64;
	let mut v465: u64;
	let mut v466: bool;
	let mut v468: u32;
	let mut v481: R<2>;
	let mut v473: u64;
	let mut v474: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v482: R<2>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: u64;
	let mut v491: bool;
	let mut v493: u32;
	let mut v506: R<2>;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v507: R<2>;
	let mut v510: u32;
	let mut v512: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: u32;
	let mut v531: R<2>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v532: R<2>;
	let mut v535: u32;
	let mut v537: u64;
	let mut v540: u64;
	let mut v541: bool;
	let mut v543: u32;
	let mut v556: R<2>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v557: R<2>;
	let mut v560: u32;
	let mut v562: u64;
	let mut v565: u64;
	let mut v566: bool;
	let mut v568: u32;
	let mut v581: R<2>;
	let mut v574: u32;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v582: R<2>;
	let mut v585: u32;
	let mut v587: u64;
	let mut v590: u64;
	let mut v591: bool;
	let mut v593: R<2>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = (((a0 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v91 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v48, a1);
		v93 = lda_u64(add64(v91, splat64(16u64 as u64)), v21);
		v94 = v50.wrapping_add(0u64);
		v95 = (((v94 as u64)) as *const u32).read_unaligned();
		v97 = lo::<1, 2>(shr64(v93, (32u64 as u32) % 64));
		v99 = ceq_r(splat(v95 as u32), v97);
		v100 = and_r(v21, v99);
		v101 = bic_r(v21, v99);
		v102 = any(&v100);
		if v102 {
			v105 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v107 = v52.wrapping_sub(((v105 as u64)));
			v110 = v107;
			break 'b3;
		} else {
			v110 = v29;
			break 'b3;
		}
	}
	'b8: {
		v111 = any(&v101);
		if v111 {
			'b9: {
				v113 = (((v94 as u64)) as *const u32).read_unaligned();
				if ((v113 == 0u32)) {
					v131 = splat64(0u64 as u64);
					break 'b9;
				} else {
					'b12: {
						v123 = v50.wrapping_add(8u64);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v126 = ceq_r(splat(v124 as u32), v97);
						v127 = and_r(v101, v126);
						v128 = bic_r(v101, v126);
						v129 = any(&v127);
						if v129 {
							v135 = (((v50.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v54.wrapping_sub(((v135 as u64)));
							v140 = v137;
							break 'b12;
						} else {
							v140 = v29;
							break 'b12;
						}
					}
					v141 = any(&v128);
					if v141 {
						'b17: {
							v143 = (((v123 as u64)) as *const u32).read_unaligned();
							if ((v143 == 0u32)) {
								v156 = splat64(0u64 as u64);
								break 'b17;
							} else {
								'b20: {
									v148 = v50.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v151 = ceq_r(splat(v149 as u32), v97);
									v152 = and_r(v128, v151);
									v153 = bic_r(v128, v151);
									v154 = any(&v152);
									if v154 {
										v160 = (((v50.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v162 = v56.wrapping_sub(((v160 as u64)));
										v165 = v162;
										break 'b20;
									} else {
										v165 = v29;
										break 'b20;
									}
								}
								v166 = any(&v153);
								if v166 {
									'b25: {
										v168 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v168 == 0u32)) {
											v181 = splat64(0u64 as u64);
											break 'b25;
										} else {
											'b28: {
												v173 = v50.wrapping_add(24u64);
												v174 = (((v173 as u64)) as *const u32).read_unaligned();
												v176 = ceq_r(splat(v174 as u32), v97);
												v177 = and_r(v153, v176);
												v178 = bic_r(v153, v176);
												v179 = any(&v177);
												if v179 {
													v185 = (((v50.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v187 = v58.wrapping_sub(((v185 as u64)));
													v190 = v187;
													break 'b28;
												} else {
													v190 = v29;
													break 'b28;
												}
											}
											v191 = any(&v178);
											if v191 {
												'b33: {
													v193 = (((v173 as u64)) as *const u32).read_unaligned();
													if ((v193 == 0u32)) {
														v206 = splat64(0u64 as u64);
														break 'b33;
													} else {
														'b36: {
															v198 = v50.wrapping_add(32u64);
															v199 = (((v198 as u64)) as *const u32).read_unaligned();
															v201 = ceq_r(splat(v199 as u32), v97);
															v202 = and_r(v178, v201);
															v203 = bic_r(v178, v201);
															v204 = any(&v202);
															if v204 {
																v210 = (((v50.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																v212 = v60.wrapping_sub(((v210 as u64)));
																v215 = v212;
																break 'b36;
															} else {
																v215 = v29;
																break 'b36;
															}
														}
														v216 = any(&v203);
														if v216 {
															'b41: {
																v218 = (((v198 as u64)) as *const u32).read_unaligned();
																if ((v218 == 0u32)) {
																	v231 = splat64(0u64 as u64);
																	break 'b41;
																} else {
																	'b44: {
																		v223 = v50.wrapping_add(40u64);
																		v224 = (((v223 as u64)) as *const u32).read_unaligned();
																		v226 = ceq_r(splat(v224 as u32), v97);
																		v227 = and_r(v203, v226);
																		v228 = bic_r(v203, v226);
																		v229 = any(&v227);
																		if v229 {
																			v235 = (((v50.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v237 = v62.wrapping_sub(((v235 as u64)));
																			v240 = v237;
																			break 'b44;
																		} else {
																			v240 = v29;
																			break 'b44;
																		}
																	}
																	v241 = any(&v228);
																	if v241 {
																		'b49: {
																			v243 = (((v223 as u64)) as *const u32).read_unaligned();
																			if ((v243 == 0u32)) {
																				v256 = splat64(0u64 as u64);
																				break 'b49;
																			} else {
																				'b52: {
																					v248 = v50.wrapping_add(48u64);
																					v249 = (((v248 as u64)) as *const u32).read_unaligned();
																					v251 = ceq_r(splat(v249 as u32), v97);
																					v252 = and_r(v228, v251);
																					v253 = bic_r(v228, v251);
																					v254 = any(&v252);
																					if v254 {
																						v260 = (((v50.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																						v262 = v64.wrapping_sub(((v260 as u64)));
																						v265 = v262;
																						break 'b52;
																					} else {
																						v265 = v29;
																						break 'b52;
																					}
																				}
																				v266 = any(&v253);
																				if v266 {
																					'b57: {
																						v268 = (((v248 as u64)) as *const u32).read_unaligned();
																						if ((v268 == 0u32)) {
																							v281 = splat64(0u64 as u64);
																							break 'b57;
																						} else {
																							'b60: {
																								v273 = v50.wrapping_add(56u64);
																								v274 = (((v273 as u64)) as *const u32).read_unaligned();
																								v276 = ceq_r(splat(v274 as u32), v97);
																								v277 = and_r(v253, v276);
																								v278 = bic_r(v253, v276);
																								v279 = any(&v277);
																								if v279 {
																									v285 = (((v50.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																									v287 = v66.wrapping_sub(((v285 as u64)));
																									v290 = v287;
																									break 'b60;
																								} else {
																									v290 = v29;
																									break 'b60;
																								}
																							}
																							v291 = any(&v278);
																							if v291 {
																								'b65: {
																									v293 = (((v273 as u64)) as *const u32).read_unaligned();
																									if ((v293 == 0u32)) {
																										v306 = splat64(0u64 as u64);
																										break 'b65;
																									} else {
																										'b68: {
																											v298 = v50.wrapping_add(64u64);
																											v299 = (((v298 as u64)) as *const u32).read_unaligned();
																											v301 = ceq_r(splat(v299 as u32), v97);
																											v302 = and_r(v278, v301);
																											v303 = bic_r(v278, v301);
																											v304 = any(&v302);
																											if v304 {
																												v310 = (((v50.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																												v312 = v68.wrapping_sub(((v310 as u64)));
																												v315 = v312;
																												break 'b68;
																											} else {
																												v315 = v29;
																												break 'b68;
																											}
																										}
																										v316 = any(&v303);
																										if v316 {
																											'b73: {
																												v318 = (((v298 as u64)) as *const u32).read_unaligned();
																												if ((v318 == 0u32)) {
																													v331 = splat64(0u64 as u64);
																													break 'b73;
																												} else {
																													'b76: {
																														v323 = v50.wrapping_add(72u64);
																														v324 = (((v323 as u64)) as *const u32).read_unaligned();
																														v326 = ceq_r(splat(v324 as u32), v97);
																														v327 = and_r(v303, v326);
																														v328 = bic_r(v303, v326);
																														v329 = any(&v327);
																														if v329 {
																															v335 = (((v50.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																															v337 = v70.wrapping_sub(((v335 as u64)));
																															v340 = v337;
																															break 'b76;
																														} else {
																															v340 = v29;
																															break 'b76;
																														}
																													}
																													v341 = any(&v328);
																													if v341 {
																														'b81: {
																															v343 = (((v323 as u64)) as *const u32).read_unaligned();
																															if ((v343 == 0u32)) {
																																v356 = splat64(0u64 as u64);
																																break 'b81;
																															} else {
																																'b84: {
																																	v348 = v50.wrapping_add(80u64);
																																	v349 = (((v348 as u64)) as *const u32).read_unaligned();
																																	v351 = ceq_r(splat(v349 as u32), v97);
																																	v352 = and_r(v328, v351);
																																	v353 = bic_r(v328, v351);
																																	v354 = any(&v352);
																																	if v354 {
																																		v360 = (((v50.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																																		v362 = v72.wrapping_sub(((v360 as u64)));
																																		v365 = v362;
																																		break 'b84;
																																	} else {
																																		v365 = v29;
																																		break 'b84;
																																	}
																																}
																																v366 = any(&v353);
																																if v366 {
																																	'b89: {
																																		v368 = (((v348 as u64)) as *const u32).read_unaligned();
																																		if ((v368 == 0u32)) {
																																			v381 = splat64(0u64 as u64);
																																			break 'b89;
																																		} else {
																																			'b92: {
																																				v373 = v50.wrapping_add(88u64);
																																				v374 = (((v373 as u64)) as *const u32).read_unaligned();
																																				v376 = ceq_r(splat(v374 as u32), v97);
																																				v377 = and_r(v353, v376);
																																				v378 = bic_r(v353, v376);
																																				v379 = any(&v377);
																																				if v379 {
																																					v385 = (((v50.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																																					v387 = v74.wrapping_sub(((v385 as u64)));
																																					v390 = v387;
																																					break 'b92;
																																				} else {
																																					v390 = v29;
																																					break 'b92;
																																				}
																																			}
																																			v391 = any(&v378);
																																			if v391 {
																																				'b97: {
																																					v393 = (((v373 as u64)) as *const u32).read_unaligned();
																																					if ((v393 == 0u32)) {
																																						v406 = splat64(0u64 as u64);
																																						break 'b97;
																																					} else {
																																						'b100: {
																																							v398 = v50.wrapping_add(96u64);
																																							v399 = (((v398 as u64)) as *const u32).read_unaligned();
																																							v401 = ceq_r(splat(v399 as u32), v97);
																																							v402 = and_r(v378, v401);
																																							v403 = bic_r(v378, v401);
																																							v404 = any(&v402);
																																							if v404 {
																																								v410 = (((v50.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																																								v412 = v76.wrapping_sub(((v410 as u64)));
																																								v415 = v412;
																																								break 'b100;
																																							} else {
																																								v415 = v29;
																																								break 'b100;
																																							}
																																						}
																																						v416 = any(&v403);
																																						if v416 {
																																							'b105: {
																																								v418 = (((v398 as u64)) as *const u32).read_unaligned();
																																								if ((v418 == 0u32)) {
																																									v431 = splat64(0u64 as u64);
																																									break 'b105;
																																								} else {
																																									'b108: {
																																										v423 = v50.wrapping_add(104u64);
																																										v424 = (((v423 as u64)) as *const u32).read_unaligned();
																																										v426 = ceq_r(splat(v424 as u32), v97);
																																										v427 = and_r(v403, v426);
																																										v428 = bic_r(v403, v426);
																																										v429 = any(&v427);
																																										if v429 {
																																											v435 = (((v50.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																											v437 = v78.wrapping_sub(((v435 as u64)));
																																											v440 = v437;
																																											break 'b108;
																																										} else {
																																											v440 = v29;
																																											break 'b108;
																																										}
																																									}
																																									v441 = any(&v428);
																																									if v441 {
																																										'b113: {
																																											v443 = (((v423 as u64)) as *const u32).read_unaligned();
																																											if ((v443 == 0u32)) {
																																												v456 = splat64(0u64 as u64);
																																												break 'b113;
																																											} else {
																																												'b116: {
																																													v448 = v50.wrapping_add(112u64);
																																													v449 = (((v448 as u64)) as *const u32).read_unaligned();
																																													v451 = ceq_r(splat(v449 as u32), v97);
																																													v452 = and_r(v428, v451);
																																													v453 = bic_r(v428, v451);
																																													v454 = any(&v452);
																																													if v454 {
																																														v460 = (((v50.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																														v462 = v80.wrapping_sub(((v460 as u64)));
																																														v465 = v462;
																																														break 'b116;
																																													} else {
																																														v465 = v29;
																																														break 'b116;
																																													}
																																												}
																																												v466 = any(&v453);
																																												if v466 {
																																													'b121: {
																																														v468 = (((v448 as u64)) as *const u32).read_unaligned();
																																														if ((v468 == 0u32)) {
																																															v481 = splat64(0u64 as u64);
																																															break 'b121;
																																														} else {
																																															'b124: {
																																																v473 = v50.wrapping_add(120u64);
																																																v474 = (((v473 as u64)) as *const u32).read_unaligned();
																																																v476 = ceq_r(splat(v474 as u32), v97);
																																																v477 = and_r(v453, v476);
																																																v478 = bic_r(v453, v476);
																																																v479 = any(&v477);
																																																if v479 {
																																																	v485 = (((v50.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																																	v487 = v82.wrapping_sub(((v485 as u64)));
																																																	v490 = v487;
																																																	break 'b124;
																																																} else {
																																																	v490 = v29;
																																																	break 'b124;
																																																}
																																															}
																																															v491 = any(&v478);
																																															if v491 {
																																																'b129: {
																																																	v493 = (((v473 as u64)) as *const u32).read_unaligned();
																																																	if ((v493 == 0u32)) {
																																																		v506 = splat64(0u64 as u64);
																																																		break 'b129;
																																																	} else {
																																																		'b132: {
																																																			v498 = v50.wrapping_add(128u64);
																																																			v499 = (((v498 as u64)) as *const u32).read_unaligned();
																																																			v501 = ceq_r(splat(v499 as u32), v97);
																																																			v502 = and_r(v478, v501);
																																																			v503 = bic_r(v478, v501);
																																																			v504 = any(&v502);
																																																			if v504 {
																																																				v510 = (((v50.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																																				v512 = v84.wrapping_sub(((v510 as u64)));
																																																				v515 = v512;
																																																				break 'b132;
																																																			} else {
																																																				v515 = v29;
																																																				break 'b132;
																																																			}
																																																		}
																																																		v516 = any(&v503);
																																																		if v516 {
																																																			'b137: {
																																																				v518 = (((v498 as u64)) as *const u32).read_unaligned();
																																																				if ((v518 == 0u32)) {
																																																					v531 = splat64(0u64 as u64);
																																																					break 'b137;
																																																				} else {
																																																					'b140: {
																																																						v523 = v50.wrapping_add(136u64);
																																																						v524 = (((v523 as u64)) as *const u32).read_unaligned();
																																																						v526 = ceq_r(splat(v524 as u32), v97);
																																																						v527 = and_r(v503, v526);
																																																						v528 = bic_r(v503, v526);
																																																						v529 = any(&v527);
																																																						if v529 {
																																																							v535 = (((v50.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																																							v537 = v86.wrapping_sub(((v535 as u64)));
																																																							v540 = v537;
																																																							break 'b140;
																																																						} else {
																																																							v540 = v29;
																																																							break 'b140;
																																																						}
																																																					}
																																																					v541 = any(&v528);
																																																					if v541 {
																																																						'b145: {
																																																							v543 = (((v523 as u64)) as *const u32).read_unaligned();
																																																							if ((v543 == 0u32)) {
																																																								v556 = splat64(0u64 as u64);
																																																								break 'b145;
																																																							} else {
																																																								'b148: {
																																																									v548 = v50.wrapping_add(144u64);
																																																									v549 = (((v548 as u64)) as *const u32).read_unaligned();
																																																									v551 = ceq_r(splat(v549 as u32), v97);
																																																									v552 = and_r(v528, v551);
																																																									v553 = bic_r(v528, v551);
																																																									v554 = any(&v552);
																																																									if v554 {
																																																										v560 = (((v50.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																																										v562 = v88.wrapping_sub(((v560 as u64)));
																																																										v565 = v562;
																																																										break 'b148;
																																																									} else {
																																																										v565 = v29;
																																																										break 'b148;
																																																									}
																																																								}
																																																								v566 = any(&v553);
																																																								if v566 {
																																																									'b153: {
																																																										v568 = (((v548 as u64)) as *const u32).read_unaligned();
																																																										if ((v568 == 0u32)) {
																																																											v581 = splat64(0u64 as u64);
																																																											break 'b153;
																																																										} else {
																																																											'b156: {
																																																												v574 = (((v50.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																																												v576 = ceq_r(splat(v574 as u32), v97);
																																																												v577 = and_r(v553, v576);
																																																												v578 = bic_r(v553, v576);
																																																												v579 = any(&v577);
																																																												if v579 {
																																																													v585 = (((v50.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																																													v587 = v90.wrapping_sub(((v585 as u64)));
																																																													v590 = v587;
																																																													break 'b156;
																																																												} else {
																																																													v590 = v29;
																																																													break 'b156;
																																																												}
																																																											}
																																																											v591 = any(&v578);
																																																											if v591 {
																																																												v593 = bsl_w(v578, splat64(0u64 as u64), splat64(v590 as u64));
																																																												v581 = v593;
																																																												break 'b153;
																																																											} else {
																																																												v581 = splat64(v590 as u64);
																																																												break 'b153;
																																																											}
																																																										}
																																																									}
																																																									v582 = bsl_w(v553, v581, splat64(v565 as u64));
																																																									v556 = v582;
																																																									break 'b145;
																																																								} else {
																																																									v556 = splat64(v565 as u64);
																																																									break 'b145;
																																																								}
																																																							}
																																																						}
																																																						v557 = bsl_w(v528, v556, splat64(v540 as u64));
																																																						v531 = v557;
																																																						break 'b137;
																																																					} else {
																																																						v531 = splat64(v540 as u64);
																																																						break 'b137;
																																																					}
																																																				}
																																																			}
																																																			v532 = bsl_w(v503, v531, splat64(v515 as u64));
																																																			v506 = v532;
																																																			break 'b129;
																																																		} else {
																																																			v506 = splat64(v515 as u64);
																																																			break 'b129;
																																																		}
																																																	}
																																																}
																																																v507 = bsl_w(v478, v506, splat64(v490 as u64));
																																																v481 = v507;
																																																break 'b121;
																																															} else {
																																																v481 = splat64(v490 as u64);
																																																break 'b121;
																																															}
																																														}
																																													}
																																													v482 = bsl_w(v453, v481, splat64(v465 as u64));
																																													v456 = v482;
																																													break 'b113;
																																												} else {
																																													v456 = splat64(v465 as u64);
																																													break 'b113;
																																												}
																																											}
																																										}
																																										v457 = bsl_w(v428, v456, splat64(v440 as u64));
																																										v431 = v457;
																																										break 'b105;
																																									} else {
																																										v431 = splat64(v440 as u64);
																																										break 'b105;
																																									}
																																								}
																																							}
																																							v432 = bsl_w(v403, v431, splat64(v415 as u64));
																																							v406 = v432;
																																							break 'b97;
																																						} else {
																																							v406 = splat64(v415 as u64);
																																							break 'b97;
																																						}
																																					}
																																				}
																																				v407 = bsl_w(v378, v406, splat64(v390 as u64));
																																				v381 = v407;
																																				break 'b89;
																																			} else {
																																				v381 = splat64(v390 as u64);
																																				break 'b89;
																																			}
																																		}
																																	}
																																	v382 = bsl_w(v353, v381, splat64(v365 as u64));
																																	v356 = v382;
																																	break 'b81;
																																} else {
																																	v356 = splat64(v365 as u64);
																																	break 'b81;
																																}
																															}
																														}
																														v357 = bsl_w(v328, v356, splat64(v340 as u64));
																														v331 = v357;
																														break 'b73;
																													} else {
																														v331 = splat64(v340 as u64);
																														break 'b73;
																													}
																												}
																											}
																											v332 = bsl_w(v303, v331, splat64(v315 as u64));
																											v306 = v332;
																											break 'b65;
																										} else {
																											v306 = splat64(v315 as u64);
																											break 'b65;
																										}
																									}
																								}
																								v307 = bsl_w(v278, v306, splat64(v290 as u64));
																								v281 = v307;
																								break 'b57;
																							} else {
																								v281 = splat64(v290 as u64);
																								break 'b57;
																							}
																						}
																					}
																					v282 = bsl_w(v253, v281, splat64(v265 as u64));
																					v256 = v282;
																					break 'b49;
																				} else {
																					v256 = splat64(v265 as u64);
																					break 'b49;
																				}
																			}
																		}
																		v257 = bsl_w(v228, v256, splat64(v240 as u64));
																		v231 = v257;
																		break 'b41;
																	} else {
																		v231 = splat64(v240 as u64);
																		break 'b41;
																	}
																}
															}
															v232 = bsl_w(v203, v231, splat64(v215 as u64));
															v206 = v232;
															break 'b33;
														} else {
															v206 = splat64(v215 as u64);
															break 'b33;
														}
													}
												}
												v207 = bsl_w(v178, v206, splat64(v190 as u64));
												v181 = v207;
												break 'b25;
											} else {
												v181 = splat64(v190 as u64);
												break 'b25;
											}
										}
									}
									v182 = bsl_w(v153, v181, splat64(v165 as u64));
									v156 = v182;
									break 'b17;
								} else {
									v156 = splat64(v165 as u64);
									break 'b17;
								}
							}
						}
						v157 = bsl_w(v128, v156, splat64(v140 as u64));
						v131 = v157;
						break 'b9;
					} else {
						v131 = splat64(v140 as u64);
						break 'b9;
					}
				}
			}
			v132 = bsl_w(v101, v131, splat64(v110 as u64));
			v117 = v132;
			break 'b8;
		} else {
			v117 = splat64(v110 as u64);
			break 'b8;
		}
	}
	return add64(v117, cat_w((lo::<1, 2>(v93)), R([vdupq_n_u32(0); 1])));
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i838255062e3e950c(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v3: u32;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v3 = 0u32;
	v6 = (l64(a0)[first(&v0) & 7] as u64);
	v8 = eq64(a0, splat64(v6 as u64));
	v9 = bic_r(v0, v8);
	v10 = any(&v9);
	if v10 {
		v12 = lda_u32(a0, v0);
		(v16, v17, v18, v19) = (v0, v12, splat(v3 as u32), v2);
		'l3: loop {
			v20 = any(&v16);
			if v20 {
				v23 = cne_r(v17, splat(0u32 as u32));
				v24 = and_r(v16, v23);
				v25 = any(&v24);
				if v25 {
					v29 = { let a = l64(a0); let xs = words1(v17); let ys = words1(sub_r(v17, splat(1u32 as u32))); let b = bits(&v24); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v30 = bsl_r(v24, v29, v18);
					v32 = ceq_r(v30, v17);
					v33 = and_r(v24, v32);
					v34 = orr_r(v19, v33);
					v35 = bic_r(v24, v34);
					v36 = bsl_r(v35, v30, v17);
					(v16, v17, v18, v19) = (v35, v36, v30, v34);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		if344573cb2a06d5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6);
		return ;
	}
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i838ac7987f261131(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v316: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v355: bool;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v434: R<1>;
	let mut v435: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v380: R<2>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v195: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v495: bool;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v404: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v564: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v640: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v665: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v622: R<1>;
	let mut v679: bool;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v789: bool;
	let mut v705: bool;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v710: R<1>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v730: R<2>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v737: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v824: R<1>;
	let mut v742: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v834: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v757: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v848: R<1>;
	let mut v849: bool;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v856: R<1>;
	let mut v779: R<1>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v31 = add64(a0, splat64(184u64 as u64));
		v32 = lda_u64(v31, v2);
		v33 = add64(a0, splat64(176u64 as u64));
		v34 = lda_u64(v33, v2);
		v38 = lda_u32(add64(v34, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = i1d72faa53618a710(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			'b8: {
				v46 = lda_u64(v33, v43);
				v48 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v50 = lda_u32(add64(v46, v48), v43);
				v54 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v55 = and_r(v43, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v61 = lda_u64(v33, v55);
						v63 = lda_u32(add64(v61, v48), v55);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = add64(a0, splat64(192u64 as u64));
						v67 = lda_u64(v66, v55);
						v68 = lda_u64(v66, v55);
						v69 = add64(a0, splat64(200u64 as u64));
						v70 = lda_u32(v69, v55);
						v72 = lda_u32(add64(v68, splat64(324u64 as u64)), v55);
						v79 = lda_u32(add64(v67, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v72, v70), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v55);
						v81 = iaad9ff894e9500f2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, v39, v65, v79);
						v82 = lda_u64(v31, v55);
						v83 = add64(a0, splat64(208u64 as u64));
						v84 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v82, v83, v39);
						v86 = ceq_r(v81, splat(4294967295u32 as u32));
						v87 = and_r(v55, v86);
						v88 = any(&v87);
						if v88 {
							'b14: {
								v98 = cne_r(v84, splat(4294967295u32 as u32));
								v99 = and_r(v87, v98);
								v100 = bic_r(v87, v98);
								v101 = any(&v99);
								if v101 {
									v109 = i8d8904fce749bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, a1, v84, a2, a3, a4, splat(0u32 as u32));
									v112 = v109;
									break 'b14;
								} else {
									v112 = splat(v11 as u32);
									break 'b14;
								}
							}
							v114 = bsl_r(v87, bsl_r(v100, splat(0u32 as u32), v112), splat(0u32 as u32));
							v115 = orr_r(v42, v87);
							(v104, v105) = (v115, v114);
							break 'b11;
						} else {
							(v104, v105) = (v42, splat(0u32 as u32));
							break 'b11;
						}
					}
					v106 = bic_r(v55, v104);
					v107 = any(&v106);
					if v107 {
						v117 = lda_u64(v33, v106);
						v119 = lda_u32(add64(v117, v48), v106);
						v122 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v123 = lda_u64(v31, v106);
						v130 = lda_u32(add64(v123, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v39), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
						v133 = and_r(v122, ceq_r(v130, splat(4294967295u32 as u32)));
						v134 = and_r(v106, v133);
						v135 = bsl_r(v134, splat(0u32 as u32), v105);
						v136 = orr_r(v104, v134);
						v137 = bic_r(v106, v136);
						v138 = any(&v137);
						if v138 {
							'b29: {
								v141 = v122;
								v142 = and_r(v137, v141);
								v143 = bic_r(v137, v141);
								v144 = any(&v142);
								if v144 {
									v147 = i942c1e7e8650d7ce(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v142, a0, v130);
									v150 = v147;
									break 'b29;
								} else {
									v150 = splat(v11 as u32);
									break 'b29;
								}
							}
							'b41: {
								v151 = bsl_r(v143, splat(0u32 as u32), v150);
								v152 = lda_u64(v31, v137);
								v153 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v152, v83, v39);
								v154 = lda_u64(v33, v137);
								v156 = lda_u32(add64(v154, v48), v137);
								v159 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v160 = v159;
								v161 = and_r(v137, v160);
								v162 = any(&v161);
								if v162 {
									v164 = lda_u64(v66, v161);
									v165 = lda_u64(v66, v161);
									v166 = lda_u32(v69, v161);
									v168 = lda_u32(add64(v165, splat64(324u64 as u64)), v161);
									v175 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v168, v166), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v161);
									v178 = bsl_r(v161, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v175.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v159);
									v181 = v178;
									break 'b41;
								} else {
									v181 = v159;
									break 'b41;
								}
							}
							v182 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v183 = fla((cx.fp as u64).wrapping_add(22784), 352);
							i3287557c13724279(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, a0, a1, v39, v81);
							v185 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v137, 352);
							v188 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v182);
							(v190, v191, v192, v193, v194) = (v137, v188, v136, splat(0u32 as u32), v135);
							'l47: loop {
								'b64: {
									v195 = any(&v190);
									if v195 {
										v204 = cne_r(v191, splat(4294967295u32 as u32));
										v205 = and_r(v190, v204);
										v206 = any(&v205);
										if v206 {
											'b78: {
												v209 = and_r(v205, v141);
												v210 = any(&v209);
												if v210 {
													'b84: {
														v213 = cge_r(v191, v151);
														v214 = v213;
														v215 = bic_r(v209, v214);
														v216 = any(&v215);
														if v216 {
															v226 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v215, a0, v130, v191);
															v228 = bsl_r(v215, ceq_r(v226, R([vdupq_n_u32(0); 1])), v213);
															v231 = v228;
															break 'b84;
														} else {
															v231 = v213;
															break 'b84;
														}
													}
													v232 = bsl_r(v209, v231, v122);
													v219 = v232;
													break 'b78;
												} else {
													v219 = v122;
													break 'b78;
												}
											}
											'b95: {
												v220 = v219;
												v221 = and_r(v205, v220);
												v222 = bic_r(v205, v221);
												v223 = bic_r(v222, v192);
												v224 = any(&v223);
												if v224 {
													v234 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v223, a0, a1, v39, v81, v191);
													v236 = ceq_r(v234, R([vdupq_n_u32(0); 1]));
													v237 = and_r(v223, v236);
													v238 = orr_r(v221, v237);
													v239 = bic_r(v223, v238);
													v240 = bic_r(v239, v192);
													v241 = any(&v240);
													if v241 {
														'b112: {
															v250 = cne_r(v153, splat(4294967295u32 as u32));
															v251 = v250;
															v252 = and_r(v240, v251);
															v253 = any(&v252);
															if v253 {
																v256 = lda_u64(v31, v252);
																v257 = if5c0d83a4a64fe80(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v252, a0, v256, v83, v39, v153, v81, v191, v181);
																v259 = bsl_r(v252, ceq_r(v257, R([vdupq_n_u32(0); 1])), v250);
																v262 = v259;
																break 'b112;
															} else {
																v262 = v250;
																break 'b112;
															}
														}
														v263 = v262;
														v264 = and_r(v240, v263);
														v265 = orr_r(v238, v264);
														v266 = bic_r(v240, v265);
														v267 = bic_r(v266, v192);
														v268 = any(&v267);
														if v268 {
															v270 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v267, a0, a1, v191, splat((1i64 as i32) as u32), a3, a4, v193);
															v271 = bsl_r(v267, v270, v193);
															if a2 {
																v274 = bsl_r(v267, v270, v194);
																v275 = orr_r(v192, v267);
																(v244, v245, v246) = (v275, v271, v274);
																break 'b95;
															} else {
																(v244, v245, v246) = (v192, v271, v194);
																break 'b95;
															}
														} else {
															(v244, v245, v246) = (v192, v193, v194);
															break 'b95;
														}
													} else {
														(v244, v245, v246) = (v192, v193, v194);
														break 'b95;
													}
												} else {
													(v244, v245, v246) = (v192, v193, v194);
													break 'b95;
												}
											}
											v247 = bic_r(v205, v244);
											v248 = any(&v247);
											if v248 {
												v278 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, v182);
												v279 = bsl_r(v247, v278, v191);
												(v190, v191, v192, v193, v194) = (v247, v279, v244, v245, v246);
												continue 'l47;
											} else {
												(v197, v198, v199) = (v244, v245, v246);
												break 'b64;
											}
										} else {
											(v197, v198, v199) = (v192, v193, v194);
											break 'b64;
										}
									} else {
										(v197, v198, v199) = (v192, v193, v194);
										break 'b64;
									}
								}
								v200 = bic_r(v137, v197);
								v201 = any(&v200);
								if v201 {
									'b87: {
										v283 = cne_r(v153, splat(4294967295u32 as u32));
										v284 = and_r(v200, v283);
										v285 = bic_r(v200, v283);
										v286 = any(&v284);
										if v286 {
											v289 = i8d8904fce749bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v284, a0, a1, v153, a2, a3, a4, v198);
											v292 = v289;
											break 'b87;
										} else {
											v292 = splat(v11 as u32);
											break 'b87;
										}
									}
									v294 = bsl_r(v200, bsl_r(v285, v198, v292), v199);
									v295 = orr_r(v197, v200);
									(v91, v92, v93) = (v295, v294, v198);
									break 'b8;
								} else {
									(v91, v92, v93) = (v197, v199, v198);
									break 'b8;
								}
							}
						} else {
							(v91, v92, v93) = (v136, v135, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v91, v92, v93) = (v104, v105, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v91, v92, v93) = (v42, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v94 = bic_r(v43, v91);
			v95 = any(&v94);
			if v95 {
				'b23: {
					v297 = lda_u64(v31, v94);
					v298 = add64(a0, splat64(208u64 as u64));
					v299 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, v297, v298, v39);
					v301 = cne_r(v299, splat(4294967295u32 as u32));
					v302 = and_r(v94, v301);
					v303 = any(&v302);
					if v303 {
						v306 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v298), &v302, 48);
						v308 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v309 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v311 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v299));
						v314 = lda_u32(add64(v309, cat_w(v311, R([vdupq_n_u32(0); 1]))), v302);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v298), &v302, 48);
						v316 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v320 = lda_u32(add64(v316, cat_w(add_r(v311, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v302);
						v322 = cge_r(v314, v320);
						v323 = and_r(v302, v322);
						v324 = bsl_r(v323, splat(0u32 as u32), v92);
						v325 = orr_r(v91, v323);
						v326 = bic_r(v302, v325);
						v327 = any(&v326);
						if v327 {
							v336 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v298), &v326, 48);
							v338 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v339 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v340 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v345 = lda_u32(add64(v338, mul64(cat_w(add_r(v340, v299), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v326);
							v346 = i16518c53672f6c45(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v326, a0, v345);
							(v349, v350, v351, v352, v353, v354) = (v326, v314, v325, splat(v27 as u32), v93, v324);
							'l26: loop {
								'b38: {
									v355 = any(&v349);
									if v355 {
										v365 = clt_r(v350, v320);
										v366 = and_r(v349, v365);
										v367 = any(&v366);
										if v367 {
											'b50: {
												v370 = iaf2d73324973f22e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v366, a0, a1, v346, v350);
												v372 = ceq_r(v370, R([vdupq_n_u32(0); 1]));
												v373 = and_r(v366, v372);
												v374 = bic_r(v366, v373);
												v375 = bic_r(v374, v351);
												v376 = any(&v375);
												if v376 {
													v380 = lda_u64(add64(v346, splat64(600u64 as u64)), v375);
													v386 = lda_u32(add64(v346, add64(v380, cat_w(mul_r(splat(4u32 as u32), v350), R([vdupq_n_u32(0); 1])))), v375);
													v387 = bsl_r(v375, v386, v352);
													v388 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v375, a0, a1, v350, v387, a3, a4, v353);
													v389 = bsl_r(v375, v388, v353);
													if a2 {
														v399 = bsl_r(v375, v388, v354);
														v400 = orr_r(v351, v375);
														(v392, v393, v394, v395) = (v400, v387, v389, v399);
														break 'b50;
													} else {
														(v392, v393, v394, v395) = (v351, v387, v389, v354);
														break 'b50;
													}
												} else {
													(v392, v393, v394, v395) = (v351, v352, v353, v354);
													break 'b50;
												}
											}
											v396 = bic_r(v366, v392);
											v397 = any(&v396);
											if v397 {
												v404 = bsl_r(v396, add_r(v350, splat(1u32 as u32)), v350);
												(v349, v350, v351, v352, v353, v354) = (v396, v404, v392, v393, v394, v395);
												continue 'l26;
											} else {
												(v357, v358, v359) = (v392, v394, v395);
												break 'b38;
											}
										} else {
											(v357, v358, v359) = (v351, v353, v354);
											break 'b38;
										}
									} else {
										(v357, v358, v359) = (v351, v353, v354);
										break 'b38;
									}
								}
								v360 = bic_r(v326, v357);
								v361 = bsl_r(v360, v358, v359);
								v362 = orr_r(v357, v360);
								(v330, v331, v332) = (v362, v361, v358);
								break 'b23;
							}
						} else {
							(v330, v331, v332) = (v325, v324, v93);
							break 'b23;
						}
					} else {
						(v330, v331, v332) = (v91, v92, v93);
						break 'b23;
					}
				}
				v333 = bic_r(v94, v330);
				v334 = any(&v333);
				if v334 {
					v407 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v298), &v333, 48);
					v409 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v410 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v411 = cle_r(v410, splat(1u32 as u32));
					v412 = v411;
					v413 = bic_r(v333, v412);
					v414 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v415 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v419 = ceq_r(orr_r(v411, ceq_r(v415, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v420 = and_r(v333, v419);
					v421 = bsl_r(v420, splat(0u32 as u32), v331);
					v422 = orr_r(v330, v420);
					v423 = bic_r(v333, v422);
					v424 = any(&v423);
					if v424 {
						'b46: {
							v427 = lda_u64(v31, v423);
							v428 = mul_r(splat(8u32 as u32), v39);
							v434 = lda_u32(add64(v427, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v428, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v423);
							v435 = lda_u64(v31, v423);
							v441 = lda_u32(add64(v435, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v428, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v423);
							v442 = i942c1e7e8650d7ce(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v423, a0, v434);
							v443 = lda_u64(v33, v423);
							v445 = lda_u32(add64(v443, v48), v423);
							v449 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v445.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v450 = bic_r(v423, v449);
							v452 = bsl_r(v450, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v453 = i48912ea529b1dd97(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v423, a0);
							v454 = v452;
							v455 = i460b4b6dec03006a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v423, v298, v454, v453);
							v456 = sub_r(R([vdupq_n_u32(0); 1]), v454);
							v457 = i460b4b6dec03006a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v423, v298, v456, v453);
							v459 = ceq_r(v441, splat(4294967295u32 as u32));
							v460 = and_r(v423, v459);
							v461 = any(&v460);
							if v461 {
								v464 = ceq_r(v434, splat(4294967295u32 as u32));
								v467 = orr_r(v464, ceq_r(v457, R([vdupq_n_u32(0); 1])));
								v468 = and_r(v460, v467);
								v469 = bsl_r(v468, splat(0u32 as u32), v421);
								v470 = orr_r(v422, v468);
								v471 = bic_r(v460, v470);
								v472 = any(&v471);
								if v472 {
									v481 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v482 = fla((cx.fp as u64).wrapping_add(23040), 352);
									i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v471, a0, v434);
									v484 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v471, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v471, 352);
									v487 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v471, v481);
									(v490, v491, v492, v493, v494) = (v471, v487, v470, v332, v469);
									'l51: loop {
										'b67: {
											v495 = any(&v490);
											if v495 {
												v505 = cne_r(v491, splat(4294967295u32 as u32));
												v506 = and_r(v490, v505);
												v507 = any(&v506);
												if v507 {
													'b81: {
														v510 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v506, a0, a1, v39, v434, v491);
														v511 = ceq_r(v510, R([vdupq_n_u32(0); 1]));
														v512 = v511;
														v513 = bic_r(v506, v512);
														v514 = any(&v513);
														if v514 {
															v517 = id2a5e2dc336eecf4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v513, a0, a1, v39, v491, (-1i64 as i32));
															v519 = bsl_r(v513, ceq_r(v517, R([vdupq_n_u32(0); 1])), v511);
															v522 = v519;
															break 'b81;
														} else {
															v522 = v511;
															break 'b81;
														}
													}
													'b98: {
														v523 = v522;
														v524 = and_r(v506, v523);
														v525 = bic_r(v506, v524);
														v526 = bic_r(v525, v492);
														v527 = any(&v526);
														if v527 {
															v529 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v526, a0, a1, v491, v456, a3, a4, v493);
															v530 = bsl_r(v526, v529, v493);
															if a2 {
																v539 = bsl_r(v526, v529, v494);
																v540 = orr_r(v492, v526);
																(v533, v534, v535) = (v540, v530, v539);
																break 'b98;
															} else {
																(v533, v534, v535) = (v492, v530, v494);
																break 'b98;
															}
														} else {
															(v533, v534, v535) = (v492, v493, v494);
															break 'b98;
														}
													}
													v536 = bic_r(v506, v533);
													v537 = any(&v536);
													if v537 {
														v543 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v536, v481);
														v544 = bsl_r(v536, v543, v491);
														(v490, v491, v492, v493, v494) = (v536, v544, v533, v534, v535);
														continue 'l51;
													} else {
														(v497, v498, v499) = (v533, v534, v535);
														break 'b67;
													}
												} else {
													(v497, v498, v499) = (v492, v493, v494);
													break 'b67;
												}
											} else {
												(v497, v498, v499) = (v492, v493, v494);
												break 'b67;
											}
										}
										v500 = bic_r(v471, v497);
										v501 = bsl_r(v500, v498, v499);
										v502 = orr_r(v497, v500);
										(v475, v476, v477) = (v502, v498, v501);
										break 'b46;
									}
								} else {
									(v475, v476, v477) = (v470, v332, v469);
									break 'b46;
								}
							} else {
								(v475, v476, v477) = (v422, v332, v421);
								break 'b46;
							}
						}
						v478 = bic_r(v423, v475);
						v479 = any(&v478);
						if v479 {
							'b68: {
								v547 = v455;
								v548 = and_r(v478, v547);
								v549 = bic_r(v478, v547);
								v550 = any(&v548);
								if v550 {
									v553 = i942c1e7e8650d7ce(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, v441);
									v556 = v553;
									break 'b68;
								} else {
									v556 = splat(v11 as u32);
									break 'b68;
								}
							}
							v557 = bsl_r(v549, v442, v556);
							(v559, v560, v561, v562, v563) = (v478, v442, v475, v476, v477);
							'l75: loop {
								'b92: {
									v564 = any(&v559);
									if v564 {
										v573 = clt_r(v560, v557);
										v574 = and_r(v559, v573);
										v575 = any(&v574);
										if v575 {
											'b109: {
												v578 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v574, a0, v441, v560);
												v579 = ceq_r(v578, R([vdupq_n_u32(0); 1]));
												v580 = v579;
												v581 = bic_r(v574, v580);
												v582 = any(&v581);
												if v582 {
													v585 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v581, a0, a1, v39, v441, v560);
													v587 = bsl_r(v581, ceq_r(v585, R([vdupq_n_u32(0); 1])), v579);
													v590 = v587;
													break 'b109;
												} else {
													v590 = v579;
													break 'b109;
												}
											}
											'b118: {
												v591 = v590;
												v592 = bic_r(v574, v591);
												v593 = any(&v592);
												if v593 {
													v595 = id2a5e2dc336eecf4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v592, a0, a1, v39, v560, (1i64 as i32));
													v597 = bsl_r(v592, ceq_r(v595, R([vdupq_n_u32(0); 1])), v590);
													v600 = v597;
													break 'b118;
												} else {
													v600 = v590;
													break 'b118;
												}
											}
											'b130: {
												v601 = v600;
												v602 = and_r(v574, v601);
												v603 = bic_r(v574, v602);
												v604 = bic_r(v603, v561);
												v605 = any(&v604);
												if v605 {
													v607 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v604, a0, a1, v560, v454, a3, a4, v562);
													v608 = bsl_r(v604, v607, v562);
													if a2 {
														v617 = bsl_r(v604, v607, v563);
														v618 = orr_r(v561, v604);
														(v611, v612, v613) = (v618, v608, v617);
														break 'b130;
													} else {
														(v611, v612, v613) = (v561, v608, v563);
														break 'b130;
													}
												} else {
													(v611, v612, v613) = (v561, v562, v563);
													break 'b130;
												}
											}
											v614 = bic_r(v574, v611);
											v615 = any(&v614);
											if v615 {
												v622 = bsl_r(v614, add_r(v560, splat(1u32 as u32)), v560);
												(v559, v560, v561, v562, v563) = (v614, v622, v611, v612, v613);
												continue 'l75;
											} else {
												(v566, v567, v568) = (v611, v612, v613);
												break 'b92;
											}
										} else {
											(v566, v567, v568) = (v561, v562, v563);
											break 'b92;
										}
									} else {
										(v566, v567, v568) = (v561, v562, v563);
										break 'b92;
									}
								}
								v569 = bic_r(v478, v566);
								v570 = any(&v569);
								if v570 {
									v625 = ceq_r(v434, splat(4294967295u32 as u32));
									v628 = orr_r(v625, ceq_r(v457, R([vdupq_n_u32(0); 1])));
									v629 = and_r(v569, v628);
									v630 = bsl_r(v629, v567, v568);
									v631 = orr_r(v566, v629);
									v632 = bic_r(v569, v631);
									v633 = any(&v632);
									if v633 {
										(v638, v639) = (v632, v441);
										'l115: loop {
											'b127: {
												v640 = any(&v638);
												if v640 {
													v647 = cne_r(v639, splat(4294967295u32 as u32));
													v650 = and_r(v647, cne_r(v639, v434));
													v651 = and_r(v638, v650);
													v652 = any(&v651);
													if v652 {
														v655 = fla((cx.fp as u64).wrapping_add(12032), 80);
														id6a7e2676bb31673(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v651, a0, v639);
														v657 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v651, 80);
														v660 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v661 = bsl_r(v651, v660, v639);
														v662 = bic_r(v651, v631);
														(v638, v639) = (v662, v661);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v643 = ceq_r(v639, v434);
												v644 = and_r(v632, v643);
												v645 = any(&v644);
												if v645 {
													v665 = bsl_r(v644, v441, v639);
													(v674, v675, v676, v677, v678) = (v644, v665, v631, v567, v630);
													'l135: loop {
														'b143: {
															v679 = any(&v674);
															if v679 {
																v686 = cne_r(v675, v434);
																v687 = and_r(v674, v686);
																v688 = any(&v687);
																if v688 {
																	v691 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v692 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	id6a7e2676bb31673(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v687, a0, v675);
																	v694 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v687, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v687, 80);
																	v697 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v687, v691);
																	(v700, v701, v702, v703, v704) = (v687, splat(0u32 as u32), v676, v677, v678);
																	'l145: loop {
																		'b155: {
																			v705 = any(&v700);
																			if v705 {
																				v716 = clt_r(v701, v697);
																				v717 = and_r(v700, v716);
																				v718 = any(&v717);
																				if v718 {
																					'b161: {
																						v721 = id3765073d5facfc2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v717, a0, v691, v701);
																						v722 = ceq_r(v721, splat(4294967295u32 as u32));
																						v724 = orr_r(v722, cge_r(v721, v442));
																						v725 = v724;
																						v726 = bic_r(v717, v725);
																						v727 = any(&v726);
																						if v727 {
																							v730 = fla((cx.fp as u64).wrapping_add(12084), 80);
																							v731 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																							v732 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v726, a0, v731, v721);
																							v734 = bsl_r(v726, ceq_r(v732, R([vdupq_n_u32(0); 1])), v724);
																							v737 = v734;
																							break 'b161;
																						} else {
																							v737 = v724;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v738 = v737;
																						v739 = bic_r(v717, v738);
																						v740 = any(&v739);
																						if v740 {
																							v742 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v739, a0, a1, v39, v434, v721);
																							v744 = bsl_r(v739, ceq_r(v742, R([vdupq_n_u32(0); 1])), v737);
																							v747 = v744;
																							break 'b167;
																						} else {
																							v747 = v737;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v748 = v747;
																						v749 = bic_r(v717, v748);
																						v750 = any(&v749);
																						if v750 {
																							v752 = id2a5e2dc336eecf4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v749, a0, a1, v39, v721, (-1i64 as i32));
																							v754 = bsl_r(v749, ceq_r(v752, R([vdupq_n_u32(0); 1])), v747);
																							v757 = v754;
																							break 'b173;
																						} else {
																							v757 = v747;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v758 = v757;
																						v759 = and_r(v717, v758);
																						v760 = bic_r(v717, v759);
																						v761 = bic_r(v760, v702);
																						v762 = any(&v761);
																						if v762 {
																							v764 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v761, a0, a1, v721, v456, a3, a4, v703);
																							v765 = bsl_r(v761, v764, v703);
																							if a2 {
																								v774 = bsl_r(v761, v764, v704);
																								v775 = orr_r(v702, v761);
																								(v768, v769, v770) = (v775, v765, v774);
																								break 'b183;
																							} else {
																								(v768, v769, v770) = (v702, v765, v704);
																								break 'b183;
																							}
																						} else {
																							(v768, v769, v770) = (v702, v703, v704);
																							break 'b183;
																						}
																					}
																					v771 = bic_r(v717, v768);
																					v772 = any(&v771);
																					if v772 {
																						v779 = bsl_r(v771, add_r(v701, splat(1u32 as u32)), v701);
																						(v700, v701, v702, v703, v704) = (v771, v779, v768, v769, v770);
																						continue 'l145;
																					} else {
																						(v707, v708, v709) = (v768, v769, v770);
																						break 'b155;
																					}
																				} else {
																					(v707, v708, v709) = (v702, v703, v704);
																					break 'b155;
																				}
																			} else {
																				(v707, v708, v709) = (v702, v703, v704);
																				break 'b155;
																			}
																		}
																		v710 = bic_r(v687, v707);
																		v711 = fla((cx.fp as u64).wrapping_add(12084), 80);
																		v712 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																		v713 = bsl_r(v710, v712, v675);
																		(v674, v675, v676, v677, v678) = (v710, v713, v707, v708, v709);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v681 = bic_r(v644, v676);
														v682 = bsl_r(v681, v677, v678);
														v683 = orr_r(v676, v681);
														(v668, v669, v670) = (v683, v677, v682);
														break 'b136;
													}
												} else {
													(v668, v669, v670) = (v631, v567, v630);
													break 'b136;
												}
											}
											v671 = bic_r(v632, v668);
											v672 = any(&v671);
											if v672 {
												(v784, v785, v786, v787, v788) = (v671, splat(0u32 as u32), v668, v669, v670);
												'l144: loop {
													'b152: {
														v789 = any(&v784);
														if v789 {
															v798 = clt_r(v785, v442);
															v799 = and_r(v784, v798);
															v800 = any(&v799);
															if v800 {
																'b160: {
																	v803 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v799, a0, v434, v785);
																	v804 = ceq_r(v803, R([vdupq_n_u32(0); 1]));
																	v805 = v804;
																	v806 = bic_r(v799, v805);
																	v807 = any(&v806);
																	if v807 {
																		v810 = ie5e269a81c22d2de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v806, a0, v441, v785);
																		v811 = bsl_r(v806, v810, v804);
																		v814 = v811;
																		break 'b160;
																	} else {
																		v814 = v804;
																		break 'b160;
																	}
																}
																'b166: {
																	v815 = v814;
																	v816 = bic_r(v799, v815);
																	v817 = any(&v816);
																	if v817 {
																		v819 = ie0e05ea752ce20aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v816, a0, a1, v39, v434, v785);
																		v821 = bsl_r(v816, ceq_r(v819, R([vdupq_n_u32(0); 1])), v814);
																		v824 = v821;
																		break 'b166;
																	} else {
																		v824 = v814;
																		break 'b166;
																	}
																}
																'b172: {
																	v825 = v824;
																	v826 = bic_r(v799, v825);
																	v827 = any(&v826);
																	if v827 {
																		v829 = id2a5e2dc336eecf4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v826, a0, a1, v39, v785, (-1i64 as i32));
																		v831 = bsl_r(v826, ceq_r(v829, R([vdupq_n_u32(0); 1])), v824);
																		v834 = v831;
																		break 'b172;
																	} else {
																		v834 = v824;
																		break 'b172;
																	}
																}
																'b180: {
																	v835 = v834;
																	v836 = and_r(v799, v835);
																	v837 = bic_r(v799, v836);
																	v838 = bic_r(v837, v786);
																	v839 = any(&v838);
																	if v839 {
																		v841 = i2fe45313edf59eb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v838, a0, a1, v785, v456, a3, a4, v787);
																		v842 = bsl_r(v838, v841, v787);
																		if a2 {
																			v851 = bsl_r(v838, v841, v788);
																			v852 = orr_r(v786, v838);
																			(v845, v846, v847) = (v852, v842, v851);
																			break 'b180;
																		} else {
																			(v845, v846, v847) = (v786, v842, v788);
																			break 'b180;
																		}
																	} else {
																		(v845, v846, v847) = (v786, v787, v788);
																		break 'b180;
																	}
																}
																v848 = bic_r(v799, v845);
																v849 = any(&v848);
																if v849 {
																	v856 = bsl_r(v848, add_r(v785, splat(1u32 as u32)), v785);
																	(v784, v785, v786, v787, v788) = (v848, v856, v845, v846, v847);
																	continue 'l144;
																} else {
																	(v791, v792, v793) = (v845, v846, v847);
																	break 'b152;
																}
															} else {
																(v791, v792, v793) = (v786, v787, v788);
																break 'b152;
															}
														} else {
															(v791, v792, v793) = (v786, v787, v788);
															break 'b152;
														}
													}
													v794 = bic_r(v671, v791);
													v795 = bsl_r(v794, v792, v793);
													v59 = v795;
													break 'b5;
												}
											} else {
												v59 = v670;
												break 'b5;
											}
										}
									} else {
										v59 = v630;
										break 'b5;
									}
								} else {
									v59 = v568;
									break 'b5;
								}
							}
						} else {
							v59 = v477;
							break 'b5;
						}
					} else {
						v59 = v421;
						break 'b5;
					}
				} else {
					v59 = v331;
					break 'b5;
				}
			} else {
				v59 = v92;
				break 'b5;
			}
		} else {
			v59 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v59;
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i839041b885f018de(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v12: R<1>;
	v0 = k;
	v7 = lda_u64(add64(a0, splat64(16u64 as u64)), v0);
	v12 = lda_u32(add64(v7, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	return cat_w(v12, R([vdupq_n_u32(0); 1]));
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i839bbb3deefff09d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(splat(a1 as u32), v57);
	return add_r(v58, mul_r(v51, splat(v18 as u32)));
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83ccb7de266de28c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>) {
	let mut v1: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u32;
	v1 = k;
	v12 = fla((cx.fp as u64).wrapping_add(12544), 24);
	v13 = fla((cx.fp as u64).wrapping_add(13312), 24);
	i4554cc70ee44f76a(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
	v15 = fla((cx.fp as u64).wrapping_add(19456), 24);
	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
	cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13312), &v1, 24);
	v18 = fla((cx.fp as u64).wrapping_add(14080), 48);
	zrob((cx.fp as u64).wrapping_add(14080), &v1, 48);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v21 = ia9b578c315b12559(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v20);
	{ let i = words1(iota(0)); stj_u64(v1, v21, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(14088), 48);
	v24 = fla((cx.fp as u64).wrapping_add(12548), 24);
	v25 = ld_u32(((cx.fp as u64).wrapping_add(12548)) as *const u8, iota(0), 24);
	v26 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v25);
	v27 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v28 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v27);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v26, v28), |j| (((cx.fp as u64).wrapping_add(14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(14096), 48);
	v33 = fla((cx.fp as u64).wrapping_add(12556), 24);
	v34 = ld_u32(((cx.fp as u64).wrapping_add(12556)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v34, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(14104), 48);
	v38 = fla((cx.fp as u64).wrapping_add(12560), 24);
	v39 = ld_u32(((cx.fp as u64).wrapping_add(12560)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v39, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v42 = fla((cx.fp as u64).wrapping_add(14112), 48);
	v43 = fla((cx.fp as u64).wrapping_add(12552), 24);
	v44 = ld_u32(((cx.fp as u64).wrapping_add(12552)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v44, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(14120), 48);
	v48 = fla((cx.fp as u64).wrapping_add(12564), 24);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v49, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v53 = 0u32;
	'l1: loop {
		v55 = (((a3.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v56 = (v55 as u32);
		v58 = ((v53 as u64)).wrapping_mul(8u64);
		v60 = ld_u64(((cx.fp as u64).wrapping_add(14080).wrapping_add((v58 as u64))) as *const u8, iota(0), 48);
		v61 = v56.wrapping_add(40u32);
		v63 = i87671ce4b70b7fd3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a3, v61, a4, v53, v60);
		v64 = any(&v1);
		if v64 {
			v66 = v53.wrapping_add(1u32);
			if v64 {
				if ((v66 < 6u32)) {
					v53 = v66;
					continue 'l1;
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
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d23dc794b7f741(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v31: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i35d5aa60148313fb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		if ((v20 == 0u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			v24 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19, a4);
			v28 = (((a0.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = ic476d70f990fef4a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a1, v28);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83e3ee32f6ca6b41(cx: Cx) {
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i8fc16930e6fadba5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83fa060f6a16bf69(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 352);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 352), l64(a0), &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6192), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6196), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6200), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6188), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6204), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6208), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6212), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6216), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6220), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6224), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6064), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6184), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6152), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6160), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6168), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6176), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(17408), 352);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(5888), &v3, 352);
	return ;
}

/// `consolidate_segments_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8447c5a053ab023c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	v1 = k;
	v6 = (cx.fp as u64).wrapping_add(7424);
	v7 = (cx.fp as u64).wrapping_add(14080);
	iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
	v9 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 208);
	core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 208);
	v12 = (cx.fp as u64).wrapping_add(20736);
	v13 = a1.wrapping_add(4u64);
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v15 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
	v16 = (cx.fp as u64).wrapping_add(7628);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = (cx.fp as u64).wrapping_add(22784);
	iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
	v20 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
	core::ptr::copy((v18 as u64) as *const u8, (v12 as u64) as *mut u8, 64);
	v23 = (((v13 as u64)) as *const u32).read_unaligned();
	v24 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	v25 = (((v16 as u64)) as *const u32).read_unaligned();
	return v25;
}


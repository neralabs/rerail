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

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83abb70047592203(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v264: R<1>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v207: R<1>;
	let mut v293: R<1>;
	let mut v294: u64;
	let mut v295: u64;
	let mut v297: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u64;
	let mut v313: R<1>;
	let mut v315: u32;
	let mut v316: u32;
	let mut v323: R<1>;
	let mut v324: u32;
	let mut v328: u32;
	let mut v329: u64;
	let mut v331: u64;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v338: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: bool;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v342: R<1>;
	let mut v363: u64;
	let mut v364: u64;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v376: R<1>;
	let mut v377: u32;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v401: u32;
	let mut v402: u32;
	let mut v409: R<1>;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u64;
	let mut v416: u32;
	let mut v417: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v230: u32;
	let mut v345: u32;
	let mut v421: u64;
	let mut v422: i64;
	let mut v423: i64;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v350: R<1>;
	let mut v427: i64;
	let mut v428: u64;
	let mut v429: i64;
	let mut v496: bool;
	let mut v811: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: u64;
	let mut v833: u64;
	let mut v834: u32;
	let mut v835: R<1>;
	let mut v839: R<1>;
	let mut v840: u32;
	let mut v841: u64;
	let mut v843: u64;
	let mut v845: u64;
	let mut v847: u64;
	let mut v849: u64;
	let mut v851: u64;
	let mut v853: u64;
	let mut v855: u64;
	let mut v857: u32;
	let mut v858: u32;
	let mut v859: bool;
	let mut v221: u32;
	let mut v353: u32;
	let mut v354: u32;
	let mut v355: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v435: u64;
	let mut v438: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v445: u64;
	let mut v447: u64;
	let mut v450: u32;
	let mut v451: u32;
	let mut v458: R<1>;
	let mut v459: u32;
	let mut v460: u64;
	let mut v462: u64;
	let mut v464: u64;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u32;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v778: u32;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v814: u32;
	let mut v866: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v868: bool;
	let mut v360: R<1>;
	let mut v498: R<2>;
	let mut v508: R<2>;
	let mut v500: u64;
	let mut v501: u64;
	let mut v502: u64;
	let mut v503: u64;
	let mut v506: R<2>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v876: R<1>;
	let mut v878: u32;
	let mut v882: R<1>;
	let mut v883: u32;
	let mut v891: u64;
	let mut v893: u32;
	let mut v894: bool;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v797: u32;
	let mut v798: u32;
	let mut v799: u32;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v936: R<1>;
	let mut v898: R<1>;
	let mut v513: bool;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v939: u32;
	let mut v901: R<1>;
	let mut v903: R<1>;
	let mut v905: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v908: u32;
	let mut v915: R<1>;
	let mut v916: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: u32;
	let mut v928: bool;
	let mut v932: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v555: R<1>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<1>;
	let mut v650: u32;
	let mut v651: u32;
	let mut v658: R<1>;
	let mut v659: u32;
	let mut v663: u32;
	let mut v664: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v569: bool;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v677: u64;
	let mut v680: R<2>;
	let mut v681: R<1>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v691: R<1>;
	let mut v692: u32;
	let mut v700: u64;
	let mut v703: u64;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v640: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v714: u32;
	let mut v715: u32;
	let mut v722: R<1>;
	let mut v723: u32;
	let mut v731: u64;
	let mut v733: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v591: u32;
	let mut v592: u32;
	let mut v599: R<1>;
	let mut v600: u32;
	let mut v601: u64;
	let mut v602: u32;
	let mut v603: u32;
	let mut v606: u64;
	let mut v609: u64;
	let mut v613: u32;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v643: u32;
	let mut v740: bool;
	let mut v741: u64;
	let mut v742: u64;
	let mut v617: R<2>;
	let mut v627: R<2>;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u64;
	let mut v622: u64;
	let mut v625: R<2>;
	let mut v748: R<1>;
	let mut v749: u32;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: u32;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v764: R<1>;
	let mut v765: u32;
	let mut v766: R<1>;
	let mut v628: R<2>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v636: R<1>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (cx.fp as u64).wrapping_add(12544);
						i7c20a8a9ffc253d6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v85);
						v88 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (cx.fp as u64).wrapping_add(57392);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i31134f17d1095b6f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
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
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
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
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v20);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (cx.fp as u64).wrapping_add(57384);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (cx.fp as u64).wrapping_add(57440);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (cx.fp as u64).wrapping_add(67840);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v51, v187);
								v190 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (cx.fp as u64).wrapping_add(59904);
								id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v188, 4294967295u32);
								v194 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 248);
								v196 = (cx.fp as u64).wrapping_add(57856);
								ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v192);
								v198 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v50, v175, v202, 0u32, v153, 0u32, v172, a2);
								if ((!v204)) {
									v213 = orr_r(v173, v9);
									v216 = v213;
									break 'b52;
								} else {
									v216 = v173;
									break 'b52;
								}
							}
							v217 = bic_r(v9, v216);
							v218 = any(&v217);
							if v218 {
								v221 = if any(&v217) { v172.wrapping_add(1u32) } else { v172 };
								if v218 {
									if ((v221 < v61)) {
										(v172, v173) = (v221, v216);
										continue 'l32;
									} else {
										v207 = v216;
										break 'b33;
									}
								} else {
									v207 = v216;
									break 'b33;
								}
							} else {
								v207 = v216;
								break 'b33;
							}
						}
					} else {
						v207 = v154;
						break 'b33;
					}
				}
				v208 = bic_r(v9, v207);
				v209 = any(&v208);
				if v209 {
					v230 = if any(&v208) { v153.wrapping_add(1u32) } else { v153 };
					if v209 {
						if ((v230 < v59)) {
							(v153, v154) = (v230, v207);
							continue 'l17;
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
	} else {
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v261 = add_r(splat(v140 as u32), mul_r(v239, splat(136u32 as u32)));
						if ((v57 == 3u32)) {
							'b46: {
								v293 = add_r(splat(v55 as u32), v239);
								v294 = (cx.fp as u64).wrapping_add(13568);
								v295 = (cx.fp as u64).wrapping_add(57344);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v297 = (cx.fp as u64).wrapping_add(57384);
								v298 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v299 = (cx.fp as u64).wrapping_add(57440);
								v300 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v307 = bsl_r(v238, add_r(splat(v298 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v300 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v240);
								v308 = (words1(v307)[first(&v238) & 7] as u32);
								v309 = (cx.fp as u64).wrapping_add(17664);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v308);
								v311 = (cx.fp as u64).wrapping_add(60928);
								if any(&v238) { core::ptr::copy((v311 as u64) as *const u8, (v309 as u64) as *mut u8, 88); }
								v313 = add_r(splat(v59 as u32), v293);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v315 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v316 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = bsl_r(v238, add_r(splat(v315 as u32), mul_r(add_r(mul_r(add_r(mul_r(v313, splat(v316 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v241);
								v324 = (words1(v323)[first(&v238) & 7] as u32);
								v328 = (((base_on(&v238, (v51.wrapping_add(((v324.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v329 = (cx.fp as u64).wrapping_add(15616);
								i75ab5158d4d90df5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v309, v328);
								v331 = (cx.fp as u64).wrapping_add(80896);
								if any(&v238) { core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64); }
								if any(&v238) { core::ptr::copy((v329 as u64) as *const u8, (v294 as u64) as *mut u8, 64); }
								v334 = add_r(v261, splat(8u32 as u32));
								v335 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v335 == 5u32)) {
									v340 = bsl_r(v238, splat(2u32 as u32), v242);
									v344 = v340;
									break 'b46;
								} else {
									v342 = bsl_r(v238, splat(0u32 as u32), v242);
									v344 = v342;
									break 'b46;
								}
							}
							'b67: {
								v345 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v345 == 5u32)) {
									v348 = bsl_r(v238, v293, v243);
									v352 = v348;
									break 'b67;
								} else {
									v350 = bsl_r(v238, splat(0u32 as u32), v243);
									v352 = v350;
									break 'b67;
								}
							}
							v353 = (words1(v334)[first(&v238) & 7] as u32);
							v354 = (words1(v344)[first(&v238) & 7] as u32);
							v355 = (words1(v239)[first(&v238) & 7] as u32);
							v356 = (words1(v352)[first(&v238) & 7] as u32);
							v357 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a1, v50, v353, v294, v354, v355, v356, 0u32, a2);
							if ((!v357)) {
								v360 = orr_r(v244, v238);
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v360, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						} else {
							v338 = any(&v238);
							if v338 {
								'b59: {
									v363 = (cx.fp as u64).wrapping_add(13312);
									v364 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v366 = (cx.fp as u64).wrapping_add(57384);
									v367 = (((v366 as u64)) as *const u32).read_unaligned();
									v368 = (cx.fp as u64).wrapping_add(57440);
									v369 = (((v368 as u64)) as *const u32).read_unaligned();
									v376 = bsl_r(v238, add_r(splat(v367 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v369 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v245);
									v377 = (words1(v376)[first(&v238) & 7] as u32);
									v378 = (cx.fp as u64).wrapping_add(67840);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v51, v377);
									v380 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
									v382 = (cx.fp as u64).wrapping_add(59904);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v378, 4294967295u32);
									v384 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
									v386 = (cx.fp as u64).wrapping_add(57856);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v382);
									v388 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
									v390 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
									v392 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v390 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									core::ptr::copy((v392 as u64) as *const u8, (v363 as u64) as *mut u8, 64);
									v395 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v363 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
									v397 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v363 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
									v399 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v401 = (((v366 as u64)) as *const u32).read_unaligned();
									v402 = (((v368 as u64)) as *const u32).read_unaligned();
									v409 = bsl_r(v238, add_r(splat(v401 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v402 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v246);
									v410 = (words1(v409)[first(&v238) & 7] as u32);
									v411 = (cx.fp as u64).wrapping_add(25344);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v410);
									v413 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v413 as u64) as *const u8, (v411 as u64) as *mut u8, 88);
									core::ptr::copy((v411 as u64) as *const u8, (v399 as u64) as *mut u8, 88);
									v416 = (words1(v239)[first(&v238) & 7] as u32);
									v417 = i03f37c1a4e82ebe8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v49, v59, v416);
									if ((v63 > 16u32)) {
										v421 = (cx.fp as u64).wrapping_add(22536);
										v422 = (((v421 as u64)) as *const i64).read_unaligned();
										v423 = (((v399 as u64)) as *const i64).read_unaligned();
										if ((v422 >= v423)) {
											v427 = (((v421 as u64)) as *const i64).read_unaligned();
											v428 = (v427 as u64);
											v429 = (((v399 as u64)) as *const i64).read_unaligned();
											if ((v428.wrapping_sub(((v429 as u64))) >= 262144u64)) {
												'b91: {
													v435 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v435 as u64) as *mut u8, 0, 12);
													(((v435 as u64)) as *mut u32).write_unaligned(1u32);
													v438 = (cx.fp as u64).wrapping_add(28932);
													(((v438 as u64)) as *mut u32).write_unaligned(3u32);
													v440 = (cx.fp as u64).wrapping_add(28936);
													(((v440 as u64)) as *mut u32).write_unaligned(4u32);
													v442 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v442 as u64) as *mut u8, 0, 12);
													(((v442 as u64)) as *mut u32).write_unaligned(3u32);
													v445 = (cx.fp as u64).wrapping_add(29444);
													(((v445 as u64)) as *mut u32).write_unaligned(4u32);
													v447 = (cx.fp as u64).wrapping_add(29448);
													(((v447 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v450 = (((v366 as u64)) as *const u32).read_unaligned();
													v451 = (((v368 as u64)) as *const u32).read_unaligned();
													v458 = bsl_r(v238, add_r(splat(v450 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v451 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v247);
													v459 = (words1(v458)[first(&v238) & 7] as u32);
													v460 = (cx.fp as u64).wrapping_add(40192);
													i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, 0u32, v63, v459);
													v462 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v462 as u64) as *const u8, (v460 as u64) as *mut u8, 88);
													v464 = (cx.fp as u64).wrapping_add(32256);
													id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v460, 4294967295u32);
													v466 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v466 as u64) as *const u8, (v464 as u64) as *mut u8, 248);
													v468 = (cx.fp as u64).wrapping_add(30208);
													ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v464);
													v470 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v470 as u64) as *const u8, (v468 as u64) as *mut u8, 64);
													v472 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v468 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
													v474 = (((v472 as u64)) as *const u32).read_unaligned();
													if ((v474 == 0u32)) {
														v498 = bsl_w(v238, splat64(0u64 as u64), v248);
														v508 = v498;
														break 'b91;
													} else {
														v500 = (cx.fp as u64).wrapping_add(57392);
														v501 = (((v500 as u64)) as *const u64).read_unaligned();
														v502 = (cx.fp as u64).wrapping_add(57400);
														v503 = (((v502 as u64)) as *const u64).read_unaligned();
														v506 = bsl_w(v238, splat64(8u64.wrapping_mul(v501.wrapping_add(v503)) as u64), v248);
														v508 = v506;
														break 'b91;
													}
												}
												'b105: {
													v509 = bsl_w(v238, v508, v249);
													v510 = add64(v509, splat64(128u64 as u64));
													v511 = (v417 != 0u32);
													if v511 {
														v513 = i9c2169dd34b93450(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, v63);
														v514 = bsl_r(v238, splat(if v513 { u32::MAX } else { 0 }), splat(if v511 { u32::MAX } else { 0 }));
														v517 = v514;
														break 'b105;
													} else {
														v517 = splat(if v511 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v338 {
														(v519, v520, v521, v522, v523, v524, v525) = (v238, splat(0u32 as u32), v250, v251, v252, v510, splat(3u32 as u32));
														'l112: loop {
															'b119: {
																v526 = cgt_r(v520, splat(0u32 as u32));
																v528 = and_r(v526, splat(if ((v417 == 0u32)) { u32::MAX } else { 0 }));
																v529 = ceq_r(v520, splat(1u32 as u32));
																v534 = orr_r(v528, and_r(and_r(v529, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), v517));
																v535 = and_r(v519, v534);
																v536 = bic_r(v519, v535);
																v537 = bic_r(v536, v244);
																v538 = any(&v537);
																if v538 {
																	v550 = mul64(cat_w(v520, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v552 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v537, v520), 4);
																	(v563, v564, v565, v566, v567, v568) = (v537, v552, v521, v522, v523, splat64(0u64 as u64));
																	'l118: loop {
																		'b130: {
																			v569 = any(&v563);
																			if v569 {
																				v583 = ld_u32((0u64.wrapping_add((v442 as u64))) as *const u8, ix_on(v563, v520), 4);
																				v585 = clt_r(v564, v583);
																				v586 = and_r(v563, v585);
																				v587 = any(&v586);
																				if v587 {
																					'b140: {
																						core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																						v591 = (((v366 as u64)) as *const u32).read_unaligned();
																						v592 = (((v368 as u64)) as *const u32).read_unaligned();
																						v599 = bsl_r(v586, add_r(splat(v591 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v592 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v564), splat(128u32 as u32))), v565);
																						v600 = (words1(v599)[first(&v586) & 7] as u32);
																						v601 = (cx.fp as u64).wrapping_add(54016);
																						v602 = (words1(v239)[first(&v586) & 7] as u32);
																						v603 = (words1(v564)[first(&v586) & 7] as u32);
																						i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, a0, v602, v603, v63, v600);
																						core::ptr::copy((v462 as u64) as *const u8, (v601 as u64) as *mut u8, 88);
																						v606 = (cx.fp as u64).wrapping_add(46080);
																						id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v601, 4294967295u32);
																						core::ptr::copy((v466 as u64) as *const u8, (v606 as u64) as *mut u8, 248);
																						v609 = (cx.fp as u64).wrapping_add(44032);
																						ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v606);
																						core::ptr::copy((v470 as u64) as *const u8, (v609 as u64) as *mut u8, 64);
																						core::ptr::copy((v609 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
																						v613 = (((v472 as u64)) as *const u32).read_unaligned();
																						if ((v613 == 0u32)) {
																							v617 = bsl_w(v586, splat64(0u64 as u64), v566);
																							v627 = v617;
																							break 'b140;
																						} else {
																							v619 = (cx.fp as u64).wrapping_add(57392);
																							v620 = (((v619 as u64)) as *const u64).read_unaligned();
																							v621 = (cx.fp as u64).wrapping_add(57400);
																							v622 = (((v621 as u64)) as *const u64).read_unaligned();
																							v625 = bsl_w(v586, splat64(8u64.wrapping_mul(v620.wrapping_add(v622)) as u64), v566);
																							v627 = v625;
																							break 'b140;
																						}
																					}
																					v628 = bsl_w(v586, v627, v567);
																					v631 = bsl_w(v586, add64(v568, add64(v628, splat64(128u64 as u64))), v568);
																					v632 = bic_r(v586, v244);
																					v633 = any(&v632);
																					if v633 {
																						v636 = bsl_r(v632, add_r(v564, splat(1u32 as u32)), v564);
																						(v563, v564, v565, v566, v567, v568) = (v632, v636, v599, v627, v628, v631);
																						continue 'l118;
																					} else {
																						(v571, v572, v573, v574) = (v631, v599, v627, v628);
																						break 'b130;
																					}
																				} else {
																					(v571, v572, v573, v574) = (v568, v565, v566, v567);
																					break 'b130;
																				}
																			} else {
																				(v571, v572, v573, v574) = (v568, v565, v566, v567);
																				break 'b130;
																			}
																		}
																		v575 = bic_r(v537, v244);
																		v577 = lt64(v571, v524);
																		v578 = and_r(v575, v577);
																		v579 = bsl_w(v578, v571, v524);
																		v580 = bsl_r(v578, v520, v525);
																		(v555, v556, v557, v558, v559) = (v572, v573, v574, v579, v580);
																		break 'b119;
																	}
																} else {
																	(v555, v556, v557, v558, v559) = (v521, v522, v523, v524, v525);
																	break 'b119;
																}
															}
															v560 = bic_r(v519, v244);
															v561 = any(&v560);
															if v561 {
																v640 = bsl_r(v560, add_r(v520, splat(1u32 as u32)), v520);
																if v561 {
																	v643 = (words1(v640)[first(&v560) & 7] as u32);
																	if ((v643 < 3u32)) {
																		(v519, v520, v521, v522, v523, v524, v525) = (v560, v640, v555, v556, v557, v558, v559);
																		continue 'l112;
																	} else {
																		(v540, v541, v542, v543) = (v559, v555, v556, v557);
																		break 'b113;
																	}
																} else {
																	(v540, v541, v542, v543) = (v559, v555, v556, v557);
																	break 'b113;
																}
															} else {
																(v540, v541, v542, v543) = (v559, v555, v556, v557);
																break 'b113;
															}
														}
													} else {
														(v540, v541, v542, v543) = (splat(3u32 as u32), v250, v251, v252);
														break 'b113;
													}
												}
												v544 = bic_r(v238, v244);
												v545 = any(&v544);
												if v545 {
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v650 = (((v366 as u64)) as *const u32).read_unaligned();
													v651 = (((v368 as u64)) as *const u32).read_unaligned();
													v658 = bsl_r(v544, add_r(splat(v650 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v651 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v253);
													v659 = (words1(v658)[first(&v544) & 7] as u32);
													v663 = (((v51.wrapping_add(((v659.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v664 = (v663 != 0u32);
													v665 = clt_r(v540, splat(3u32 as u32));
													v666 = ceq_r(v540, splat(1u32 as u32));
													v672 = and_r(v665, ceq_r(and_r(and_r(v666, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), splat(if v664 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v673 = and_r(v544, v672);
													v674 = any(&v673);
													if v674 {
														'b133: {
															v677 = (cx.fp as u64).wrapping_add(43520);
															v680 = add64(splat64(v435 as u64), mul64(cat_w(v540, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v681 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
															v683 = (((v366 as u64)) as *const u32).read_unaligned();
															v684 = (((v368 as u64)) as *const u32).read_unaligned();
															v691 = bsl_r(v673, add_r(splat(v683 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v684 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v681), splat(128u32 as u32))), v254);
															v692 = (words1(v691)[first(&v673) & 7] as u32);
															i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v51, v692);
															core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
															id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v378, 4294967295u32);
															core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
															ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v382);
															core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
															core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
															v700 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v390 as u64) as *const u8, (v700 as u64) as *mut u8, 64);
															core::ptr::copy((v700 as u64) as *const u8, (v677 as u64) as *mut u8, 64);
															v703 = (cx.fp as u64).wrapping_add(47616);
															v704 = v666;
															v705 = and_r(v673, v704);
															v706 = bic_r(v673, v704);
															v707 = bsl_w(v705, splat64(v677 as u64), v255);
															v708 = any(&v706);
															if v708 {
																v711 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v706, v540), 4);
																v712 = add_r(v711, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																v714 = (((v366 as u64)) as *const u32).read_unaligned();
																v715 = (((v368 as u64)) as *const u32).read_unaligned();
																v722 = bsl_r(v706, add_r(splat(v714 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v715 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v712), splat(128u32 as u32))), v256);
																v723 = (words1(v722)[first(&v706) & 7] as u32);
																i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v51, v723);
																core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
																id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v378, 4294967295u32);
																core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
																ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v382);
																core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
																core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
																v731 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v390 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
																v733 = bsl_w(v706, splat64(v731 as u64), v707);
																(v736, v737) = (v733, v722);
																break 'b133;
															} else {
																(v736, v737) = (v707, v256);
																break 'b133;
															}
														}
														{ let f = l64(v736); core::ptr::copy(f[first(&v673) & 7] as *const u8, (v703 as u64) as *mut u8, 64); }
														v740 = (words1(cne_r(v540, splat(1u32 as u32)))[first(&v673) & 7] != 0);
														v741 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v677, v703, v740);
														v742 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v363, v363, false);
														if ((v741 < v742)) {
															core::ptr::copy((v677 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
															core::ptr::copy((v703 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
															v748 = bsl_r(v706, splat(18u32 as u32), bsl_r(v705, splat(0u32 as u32), v257));
															v749 = (words1(v748)[first(&v673) & 7] as u32);
															v750 = bsl_r(v673, splat(v749 as u32), splat(0u32 as u32));
															v752 = ceq_r(v540, splat(0u32 as u32));
															v753 = and_r(v673, v752);
															v754 = bic_r(v673, v752);
															v756 = bsl_r(v754, splat(1u32 as u32), bsl_r(v753, splat(0u32 as u32), v258));
															v757 = (words1(v756)[first(&v673) & 7] as u32);
															v758 = bsl_r(v673, splat(v757 as u32), splat(0u32 as u32));
															v759 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															v760 = bsl_r(v673, v759, splat(0u32 as u32));
															v761 = bsl_r(v705, splat(0u32 as u32), v259);
															v762 = ld_u32(base_on(&v706, 0u64.wrapping_add((v435 as u64))), ix_on(v706, v540), 4);
															v764 = bsl_r(v706, add_r(v762, splat(1u32 as u32)), v761);
															v765 = (words1(v764)[first(&v673) & 7] as u32);
															v766 = bsl_r(v673, splat(v765 as u32), splat(0u32 as u32));
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, v750, v758, v760, v766, v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v748, v756, v764);
															break 'b59;
														} else {
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v257, v258, v259);
															break 'b59;
														}
													} else {
														(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v254, v255, v256, v257, v258, v259);
														break 'b59;
													}
												} else {
													(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v253, v254, v255, v256, v257, v258, v259);
													break 'b59;
												}
											} else {
												(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
												break 'b59;
											}
										} else {
											(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
											break 'b59;
										}
									} else {
										(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
										break 'b59;
									}
								}
								v496 = any(&v478);
								if v496 {
									v769 = add_r(v261, splat(0u32 as u32));
									{ let i = words1(v769); stj_u32(v478, v479, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v773 = add_r(v261, splat(4u32 as u32));
									{ let i = words1(v773); stj_u32(v478, v480, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v778 = (words1(add_r(v261, splat(8u32 as u32)))[first(&v478) & 7] as u32);
									v779 = (words1(v239)[first(&v478) & 7] as u32);
									v780 = (words1(v481)[first(&v478) & 7] as u32);
									v781 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v478, a1, v50, v778, v395, 0u32, v779, v780, 0u32, a2);
									v783 = ceq_r(v781, R([vdupq_n_u32(0); 1]));
									v784 = and_r(v478, v783);
									v785 = orr_r(v244, v784);
									v786 = bic_r(v478, v785);
									v787 = any(&v786);
									if v787 {
										'b100: {
											v790 = cne_r(v479, splat(0u32 as u32));
											v791 = v790;
											v792 = and_r(v786, v791);
											v793 = any(&v792);
											if v793 {
												v797 = (words1(add_r(v261, splat(72u32 as u32)))[first(&v792) & 7] as u32);
												v798 = (words1(v239)[first(&v792) & 7] as u32);
												v799 = (words1(v482)[first(&v792) & 7] as u32);
												v800 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v792, a1, v50, v797, v397, 0u32, v798, v799, 0u32, a2);
												v802 = bsl_r(v792, ceq_r(v800, R([vdupq_n_u32(0); 1])), v790);
												v805 = v802;
												break 'b100;
											} else {
												v805 = v790;
												break 'b100;
											}
										}
										v806 = v805;
										v807 = and_r(v786, v806);
										v808 = orr_r(v785, v807);
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v808, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									} else {
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v785, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									}
								} else {
									(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
									break 'b49;
								}
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						}
					}
					v290 = bic_r(v238, v270);
					v291 = any(&v290);
					if v291 {
						v811 = bsl_r(v290, add_r(v239, splat(1u32 as u32)), v239);
						if v291 {
							v814 = (words1(v811)[first(&v290) & 7] as u32);
							if ((v814 < v59)) {
								(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v290, v811, v271, v272, v273, v274, v270, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289);
								continue 'l18;
							} else {
								v264 = v270;
								break 'b19;
							}
						} else {
							v264 = v270;
							break 'b19;
						}
					} else {
						v264 = v270;
						break 'b19;
					}
				}
			} else {
				v264 = v20;
				break 'b19;
			}
		}
		v265 = bic_r(v9, v264);
		v266 = any(&v265);
		if v266 {
			if v266 {
				if v73 {
					(v822, v823, v824, v825, v826, v827) = (v265, splat(0u32 as u32), splat(v19 as u32), v264, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v829 = add_r(splat(v150 as u32), mul_r(v823, splat(200u32 as u32)));
							v830 = add_r(v829, splat(8u32 as u32));
							v831 = (cx.fp as u64).wrapping_add(57344);
							if any(&v822) { core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104); }
							v833 = (cx.fp as u64).wrapping_add(57392);
							v834 = (((base_on(&v822, (v833 as u64)) as u64)) as *const u32).read_unaligned();
							v835 = mul_r(splat(2u32 as u32), v823);
							v839 = bsl_r(v822, add_r(splat(v834 as u32), mul_r(add_r(v835, splat(0u32 as u32)), splat(128u32 as u32))), v824);
							v840 = (words1(v839)[first(&v822) & 7] as u32);
							v841 = (cx.fp as u64).wrapping_add(67840);
							i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v840);
							v843 = (cx.fp as u64).wrapping_add(76288);
							if any(&v822) { core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88); }
							v845 = (cx.fp as u64).wrapping_add(59904);
							id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
							v847 = (cx.fp as u64).wrapping_add(88064);
							if any(&v822) { core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248); }
							v849 = (cx.fp as u64).wrapping_add(57856);
							ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
							v851 = (cx.fp as u64).wrapping_add(85504);
							if any(&v822) { core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64); }
							v853 = (cx.fp as u64).wrapping_add(70656);
							if any(&v822) { core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64); }
							v855 = (cx.fp as u64).wrapping_add(13312);
							if any(&v822) { core::ptr::copy((v853 as u64) as *const u8, (v855 as u64) as *mut u8, 64); }
							v857 = (words1(v830)[first(&v822) & 7] as u32);
							v858 = (words1(v823)[first(&v822) & 7] as u32);
							v859 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v857, v855, 1u32, v858, 0u32, 0u32, a2);
							if ((!v859)) {
								v866 = orr_r(v825, v822);
								(v870, v871, v872) = (v866, v826, v827);
								break 'b86;
							} else {
								v868 = any(&v822);
								if v868 {
									v876 = add_r(v829, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
									v878 = (((v833 as u64)) as *const u32).read_unaligned();
									v882 = bsl_r(v822, add_r(splat(v878 as u32), mul_r(add_r(v835, splat(1u32 as u32)), splat(128u32 as u32))), v826);
									v883 = (words1(v882)[first(&v822) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v883);
									core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
									id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
									core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
									core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
									core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
									v891 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v853 as u64) as *const u8, (v891 as u64) as *mut u8, 64);
									v893 = (words1(v876)[first(&v822) & 7] as u32);
									v894 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v893, v891, 1u32, v858, 1u32, 0u32, a2);
									if ((!v894)) {
										v898 = orr_r(v825, v822);
										(v870, v871, v872) = (v898, v882, v827);
										break 'b86;
									} else {
										if v868 {
											v901 = add_r(v829, splat(136u32 as u32));
											v903 = add_r(splat(v59.wrapping_add(v65) as u32), v823);
											core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
											v905 = (cx.fp as u64).wrapping_add(57384);
											v906 = (((v905 as u64)) as *const u32).read_unaligned();
											v907 = (cx.fp as u64).wrapping_add(57440);
											v908 = (((v907 as u64)) as *const u32).read_unaligned();
											v915 = bsl_r(v822, add_r(splat(v906 as u32), mul_r(add_r(mul_r(add_r(mul_r(v903, splat(v908 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v827);
											v916 = (words1(v915)[first(&v822) & 7] as u32);
											i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v916);
											core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
											id54c02c9a287288a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
											core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
											ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
											core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
											core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
											v924 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v853 as u64) as *const u8, (v924 as u64) as *mut u8, 64);
											v926 = (words1(v901)[first(&v822) & 7] as u32);
											v927 = (words1(v903)[first(&v822) & 7] as u32);
											v928 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v926, v924, 0u32, v927, 0u32, 0u32, a2);
											if ((!v928)) {
												v932 = orr_r(v825, v822);
												(v870, v871, v872) = (v932, v882, v915);
												break 'b86;
											} else {
												(v870, v871, v872) = (v825, v882, v915);
												break 'b86;
											}
										} else {
											(v870, v871, v872) = (v825, v882, v827);
											break 'b86;
										}
									}
								} else {
									(v870, v871, v872) = (v825, v826, v827);
									break 'b86;
								}
							}
						}
						v873 = bic_r(v822, v870);
						v874 = any(&v873);
						if v874 {
							v936 = bsl_r(v873, add_r(v823, splat(1u32 as u32)), v823);
							if v874 {
								v939 = (words1(v936)[first(&v873) & 7] as u32);
								if ((v939 < v55)) {
									(v822, v823, v824, v825, v826, v827) = (v873, v936, v839, v870, v871, v872);
									continue 'l62;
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


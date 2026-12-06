//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffc5bca9965beac4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v17: u32;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v76: R<1>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<1>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: u64;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: u64;
	let mut v205: i64;
	let mut v206: i64;
	let mut v207: i64;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: u64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: u64;
	let mut v266: u64;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v321: i64;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v332: bool;
	let mut v752: u64;
	let mut v753: u64;
	let mut v754: R<1>;
	let mut v755: u64;
	let mut v756: u64;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v359: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v372: u64;
	let mut v373: u64;
	let mut v374: u64;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v427: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v400: i64;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v447: u64;
	let mut v448: u64;
	let mut v449: u64;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v469: u64;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v477: i64;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v679: i64;
	let mut v680: R<2>;
	let mut v681: i64;
	let mut v683: i64;
	let mut v685: u64;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v695: R<1>;
	let mut v696: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v528: bool;
	let mut v705: u32;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v541: i64;
	let mut v542: R<2>;
	let mut v543: i64;
	let mut v545: i64;
	let mut v547: u64;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v662: i64;
	let mut v663: R<2>;
	let mut v664: i64;
	let mut v667: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v594: i64;
	let mut v595: R<2>;
	let mut v596: i64;
	let mut v598: i64;
	let mut v600: u64;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v722: i64;
	let mut v723: i64;
	let mut v726: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v610: R<1>;
	let mut v611: u32;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v739: u32;
	let mut v620: u32;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v637: i64;
	let mut v638: i64;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v654: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v57 = i7fd3bdd4325e139a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if v57 {
			v59 = i02c11af3b51a90ce(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a1, a2, a3);
			v76 = v59;
			break 'b3;
		} else {
			'b6: {
				v61 = a0.wrapping_add(24u64);
				v62 = (((v61 as u64)) as *const u64).read_unaligned();
				v63 = a0.wrapping_add(8u64);
				v64 = (((v63 as u64)) as *const u64).read_unaligned();
				v65 = a0.wrapping_add(40u64);
				v66 = (((v63 as u64)) as *const u64).read_unaligned();
				v67 = id89d31266a2c5596(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v64, v65, v66, a2);
				v72 = (((v62.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v67)) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((v72 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v81, v82, v83) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v81, v82, v83) = (v1, v6, v17);
					break 'b6;
				}
			}
			v84 = any(&v81);
			if v84 {
				v86 = (((v63 as u64)) as *const u64).read_unaligned();
				v87 = (((v63 as u64)) as *const u64).read_unaligned();
				v88 = i0a0244a36a5694e4(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v81, v86, v65, v87, splat(a2 as u32));
				(v91, v92, v93, v94) = (v81, v88, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v95 = any(&v91);
						if v95 {
							v106 = cne_r(v92, splat(4294967295u32 as u32));
							v107 = and_r(v91, v106);
							v108 = any(&v107);
							if v108 {
								v111 = (((v61 as u64)) as *const u64).read_unaligned();
								v112 = (((v63 as u64)) as *const u64).read_unaligned();
								v113 = (((v63 as u64)) as *const u64).read_unaligned();
								v114 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v107, v112, v65, v113, v92);
								v116 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v114));
								v119 = ld_u32((0u64.wrapping_add((v111 as u64))) as *const u8, ix_on(v107, v116), 1);
								v124 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v119, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v125 = and_r(v107, v124);
								v127 = ceq_r(v93, splat(0u32 as u32));
								v128 = bic_r(v125, v127);
								v130 = bsl_r(v125, bsl_r(v128, v94, v92), v94);
								v132 = bsl_r(v125, add_r(v93, splat(1u32 as u32)), v93);
								v133 = bic_r(v107, v82);
								v134 = any(&v133);
								if v134 {
									v137 = (((v63 as u64)) as *const u64).read_unaligned();
									v138 = (((v63 as u64)) as *const u64).read_unaligned();
									v139 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v133, v137, v65, v138, v92);
									v140 = (((v63 as u64)) as *const u64).read_unaligned();
									v141 = (((v63 as u64)) as *const u64).read_unaligned();
									v142 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v133, v140, v65, v141, splat(a2 as u32));
									v144 = clt_r(v139, v142);
									v145 = bic_r(v133, v144);
									v146 = bsl_r(v145, splat(4294967295u32 as u32), v139);
									(v91, v92, v93, v94) = (v133, v146, v132, v130);
									continue 'l9;
								} else {
									(v97, v98) = (v132, v130);
									break 'b14;
								}
							} else {
								(v97, v98) = (v93, v94);
								break 'b14;
							}
						} else {
							(v97, v98) = (v93, v94);
							break 'b14;
						}
					}
					'b19: {
						v99 = bic_r(v81, v82);
						v101 = cne_r(v97, splat(1u32 as u32));
						v102 = and_r(v99, v101);
						v103 = any(&v102);
						if v103 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v150 = bsl_r(v102, splat(5u32 as u32), splat(v83 as u32));
							v151 = orr_r(v82, v102);
							(v154, v155) = (v151, v150);
							break 'b19;
						} else {
							(v154, v155) = (v82, splat(v83 as u32));
							break 'b19;
						}
					}
					v156 = bic_r(v99, v154);
					v157 = any(&v156);
					if v157 {
						'b24: {
							v159 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v156, a0, v98, 29u32);
							v161 = cne_r(v159, splat(4294967295u32 as u32));
							v162 = and_r(v156, v161);
							v163 = any(&v162);
							if v163 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v98)[last(&v162)] as u32));
								v167 = bsl_r(v162, splat(6u32 as u32), v155);
								v168 = orr_r(v154, v162);
								(v171, v172) = (v168, v167);
								break 'b24;
							} else {
								(v171, v172) = (v154, v155);
								break 'b24;
							}
						}
						v173 = bic_r(v156, v171);
						v174 = any(&v173);
						if v174 {
							'b29: {
								v176 = if63fe49b7508613d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v173, a0, a2, 28u32);
								v178 = cne_r(v176, splat(4294967295u32 as u32));
								v179 = and_r(v173, v178);
								v180 = any(&v179);
								if v180 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v184 = bsl_r(v179, splat(7u32 as u32), v172);
									v185 = orr_r(v171, v179);
									(v188, v189) = (v185, v184);
									break 'b29;
								} else {
									(v188, v189) = (v171, v172);
									break 'b29;
								}
							}
							v190 = bic_r(v173, v188);
							v191 = any(&v190);
							if v191 {
								v193 = (cx.fp as u64).wrapping_add(1792);
								v194 = i151dc0ee7686105f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v190, a0, v98, v193, a3);
								v196 = cne_r(v194, splat(4294967295u32 as u32));
								v197 = and_r(v190, v196);
								v198 = bsl_r(v197, v194, v189);
								v199 = orr_r(v188, v197);
								v200 = bic_r(v190, v199);
								v201 = any(&v200);
								if v201 {
									'b36: {
										v204 = a0.wrapping_add(176u64);
										v205 = (((v204 as u64)) as *const i64).read_unaligned();
										v206 = (a2 as i64);
										v207 = (((v193 as u64)) as *const i64).read_unaligned();
										i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a1, 0u32, splat64(v205 as u64), splat64(v206 as u64), splat64(v207 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v209 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a0, v98, 30u32);
										v211 = cne_r(v209, splat(4294967295u32 as u32));
										v212 = and_r(v200, v211);
										v213 = any(&v212);
										if v213 {
											v216 = ia4dfe38ec4c6be7a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v212, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v209, a3);
											v218 = cne_r(v216, splat(4294967295u32 as u32));
											v219 = and_r(v212, v218);
											v220 = bsl_r(v219, v216, v198);
											v221 = orr_r(v199, v219);
											(v224, v225) = (v221, v220);
											break 'b36;
										} else {
											(v224, v225) = (v199, v198);
											break 'b36;
										}
									}
									v226 = bic_r(v200, v224);
									v227 = any(&v226);
									if v227 {
										v229 = if63fe49b7508613d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v226, a0, a2, 27u32);
										v231 = ceq_r(v229, splat(4294967295u32 as u32));
										v232 = and_r(v226, v231);
										v233 = bsl_r(v232, splat(4294967295u32 as u32), v225);
										v234 = orr_r(v224, v232);
										v235 = bic_r(v226, v234);
										v236 = any(&v235);
										if v236 {
											'b43: {
												v239 = (((v61 as u64)) as *const u64).read_unaligned();
												v240 = (((v63 as u64)) as *const u64).read_unaligned();
												v241 = (((v63 as u64)) as *const u64).read_unaligned();
												v242 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v235, v240, v65, v241, v229);
												v244 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v242));
												v247 = ld_u32((0u64.wrapping_add((v239 as u64))) as *const u8, ix_on(v235, v244), 1);
												v250 = cne_r(and_r(v247, splat(65535u32 as u32)), splat(23u32 as u32));
												v251 = and_r(v235, v250);
												v252 = any(&v251);
												if v252 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v229)[last(&v251)] as u32));
													v256 = bsl_r(v251, splat(8u32 as u32), v233);
													v257 = orr_r(v234, v251);
													(v260, v261) = (v257, v256);
													break 'b43;
												} else {
													(v260, v261) = (v234, v233);
													break 'b43;
												}
											}
											v262 = bic_r(v235, v260);
											v263 = any(&v262);
											if v263 {
												v265 = (((v63 as u64)) as *const u64).read_unaligned();
												v266 = (((v63 as u64)) as *const u64).read_unaligned();
												v267 = i0a0244a36a5694e4(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v262, v265, v65, v266, v229);
												(v270, v271, v272, v273, v274) = (v262, v267, v260, splat((0i64 as i32) as u32), v261);
												'l46: loop {
													'b51: {
														v275 = any(&v270);
														if v275 {
															v283 = cne_r(v271, splat(4294967295u32 as u32));
															v284 = and_r(v270, v283);
															v285 = any(&v284);
															if v285 {
																'b56: {
																	v288 = i69873713621c946e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v284, a0, v271);
																	v290 = ceq_r(v288, R([vdupq_n_u32(0); 1]));
																	v291 = and_r(v284, v290);
																	v292 = bic_r(v284, v291);
																	v293 = bic_r(v292, v272);
																	v294 = any(&v293);
																	if v294 {
																		'b57: {
																			v297 = (((v61 as u64)) as *const u64).read_unaligned();
																			v298 = (((v63 as u64)) as *const u64).read_unaligned();
																			v299 = (((v63 as u64)) as *const u64).read_unaligned();
																			v300 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v293, v298, v65, v299, v271);
																			v302 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v300));
																			v305 = ld_u32((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v293, v302), 1);
																			v306 = and_r(v305, splat(65535u32 as u32));
																			v308 = ceq_r(v306, splat(25u32 as u32));
																			v309 = and_r(v293, v308);
																			v310 = bic_r(v293, v308);
																			v311 = any(&v309);
																			if v311 {
																				v321 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v322 = i348e6cf4afe556c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v309, a0, a1, a2, v273, v321, v271, a3);
																				v324 = cne_r(v322, splat(4294967295u32 as u32));
																				v325 = and_r(v309, v324);
																				v326 = bsl_r(v325, v322, v274);
																				v327 = orr_r(v272, v325);
																				(v330, v331) = (v326, v327);
																				break 'b57;
																			} else {
																				(v330, v331) = (v274, v272);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v332 = any(&v310);
																			if v332 {
																				'b67: {
																					v335 = ceq_r(v306, splat(26u32 as u32));
																					v336 = and_r(v310, v335);
																					v337 = bic_r(v310, v335);
																					v338 = any(&v336);
																					if v338 {
																						'b68: {
																							v350 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v336, a0, v271, 33u32);
																							v352 = ceq_r(v350, splat(4294967295u32 as u32));
																							v353 = and_r(v336, v352);
																							v354 = any(&v353);
																							if v354 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v353)] as u32));
																								v362 = bsl_r(v353, splat(9u32 as u32), v330);
																								v363 = orr_r(v331, v353);
																								(v366, v367) = (v363, v362);
																								break 'b68;
																							} else {
																								(v366, v367) = (v331, v330);
																								break 'b68;
																							}
																						}
																						v368 = bic_r(v336, v291);
																						v369 = bic_r(v368, v366);
																						v370 = any(&v369);
																						if v370 {
																							'b80: {
																								v372 = (((v61 as u64)) as *const u64).read_unaligned();
																								v373 = (((v63 as u64)) as *const u64).read_unaligned();
																								v374 = (((v63 as u64)) as *const u64).read_unaligned();
																								v375 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v369, v373, v65, v374, v350);
																								v377 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v375));
																								v380 = ld_u32((0u64.wrapping_add((v372 as u64))) as *const u8, ix_on(v369, v377), 1);
																								v383 = cne_r(and_r(v380, splat(65535u32 as u32)), splat(25u32 as u32));
																								v384 = and_r(v369, v383);
																								v385 = any(&v384);
																								if v385 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v350)[last(&v384)] as u32));
																									v389 = bsl_r(v384, splat(10u32 as u32), v367);
																									v390 = orr_r(v366, v384);
																									(v393, v394) = (v390, v389);
																									break 'b80;
																								} else {
																									(v393, v394) = (v366, v367);
																									break 'b80;
																								}
																							}
																							v395 = bic_r(v369, v291);
																							v396 = bic_r(v395, v393);
																							v397 = any(&v396);
																							if v397 {
																								v400 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v401 = i348e6cf4afe556c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v396, a0, a1, a2, v273, v400, v350, a3);
																								v403 = cne_r(v401, splat(4294967295u32 as u32));
																								v404 = and_r(v396, v403);
																								v405 = bsl_r(v404, v401, v394);
																								v406 = orr_r(v393, v404);
																								(v357, v358) = (v405, v406);
																								break 'b67;
																							} else {
																								(v357, v358) = (v394, v393);
																								break 'b67;
																							}
																						} else {
																							(v357, v358) = (v367, v366);
																							break 'b67;
																						}
																					} else {
																						(v357, v358) = (v330, v331);
																						break 'b67;
																					}
																				}
																				v359 = any(&v337);
																				if v359 {
																					'b79: {
																						v410 = ceq_r(v306, splat(27u32 as u32));
																						v411 = and_r(v337, v410);
																						v412 = bic_r(v337, v410);
																						v413 = any(&v411);
																						if v413 {
																							'b81: {
																								v416 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v411, a0, v271, 35u32);
																								v418 = ceq_r(v416, splat(4294967295u32 as u32));
																								v419 = and_r(v411, v418);
																								v420 = any(&v419);
																								if v420 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v419)] as u32));
																									v430 = bsl_r(v419, splat(11u32 as u32), v357);
																									v431 = orr_r(v358, v419);
																									(v434, v435) = (v431, v430);
																									break 'b81;
																								} else {
																									(v434, v435) = (v358, v357);
																									break 'b81;
																								}
																							}
																							v436 = bic_r(v411, v291);
																							v437 = bic_r(v436, v434);
																							v438 = any(&v437);
																							if v438 {
																								'b90: {
																									v440 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v437, a0, v271, 36u32);
																									v442 = ceq_r(v440, splat(4294967295u32 as u32));
																									v443 = bic_r(v437, v442);
																									v444 = any(&v443);
																									if v444 {
																										v447 = (((v61 as u64)) as *const u64).read_unaligned();
																										v448 = (((v63 as u64)) as *const u64).read_unaligned();
																										v449 = (((v63 as u64)) as *const u64).read_unaligned();
																										v450 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v443, v448, v65, v449, v440);
																										v452 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v450));
																										v455 = ld_u32((0u64.wrapping_add((v447 as u64))) as *const u8, ix_on(v443, v452), 1);
																										v457 = bsl_r(v443, and_r(v455, splat(65535u32 as u32)), splat(0u32 as u32));
																										v460 = v457;
																										break 'b90;
																									} else {
																										v460 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v461 = ceq_r(v460, splat(31u32 as u32));
																									v463 = orr_r(v461, ceq_r(v460, splat(32u32 as u32)));
																									v464 = v463;
																									v465 = and_r(v437, v464);
																									v466 = any(&v465);
																									if v466 {
																										v469 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																										v471 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v416));
																										v474 = ld_u32((0u64.wrapping_add((v469 as u64))) as *const u8, ix_on(v465, v471), 1);
																										v475 = cat_w(v474, R([vdupq_n_u32(0); 1]));
																										v477 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v479 = bsl_r(v465, eq64(v475, splat64(v477 as u64)), v463);
																										v482 = v479;
																										break 'b93;
																									} else {
																										v482 = v463;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v483 = v482;
																									v484 = and_r(v437, v483);
																									v485 = any(&v484);
																									if v485 {
																										'b99: {
																											v487 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v271, 34u32);
																											v489 = ceq_r(v487, splat(4294967295u32 as u32));
																											v490 = and_r(v484, v489);
																											v491 = any(&v490);
																											if v491 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v490)] as u32));
																												v503 = bsl_r(v490, splat(12u32 as u32), v435);
																												v504 = orr_r(v434, v490);
																												(v507, v508) = (v504, v503);
																												break 'b99;
																											} else {
																												(v507, v508) = (v434, v435);
																												break 'b99;
																											}
																										}
																										v509 = bic_r(v484, v291);
																										v510 = bic_r(v509, v507);
																										v511 = any(&v510);
																										if v511 {
																											'b111: {
																												v513 = v461;
																												v514 = and_r(v510, v513);
																												v515 = bic_r(v510, v513);
																												v516 = any(&v514);
																												if v516 {
																													'b114: {
																														v519 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v514, a0, v440, 39u32);
																														v521 = ceq_r(v519, splat(4294967295u32 as u32));
																														v522 = and_r(v514, v521);
																														v523 = any(&v522);
																														if v523 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v440)[last(&v522)] as u32));
																															v531 = bsl_r(v522, splat(16u32 as u32), v508);
																															v532 = orr_r(v507, v522);
																															(v535, v536) = (v532, v531);
																															break 'b114;
																														} else {
																															(v535, v536) = (v507, v508);
																															break 'b114;
																														}
																													}
																													v537 = bic_r(v514, v291);
																													v538 = bic_r(v537, v535);
																													v539 = any(&v538);
																													if v539 {
																														v541 = (((v204 as u64)) as *const i64).read_unaligned();
																														v542 = sx64(v273);
																														v543 = ((-1i64 as i32) as i64);
																														v545 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v547 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																														v549 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v519));
																														v552 = ld_u32((0u64.wrapping_add((v547 as u64))) as *const u8, ix_on(v538, v549), 1);
																														i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v538, a1, 1u32, splat64(v541 as u64), splat64(v206 as u64), v542, splat64(v543 as u64), splat64(v545 as u64), cat_w(v552, R([vdupq_n_u32(0); 1])));
																														v555 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v538, a0, v440, 30u32);
																														v557 = cne_r(v555, splat(4294967295u32 as u32));
																														v558 = and_r(v538, v557);
																														v559 = any(&v558);
																														if v559 {
																															v562 = ia4dfe38ec4c6be7a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v558, a0, a1, splat(a2 as u32), v273, v555, a3);
																															v564 = cne_r(v562, splat(4294967295u32 as u32));
																															v565 = and_r(v558, v564);
																															v566 = bsl_r(v565, v562, v536);
																															v567 = orr_r(v535, v565);
																															(v526, v527) = (v566, v567);
																															break 'b111;
																														} else {
																															(v526, v527) = (v536, v535);
																															break 'b111;
																														}
																													} else {
																														(v526, v527) = (v536, v535);
																														break 'b111;
																													}
																												} else {
																													(v526, v527) = (v508, v507);
																													break 'b111;
																												}
																											}
																											'b122: {
																												v528 = any(&v515);
																												if v528 {
																													'b127: {
																														v570 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v515, a0, v440, 35u32);
																														v572 = ceq_r(v570, splat(4294967295u32 as u32));
																														v573 = and_r(v515, v572);
																														v574 = any(&v573);
																														if v574 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v440)[last(&v573)] as u32));
																															v584 = bsl_r(v573, splat(17u32 as u32), v526);
																															v585 = orr_r(v527, v573);
																															(v588, v589) = (v585, v584);
																															break 'b127;
																														} else {
																															(v588, v589) = (v527, v526);
																															break 'b127;
																														}
																													}
																													v590 = bic_r(v515, v291);
																													v591 = bic_r(v590, v588);
																													v592 = any(&v591);
																													if v592 {
																														v594 = (((v204 as u64)) as *const i64).read_unaligned();
																														v595 = sx64(v273);
																														v596 = ((-1i64 as i32) as i64);
																														v598 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v600 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																														v602 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v570));
																														v605 = ld_u32((0u64.wrapping_add((v600 as u64))) as *const u8, ix_on(v591, v602), 1);
																														i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v591, a1, 1u32, splat64(v594 as u64), splat64(v206 as u64), v595, splat64(v596 as u64), splat64(v598 as u64), cat_w(v605, R([vdupq_n_u32(0); 1])));
																														if v592 {
																															(v610, v611, v612, v613) = (v591, 0u32, v589, v588);
																															'l138: loop {
																																'b145: {
																																	if ((v611 == 0u32)) {
																																		v620 = 34u32;
																																		break 'b145;
																																	} else {
																																		v620 = 36u32;
																																		break 'b145;
																																	}
																																}
																																'b150: {
																																	v621 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v610, a0, v440, v620);
																																	v623 = ceq_r(v621, splat(4294967295u32 as u32));
																																	v624 = and_r(v610, v623);
																																	v625 = any(&v624);
																																	if v625 {
																																		(((a3 as u64)) as *mut u32).write_unaligned((words1(v440)[last(&v624)] as u32));
																																		v628 = bsl_r(v624, splat(18u32 as u32), v612);
																																		v629 = orr_r(v613, v624);
																																		(v632, v633) = (v629, v628);
																																		break 'b150;
																																	} else {
																																		(v632, v633) = (v613, v612);
																																		break 'b150;
																																	}
																																}
																																'b153: {
																																	v634 = bic_r(v610, v632);
																																	v635 = any(&v634);
																																	if v635 {
																																		v637 = (((v204 as u64)) as *const i64).read_unaligned();
																																		v638 = (v611 as i64);
																																		i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v634, a1, 2u32, splat64(v637 as u64), splat64(v206 as u64), v595, splat64(v596 as u64), splat64(v638 as u64), cat_w(v621, R([vdupq_n_u32(0); 1])));
																																		v641 = i39b41cbcf5e557d5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v634, a0, a1, v621, a3);
																																		v643 = cne_r(v641, splat(4294967295u32 as u32));
																																		v644 = and_r(v634, v643);
																																		v645 = bsl_r(v644, v641, v633);
																																		v646 = orr_r(v632, v644);
																																		(v649, v650) = (v646, v645);
																																		break 'b153;
																																	} else {
																																		(v649, v650) = (v632, v633);
																																		break 'b153;
																																	}
																																}
																																v651 = bic_r(v610, v649);
																																v652 = any(&v651);
																																if v652 {
																																	v654 = v611.wrapping_add(1u32);
																																	if v652 {
																																		if ((v654 < 2u32)) {
																																			(v610, v611, v612, v613) = (v651, v654, v650, v649);
																																			continue 'l138;
																																		} else {
																																			(v577, v578) = (v649, v650);
																																			break 'b122;
																																		}
																																	} else {
																																		(v577, v578) = (v649, v650);
																																		break 'b122;
																																	}
																																} else {
																																	(v577, v578) = (v649, v650);
																																	break 'b122;
																																}
																															}
																														} else {
																															(v577, v578) = (v588, v589);
																															break 'b122;
																														}
																													} else {
																														(v577, v578) = (v588, v589);
																														break 'b122;
																													}
																												} else {
																													(v577, v578) = (v527, v526);
																													break 'b122;
																												}
																											}
																											v579 = bic_r(v510, v291);
																											v580 = bic_r(v579, v577);
																											v581 = any(&v580);
																											if v581 {
																												v662 = (((v204 as u64)) as *const i64).read_unaligned();
																												v663 = sx64(v273);
																												v664 = ((-1i64 as i32) as i64);
																												i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v580, a1, 2u32, splat64(v662 as u64), splat64(v206 as u64), v663, splat64(v664 as u64), splat64(v664 as u64), cat_w(v487, R([vdupq_n_u32(0); 1])));
																												v667 = i39b41cbcf5e557d5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v580, a0, a1, v487, a3);
																												v669 = cne_r(v667, splat(4294967295u32 as u32));
																												v670 = and_r(v580, v669);
																												v671 = bsl_r(v670, v667, v578);
																												v672 = orr_r(v577, v670);
																												v673 = bic_r(v580, v672);
																												v675 = bsl_r(v673, add_r(v273, splat((1i64 as i32) as u32)), v273);
																												v676 = orr_r(v291, v673);
																												(v494, v495, v496, v497) = (v676, v672, v675, v671);
																												break 'b98;
																											} else {
																												(v494, v495, v496, v497) = (v291, v577, v273, v578);
																												break 'b98;
																											}
																										} else {
																											(v494, v495, v496, v497) = (v291, v507, v273, v508);
																											break 'b98;
																										}
																									} else {
																										(v494, v495, v496, v497) = (v291, v434, v273, v435);
																										break 'b98;
																									}
																								}
																								v498 = bic_r(v437, v494);
																								v499 = bic_r(v498, v495);
																								v500 = any(&v499);
																								if v500 {
																									v679 = (((v204 as u64)) as *const i64).read_unaligned();
																									v680 = sx64(v496);
																									v681 = ((-1i64 as i32) as i64);
																									v683 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v685 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																									v687 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v416));
																									v690 = ld_u32((0u64.wrapping_add((v685 as u64))) as *const u8, ix_on(v499, v687), 1);
																									i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v499, a1, 1u32, splat64(v679 as u64), splat64(v206 as u64), v680, splat64(v681 as u64), splat64(v683 as u64), cat_w(v690, R([vdupq_n_u32(0); 1])));
																									if v500 {
																										(v695, v696, v697, v698) = (v499, 0u32, v497, v495);
																										'l108: loop {
																											'b117: {
																												if ((v696 == 0u32)) {
																													v705 = 34u32;
																													break 'b117;
																												} else {
																													v705 = 36u32;
																													break 'b117;
																												}
																											}
																											'b130: {
																												v706 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v695, a0, v271, v705);
																												v708 = ceq_r(v706, splat(4294967295u32 as u32));
																												v709 = and_r(v695, v708);
																												v710 = any(&v709);
																												if v710 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v709)] as u32));
																													v713 = bsl_r(v709, splat(12u32 as u32), v697);
																													v714 = orr_r(v698, v709);
																													(v717, v718) = (v714, v713);
																													break 'b130;
																												} else {
																													(v717, v718) = (v698, v697);
																													break 'b130;
																												}
																											}
																											'b137: {
																												v719 = bic_r(v695, v717);
																												v720 = any(&v719);
																												if v720 {
																													v722 = (((v204 as u64)) as *const i64).read_unaligned();
																													v723 = (v696 as i64);
																													i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v719, a1, 2u32, splat64(v722 as u64), splat64(v206 as u64), v680, splat64(v681 as u64), splat64(v723 as u64), cat_w(v706, R([vdupq_n_u32(0); 1])));
																													v726 = i39b41cbcf5e557d5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v719, a0, a1, v706, a3);
																													v728 = cne_r(v726, splat(4294967295u32 as u32));
																													v729 = and_r(v719, v728);
																													v730 = bsl_r(v729, v726, v718);
																													v731 = orr_r(v717, v729);
																													(v734, v735) = (v731, v730);
																													break 'b137;
																												} else {
																													(v734, v735) = (v717, v718);
																													break 'b137;
																												}
																											}
																											v736 = bic_r(v695, v734);
																											v737 = any(&v736);
																											if v737 {
																												v739 = v696.wrapping_add(1u32);
																												if v737 {
																													if ((v739 < 2u32)) {
																														(v695, v696, v697, v698) = (v736, v739, v735, v734);
																														continue 'l108;
																													} else {
																														(v423, v424, v425, v426) = (v494, v735, v734, v496);
																														break 'b79;
																													}
																												} else {
																													(v423, v424, v425, v426) = (v494, v735, v734, v496);
																													break 'b79;
																												}
																											} else {
																												(v423, v424, v425, v426) = (v494, v735, v734, v496);
																												break 'b79;
																											}
																										}
																									} else {
																										(v423, v424, v425, v426) = (v494, v497, v495, v496);
																										break 'b79;
																									}
																								} else {
																									(v423, v424, v425, v426) = (v494, v497, v495, v496);
																									break 'b79;
																								}
																							} else {
																								(v423, v424, v425, v426) = (v291, v435, v434, v273);
																								break 'b79;
																							}
																						} else {
																							(v423, v424, v425, v426) = (v291, v357, v358, v273);
																							break 'b79;
																						}
																					}
																					v427 = any(&v412);
																					if v427 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v412)] as u32));
																						v748 = bsl_r(v412, splat(13u32 as u32), v424);
																						v749 = orr_r(v425, v412);
																						(v341, v342, v343, v344) = (v423, v749, v426, v748);
																						break 'b64;
																					} else {
																						(v341, v342, v343, v344) = (v423, v425, v426, v424);
																						break 'b64;
																					}
																				} else {
																					(v341, v342, v343, v344) = (v291, v358, v273, v357);
																					break 'b64;
																				}
																			} else {
																				(v341, v342, v343, v344) = (v291, v331, v273, v330);
																				break 'b64;
																			}
																		}
																		v345 = bic_r(v293, v341);
																		v346 = bic_r(v345, v342);
																		v348 = bsl_r(v346, add_r(v343, splat((1i64 as i32) as u32)), v343);
																		(v314, v315, v316) = (v342, v348, v344);
																		break 'b56;
																	} else {
																		(v314, v315, v316) = (v272, v273, v274);
																		break 'b56;
																	}
																}
																v317 = bic_r(v284, v314);
																v318 = any(&v317);
																if v318 {
																	v752 = (((v63 as u64)) as *const u64).read_unaligned();
																	v753 = (((v63 as u64)) as *const u64).read_unaligned();
																	v754 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v317, v752, v65, v753, v271);
																	v755 = (((v63 as u64)) as *const u64).read_unaligned();
																	v756 = (((v63 as u64)) as *const u64).read_unaligned();
																	v757 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v317, v755, v65, v756, v229);
																	v759 = clt_r(v754, v757);
																	v760 = bic_r(v317, v759);
																	v761 = bsl_r(v760, splat(4294967295u32 as u32), v754);
																	(v270, v271, v272, v273, v274) = (v317, v761, v314, v315, v316);
																	continue 'l46;
																} else {
																	(v277, v278) = (v314, v316);
																	break 'b51;
																}
															} else {
																(v277, v278) = (v272, v274);
																break 'b51;
															}
														} else {
															(v277, v278) = (v272, v274);
															break 'b51;
														}
													}
													v279 = bic_r(v262, v277);
													v280 = bsl_r(v279, splat(4294967295u32 as u32), v278);
													v76 = v280;
													break 'b3;
												}
											} else {
												v76 = v261;
												break 'b3;
											}
										} else {
											v76 = v233;
											break 'b3;
										}
									} else {
										v76 = v225;
										break 'b3;
									}
								} else {
									v76 = v198;
									break 'b3;
								}
							} else {
								v76 = v189;
								break 'b3;
							}
						} else {
							v76 = v172;
							break 'b3;
						}
					} else {
						v76 = v155;
						break 'b3;
					}
				}
			} else {
				v76 = splat(v83 as u32);
				break 'b3;
			}
		}
	}
	return v76;
}

/// `wv_value`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffc70332586c1cbc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let mut v1: R<1>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v27: i64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: u32;
	let mut v40: u32;
	let mut v45: u64;
	let mut v46: i64;
	let mut v48: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v67: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v65: u32;
	let mut v68: i64;
	'b3: {
		v1 = k;
		v17 = (a5 & 255u32);
		v19 = (a5.wrapping_shr(8u32 as u32) & 255u32);
		v21 = (a5.wrapping_shr(16u32 as u32) & 255u32);
		if ((v19 == 255u32)) {
			v27 = a2;
			break 'b3;
		} else {
			if ((v19 == 253u32)) {
				v30 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
				v31 = 4u32.wrapping_add(v17);
				v33 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v40 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v33.wrapping_mul(a4).wrapping_add(v31))) as u64))) as u64)) as *const u32).read_unaligned();
				v45 = (((v30.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v40)) as u64))) as u64)) as *const u64).read_unaligned();
				v46 = (v45 as i64);
				v27 = v46;
				break 'b3;
			} else {
				'b8: {
					v48 = (v19 == 6u32);
					if v48 {
						v53 = v48;
						break 'b8;
					} else {
						v51 = (v17 == 255u32);
						v53 = v51;
						break 'b8;
					}
				}
				'b11: {
					if v53 {
						v67 = 0u32;
						break 'b11;
					} else {
						v56 = 4u32.wrapping_add(v17);
						v58 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v65 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v58.wrapping_mul(a4).wrapping_add(v56))) as u64))) as u64)) as *const u32).read_unaligned();
						v67 = v65;
						break 'b11;
					}
				}
				v68 = i2669753ac5d22689(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, v19, v67, v21);
				v27 = v68;
				break 'b3;
			}
		}
	}
	return v27;
}


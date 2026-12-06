//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i650b8c6d2f76b209(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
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
			v59 = i6c38375516ba2e02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a1, a2, a3);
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
				v88 = i1f21bb2867fe9b3a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v81, v86, v65, v87, splat(a2 as u32));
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
								v114 = i19f1748a36f80a9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v107, v112, v65, v113, v92);
								v116 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v114));
								v119 = ld_u32((0u64.wrapping_add((v111 as u64))) as *const u8, ix_on(v107, v116), 1);
								v124 = ceq_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v119, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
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
									v139 = i99f7b70b4285785b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v133, v137, v65, v138, v92);
									v140 = (((v63 as u64)) as *const u64).read_unaligned();
									v141 = (((v63 as u64)) as *const u64).read_unaligned();
									v142 = i99f7b70b4285785b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v133, v140, v65, v141, splat(a2 as u32));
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
							v159 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v156, a0, v98, 29u32);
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
								v176 = i9254a0db4515b72a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v173, a0, a2, 28u32);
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
								v194 = i2d24ac26748d8e06(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v190, a0, v98, v193, a3);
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
										iaffe94de16f64438(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a1, 0u32, splat64(v205 as u64), splat64(v206 as u64), splat64(v207 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v209 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a0, v98, 30u32);
										v211 = cne_r(v209, splat(4294967295u32 as u32));
										v212 = and_r(v200, v211);
										v213 = any(&v212);
										if v213 {
											v216 = i1bb29538f8ae32e9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v212, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v209, a3);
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
										v229 = i9254a0db4515b72a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v226, a0, a2, 27u32);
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
												v242 = i19f1748a36f80a9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v235, v240, v65, v241, v229);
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
												v267 = i1f21bb2867fe9b3a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v262, v265, v65, v266, v229);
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
																	v288 = i827310fbe80fa3b2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v284, a0, v271);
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
																			v300 = i19f1748a36f80a9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v293, v298, v65, v299, v271);
																			v302 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v300));
																			v305 = ld_u32((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v293, v302), 1);
																			v306 = and_r(v305, splat(65535u32 as u32));
																			v308 = ceq_r(v306, splat(25u32 as u32));
																			v309 = and_r(v293, v308);
																			v310 = bic_r(v293, v308);
																			v311 = any(&v309);
																			if v311 {
																				v321 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v322 = i736ad8280faf3591(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v309, a0, a1, a2, v273, v321, v271, a3);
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
																							v350 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v336, a0, v271, 33u32);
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
																								v375 = i19f1748a36f80a9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v369, v373, v65, v374, v350);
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
																								v401 = i736ad8280faf3591(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v396, a0, a1, a2, v273, v400, v350, a3);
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
																								v416 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v411, a0, v271, 35u32);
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
																									v440 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v437, a0, v271, 36u32);
																									v442 = ceq_r(v440, splat(4294967295u32 as u32));
																									v443 = bic_r(v437, v442);
																									v444 = any(&v443);
																									if v444 {
																										v447 = (((v61 as u64)) as *const u64).read_unaligned();
																										v448 = (((v63 as u64)) as *const u64).read_unaligned();
																										v449 = (((v63 as u64)) as *const u64).read_unaligned();
																										v450 = i19f1748a36f80a9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v443, v448, v65, v449, v440);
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
																											v487 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v271, 34u32);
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
																														v519 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v514, a0, v440, 39u32);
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
																														iaffe94de16f64438(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v538, a1, 1u32, splat64(v541 as u64), splat64(v206 as u64), v542, splat64(v543 as u64), splat64(v545 as u64), cat_w(v552, R([vdupq_n_u32(0); 1])));
																														v555 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v538, a0, v440, 30u32);
																														v557 = cne_r(v555, splat(4294967295u32 as u32));
																														v558 = and_r(v538, v557);
																														v559 = any(&v558);
																														if v559 {
																															v562 = i1bb29538f8ae32e9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v558, a0, a1, splat(a2 as u32), v273, v555, a3);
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
																														v570 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v515, a0, v440, 35u32);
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
																														iaffe94de16f64438(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v591, a1, 1u32, splat64(v594 as u64), splat64(v206 as u64), v595, splat64(v596 as u64), splat64(v598 as u64), cat_w(v605, R([vdupq_n_u32(0); 1])));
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
																																	v621 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v610, a0, v440, v620);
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
																																		iaffe94de16f64438(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v634, a1, 2u32, splat64(v637 as u64), splat64(v206 as u64), v595, splat64(v596 as u64), splat64(v638 as u64), cat_w(v621, R([vdupq_n_u32(0); 1])));
																																		v641 = i9c8b89261d7c3506(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v634, a0, a1, v621, a3);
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
																												iaffe94de16f64438(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v580, a1, 2u32, splat64(v662 as u64), splat64(v206 as u64), v663, splat64(v664 as u64), splat64(v664 as u64), cat_w(v487, R([vdupq_n_u32(0); 1])));
																												v667 = i9c8b89261d7c3506(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v580, a0, a1, v487, a3);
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
																									iaffe94de16f64438(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v499, a1, 1u32, splat64(v679 as u64), splat64(v206 as u64), v680, splat64(v681 as u64), splat64(v683 as u64), cat_w(v690, R([vdupq_n_u32(0); 1])));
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
																												v706 = i0d358ce257113b44(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v695, a0, v271, v705);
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
																													iaffe94de16f64438(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v719, a1, 2u32, splat64(v722 as u64), splat64(v206 as u64), v680, splat64(v681 as u64), splat64(v723 as u64), cat_w(v706, R([vdupq_n_u32(0); 1])));
																													v726 = i9c8b89261d7c3506(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v719, a0, a1, v706, a3);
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
																	v754 = i99f7b70b4285785b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v317, v752, v65, v753, v271);
																	v755 = (((v63 as u64)) as *const u64).read_unaligned();
																	v756 = (((v63 as u64)) as *const u64).read_unaligned();
																	v757 = i99f7b70b4285785b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v317, v755, v65, v756, v229);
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

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i650ec48ae4340c51(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<1>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<1>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<1>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			v403 = clt_r(v92, splat(v401 as u32));
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words1(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6513c20f266d4f27(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v22 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v23 = fla((cx.fp as u64).wrapping_add(51456), 368);
			ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v17 as u32));
			v25 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v28 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v30 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words1(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v32 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v38 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v41 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, a0, v17, v46);
								v63 = fla((cx.fp as u64).wrapping_add(39168), 80);
								i087d32066042467e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, a0, v62);
								v65 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v58, 80);
								v67 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, v63, v46, splat(2u32 as u32));
								v68 = eq64(v67, splat64(a3 as u64));
								v69 = v68;
								v70 = and_r(v58, v69);
								v71 = any(&v70);
								if v71 {
									v74 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, a0, v17, v46);
									i087d32066042467e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v70, 80);
									v77 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, v63, v46, splat(3u32 as u32));
									v79 = bsl_r(v70, eq64(v77, splat64(a4 as u64)), v68);
									v82 = v79;
									break 'b12;
								} else {
									v82 = v68;
									break 'b12;
								}
							}
							'b15: {
								v83 = v82;
								v84 = and_r(v58, v83);
								v85 = any(&v84);
								if v85 {
									v87 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v17, v46);
									i087d32066042467e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v63, v46, splat(4u32 as u32));
									v92 = bsl_r(v84, eq64(v90, splat64(a5 as u64)), v82);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v82;
									break 'b15;
								}
							}
							'b18: {
								v96 = v95;
								v97 = and_r(v58, v96);
								v98 = any(&v97);
								if v98 {
									v100 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, a0, v17, v46);
									i087d32066042467e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, a0, v100);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v97, 80);
									v103 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, v63, v46, splat(5u32 as u32));
									v105 = bsl_r(v97, (lo::<1, 2>(v103)), v47);
									v106 = orr_r(v48, v97);
									(v109, v110) = (v106, v105);
									break 'b18;
								} else {
									(v109, v110) = (v48, v47);
									break 'b18;
								}
							}
							v111 = bic_r(v58, v109);
							v112 = any(&v111);
							if v112 {
								v114 = i58cc0e92cb7f325c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v111, v21);
								(v45, v46, v47, v48) = (v111, v114, v110, v109);
								continue 'l4;
							} else {
								(v51, v52) = (v109, v110);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652f6d2247ad7954(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v42: bool;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v40: bool;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(14336);
		iad23a0119a22a972(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v20, v17);
		v23 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v27);
		v29 = v26.wrapping_add(12u64);
		v30 = (((v29 as u64)) as *const u32).read_unaligned();
		if ((v30 >= v17)) {
			v42 = false;
			break 'b3;
		} else {
			v34 = 16u32.wrapping_mul(v30);
			(((v29 as u64)) as *mut u32).write_unaligned(v34);
			v36 = v26.wrapping_add(16u64);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(((v37 ^ 1u32)));
			v40 = (v34 < v17);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `sk_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6558c13125d73d35(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v8: u8;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v23: R<1>;
	let mut v24: u8;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u8;
		v10 = add64(a0, splat64(8u64 as u64));
		v11 = lda_u32(v10, v2);
		v13 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
		v15 = cge_r(v11, v13);
		v16 = and_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			sta_u8(add64(a0, splat64(16u64 as u64)), v16, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
			(v23, v24) = (v16, 0u8);
			break 'b3;
		} else {
			(v23, v24) = (v6, v8);
			break 'b3;
		}
	}
	'b6: {
		v25 = bic_r(v2, v23);
		v26 = any(&v25);
		if v26 {
			v28 = lda_u64(a0, v25);
			v29 = lda_u32(v10, v25);
			sta_u32(v10, v25, add_r(v29, splat(1u32 as u32)));
			v34 = lda_u8(add64(v28, cat_w(v29, R([vdupq_n_u32(0); 1]))), v25);
			v35 = bsl_r(v25, v34, splat(v24 as u32));
			v38 = v35;
			break 'b6;
		} else {
			v38 = splat(v24 as u32);
			break 'b6;
		}
	}
	return v38;
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6580370bfc1b878b(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v18: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v18 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = ibf3c535c550a7c28(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, v8, 0u32, a1);
			v14 = ceq_r(v12, splat(4294967295u32 as u32));
			v15 = bic_r(v0, v14);
			v16 = any(&v15);
			if v16 {
				v20 = i1e5aa98cbe77532c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v15, a0, v8, v12);
				v21 = fla((cx.fp as u64).wrapping_add(14592), 80);
				i087d32066042467e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v15, a0, v20);
				v23 = fla((cx.fp as u64).wrapping_add(26624), 80);
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v15, 80);
				v25 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v15, v21, v12, splat(1u32 as u32));
				v27 = bsl_r(v15, (lo::<1, 2>(v25)), splat(4294967295u32 as u32));
				v18 = v27;
				break 'b3;
			} else {
				v18 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v18;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65a719843a666442(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = i52bb14808ccc6398(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65c9927971b39822(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = if90c527ef9325c00(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = if90c527ef9325c00(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65cc99f916fa92ff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: bool;
	let mut v162: u32;
	let mut v163: R<1>;
	let mut v165: u32;
	let mut v170: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v6, v60);
	v62 = bic_r(v6, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 15] as u64);
				v71 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(32512), 144);
								v149 = (l64(v146)[first(&v115) & 15] as u64);
								ia82393c6b8b69caa(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v115, v149, v142, v145);
								v151 = (cx.fp as u64).wrapping_add(52224);
								cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 144), [(v151 as u64); 16], &v115, 144);
								v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32512).wrapping_add(136u64)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
								v155 = bsl_r(v115, v154, v85);
								v157 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v115, v149, v157);
								v159 = (words1(v155)[first(&v115) & 15] != 0);
								if v159 {
									(v162, v163) = (0u32, v155);
									break 'b27;
								} else {
									(v162, v163) = (1u32, v155);
									break 'b27;
								}
							} else {
								(v162, v163) = (v45, v85);
								break 'b27;
							}
						}
						v165 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v162 as u32)))[first(&v62) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v165);
						if v63 {
							v170 = v84.wrapping_add(1u32);
							if v63 {
								if ((v170 < v48)) {
									(v84, v85) = (v170, v163);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65f465694e77cecb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v94: R<1>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v13 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v15 = add64(a3, splat64(8u64 as u64));
	sta_u64(v15, v1, splat64(0u64 as u64));
	v17 = add64(a3, splat64(16u64 as u64));
	sta_u64(v17, v1, splat64(0u64 as u64));
	(v20, v21, v22, v23, v24) = (v1, a1, splat(v13 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		v25 = any(&v20);
		if v25 {
			v28 = cne_r(v21, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = any(&v29);
			if v30 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(6656), 80);
					v34 = fla((cx.fp as u64).wrapping_add(9216), 80);
					v35 = (l64(a0)[first(&v29) & 15] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						i7a2a601ad31142fc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v21);
						v43 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					} else {
						i087d32066042467e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v21);
						v47 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v29, 80);
					v52 = ld_u32(((cx.fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9216).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v55 = bsl_r(v29, v52, v22);
					v56 = bsl_r(v29, v54, v23);
					v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
					v59 = and_r(v29, v58);
					v60 = any(&v59);
					if v60 {
						'b14: {
							v62 = fla((cx.fp as u64).wrapping_add(12288), 80);
							cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6656), &v59, 80);
							v64 = fla((cx.fp as u64).wrapping_add(15360), 4);
							v65 = fla((cx.fp as u64).wrapping_add(15616), 4);
							v66 = ifaf67a294a98486b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v59, v62, a2, v64, v65);
							v67 = v66;
							v68 = and_r(v59, v67);
							v69 = any(&v68);
							if v69 {
								v76 = ld_u64(((cx.fp as u64).wrapping_add(12288)) as *const u8, iota(0), 80);
								v77 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
								v78 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(16 * r))));
								v79 = ib5bb5a0ee76e34b8(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v68, v76, v77, v78, a3);
								v80 = bsl_r(v68, v79, v66);
								v83 = v80;
								break 'b14;
							} else {
								v83 = v66;
								break 'b14;
							}
						}
						'b17: {
							v85 = ceq_r(v83, R([vdupq_n_u32(0); 1]));
							v86 = and_r(v59, v85);
							v87 = any(&v86);
							if v87 {
								sta_u64(a3, v86, splat64(0u64 as u64));
								sta_u64(v15, v86, splat64(0u64 as u64));
								sta_u64(v17, v86, splat64(0u64 as u64));
								break 'b17;
							} else {
								break 'b17;
							}
						}
						v94 = orr_r(v24, v59);
						v72 = v94;
						break 'b13;
					} else {
						v72 = v24;
						break 'b13;
					}
				}
				v73 = bic_r(v29, v72);
				v74 = bsl_r(v73, v55, v21);
				(v20, v21, v22, v23, v24) = (v73, v74, v55, v56, v72);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6612e2e5aa713bcb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v28: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v48 = cat_w(v46, R([vdupq_n_u32(0); 1]));
						v50 = lda_u32(add64(v47, v48), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a2, a3, splat(v21 as u32));
							v59 = lda_u64(v31, v53);
							v63 = lda_u32(add64(v59, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
							v66 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a2, a3, and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v58, v66);
							v69 = and_r(v53, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v22);
							v71 = orr_r(v23, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v54);
						if v76 {
							'b15: {
								v78 = lda_u64(v31, v54);
								v80 = lda_u32(add64(v78, v48), v54);
								v81 = ceq_r(v80, splat(2u32 as u32));
								v83 = orr_r(v81, ceq_r(v80, splat(4u32 as u32)));
								v85 = orr_r(v83, ceq_r(v80, splat(5u32 as u32)));
								v86 = v85;
								v87 = and_r(v54, v86);
								v88 = any(&v87);
								if v88 {
									v96 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a2, a3, splat(v21 as u32));
									v97 = id43ba31316eb4631(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a0, v46);
									v99 = bsl_r(v87, ne64(v96, v97), v85);
									v102 = v99;
									break 'b15;
								} else {
									v102 = v85;
									break 'b15;
								}
							}
							v103 = v102;
							v104 = and_r(v54, v103);
							v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v74);
							v106 = orr_r(v75, v104);
							(v91, v92) = (v106, v105);
							break 'b14;
						} else {
							(v91, v92) = (v75, v74);
							break 'b14;
						}
					}
					v93 = bic_r(v39, v91);
					v94 = any(&v93);
					if v94 {
						v108 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v93, v108, v92, v91);
						continue 'l1;
					} else {
						(v26, v27) = (v91, v92);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `semi_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6626b357a3db32c8(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: bool, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v139: R<1>;
	let mut v125: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v168: u32;
	let mut v170: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v194: R<1>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v183: u32;
	let mut v185: u32;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: u64;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v226: u32;
	let mut v228: u32;
	let mut v230: u32;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v233: u64;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (cx.fp as u64).wrapping_add(6656);
		v20 = (cx.fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64).wrapping_add(9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v32 = (cx.fp as u64).wrapping_add(6912);
		core::ptr::copy((v30 as u64) as *const u8, (v32 as u64) as *mut u8, 8);
		core::ptr::copy((v32 as u64) as *const u8, (v19 as u64) as *mut u8, 8);
		v35 = (cx.fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v46 = (cx.fp as u64).wrapping_add(7424);
		core::ptr::copy((v30 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		core::ptr::copy((v46 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = i144a040a8436897a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = cne_r(v54, splat(4294967295u32 as u32));
		v56 = v55;
		v57 = and_r(v0, v56);
		v58 = any(&v57);
		if v58 {
			'b6: {
				v60 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v61 = (l64(a0)[first(&v57) & 15] as u64);
				v63 = eq64(a0, splat64(v61 as u64));
				v64 = bic_r(v57, v63);
				v65 = any(&v64);
				if v65 {
					i7a2a601ad31142fc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, v54);
					v78 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v57, 80);
					break 'b6;
				} else {
					i087d32066042467e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, v61, v54);
					v82 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v57, 80);
					break 'b6;
				}
			}
			v85 = i92ea8150de26cdac(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, splat(v53 as u32), v54, v60, a3);
			v86 = bsl_r(v57, v85, v55);
			v68 = v86;
			break 'b5;
		} else {
			v68 = v55;
			break 'b5;
		}
	}
	'b11: {
		v69 = (cx.fp as u64).wrapping_add(6660);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		v71 = i144a040a8436897a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, splat(v70 as u32), a3);
		v72 = cne_r(v71, splat(4294967295u32 as u32));
		v73 = v72;
		v74 = and_r(v0, v73);
		v75 = any(&v74);
		if v75 {
			'b12: {
				v88 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v89 = (l64(a0)[first(&v74) & 15] as u64);
				v91 = eq64(a0, splat64(v89 as u64));
				v92 = bic_r(v74, v91);
				v93 = any(&v92);
				if v93 {
					i7a2a601ad31142fc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, a0, v71);
					v104 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v74, 80);
					break 'b12;
				} else {
					i087d32066042467e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, v89, v71);
					v108 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v74, 80);
					break 'b12;
				}
			}
			v111 = i92ea8150de26cdac(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, a0, splat(v70 as u32), v71, v88, a3);
			v112 = bsl_r(v74, v111, v72);
			v96 = v112;
			break 'b11;
		} else {
			v96 = v72;
			break 'b11;
		}
	}
	'b17: {
		v99 = and_r(v68, ceq_r(v96, R([vdupq_n_u32(0); 1])));
		v100 = and_r(v0, v99);
		v101 = any(&v100);
		if v101 {
			'b18: {
				v114 = (((v19 as u64)) as *const u32).read_unaligned();
				sta_u32(a4, v100, splat(v114 as u32));
				v116 = (!a2);
				if v116 {
					v139 = splat(if v116 { u32::MAX } else { 0 });
					break 'b18;
				} else {
					'b23: {
						v125 = (((v35 as u64)) as *const u32).read_unaligned();
						v127 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v128 = (((v19 as u64)) as *const u32).read_unaligned();
						v130 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v131 = i144a040a8436897a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, a0, splat(v128 as u32), a3);
						v132 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v133 = (l64(a0)[first(&v100) & 15] as u64);
						v135 = eq64(a0, splat64(v133 as u64));
						v136 = bic_r(v100, v135);
						v137 = any(&v136);
						if v137 {
							i7a2a601ad31142fc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, a0, v131);
							v145 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v100, 80);
							break 'b23;
						} else {
							i087d32066042467e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, v133, v131);
							v149 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v100, 80);
							break 'b23;
						}
					}
					v152 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, v132, a3, splat(v130 as u32));
					v153 = i88662e0ca9e20647(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v100, a0, v125, v127, v152);
					v157 = bsl_r(v100, cne_r(and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v116 { u32::MAX } else { 0 }));
					v139 = v157;
					break 'b18;
				}
			}
			v140 = v139;
			v141 = bic_r(v100, v140);
			v142 = bsl_r(v141, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v119, v120) = (v100, v142);
			break 'b17;
		} else {
			(v119, v120) = (v6, splat(v16 as u32));
			break 'b17;
		}
	}
	'b26: {
		v121 = bic_r(v0, v119);
		v122 = any(&v121);
		if v122 {
			'b29: {
				v159 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
				v161 = and_r(v96, v159);
				v162 = and_r(v121, v161);
				v163 = any(&v162);
				if v163 {
					'b30: {
						v168 = (((v69 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v162, splat(v168 as u32));
						v170 = (!a2);
						if v170 {
							v194 = splat(if v170 { u32::MAX } else { 0 });
							break 'b30;
						} else {
							'b35: {
								v179 = (cx.fp as u64).wrapping_add(7172);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v182 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v183 = (((v69 as u64)) as *const u32).read_unaligned();
								v185 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v186 = i144a040a8436897a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, a0, splat(v183 as u32), a3);
								v187 = fla((cx.fp as u64).wrapping_add(16128), 80);
								v188 = (l64(a0)[first(&v162) & 15] as u64);
								v190 = eq64(a0, splat64(v188 as u64));
								v191 = bic_r(v162, v190);
								v192 = any(&v191);
								if v192 {
									i7a2a601ad31142fc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, a0, v186);
									v202 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v162, 80);
									break 'b35;
								} else {
									i087d32066042467e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, v188, v186);
									v206 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v162, 80);
									break 'b35;
								}
							}
							v209 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, v187, a3, splat(v185 as u32));
							v210 = i88662e0ca9e20647(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v162, a0, v180, v182, v209);
							v214 = bsl_r(v162, cne_r(and_r(cne_r(v210, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v170 { u32::MAX } else { 0 }));
							v194 = v214;
							break 'b30;
						}
					}
					v195 = v194;
					v196 = bic_r(v162, v195);
					v198 = bsl_r(v162, bsl_r(v196, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v120);
					v199 = orr_r(v119, v162);
					(v173, v174) = (v199, v198);
					break 'b29;
				} else {
					(v173, v174) = (v119, v120);
					break 'b29;
				}
			}
			v175 = bic_r(v121, v173);
			v176 = any(&v175);
			if v176 {
				v218 = orr_r(v159, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v219 = and_r(v175, v218);
				v220 = bsl_r(v219, splat((0i64 as i32) as u32), v174);
				v221 = orr_r(v173, v219);
				v222 = bic_r(v175, v221);
				v223 = any(&v222);
				if v223 {
					'b40: {
						v226 = (((v69 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v222, splat(v226 as u32));
						v228 = (((v69 as u64)) as *const u32).read_unaligned();
						v230 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v231 = i144a040a8436897a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, a0, splat(v228 as u32), a3);
						v232 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v233 = (l64(a0)[first(&v222) & 15] as u64);
						v235 = eq64(a0, splat64(v233 as u64));
						v236 = bic_r(v222, v235);
						v237 = any(&v236);
						if v237 {
							i7a2a601ad31142fc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, a0, v231);
							v241 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v222, 80);
							break 'b40;
						} else {
							i087d32066042467e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, v233, v231);
							v245 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v222, 80);
							break 'b40;
						}
					}
					v248 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, v232, a3, splat(v230 as u32));
					v249 = (((v35 as u64)) as *const u32).read_unaligned();
					v250 = a1.wrapping_add(44u64);
					v251 = (((v250 as u64)) as *const u32).read_unaligned();
					v252 = i88662e0ca9e20647(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v222, a0, v249, v251, v248);
					v254 = and_r(cne_r(v252, splat(4294967295u32 as u32)), splat(1));
					v255 = (cx.fp as u64).wrapping_add(7172);
					v256 = (((v255 as u64)) as *const u32).read_unaligned();
					v257 = (((v250 as u64)) as *const u32).read_unaligned();
					v258 = i88662e0ca9e20647(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v222, a0, v256, v257, v248);
					v260 = and_r(cne_r(v258, splat(4294967295u32 as u32)), splat(1));
					v262 = ceq_r(v260, v254);
					v263 = and_r(v222, v262);
					v264 = bsl_r(v263, splat((0i64 as i32) as u32), v220);
					v265 = orr_r(v221, v263);
					v266 = bic_r(v222, v265);
					v268 = cne_r(v260, splat(v52 as u32));
					v269 = bic_r(v266, v268);
					v271 = bsl_r(v266, bsl_r(v269, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v264);
					v166 = v271;
					break 'b26;
				} else {
					v166 = v220;
					break 'b26;
				}
			} else {
				v166 = v174;
				break 'b26;
			}
		} else {
			v166 = v120;
			break 'b26;
		}
	}
	return v166;
}


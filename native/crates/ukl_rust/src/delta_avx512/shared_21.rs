//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eca4b3e83e61d69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v251: R<1>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v248: u32;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v212: R<1>;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: bool;
	let mut v308: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: bool;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v312: u32;
	let mut v323: u64;
	let mut v324: u64;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v354: u64;
	let mut v357: u64;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u32;
	let mut v369: u32;
	let mut v370: u64;
	let mut v372: u64;
	let mut v375: i64;
	let mut v377: i64;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v233: u32;
	let mut v385: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v738: R<1>;
	let mut v739: u32;
	let mut v740: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v316: u32;
	let mut v388: R<2>;
	let mut v392: bool;
	let mut v445: bool;
	let mut v728: u32;
	let mut v742: u32;
	let mut v743: u32;
	let mut v744: u64;
	let mut v746: u64;
	let mut v747: u32;
	let mut v748: u32;
	let mut v751: u32;
	let mut v752: u64;
	let mut v754: u64;
	let mut v756: u64;
	let mut v758: u64;
	let mut v760: u64;
	let mut v762: u64;
	let mut v764: u64;
	let mut v766: u64;
	let mut v768: u64;
	let mut v770: u64;
	let mut v772: bool;
	let mut v225: u32;
	let mut v317: bool;
	let mut v395: u64;
	let mut v398: u64;
	let mut v400: u64;
	let mut v402: u64;
	let mut v405: u64;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u32;
	let mut v417: u32;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u64;
	let mut v426: u64;
	let mut v428: u64;
	let mut v430: u64;
	let mut v432: u64;
	let mut v434: u64;
	let mut v436: u32;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: bool;
	let mut v779: R<1>;
	let mut v783: R<1>;
	let mut v781: bool;
	let mut v320: R<1>;
	let mut v455: u64;
	let mut v448: u64;
	let mut v449: u64;
	let mut v450: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v784: R<1>;
	let mut v785: bool;
	let mut v787: u32;
	let mut v789: u32;
	let mut v802: u64;
	let mut v804: bool;
	let mut v456: u64;
	let mut v457: bool;
	let mut v716: u32;
	let mut v717: u32;
	let mut v718: R<1>;
	let mut v720: R<1>;
	let mut v723: R<1>;
	let mut v843: u32;
	let mut v808: R<1>;
	let mut v459: bool;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v811: u32;
	let mut v813: u32;
	let mut v815: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v818: u32;
	let mut v834: u64;
	let mut v836: bool;
	let mut v840: R<1>;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v471: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v579: u32;
	let mut v580: u32;
	let mut v590: u32;
	let mut v591: bool;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v604: u64;
	let mut v607: R<2>;
	let mut v608: R<1>;
	let mut v610: u32;
	let mut v611: u32;
	let mut v618: u32;
	let mut v628: u64;
	let mut v631: u64;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v640: u32;
	let mut v641: u32;
	let mut v648: u32;
	let mut v658: u64;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v666: bool;
	let mut v667: u64;
	let mut v668: u64;
	let mut v500: u64;
	let mut v502: u32;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v674: u32;
	let mut v675: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: u32;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v687: u32;
	let mut v688: R<1>;
	let mut v542: u64;
	let mut v543: u32;
	let mut v535: u64;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v510: u32;
	let mut v511: u64;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v570: u32;
	let mut v513: u32;
	let mut v514: u32;
	let mut v520: u32;
	let mut v521: u64;
	let mut v529: u64;
	let mut v532: u32;
	let mut v557: u64;
	let mut v550: u64;
	let mut v551: u64;
	let mut v552: u64;
	let mut v553: u64;
	let mut v555: u64;
	let mut v559: u64;
	let mut v561: u32;
	let mut v564: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (cx.fp as u64).wrapping_add(12800);
						i6d7b6d69ec677b16(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, v51, v76, v86);
						v89 = (cx.fp as u64).wrapping_add(49664);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (cx.fp as u64).wrapping_add(44544);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (cx.fp as u64).wrapping_add(44592);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						id4f9b032b31a8df3(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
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
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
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
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (cx.fp as u64).wrapping_add(44544);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (cx.fp as u64).wrapping_add(44584);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (cx.fp as u64).wrapping_add(44640);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (cx.fp as u64).wrapping_add(47104);
								ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v9, v52, v188);
								v191 = (cx.fp as u64).wrapping_add(55808);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (cx.fp as u64).wrapping_add(52224);
								core::ptr::copy((v189 as u64) as *const u8, (v193 as u64) as *mut u8, 88);
								v195 = (cx.fp as u64).wrapping_add(55040);
								i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v193, 4294967295u32, v195);
								v197 = (cx.fp as u64).wrapping_add(62976);
								i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v195);
								v199 = (cx.fp as u64).wrapping_add(79872);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (cx.fp as u64).wrapping_add(65024);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (cx.fp as u64).wrapping_add(45056);
								core::ptr::copy((v201 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (cx.fp as u64).wrapping_add(50176);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = (cx.fp as u64).wrapping_add(13568);
								core::ptr::copy((v205 as u64) as *const u8, (v207 as u64) as *mut u8, 64);
								v209 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a1, v51, v176, v207, 0u32, v154, 0u32, v173, a2);
								if ((!v209)) {
									v218 = orr_r(v174, v9);
									v221 = v218;
									break 'b52;
								} else {
									v221 = v174;
									break 'b52;
								}
							}
							v222 = bic_r(v9, v221);
							v223 = any(&v222);
							if v223 {
								v225 = v173.wrapping_add(1u32);
								if v223 {
									if ((v225 < v62)) {
										(v173, v174) = (v225, v221);
										continue 'l32;
									} else {
										v212 = v221;
										break 'b33;
									}
								} else {
									v212 = v221;
									break 'b33;
								}
							} else {
								v212 = v221;
								break 'b33;
							}
						}
					} else {
						v212 = v155;
						break 'b33;
					}
				}
				v213 = bic_r(v9, v212);
				v214 = any(&v213);
				if v214 {
					v233 = v154.wrapping_add(1u32);
					if v214 {
						if ((v233 < v60)) {
							(v154, v155) = (v233, v212);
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
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v241, v242, v243, v244, v245, v246) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v248 = v141.wrapping_add(v242.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v264 = v56.wrapping_add(v242);
								v265 = (cx.fp as u64).wrapping_add(13824);
								v266 = (cx.fp as u64).wrapping_add(44544);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v268 = (cx.fp as u64).wrapping_add(44584);
								v269 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v270 = (cx.fp as u64).wrapping_add(44640);
								v271 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v277 = v269.wrapping_add(v242.wrapping_mul(v271).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v278 = (cx.fp as u64).wrapping_add(17920);
								ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v277);
								v280 = (cx.fp as u64).wrapping_add(48128);
								if any(&v241) { core::ptr::copy((v280 as u64) as *const u8, (v278 as u64) as *mut u8, 88); }
								v282 = v60.wrapping_add(v264);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v284 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v285 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v295 = (((base_on(&v241, (v52.wrapping_add(((v284.wrapping_add(v282.wrapping_mul(v285).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v296 = (cx.fp as u64).wrapping_add(15872);
								icb4fb11401c4783a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v278, v295);
								v298 = (cx.fp as u64).wrapping_add(59904);
								if any(&v241) { core::ptr::copy((v298 as u64) as *const u8, (v296 as u64) as *mut u8, 64); }
								if any(&v241) { core::ptr::copy((v296 as u64) as *const u8, (v265 as u64) as *mut u8, 64); }
								v302 = (((base_on(&v241, (v296.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v303 = bsl_r(v241, splat(v302 as u32), v243);
								v304 = v248.wrapping_add(8u32);
								v305 = v302;
								v306 = (v305 == 5u32);
								if v306 {
									v312 = 2u32;
									break 'b46;
								} else {
									v312 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v306 {
									v316 = v264;
									break 'b67;
								} else {
									v316 = 0u32;
									break 'b67;
								}
							}
							v317 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a1, v51, v304, v265, v312, v242, v316, 0u32, a2);
							if ((!v317)) {
								v320 = orr_r(v244, v241);
								(v257, v258, v259, v260) = (v320, v303, v245, v246);
								break 'b49;
							} else {
								(v257, v258, v259, v260) = (v244, v303, v245, v246);
								break 'b49;
							}
						} else {
							v308 = any(&v241);
							if v308 {
								'b59: {
									v323 = (cx.fp as u64).wrapping_add(13568);
									v324 = (cx.fp as u64).wrapping_add(44544);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v326 = (cx.fp as u64).wrapping_add(44584);
									v327 = (((v326 as u64)) as *const u32).read_unaligned();
									v328 = (cx.fp as u64).wrapping_add(44640);
									v329 = (((v328 as u64)) as *const u32).read_unaligned();
									v335 = v327.wrapping_add(v242.wrapping_mul(v329).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v336 = (cx.fp as u64).wrapping_add(47104);
									ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v241, v52, v335);
									v338 = (cx.fp as u64).wrapping_add(55808);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
									v340 = (cx.fp as u64).wrapping_add(52224);
									core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
									v342 = (cx.fp as u64).wrapping_add(55040);
									i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v340, 4294967295u32, v342);
									v344 = (cx.fp as u64).wrapping_add(62976);
									i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v342);
									v346 = (cx.fp as u64).wrapping_add(79872);
									core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v348 = (cx.fp as u64).wrapping_add(65024);
									core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
									v350 = (cx.fp as u64).wrapping_add(45056);
									core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
									v352 = (cx.fp as u64).wrapping_add(50176);
									core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
									v354 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v352 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
									core::ptr::copy((v354 as u64) as *const u8, (v323 as u64) as *mut u8, 64);
									v357 = (cx.fp as u64).wrapping_add(17664);
									core::ptr::copy((v323 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
									v359 = (cx.fp as u64).wrapping_add(19712);
									core::ptr::copy((v323 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v362 = (((v326 as u64)) as *const u32).read_unaligned();
									v363 = (((v328 as u64)) as *const u32).read_unaligned();
									v369 = v362.wrapping_add(v242.wrapping_mul(v363).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v370 = (cx.fp as u64).wrapping_add(25600);
									ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v369);
									v372 = (cx.fp as u64).wrapping_add(48128);
									core::ptr::copy((v372 as u64) as *const u8, (v370 as u64) as *mut u8, 88);
									v375 = (((v370.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v377 = (((v370.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v378 = bsl_w(v241, splat64(v375 as u64), v245);
									v379 = bsl_w(v241, splat64(v377 as u64), v246);
									v380 = i635c1768af713e8a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v50, v60, v242);
									if ((v64 > 16u32)) {
										v385 = (words1(ge64s(v379, v378))[first(&v241) & 15] != 0);
										if v385 {
											v388 = v379;
											v392 = (words1(ge64(sub64(v388, v378), splat64(262144u64 as u64)))[first(&v241) & 15] != 0);
											if v392 {
												'b91: {
													v395 = (cx.fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v395 as u64) as *mut u8, 0, 12);
													(((v395 as u64)) as *mut u32).write_unaligned(1u32);
													v398 = (cx.fp as u64).wrapping_add(29188);
													(((v398 as u64)) as *mut u32).write_unaligned(3u32);
													v400 = (cx.fp as u64).wrapping_add(29192);
													(((v400 as u64)) as *mut u32).write_unaligned(4u32);
													v402 = (cx.fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v402 as u64) as *mut u8, 0, 12);
													(((v402 as u64)) as *mut u32).write_unaligned(3u32);
													v405 = (cx.fp as u64).wrapping_add(29700);
													(((v405 as u64)) as *mut u32).write_unaligned(4u32);
													v407 = (cx.fp as u64).wrapping_add(29704);
													(((v407 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v410 = (((v326 as u64)) as *const u32).read_unaligned();
													v411 = (((v328 as u64)) as *const u32).read_unaligned();
													v417 = v410.wrapping_add(v242.wrapping_mul(v411).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v418 = (cx.fp as u64).wrapping_add(32512);
													i21e5bc6bb84d14b7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, 0u32, v64, v417);
													v420 = (cx.fp as u64).wrapping_add(67584);
													core::ptr::copy((v420 as u64) as *const u8, (v418 as u64) as *mut u8, 88);
													v422 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v418 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
													v424 = (cx.fp as u64).wrapping_add(47360);
													i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v422, 4294967295u32, v424);
													v426 = (cx.fp as u64).wrapping_add(55296);
													i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v424);
													v428 = (cx.fp as u64).wrapping_add(72192);
													core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
													v430 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
													v432 = (cx.fp as u64).wrapping_add(30464);
													core::ptr::copy((v430 as u64) as *const u8, (v432 as u64) as *mut u8, 64);
													v434 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v432 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
													v436 = (((v434 as u64)) as *const u32).read_unaligned();
													if ((v436 == 0u32)) {
														v455 = 0u64;
														break 'b91;
													} else {
														v448 = (cx.fp as u64).wrapping_add(44592);
														v449 = (((v448 as u64)) as *const u64).read_unaligned();
														v450 = (cx.fp as u64).wrapping_add(44600);
														v451 = (((v450 as u64)) as *const u64).read_unaligned();
														v453 = 8u64.wrapping_mul(v449.wrapping_add(v451));
														v455 = v453;
														break 'b91;
													}
												}
												'b105: {
													v456 = v455.wrapping_add(128u64);
													v457 = (v380 != 0u32);
													if v457 {
														v459 = i9a384104153fbcf8(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, v64);
														v460 = bsl_r(v241, splat(if v459 { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
														v463 = v460;
														break 'b105;
													} else {
														v463 = splat(if v457 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v308 {
														(v465, v466, v467, v468) = (v241, 0u32, splat64(v456 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v469 = (v466 > 0u32);
																if v469 {
																	v478 = bsl_r(v465, splat(if ((v380 == 0u32)) { u32::MAX } else { 0 }), splat(if v469 { u32::MAX } else { 0 }));
																	v481 = v478;
																	break 'b118;
																} else {
																	v481 = splat(if v469 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v482 = v481;
																v483 = bic_r(v465, v482);
																v484 = (v466 == 1u32);
																if v484 {
																	v487 = bsl_r(v483, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 }), splat(if v484 { u32::MAX } else { 0 }));
																	v490 = v487;
																	break 'b125;
																} else {
																	v490 = splat(if v484 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v493 = orr_r(v481, and_r(v490, v463));
																v494 = and_r(v465, v493);
																v495 = bic_r(v465, v494);
																v496 = bic_r(v495, v244);
																v497 = any(&v496);
																if v497 {
																	'b136: {
																		v500 = ((v466 as u64)).wrapping_mul(4u64);
																		v502 = (((v395.wrapping_add(v500) as u64)) as *const u32).read_unaligned();
																		if v497 {
																			v542 = v402.wrapping_add(v500);
																			v543 = (((v542 as u64)) as *const u32).read_unaligned();
																			if ((v502 < v543)) {
																				(v510, v511) = (v502, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																						v513 = (((v326 as u64)) as *const u32).read_unaligned();
																						v514 = (((v328 as u64)) as *const u32).read_unaligned();
																						v520 = v513.wrapping_add(v242.wrapping_mul(v514).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v510).wrapping_mul(128u32));
																						v521 = (cx.fp as u64).wrapping_add(38400);
																						i21e5bc6bb84d14b7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v496, a0, v242, v510, v64, v520);
																						core::ptr::copy((v420 as u64) as *const u8, (v521 as u64) as *mut u8, 88);
																						core::ptr::copy((v521 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
																						i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v422, 4294967295u32, v424);
																						i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v424);
																						core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
																						core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
																						v529 = (cx.fp as u64).wrapping_add(36352);
																						core::ptr::copy((v430 as u64) as *const u8, (v529 as u64) as *mut u8, 64);
																						core::ptr::copy((v529 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
																						v532 = (((v434 as u64)) as *const u32).read_unaligned();
																						if ((v532 == 0u32)) {
																							v557 = 0u64;
																							break 'b146;
																						} else {
																							v550 = (cx.fp as u64).wrapping_add(44592);
																							v551 = (((v550 as u64)) as *const u64).read_unaligned();
																							v552 = (cx.fp as u64).wrapping_add(44600);
																							v553 = (((v552 as u64)) as *const u64).read_unaligned();
																							v555 = 8u64.wrapping_mul(v551.wrapping_add(v553));
																							v557 = v555;
																							break 'b146;
																						}
																					}
																					v559 = v511.wrapping_add(v557.wrapping_add(128u64));
																					if v497 {
																						v561 = v510.wrapping_add(1u32);
																						if v497 {
																							v564 = (((v542 as u64)) as *const u32).read_unaligned();
																							if ((v561 < v564)) {
																								(v510, v511) = (v561, v559);
																								continue 'l139;
																							} else {
																								v535 = v559;
																								break 'b136;
																							}
																						} else {
																							v535 = v559;
																							break 'b136;
																						}
																					} else {
																						v535 = v559;
																						break 'b136;
																					}
																				}
																			} else {
																				v535 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v535 = 0u64;
																			break 'b136;
																		}
																	}
																	v537 = lt64(splat64(v535 as u64), v467);
																	v538 = and_r(v496, v537);
																	v539 = bsl_w(v538, splat64(v535 as u64), v467);
																	v540 = bsl_r(v538, splat(v466 as u32), v468);
																	(v505, v506) = (v539, v540);
																	break 'b133;
																} else {
																	(v505, v506) = (v467, v468);
																	break 'b133;
																}
															}
															v507 = bic_r(v465, v244);
															v508 = any(&v507);
															if v508 {
																v570 = v466.wrapping_add(1u32);
																if v508 {
																	if ((v570 < 3u32)) {
																		(v465, v466, v467, v468) = (v507, v570, v505, v506);
																		continue 'l112;
																	} else {
																		v471 = v506;
																		break 'b113;
																	}
																} else {
																	v471 = v506;
																	break 'b113;
																}
															} else {
																v471 = v506;
																break 'b113;
															}
														}
													} else {
														v471 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v472 = bic_r(v241, v244);
												v473 = any(&v472);
												if v473 {
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v579 = (((v326 as u64)) as *const u32).read_unaligned();
													v580 = (((v328 as u64)) as *const u32).read_unaligned();
													v590 = (((v52.wrapping_add(((v579.wrapping_add(v242.wrapping_mul(v580).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v591 = (v590 != 0u32);
													v592 = clt_r(v471, splat(3u32 as u32));
													v593 = ceq_r(v471, splat(1u32 as u32));
													v599 = and_r(v592, ceq_r(and_r(and_r(v593, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 })), splat(if v591 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v600 = and_r(v472, v599);
													v601 = any(&v600);
													if v601 {
														'b126: {
															v604 = (cx.fp as u64).wrapping_add(35840);
															v607 = add64(splat64(v395 as u64), mul64(cat_w(v471, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v608 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
															v610 = (((v326 as u64)) as *const u32).read_unaligned();
															v611 = (((v328 as u64)) as *const u32).read_unaligned();
															v618 = (words1(add_r(splat(v610 as u32), mul_r(add_r(splat(v242.wrapping_mul(v611).wrapping_add(0u32).wrapping_mul(6u32) as u32), v608), splat(128u32 as u32))))[first(&v600) & 15] as u32);
															ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v600, v52, v618);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
															core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
															i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v340, 4294967295u32, v342);
															i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v342);
															core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
															core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
															v628 = (cx.fp as u64).wrapping_add(37888);
															core::ptr::copy((v352 as u64) as *const u8, (v628 as u64) as *mut u8, 64);
															core::ptr::copy((v628 as u64) as *const u8, (v604 as u64) as *mut u8, 64);
															v631 = (cx.fp as u64).wrapping_add(39936);
															v632 = v593;
															v633 = bic_r(v600, v632);
															v634 = any(&v633);
															if v634 {
																v637 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v633, v471), 4);
																v638 = add_r(v637, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																v640 = (((v326 as u64)) as *const u32).read_unaligned();
																v641 = (((v328 as u64)) as *const u32).read_unaligned();
																v648 = (words1(add_r(splat(v640 as u32), mul_r(add_r(splat(v242.wrapping_mul(v641).wrapping_add(0u32).wrapping_mul(6u32) as u32), v638), splat(128u32 as u32))))[first(&v633) & 15] as u32);
																ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v633, v52, v648);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
																core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
																i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v340, 4294967295u32, v342);
																i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v342);
																core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
																core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
																core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
																v658 = (cx.fp as u64).wrapping_add(41984);
																core::ptr::copy((v352 as u64) as *const u8, (v658 as u64) as *mut u8, 64);
																v660 = bsl_w(v633, splat64(v658 as u64), splat64(v604 as u64));
																v663 = v660;
																break 'b126;
															} else {
																v663 = splat64(v604 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v663); core::ptr::copy(f[first(&v600) & 15] as *const u8, (v631 as u64) as *mut u8, 64); }
														v666 = (words1(cne_r(v471, splat(1u32 as u32)))[first(&v600) & 15] != 0);
														v667 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v604, v631, v666);
														v668 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v323, v323, false);
														if ((v667 < v668)) {
															core::ptr::copy((v604 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
															core::ptr::copy((v631 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
															v674 = (words1(bsl_r(v633, splat(18u32 as u32), splat(0u32 as u32)))[first(&v600) & 15] as u32);
															v675 = bsl_r(v600, splat(v674 as u32), splat(0u32 as u32));
															v677 = ceq_r(v471, splat(0u32 as u32));
															v678 = bic_r(v600, v677);
															v680 = (words1(bsl_r(v678, splat(1u32 as u32), splat(0u32 as u32)))[first(&v600) & 15] as u32);
															v681 = bsl_r(v600, splat(v680 as u32), splat(0u32 as u32));
															v682 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															v683 = bsl_r(v600, v682, splat(0u32 as u32));
															v684 = ld_u32(base_on(&v633, 0u64.wrapping_add((v395 as u64))), ix_on(v633, v471), 4);
															v687 = (words1(bsl_r(v633, add_r(v684, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v600) & 15] as u32);
															v688 = bsl_r(v600, splat(v687 as u32), splat(0u32 as u32));
															(v440, v441, v442, v443, v444) = (v472, v675, v681, v683, v688);
															break 'b59;
														} else {
															(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v445 = any(&v440);
								if v445 {
									(((a1.wrapping_add(((v248.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v441)[last(&v440)] as u32));
									(((a1.wrapping_add(((v248.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v442)[last(&v440)] as u32));
									v699 = v248.wrapping_add(8u32);
									v700 = (words1(v443)[first(&v440) & 15] as u32);
									v701 = ie12364ec08dfd106(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v440, a1, v51, v699, v357, 0u32, v242, v700, 0u32, a2);
									v703 = ceq_r(v701, R([vdupq_n_u32(0); 1]));
									v704 = and_r(v440, v703);
									v705 = orr_r(v244, v704);
									v706 = bic_r(v440, v705);
									v707 = any(&v706);
									if v707 {
										'b100: {
											v710 = cne_r(v441, splat(0u32 as u32));
											v711 = v710;
											v712 = and_r(v706, v711);
											v713 = any(&v712);
											if v713 {
												v716 = v248.wrapping_add(72u32);
												v717 = (words1(v444)[first(&v712) & 15] as u32);
												v718 = ie12364ec08dfd106(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v712, a1, v51, v716, v359, 0u32, v242, v717, 0u32, a2);
												v720 = bsl_r(v712, ceq_r(v718, R([vdupq_n_u32(0); 1])), v710);
												v723 = v720;
												break 'b100;
											} else {
												v723 = v710;
												break 'b100;
											}
										}
										v724 = v723;
										v725 = and_r(v706, v724);
										v726 = orr_r(v705, v725);
										(v257, v258, v259, v260) = (v726, v243, v378, v379);
										break 'b49;
									} else {
										(v257, v258, v259, v260) = (v705, v243, v378, v379);
										break 'b49;
									}
								} else {
									(v257, v258, v259, v260) = (v244, v243, v378, v379);
									break 'b49;
								}
							} else {
								(v257, v258, v259, v260) = (v244, v243, v245, v246);
								break 'b49;
							}
						}
					}
					v261 = bic_r(v241, v257);
					v262 = any(&v261);
					if v262 {
						v728 = v242.wrapping_add(1u32);
						if v262 {
							if ((v728 < v60)) {
								(v241, v242, v243, v244, v245, v246) = (v261, v728, v258, v257, v259, v260);
								continue 'l18;
							} else {
								v251 = v257;
								break 'b19;
							}
						} else {
							v251 = v257;
							break 'b19;
						}
					} else {
						v251 = v257;
						break 'b19;
					}
				}
			} else {
				v251 = v18;
				break 'b19;
			}
		}
		v252 = bic_r(v9, v251);
		v253 = any(&v252);
		if v253 {
			if v253 {
				if v74 {
					(v738, v739, v740) = (v252, 0u32, v251);
					'l62: loop {
						'b86: {
							v742 = v151.wrapping_add(v739.wrapping_mul(200u32));
							v743 = v742.wrapping_add(8u32);
							v744 = (cx.fp as u64).wrapping_add(44544);
							if any(&v738) { core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104); }
							v746 = (cx.fp as u64).wrapping_add(44592);
							v747 = (((base_on(&v738, (v746 as u64)) as u64)) as *const u32).read_unaligned();
							v748 = 2u32.wrapping_mul(v739);
							v751 = v747.wrapping_add(v748.wrapping_add(0u32).wrapping_mul(128u32));
							v752 = (cx.fp as u64).wrapping_add(47104);
							ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v751);
							v754 = (cx.fp as u64).wrapping_add(55808);
							if any(&v738) { core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88); }
							v756 = (cx.fp as u64).wrapping_add(52224);
							if any(&v738) { core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88); }
							v758 = (cx.fp as u64).wrapping_add(55040);
							i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
							v760 = (cx.fp as u64).wrapping_add(62976);
							i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
							v762 = (cx.fp as u64).wrapping_add(79872);
							if any(&v738) { core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64); }
							v764 = (cx.fp as u64).wrapping_add(65024);
							if any(&v738) { core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64); }
							v766 = (cx.fp as u64).wrapping_add(45056);
							if any(&v738) { core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64); }
							v768 = (cx.fp as u64).wrapping_add(50176);
							if any(&v738) { core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64); }
							v770 = (cx.fp as u64).wrapping_add(13568);
							if any(&v738) { core::ptr::copy((v768 as u64) as *const u8, (v770 as u64) as *mut u8, 64); }
							v772 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v743, v770, 1u32, v739, 0u32, 0u32, a2);
							if ((!v772)) {
								v779 = orr_r(v740, v738);
								v783 = v779;
								break 'b86;
							} else {
								v781 = any(&v738);
								if v781 {
									v787 = v742.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
									v789 = (((v746 as u64)) as *const u32).read_unaligned();
									ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v789.wrapping_add(v748.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
									core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
									i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
									i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
									core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
									core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
									core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
									core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
									v802 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v768 as u64) as *const u8, (v802 as u64) as *mut u8, 64);
									v804 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v787, v802, 1u32, v739, 1u32, 0u32, a2);
									if ((!v804)) {
										v808 = orr_r(v740, v738);
										v783 = v808;
										break 'b86;
									} else {
										if v781 {
											v811 = v742.wrapping_add(136u32);
											v813 = v60.wrapping_add(v66).wrapping_add(v739);
											core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
											v815 = (cx.fp as u64).wrapping_add(44584);
											v816 = (((v815 as u64)) as *const u32).read_unaligned();
											v817 = (cx.fp as u64).wrapping_add(44640);
											v818 = (((v817 as u64)) as *const u32).read_unaligned();
											ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v816.wrapping_add(v813.wrapping_mul(v818).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
											core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
											i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
											i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
											core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
											core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
											core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
											core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
											v834 = (cx.fp as u64).wrapping_add(17664);
											core::ptr::copy((v768 as u64) as *const u8, (v834 as u64) as *mut u8, 64);
											v836 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v811, v834, 0u32, v813, 0u32, 0u32, a2);
											if ((!v836)) {
												v840 = orr_r(v740, v738);
												v783 = v840;
												break 'b86;
											} else {
												v783 = v740;
												break 'b86;
											}
										} else {
											v783 = v740;
											break 'b86;
										}
									}
								} else {
									v783 = v740;
									break 'b86;
								}
							}
						}
						v784 = bic_r(v738, v783);
						v785 = any(&v784);
						if v785 {
							v843 = v739.wrapping_add(1u32);
							if v785 {
								if ((v843 < v56)) {
									(v738, v739, v740) = (v784, v843, v783);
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

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ece6bbbfb622513(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v10 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v17 = lda_u32(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 1]))), v2);
	v21 = lo::<1, 2>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eeb3970ae5afe84(cx: Cx) {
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
	i87bbc7f5bb6c965c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_atom`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f04e8e8a92d3b73(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: i64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: i64;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v14 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v15 = icf71eb1f40564d61(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v14, splat64(a6 as u64));
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v24 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a1, 1u32, splat64(v23 as u64), v24, v25, splat64(v26 as u64), a4, v27);
			v29 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			v31 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v33 = i0aa61f8c1b21378c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3, a5, v29, eq64(a4, splat64(v31 as u64)), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = ia4dfe38ec4c6be7a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f45e57e0357ee3c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v171: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v186: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v29 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v30 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v31 = add64(a0, splat64(248u64 as u64));
		v32 = add64(a0, splat64(316u64 as u64));
		v33 = lda_u32(v32, v1);
		v34 = add_r(v33, v28);
		v35 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v36 = (l64(v31)[first(&v1) & 15] as u64);
		v38 = eq64(v31, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			i3218fb40e1b0df12(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v31, v34, splat(0u32 as u32), splat(0u32 as u32));
			v43 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		} else {
			i7078fd65f5d1afa1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v36, v34, splat(0u32 as u32), 0u32);
			v47 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v1, 32);
		v52 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v53 = mul_r(splat(4u32 as u32), v28);
		v54 = add64(a0, splat64(312u64 as u64));
		v55 = lda_u32(v54, v1);
		v58 = add_r(v52, mul_r(v53, add_r(v55, splat(1u32 as u32))));
		v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v61 = mul_r(splat(8u32 as u32), v28);
		v62 = lda_u32(v54, v1);
		v64 = add_r(v60, mul_r(v61, v62));
		v66 = ceq_r(v29, splat(0u32 as u32));
		v67 = and_r(v1, v66);
		v68 = any(&v67);
		if v68 {
			v70 = lda_u64(v31, v67);
			v71 = lda_u64(v31, v67);
			v72 = lda_u32(v32, v67);
			v73 = add_r(v72, v28);
			v74 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v67, 104);
			v76 = fla((cx.fp as u64).wrapping_add(17448), 104);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v78 = fla((cx.fp as u64).wrapping_add(17504), 104);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v89 = lda_u32(add64(v71, cat_w(add_r(add_r(v77, mul_r(add_r(mul_r(add_r(mul_r(v73, v79), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v67);
			v93 = add64(v70, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 1])));
			v94 = lda_u32(v54, v67);
			sta_u32(v93, v67, v94);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v98 = mul_r(v29, splat(128u32 as u32));
	v99 = lda_u32(v54, v1);
	v100 = add_r(v98, splat(128u32 as u32));
	v102 = clt_r(v99, v100);
	v103 = bic_r(v1, v102);
	v104 = bsl_r(v103, v100, v99);
	v106 = cge_r(v98, v104);
	v107 = and_r(v1, v106);
	v108 = bic_r(v1, v107);
	v109 = any(&v108);
	if v109 {
		'b11: {
			v111 = lda_u64(v31, v108);
			v112 = lda_u32(v32, v108);
			v113 = add_r(v112, v28);
			v114 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v108, 104);
			v116 = fla((cx.fp as u64).wrapping_add(17444), 104);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v118 = fla((cx.fp as u64).wrapping_add(17496), 104);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v129 = lda_u32(add64(v111, cat_w(add_r(add_r(v117, mul_r(add_r(mul_r(add_r(mul_r(v113, v119), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
			v131 = cgt_r(v98, splat(0u32 as u32));
			v132 = and_r(v108, v131);
			v133 = bic_r(v108, v131);
			v134 = any(&v132);
			if v134 {
				v138 = i4b553d0be20a0ff5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v132, a0, v30, sub_r(v98, splat(1u32 as u32)));
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v133, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v108, v98, v142, v129);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v104);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = i4b553d0be20a0ff5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v152, a0, v30, v145);
						v157 = ceq_r(v145, splat(0u32 as u32));
						v160 = orr_r(v157, ne64(v156, v146));
						v161 = and_r(v152, v160);
						v162 = any(&v161);
						if v162 {
							v165 = lda_u64(v31, v161);
							sta_u32(add64(v165, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 1]))), v161, v145);
							v171 = lda_u64(v31, v161);
							sta_u64(add64(v171, cat_w(add_r(v64, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 1]))), v161, v156);
							v178 = bsl_r(v161, add_r(v147, splat(1u32 as u32)), v147);
							v181 = v178;
							break 'b19;
						} else {
							v181 = v147;
							break 'b19;
						}
					}
					v182 = bsl_w(v152, v156, v146);
					v183 = bic_r(v152, v107);
					v184 = any(&v183);
					if v184 {
						v186 = add_r(v145, splat(1u32 as u32));
						(v144, v145, v146, v147) = (v183, v186, v182, v181);
						continue 'l12;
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

/// `po_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f68a1ab6d61cd8d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: i64;
	let mut v19: i64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v19 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v21 = clt_r(a2, splat(64u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			v26 = v15.wrapping_add(1704u32);
			v28 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), a2));
			v31 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v22, v28), 1);
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v35 = any(&v23);
		if v35 {
			v37 = i0adc65e126c02162(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, splat64(v17 as u64), splat64(v19 as u64), a2);
			v38 = bsl_r(v23, v37, v34);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v34;
			break 'b6;
		}
	}
	return v41;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fbbbc1de3e284f0(cx: Cx) {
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
	id16d67732a865150(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc514d393a5688d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v56: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: R<1>;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<1>;
	v11 = k;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v11, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v11, v108);
		v110 = bic_r(v11, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v91), splat(3u32 as u32))));
			v136 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v110, v133), 1);
			v137 = (((v80 as u64)) as *const u32).read_unaligned();
			v140 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v141 = and_r(v110, v140);
			v142 = orr_r(v109, v141);
			v143 = bic_r(v110, v142);
			v144 = any(&v143);
			if v144 {
				v147 = v77.wrapping_add(20u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v149 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v63, v148);
				v150 = i851cf85990411c7e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v124, v149, v127, v91, v137, 5u32);
				v152 = ceq_r(v150, splat(4294967295u32 as u32));
				v153 = and_r(v143, v152);
				v154 = orr_r(v142, v153);
				v155 = bic_r(v143, v154);
				v156 = any(&v155);
				if v156 {
					'b17: {
						v159 = (cx.fp as u64).wrapping_add(21248);
						v160 = v77.wrapping_add(24u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v161);
						v164 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v165 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v164);
						v167 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v171 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v172 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v171);
						v173 = (cx.fp as u64).wrapping_add(23040);
						idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v77, v162, v165, 8u32, v167, v169, v172);
						v175 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v175 as u64) as *const u8, (v173 as u64) as *mut u8, 56);
						core::ptr::copy((v173 as u64) as *const u8, (v159 as u64) as *mut u8, 56);
						v178 = ie5978937455a7d8a(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v124, v127, v91, v137);
						v179 = v178;
						v180 = and_r(v155, v179);
						v181 = bic_r(v155, v179);
						v182 = any(&v180);
						if v182 {
							v186 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v187 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v63, v186);
							v190 = v187;
							break 'b17;
						} else {
							v190 = v56;
							break 'b17;
						}
					}
					'b20: {
						v191 = any(&v181);
						if v191 {
							v194 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v195 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v181, v63, v194);
							v196 = bsl_w(v181, splat64(v195 as u64), splat64(v190 as u64));
							v199 = v196;
							break 'b20;
						} else {
							v199 = splat64(v190 as u64);
							break 'b20;
						}
					}
					v200 = and_r(v136, splat(268435455u32 as u32));
					v201 = v77.wrapping_add(8u64);
					v202 = (((v201 as u64)) as *const u32).read_unaligned();
					v203 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v202);
					v204 = v77.wrapping_add(12u64);
					v205 = (((v204 as u64)) as *const u32).read_unaligned();
					v206 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v205);
					v207 = (((v147 as u64)) as *const u32).read_unaligned();
					v208 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v207);
					v209 = (((v160 as u64)) as *const u32).read_unaligned();
					v210 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v209);
					v211 = i28cfb869989ee07e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v124, v203, v206, v208, v210, v159, v127, v91, v150, 5u32);
					v212 = (((v201 as u64)) as *const u32).read_unaligned();
					v213 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v212);
					v214 = (((v204 as u64)) as *const u32).read_unaligned();
					v215 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v214);
					v216 = (((v147 as u64)) as *const u32).read_unaligned();
					v217 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v216);
					v218 = (((v160 as u64)) as *const u32).read_unaligned();
					v219 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v218);
					v220 = i2c71d9077d035a2c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, splat64(v63 as u64), splat64(v124 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v159 as u64), splat64(v127 as u64), v91, v150, 5u32, v199, v200);
					v221 = add_r(v200, v220);
					(v223, v224) = (v155, v221);
					'l21: loop {
						v225 = any(&v223);
						if v225 {
							v229 = clt_r(v224, add_r(v200, v211));
							v230 = and_r(v223, v229);
							v231 = any(&v230);
							if v231 {
								ie5dbecbf21aba421(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v230, v199, v224);
								v235 = bic_r(v230, v154);
								v236 = any(&v235);
								if v236 {
									v239 = add_r(v224, splat(1u32 as u32));
									(v223, v224) = (v235, v239);
									continue 'l21;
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

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fcebc7e08d59c37(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v23 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v19)), a4), 1u32);
		v24 = lo::<1, 2>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words1(v39)[first(&v34) & 15] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (l64(a0)[first(&v43) & 15] as u64);
					v45 = (l64(a1)[first(&v43) & 15] as u64);
					v46 = (l64(a2)[first(&v43) & 15] as u64);
					v47 = (words1(a7)[first(&v43) & 15] as u32);
					v48 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, v44, v45, v46, a6, v47);
					v49 = bsl_r(v43, splat(v48 as u32), v36);
					v50 = bic_r(v34, v43);
					(v34, v35, v36) = (v50, v43, v49);
					continue 'l3;
				} else {
					v52 = bsl_r(v27, v36, v24);
					v32 = v52;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i400ba02235a70f56(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v23, a0);
					v29 = v28;
					v31 = cat_w(and_r(v29, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
					v32 = (v24 as u64);
					v35 = bsl_w(v23, orr_r(v25, shl64(v31, (v32 as u32) % 64)), v25);
					v38 = ceq_r(and_r(v29, splat(128u32 as u32)), splat(0u32 as u32));
					v39 = and_r(v23, v38);
					v40 = bsl_w(v39, v35, v26);
					v41 = orr_r(v27, v39);
					v42 = bic_r(v23, v41);
					v43 = any(&v42);
					if v43 {
						v48 = v24.wrapping_add(7u32);
						if v43 {
							if ((v48 < 64u32)) {
								(v23, v24, v25, v26, v27) = (v42, v48, v35, v40, v41);
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v45 = bic_r(v2, v41);
				v46 = any(&v45);
				if v46 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v45, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v58 = bsl_w(v45, splat64(0u64 as u64), v40);
					v21 = v58;
					break 'b4;
				} else {
					v21 = v40;
					break 'b4;
				}
			}
		} else {
			v19 = i931d9b60e741eafb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12);
			v21 = splat64(v19 as u64);
			break 'b4;
		}
	}
	return v21;
}

/// `i128_max`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i406908be91906de8(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v10;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v8;
			break 'b11;
		} else {
			v27 = v6;
			break 'b11;
		}
	}
	v28 = (cx.fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40b1f416e4180bfc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40d311899cefe455(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i3fc514d393a5688d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40e98a567404a99b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = i05004d220a44dc1e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i55d8bdc1c4f1d9fc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40fc2b6a0066e312(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i3d356a2677e38f8d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4170ecba9aa0f519(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v10 = fla((cx.fp as u64).wrapping_add(12544), 360);
		v11 = fla((cx.fp as u64).wrapping_add(24064), 248);
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1) & 15] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			ia4b7fd687c3779f8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, a0, a2);
			v24 = fla((cx.fp as u64).wrapping_add(61440), 248);
			cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(61440), &v1, 248);
			break 'b3;
		} else {
			i38ed3038a5ca1cac(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, v12, v16);
			v28 = fla((cx.fp as u64).wrapping_add(61440), 248);
			cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(61440), &v1, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(12544), iota(0), 360), at((cx.fp as u64).wrapping_add(24064), iota(0), 248), &v1, 248);
	cpy(at((cx.fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), l64(a3), &v1, 104);
	v34 = fla((cx.fp as u64).wrapping_add(12896), 360);
	v35 = lda_u64(a1, v1);
	v37 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v39 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v41 = lda_u32(add64(v35, splat64(36u64 as u64)), v1);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v1, v43);
	{ let i = words1(iota(0)); stj_u32(v1, bsl_r(v44, v37, v39), |j| (((cx.fp as u64).wrapping_add(12896)).wrapping_add(i[j] as u64 * 360)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(32256), 360);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(12544), &v1, 360);
	return ;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i418c220dd9599d72(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: bool;
	let mut v20: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const i64).read_unaligned();
		v18 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(8192);
		v24 = (cx.fp as u64).wrapping_add(10240);
		i3c15452bb0c5e081(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, v15, v16);
		v26 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		if v18 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v15 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v20 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v22)) {
					v57 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v23 as u64)) as *mut u32).write_unaligned(5u32);
					v61 = (cx.fp as u64).wrapping_add(8196);
					(((v61 as u64)) as *mut u32).write_unaligned(v20);
					v63 = (cx.fp as u64).wrapping_add(8200);
					(((v63 as u64)) as *mut u32).write_unaligned(v41);
					v65 = (cx.fp as u64).wrapping_add(8204);
					(((v65 as u64)) as *mut u32).write_unaligned(a1);
					v67 = (cx.fp as u64).wrapping_add(8240);
					(((v67 as u64)) as *mut u64).write_unaligned(v47);
					v69 = (cx.fp as u64).wrapping_add(8248);
					(((v69 as u64)) as *mut u64).write_unaligned(v53);
					v71 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v71 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v30 = (cx.fp as u64).wrapping_add(13312);
	core::ptr::copy((v23 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `enc_pick`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41ea01b70fc0a1e1(cx: Cx, k: R<1>, a0: u64) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: bool;
	let mut v14: u64;
	let mut v15: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: i64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: i64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u64;
	v1 = k;
	v9 = (cx.fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 248);
	v11 = (cx.fp as u64).wrapping_add(88);
	v12 = ((((v11 as u64)) as *const u8).read_unaligned() != 0);
	if v12 {
		v14 = v9.wrapping_add(96u64);
		v15 = (cx.fp as u64).wrapping_add(12800);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v18 = (cx.fp as u64).wrapping_add(7936);
			v19 = (cx.fp as u64).wrapping_add(84);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (((v9 as u64)) as *const i64).read_unaligned();
			v22 = (cx.fp as u64).wrapping_add(9984);
			i3c15452bb0c5e081(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, v20, v21);
			v24 = (cx.fp as u64).wrapping_add(17408);
			core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
			core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
			v27 = (cx.fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (cx.fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (cx.fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (cx.fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (cx.fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (cx.fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (cx.fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v18 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (cx.fp as u64).wrapping_add(7940);
					v62 = (cx.fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (cx.fp as u64).wrapping_add(7944);
					v66 = (cx.fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (cx.fp as u64).wrapping_add(7948);
					v70 = (((v19 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (cx.fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (cx.fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (cx.fp as u64).wrapping_add(12800);
					core::ptr::copy((v18 as u64) as *const u8, (v81 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v85 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v85 == v31)) {
			(((v18 as u64)) as *mut u32).write_unaligned(2u32);
			v89 = (cx.fp as u64).wrapping_add(7940);
			v90 = (cx.fp as u64).wrapping_add(160);
			v91 = (((v90 as u64)) as *const u32).read_unaligned();
			(((v89 as u64)) as *mut u32).write_unaligned(v91);
			v93 = (cx.fp as u64).wrapping_add(7944);
			v94 = (cx.fp as u64).wrapping_add(164);
			v95 = (((v94 as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u32).write_unaligned(v95);
			v97 = (cx.fp as u64).wrapping_add(7948);
			v98 = (cx.fp as u64).wrapping_add(80);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			(((v97 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (cx.fp as u64).wrapping_add(7984);
			v102 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v101 as u64)) as *mut u64).write_unaligned(v102);
			v104 = (cx.fp as u64).wrapping_add(7992);
			v105 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v104 as u64)) as *mut u64).write_unaligned(v105);
			v107 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v107 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v110 = (((v52 as u64)) as *const u64).read_unaligned();
				v111 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v110 == v111)) {
					v114 = (((v44 as u64)) as *const u64).read_unaligned();
					v115 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v114 < v115)) {
						(((v18 as u64)) as *mut u32).write_unaligned(3u32);
						v120 = (cx.fp as u64).wrapping_add(7940);
						v121 = (cx.fp as u64).wrapping_add(176);
						v122 = (((v121 as u64)) as *const u32).read_unaligned();
						(((v120 as u64)) as *mut u32).write_unaligned(v122);
						v124 = (cx.fp as u64).wrapping_add(7960);
						v125 = (cx.fp as u64).wrapping_add(24);
						v126 = (((v125 as u64)) as *const i64).read_unaligned();
						(((v124 as u64)) as *mut i64).write_unaligned(v126);
						v128 = (cx.fp as u64).wrapping_add(7968);
						v129 = (cx.fp as u64).wrapping_add(32);
						v130 = (((v129 as u64)) as *const i64).read_unaligned();
						(((v128 as u64)) as *mut i64).write_unaligned(v130);
						v132 = (cx.fp as u64).wrapping_add(7976);
						v133 = (cx.fp as u64).wrapping_add(184);
						v134 = (((v133 as u64)) as *const i64).read_unaligned();
						(((v132 as u64)) as *mut i64).write_unaligned(v134);
						v136 = (cx.fp as u64).wrapping_add(7984);
						v137 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v136 as u64)) as *mut u64).write_unaligned(v137);
						v139 = (cx.fp as u64).wrapping_add(12800);
						core::ptr::copy((v18 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v18 as u64)) as *mut u32).write_unaligned(1u32);
			v144 = (cx.fp as u64).wrapping_add(7940);
			v145 = (cx.fp as u64).wrapping_add(160);
			v146 = (((v145 as u64)) as *const u32).read_unaligned();
			(((v144 as u64)) as *mut u32).write_unaligned(v146);
			v148 = (cx.fp as u64).wrapping_add(7984);
			v149 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v148 as u64)) as *mut u64).write_unaligned(v149);
			v151 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41f398202c9723e9(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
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

/// `row_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i424ef99187e2fcfe(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v26: R<1>;
	let mut v46: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(splat(v19 as u32), v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i7631a73f57b38a11(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a1, a2, splat(v19 as u32));
					v36 = i6d214f3a16404c05(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, a3, splat(v19 as u32));
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v19.wrapping_add(1u32);
						(v18, v19, v20, v21) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icef868569ab3d840(cx: Cx) {
	let mut v12: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<1>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<1>;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<1>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: R<2>;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: u64;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: u64;
	let mut v231: u32;
	let mut v234: u32;
	let mut v235: u32;
	let mut v255: u32;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v263: R<2>;
	let mut v268: R<1>;
	let mut v269: u32;
	let mut v266: R<2>;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v461: R<2>;
	let mut v462: u64;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v471: R<2>;
	let mut v472: u64;
	let mut v476: u64;
	let mut v478: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: u32;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: u32;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: u64;
	let mut v489: u32;
	let mut v492: u32;
	let mut v284: R<1>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: u32;
	let mut v293: R<2>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v495: u32;
	let mut v496: u64;
	let mut v515: u64;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: bool;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: u32;
	let mut v519: R<2>;
	let mut v520: u32;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v537: R<1>;
	let mut v539: R<2>;
	let mut v540: u32;
	let mut v634: R<2>;
	let mut v635: u64;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v638: u32;
	let mut v642: u64;
	let mut v643: u64;
	let mut v645: R<2>;
	let mut v646: u64;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v430: u32;
	let mut v431: u32;
	let mut v432: u32;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v348: R<1>;
	let mut v349: u32;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v452: R<2>;
	let mut v453: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: u32;
	let mut v548: R<1>;
	let mut v551: R<2>;
	let mut v554: R<1>;
	let mut v557: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v403: u32;
	let mut v378: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v387: R<2>;
	let mut v391: u32;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v394: u32;
	let mut v395: u32;
	let mut v566: u32;
	let mut v567: R<2>;
	let mut v568: u64;
	let mut v592: R<2>;
	let mut v593: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: u32;
	let mut v569: u32;
	let mut v574: u32;
	let mut v576: u64;
	let mut v580: u32;
	let mut v582: u64;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<2>;
	let mut v588: u64;
	let mut v589: u32;
	let mut v595: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v606: bool;
	let mut v414: u32;
	let mut v612: R<2>;
	let mut v613: R<1>;
	let mut v616: R<2>;
	let mut v617: u64;
	let mut v618: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: u64;
	let mut v628: u64;
	let mut v629: u32;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 1]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(3) as u64);
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v45 = (cx.tg as u64 + 0);
		v46 = (cx.tg as u64 + 528);
		v56 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v40 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v40.wrapping_add((((v41 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v40.wrapping_add((((v41.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v40.wrapping_add((((v41.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v80 >= v85)) {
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
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v93 = (cx.fp as u64 + 16896);
	v94 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v96 = (cx.fp as u64 + 71680);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v18, v16, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v18, v16, v99);
			v107 = v14.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v15.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v17.wrapping_add(v116);
			v118 = v18.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v45.wrapping_add(0u64);
					v129 = (((v117.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = (v119 >= v129);
					if v130 {
						v144 = splat(if v130 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v141 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v153 = splat(if v142 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v149 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v151 = bsl_r(v121, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
								v153 = v151;
								break 'b24;
							}
						}
						v155 = (words1(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words1(v144)[first(&v121)] != 0);
					if v145 {
						v161 = 1u32;
						break 'b27;
					} else {
						v161 = 0u32;
						break 'b27;
					}
				}
				(((v124 as u64)) as *mut u32).write_unaligned(v161);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v135 = (((v45.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b28: {
				v165 = fla(cx.fp as u64 + 29184, 216);
				v166 = fla(cx.fp as u64 + 36096, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v93, v107, v110, true);
				v168 = fla(cx.fp as u64 + 74752, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 74752), iota(0), 216), &v12, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v12, 216);
				v171 = fla(cx.fp as u64 + 43008, 64);
				v172 = v107.wrapping_add(4u64);
				v173 = (((v172 as u64)) as *const u32).read_unaligned();
				v174 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v93, v173);
				v175 = fla(cx.fp as u64 + 29396, 216);
				v176 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v177 = (((cx.fp as u64 + 29396).wrapping_add(first(&v12) as u64 * 216)) as *const u32).read_unaligned();
				v178 = fla(cx.fp as u64 + 45056, 64);
				v180 = splat(if ((v174 == v174)) { u32::MAX } else { 0 });
				v181 = bic_r(v12, v180);
				v182 = any(&v181);
				if v182 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, splat64(v174 as u64), splat(v177 as u32));
					v185 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v12, 64);
					break 'b28;
				} else {
					i52579fc71ee38056(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v174, v177);
					v189 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v12, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v12, 64);
				v193 = (((v172 as u64)) as *const u32).read_unaligned();
				v194 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v93, v193);
				v195 = fla(cx.fp as u64 + 47360, 104);
				v197 = (((v107.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v93, v197);
				v199 = fla(cx.fp as u64 + 54784, 64);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v12, 64);
				v201 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v202 = (((cx.fp as u64 + 54784).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v204 = (((v202.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v205 = fla(cx.fp as u64 + 50688, 104);
				v207 = splat(if ((v198 == v198)) { u32::MAX } else { 0 });
				v208 = bic_r(v12, v207);
				v209 = (l64(v165)[first(&v12)] as u64);
				v211 = eq64(v165, splat64(v209 as u64));
				v212 = bic_r(v12, v211);
				v213 = orr_r(v208, v212);
				v214 = any(&v213);
				if v214 {
					i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, splat64(v198 as u64), v165, splat(v204 as u32));
					v217 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v12, 104);
					break 'b31;
				} else {
					ibfbfddc268d6d981(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v198, v209, v204);
					v221 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v12, 104);
					break 'b31;
				}
			}
			'b35: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v12, 104);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v12, 64);
				v226 = fla(cx.fp as u64 + 60416, 64);
				cpy(at((cx.fp as u64 + 60416), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v12, 64);
				v228 = ld_u64(((cx.fp as u64 + 60416)) as *const u8, iota(0), 64);
				v229 = (((cx.fp as u64 + 60416).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v231 = (((v229.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v231)) {
					(v234, v235) = (0u32, 0u32);
					'l34: loop {
						'b49: {
							v236 = add_r(splat(v234 as u32), v91);
							v238 = clt_r(v236, splat(v231 as u32));
							v239 = bic_r(v12, v238);
							v240 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
							v241 = fla(cx.fp as u64 + 54836, 64);
							v242 = ld_u32(((cx.fp as u64 + 54836)) as *const u8, iota(0), 64);
							v243 = mul_r(splat(4u32 as u32), v236);
							v247 = lda_u32(add64(v240, cat_w(add_r(v242, v243), R([vdupq_n_u32(0); 1]))), v238);
							v248 = bsl_r(v239, splat(0u32 as u32), v247);
							v249 = fla(cx.fp as u64 + 59392, 8);
							v250 = and_r(v91, splat(7));
							v251 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
							v252 = v92.checked_div(8u32).unwrap_or(0);
							if ((v252 <= 1u32)) {
								v263 = fla(cx.fp as u64 + 62464, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(8 * r), v.0[r]); } }
								(v268, v269) = (v248, 1u32);
								'l40: loop {
									v270 = { let v = words1(v268); let l = words1(splat(v269 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v271 = iota(cx.lid0 % 32);
									v273 = cge_r(v271, splat(v269 as u32));
									v274 = bic_r(v12, v273);
									v275 = bsl_r(v274, v268, v270);
									v277 = cge_r(v250, splat(v269 as u32));
									v279 = bsl_r(v277, add_r(v268, v275), v268);
									v280 = v269.wrapping_shl(1u32 as u32);
									if ((v280 < 8u32)) {
										(v268, v269) = (v279, v280);
										continue 'l40;
									} else {
										v284 = { let v = words1(v279); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v284; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(8 * r), v.0[r]); } }
										v286 = fla(cx.fp as u64 + 62208, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v279, v248), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v289 = fla(cx.fp as u64 + 62212, 8);
										v290 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(8 * r))));
										v291 = (((cx.fp as u64 + 62464).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v291 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v293 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v12, 8);
										break 'b49;
									}
								}
							} else {
								v266 = fla(cx.fp as u64 + 62464, 4);
								(v302, v303) = (v248, 1u32);
								'l41: loop {
									v304 = { let v = words1(v302); let l = words1(splat(v303 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v305 = iota(cx.lid0 % 32);
									v307 = cge_r(v305, splat(v303 as u32));
									v308 = bic_r(v12, v307);
									v309 = bsl_r(v308, v302, v304);
									v311 = cge_r(v250, splat(v303 as u32));
									v313 = bsl_r(v311, add_r(v302, v309), v302);
									v314 = v303.wrapping_shl(1u32 as u32);
									if ((v314 < 8u32)) {
										(v302, v303) = (v313, v314);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<1> = v313; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(8 * r), v.0[r]); } }
											v320 = ceq_r(v250, splat(7u32 as u32));
											v321 = any(&v320);
											if v321 {
												v325 = add64(splat64(v45 as u64), mul64(cat_w(v251, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v326 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(8 * r))));
												{ let i = words1(v251); stj_u32(v320, v326, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v252 <= 8u32)) {
												v334 = clt_r(v250, splat(v252 as u32));
												v335 = bic_r(v12, v334);
												v339 = ld_u32(base_on(&v334, 0u64.wrapping_add((v45 as u64))), ix_on(v334, v250), 4);
												v340 = bsl_r(v335, splat(0u32 as u32), v339);
												(v348, v349) = (v340, 1u32);
												'l70: loop {
													v350 = { let v = words1(v348); let l = words1(splat(v349 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v352 = cge_r(v305, splat(v349 as u32));
													v353 = bic_r(v12, v352);
													v354 = bsl_r(v353, v348, v350);
													v356 = cge_r(v250, splat(v349 as u32));
													v358 = bsl_r(v356, add_r(v348, v354), v348);
													v359 = v349.wrapping_shl(1u32 as u32);
													if ((v359 < 8u32)) {
														(v348, v349) = (v358, v359);
														continue 'l70;
													} else {
														v363 = fla(cx.fp as u64 + 62208, 8);
														v364 = sub_r(v358, v340);
														v366 = { let v = words1(v364); let l = words1(and_r(v251, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v367 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v366, v367), v248), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v371 = fla(cx.fp as u64 + 62212, 8);
														v372 = { let v = words1(v358); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v372, |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b81;
													}
												}
											} else {
												'b79: {
													if v122 {
														'b84: {
															if v122 {
																if ((0u32 < v252)) {
																	(v394, v395) = (0u32, 0u32);
																	'l87: loop {
																		v398 = v45.wrapping_add((((v394 as u64)).wrapping_mul(4u64)));
																		v399 = (((v398 as u64)) as *const u32).read_unaligned();
																		(((v398 as u64)) as *mut u32).write_unaligned(v395);
																		v401 = v395.wrapping_add(v399);
																		if v122 {
																			v414 = v394.wrapping_add(1u32);
																			if v122 {
																				if ((v414 < v252)) {
																					(v394, v395) = (v414, v401);
																					continue 'l87;
																				} else {
																					v403 = v401;
																					break 'b84;
																				}
																			} else {
																				v403 = v401;
																				break 'b84;
																			}
																		} else {
																			v403 = v401;
																			break 'b84;
																		}
																	}
																} else {
																	v403 = 0u32;
																	break 'b84;
																}
															} else {
																v403 = 0u32;
																break 'b84;
															}
														}
														(((v45.wrapping_add((((v252 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v403);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v378 = fla(cx.fp as u64 + 62208, 8);
												v382 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v251, 4);
												v383 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v382, v383), v248), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v387 = fla(cx.fp as u64 + 62212, 8);
												v391 = (((v45.wrapping_add((((v252 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v391 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b81;
											}
										}
										v344 = fla(cx.fp as u64 + 62208, 8);
										v345 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v12, 8);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v296 = fla(cx.fp as u64 + 63488, 8);
							v297 = fla(cx.fp as u64 + 59648, 8);
							cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 63488), iota(0), 8), &v12, 8);
							cpy(at((cx.fp as u64 + 59392), iota(0), 8), at((cx.fp as u64 + 59648), iota(0), 8), &v12, 8);
							v300 = any(&v238);
							if v300 {
								'b67: {
									v423 = cne_r(v248, splat(0u32 as u32));
									v424 = and_r(v238, v423);
									v425 = any(&v424);
									if v425 {
										v435 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
										v436 = fla(cx.fp as u64 + 54840, 64);
										v437 = ld_u32(((cx.fp as u64 + 54840)) as *const u8, iota(0), 64);
										v438 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
										sta_u32(add64(v435, cat_w(add_r(v437, mul_r(splat(4u32 as u32), add_r(splat(v235 as u32), v438))), R([vdupq_n_u32(0); 1]))), v424, v236);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v447 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
								v448 = fla(cx.fp as u64 + 54808, 64);
								v449 = ld_u32(((cx.fp as u64 + 54808)) as *const u8, iota(0), 64);
								v452 = add64(v447, cat_w(add_r(v449, v243), R([vdupq_n_u32(0); 1])));
								v453 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
								sta_u32(v452, v238, sub_r(add_r(add_r(splat(v235 as u32), v453), v248), splat(1u32 as u32)));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v428 = fla(cx.fp as u64 + 59396, 8);
						v429 = ld_u32(((cx.fp as u64 + 59396)) as *const u8, iota(0), 8);
						v430 = (((cx.fp as u64 + 59396).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
						v431 = v235.wrapping_add(v430);
						v432 = v234.wrapping_add(v92);
						if ((v432 < v231)) {
							(v234, v235) = (v432, v431);
							continue 'l34;
						} else {
							v255 = v431;
							break 'b35;
						}
					}
				} else {
					v255 = 0u32;
					break 'b35;
				}
			}
			'b42: {
				v257 = cne_r(v91, splat(0u32 as u32));
				v258 = bic_r(v12, v257);
				v259 = any(&v258);
				if v259 {
					v461 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
					v462 = (((cx.fp as u64 + 54784).wrapping_add(first(&v258) as u64 * 64)) as *const u64).read_unaligned();
					v463 = fla(cx.fp as u64 + 54840, 64);
					v464 = ld_u32(((cx.fp as u64 + 54840)) as *const u8, iota(0), 64);
					v465 = (((cx.fp as u64 + 54840).wrapping_add(first(&v258) as u64 * 64)) as *const u32).read_unaligned();
					(((v462.wrapping_add(((v465.wrapping_add(4u32.wrapping_mul(v255)) as u64))) as u64)) as *mut u32).write_unaligned(v231);
					v471 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
					v472 = (((cx.fp as u64 + 54784).wrapping_add(first(&v258) as u64 * 64)) as *const u64).read_unaligned();
					(((v472.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v255);
					v476 = (((v194.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v478 = ic24cbe7da3303a81(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v258, v194, v118, 1u32, ((v476 as u32)), v255);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v12, 64);
				v482 = fla(cx.fp as u64 + 56832, 104);
				cpy(at((cx.fp as u64 + 56832), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v12, 104);
				v484 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v12, 64);
				v486 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v487 = (((cx.fp as u64 + 64000).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v489 = (((v487.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v492 = v489.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v492)) {
					(v495, v496) = (0u32, 0u64);
					'l52: loop {
						v497 = add_r(splat(v495 as u32), v91);
						v499 = clt_r(v497, splat(v492 as u32));
						v500 = bic_r(v12, v499);
						v501 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
						v502 = fla(cx.fp as u64 + 56844, 104);
						v503 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
						v504 = mul_r(splat(8u32 as u32), v497);
						v508 = lda_u64(add64(v501, cat_w(add_r(v503, v504), R([vdupq_n_u32(0); 1]))), v499);
						v509 = bsl_w(v500, splat64(0u64 as u64), v508);
						v510 = fla(cx.fp as u64 + 62208, 16);
						v511 = and_r(v91, splat(7));
						v512 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
						v513 = v92.checked_div(8u32).unwrap_or(0);
						(v519, v520) = (v509, 1u32);
						'l57: loop {
							v521 = lo::<1, 2>(v519);
							v522 = { let v = words1(v521); let l = words1(splat(v520 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v523 = iota(cx.lid0 % 32);
							v525 = cge_r(v523, splat(v520 as u32));
							v526 = bic_r(v12, v525);
							v527 = bsl_r(v526, v521, v522);
							v529 = lo::<1, 2>(shr64(v519, (32u64 as u32) % 64));
							v530 = { let v = words1(v529); let l = words1(splat(v520 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v533 = shl64(cat_w(bsl_r(v526, v529, v530), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v535 = orr_r(v533, cat_w(v527, R([vdupq_n_u32(0); 1])));
							v537 = cge_r(v511, splat(v520 as u32));
							v539 = bsl_w(v537, add64(v519, v535), v519);
							v540 = v520.wrapping_shl(1u32 as u32);
							if ((v540 < 8u32)) {
								(v519, v520) = (v539, v540);
								continue 'l57;
							} else {
								'b80: {
									v545 = ceq_r(v511, splat(7u32 as u32));
									v546 = any(&v545);
									if v546 {
										v548 = mul_r(splat(2u32 as u32), v512);
										v551 = add64(splat64(v46 as u64), mul64(cat_w(v548, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v548); stj_u32(v545, (lo::<1, 2>(v539)), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v554 = add_r(v548, splat(1u32 as u32));
										v557 = add64(splat64(v46 as u64), mul64(cat_w(v554, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v554); stj_u32(v545, (lo::<1, 2>(shr64(v539, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b80;
									} else {
										break 'b80;
									}
								}
								'b89: {
									if ((0u32 < v513)) {
										(v566, v567, v568) = (0u32, splat64(0u64 as u64), 0u64);
										'l88: loop {
											v569 = 2u32.wrapping_mul(v566);
											v574 = (((v46.wrapping_add((((v569.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v576 = ((v574 as u64)).wrapping_shl(32u64 as u32);
											v580 = (((v46.wrapping_add((((v569 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v582 = (v576 | ((v580 as u64)));
											v584 = clt_r(splat(v566 as u32), v512);
											v585 = bic_r(v12, v584);
											v587 = add64(v567, bsl_w(v585, splat64(0u64 as u64), splat64(v582 as u64)));
											v588 = v568.wrapping_add(v582);
											v589 = v566.wrapping_add(1u32);
											if ((v589 < v513)) {
												(v566, v567, v568) = (v589, v587, v588);
												continue 'l88;
											} else {
												(v592, v593) = (v587, v588);
												break 'b89;
											}
										}
									} else {
										(v592, v593) = (splat64(0u64 as u64), 0u64);
										break 'b89;
									}
								}
								'b98: {
									v595 = fla(cx.fp as u64 + 66560, 16);
									{ let i = words1(iota(0)); stjf_u64(sub64(add64(v592, v539), v509), |j| (((cx.fp as u64 + 66560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v599 = fla(cx.fp as u64 + 66568, 16);
									{ let i = words1(iota(0)); stjf_u64(splat64(v593 as u64), |j| (((cx.fp as u64 + 66568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v601 = fla(cx.fp as u64 + 67072, 16);
									cpy(at((cx.fp as u64 + 67072), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v12, 16);
									v603 = fla(cx.fp as u64 + 62720, 16);
									cpy(at((cx.fp as u64 + 62720), iota(0), 16), at((cx.fp as u64 + 67072), iota(0), 16), &v12, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 62720), iota(0), 16), &v12, 16);
									v606 = any(&v499);
									if v606 {
										v612 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
										v613 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
										v616 = add64(v612, cat_w(add_r(v613, v504), R([vdupq_n_u32(0); 1])));
										v617 = (v496 as u64);
										v618 = ld_u64(((cx.fp as u64 + 62208)) as *const u8, iota(0), 16);
										sta_u64(v616, v499, add64(splat64(v617 as u64), v618));
										break 'b98;
									} else {
										break 'b98;
									}
								}
								v623 = fla(cx.fp as u64 + 62216, 16);
								v624 = ld_u64(((cx.fp as u64 + 62216)) as *const u8, iota(0), 16);
								v625 = (((cx.fp as u64 + 62216).wrapping_add(first(&v12) as u64 * 16)) as *const u64).read_unaligned();
								v628 = ((((v496 as u64)).wrapping_add(v625)) as u64);
								v629 = v495.wrapping_add(v92);
								if ((v629 < v492)) {
									(v495, v496) = (v629, v628);
									continue 'l52;
								} else {
									v515 = v628;
									break 'b53;
								}
							}
						}
					}
				} else {
					v515 = 0u64;
					break 'b53;
				}
			}
			if v259 {
				v634 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
				v635 = (((cx.fp as u64 + 56832).wrapping_add(first(&v258) as u64 * 104)) as *const u64).read_unaligned();
				v636 = fla(cx.fp as u64 + 56844, 104);
				v637 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
				v638 = (((cx.fp as u64 + 56844).wrapping_add(first(&v258) as u64 * 104)) as *const u32).read_unaligned();
				v642 = v635.wrapping_add(((v638.wrapping_add(8u32.wrapping_mul(v492)) as u64)));
				v643 = (v515 as u64);
				(((v642 as u64)) as *mut u64).write_unaligned(v643);
				v645 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v646 = (((cx.fp as u64 + 54784).wrapping_add(first(&v258) as u64 * 64)) as *const u64).read_unaligned();
				(((v646.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v643);
				return;
			} else {
				return;
			}
		}
	}
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf7b3f87292988af(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	v0 = k;
	v8 = (l64(a0)[first(&v0)] as u64);
	v10 = eq64(a0, splat64(v8 as u64));
	v11 = bic_r(v0, v10);
	v12 = any(&v11);
	if v12 {
		v14 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
		v15 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
		v16 = add64(a0, splat64(344u64 as u64));
		v17 = lda_u32(v16, v0);
		v18 = bsl_r(v0, { let w0 = words1(v15); let w1 = words1(v17); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v19 = lda_u32(v16, v0);
		v20 = bsl_r(v0, { let w0 = words1(v15); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v21 = add64(a0, splat64(248u64 as u64));
		v23 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
		v24 = ie0fe236e0b6621da(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v0, v21, v23, v20);
		v26 = cge_r(v14, v24);
		v27 = and_r(v0, v26);
		v28 = bic_r(v0, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v33 = fla(cx.fp as u64 + 12544, 32);
				v34 = (l64(v21)[first(&v28)] as u64);
				v36 = eq64(v21, splat64(v34 as u64));
				v37 = bic_r(v28, v36);
				v38 = any(&v37);
				if v38 {
					i2eae2d2092b07f8d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v28, v21, v20, v14, v18);
					v42 = fla(cx.fp as u64 + 19456, 32);
					cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 19456), iota(0), 32), &v28, 32);
					break 'b7;
				} else {
					i66604cb0bad80cfb(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v28, v34, v20, v14, v18);
					v46 = fla(cx.fp as u64 + 19456, 32);
					cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 19456), iota(0), 32), &v28, 32);
					break 'b7;
				}
			}
			v49 = fla(cx.fp as u64 + 14336, 104);
			cpy(at((cx.fp as u64 + 14336), iota(0), 104), l64(v21), &v28, 104);
			v51 = fla(cx.fp as u64 + 14376, 104);
			v52 = ld_u32(((cx.fp as u64 + 14376)) as *const u8, iota(0), 104);
			v53 = fla(cx.fp as u64 + 14432, 104);
			v54 = ld_u32(((cx.fp as u64 + 14432)) as *const u8, iota(0), 104);
			i54d9da26764e5450(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v28, a0, v33, add_r(v52, mul_r(add_r(mul_r(add_r(mul_r(v20, v54), v18), splat(6u32 as u32)), v14), splat(128u32 as u32))));
			return ;
		} else {
			return ;
		}
	} else {
		i17277b278ad08c12(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
		return ;
	}
}

/// `probe_of2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf8f75c62a4db939(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: i64) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	v1 = k;
	v9 = (cx.fp as u64 + 6912);
	v10 = (cx.fp as u64 + 18688);
	i5f2da8883094a88b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64 + 60416);
	{ let f = [(v12 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v10 as u64) as *mut u8, 368); }
	{ let f = [(v10 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v9 as u64) as *mut u8, 368); }
	v15 = (cx.fp as u64 + 7216);
	(((v15 as u64)) as *mut u32).write_unaligned(2u32);
	v17 = (cx.fp as u64 + 7192);
	v18 = (a2 as u64);
	(((v17 as u64)) as *mut u64).write_unaligned(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))));
	v23 = (cx.fp as u64 + 7176);
	(((v23 as u64)) as *mut i64).write_unaligned(a3);
	v25 = (cx.fp as u64 + 7184);
	(((v25 as u64)) as *mut i64).write_unaligned(a5);
	v27 = (cx.fp as u64 + 30720);
	{ let f = [(v9 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v27 as u64) as *mut u8, 368); }
	return ;
}

/// `enc_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfb58dc71ebcd964(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: u64;
	let mut v47: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: R<1>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v91: u64;
	let mut v93: R<2>;
	let mut v95: u32;
	let mut v97: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v143: u32;
	let mut v145: R<1>;
	'b5: {
		v2 = k;
		v33 = (l64(a1)[first(&v2)] as u64);
		v35 = eq64(a1, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = (l64(a3)[first(&v2)] as u64);
		v39 = eq64(a3, splat64(v37 as u64));
		v40 = bic_r(v2, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			v46 = a0.wrapping_add(((a2.wrapping_add(0u32) as u64)));
			v47 = lda_u32(a3, v2);
			(((v46 as u64)) as *mut u32).write_unaligned((words1(v47)[last(&v2)] as u32));
			v51 = a0.wrapping_add(((a2.wrapping_add(4u32) as u64)));
			v53 = lda_u32(add64(a3, splat64(4u64 as u64)), v2);
			(((v51 as u64)) as *mut u32).write_unaligned((words1(v53)[last(&v2)] as u32));
			v57 = a0.wrapping_add(((a2.wrapping_add(8u32) as u64)));
			v59 = lda_u32(add64(a3, splat64(16u64 as u64)), v2);
			(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v2)] as u32));
			v63 = a0.wrapping_add(((a2.wrapping_add(12u32) as u64)));
			v65 = lda_u32(add64(a3, splat64(8u64 as u64)), v2);
			(((v63 as u64)) as *mut u32).write_unaligned((words1(v65)[last(&v2)] as u32));
			v67 = a2.wrapping_add(16u32);
			v69 = a0.wrapping_add(((v67 as u64)));
			v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v2);
			(((v69 as u64)) as *mut u32).write_unaligned((words1(v71)[last(&v2)] as u32));
			(((a0.wrapping_add(((v67.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v79 = a0.wrapping_add(((a2.wrapping_add(24u32) as u64)));
			v81 = lda_u64(add64(a3, splat64(24u64 as u64)), v2);
			(((v79 as u64)) as *mut i64).write_unaligned((l64(v81)[last(&v2)] as i64));
			v85 = a0.wrapping_add(((a2.wrapping_add(32u32) as u64)));
			v87 = lda_u64(add64(a3, splat64(32u64 as u64)), v2);
			(((v85 as u64)) as *mut i64).write_unaligned((l64(v87)[last(&v2)] as i64));
			v91 = a0.wrapping_add(((a2.wrapping_add(40u32) as u64)));
			v93 = lda_u64(add64(a3, splat64(40u64 as u64)), v2);
			(((v91 as u64)) as *mut i64).write_unaligned((l64(v93)[last(&v2)] as i64));
			v95 = a2.wrapping_add(48u32);
			i5340ab61083355c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v95, 0u32, 0u32, 8u32);
			v97 = a2.wrapping_add(56u32);
			i5340ab61083355c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v97, 0u32, 0u32, 8u32);
			v99 = lda_u32(a3, v2);
			v101 = ceq_r(v99, splat(0u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				v111 = lda_u64(add64(a3, splat64(48u64 as u64)), v103);
				v112 = lo::<1, 2>(v111);
				v114 = lda_u64(add64(a3, splat64(56u64 as u64)), v103);
				v115 = lo::<1, 2>(v114);
				v118 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a8, 1u32, mul_r(splat(8u32 as u32), add_r(v112, v115)), 8u32);
				v120 = ceq_r(v118, splat(4294967295u32 as u32));
				v121 = and_r(v103, v120);
				v122 = bsl_r(v121, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
				v123 = orr_r(v102, v121);
				v124 = bic_r(v103, v123);
				v125 = any(&v124);
				if v125 {
					ie980564791373f69(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v124, a0, v95, v118, v112, 8u32);
					v129 = (words1(v112)[first(&v124)] as u32);
					ib771c4a98e47dd8c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v124, a1, a2, v129, 0u32, a4, a5, a6, a7);
					v132 = ceq_r(v115, splat(0u32 as u32));
					v133 = and_r(v124, v132);
					v134 = bsl_r(v133, splat(if true { u32::MAX } else { 0 }), v122);
					v135 = orr_r(v123, v133);
					v136 = bic_r(v124, v135);
					v137 = any(&v136);
					if v137 {
						ie980564791373f69(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v136, a0, v97, add_r(v118, mul_r(splat(8u32 as u32), v112)), v115, 8u32);
						v143 = (words1(v115)[first(&v136)] as u32);
						ib771c4a98e47dd8c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v136, a1, a2, v143, 1u32, a4, a5, a6, a7);
						v145 = bsl_r(v136, splat(if true { u32::MAX } else { 0 }), v134);
						v108 = v145;
						break 'b5;
					} else {
						v108 = v134;
						break 'b5;
					}
				} else {
					v108 = v122;
					break 'b5;
				}
			} else {
				v108 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v106 = id98fba129eb903b7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, v33, a2, v37, a4, a5, a6, a7, a8);
			v108 = v106;
			break 'b5;
		}
	}
	return v108;
}

/// `plan_lines_list_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id00f53c5d9103d64(cx: Cx) {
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
	i30e59d5815d39372(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id012129b556a3d4e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
		sta_u32(v40, v23, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `ch_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id053be7395c81d06(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v22: R<1>;
	let mut v43: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, splat(0u32 as u32), v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(v40, v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, mul_r(splat(4u32 as u32), v40));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 1]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v113 = bsl_r(v84, add_r(v40, splat(1u32 as u32)), v40);
										(v39, v40, v41, v42) = (v84, v113, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `wv_value`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0c1e40ad1a05736(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v1)] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = and_r(a5, splat(255u32 as u32));
			v33 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v35 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v37 = ceq_r(v33, splat(255u32 as u32));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = ceq_r(v33, splat(6u32 as u32));
					v49 = orr_r(v46, ceq_r(v31, splat(255u32 as u32)));
					v50 = bic_r(v39, v49);
					v51 = any(&v50);
					if v51 {
						v54 = add_r(splat(4u32 as u32), v31);
						v56 = lda_u32(add64(a3, splat64(324u64 as u64)), v50);
						v63 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v56, a4), v54))), R([vdupq_n_u32(0); 1]))), v50);
						v64 = bsl_r(v50, v63, splat(0u32 as u32));
						v67 = v64;
						break 'b8;
					} else {
						v67 = splat(0u32 as u32);
						break 'b8;
					}
				}
				v68 = ib5cbe0d6059f9fb9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a1, a2, v33, v67, v35);
				v69 = bsl_w(v39, v68, a2);
				v44 = v69;
				break 'b5;
			} else {
				v44 = a2;
				break 'b5;
			}
		} else {
			v42 = i8316094f4ca6db8f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, v24, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id11fddc773260317(cx: Cx) {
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
	iefd5c3f2215ee702(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of_words`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id133b61e0ec5ff94(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v26: R<2>;
	let mut v46: R<1>;
	v0 = k;
	v9 = fla(cx.fp as u64 + 6656, 368);
	v10 = fla(cx.fp as u64 + 18432, 368);
	ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v12 = fla(cx.fp as u64 + 60416, 368);
	cpy(at((cx.fp as u64 + 18432), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
	cpy(at((cx.fp as u64 + 6656), iota(0), 368), at((cx.fp as u64 + 18432), iota(0), 368), &v0, 368);
	v15 = fla(cx.fp as u64 + 6960, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64 + 6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6832, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6956, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v22, v23) = (v0, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v22);
			if v24 {
				v30 = clt_r(v23, a4);
				v31 = and_r(v22, v30);
				v32 = any(&v31);
				if v32 {
					v35 = fla(cx.fp as u64 + 6936, 368);
					v36 = cat_w(v23, R([vdupq_n_u32(0); 1]));
					v39 = shlv64(v36, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v23), R([vdupq_n_u32(0); 1]))), splat(63)));
					v40 = ld_u64(((cx.fp as u64 + 6936)) as *const u8, iota(0), 368);
					{ let i = words1(iota(0)); stj_u64(v31, orr_r(v40, v39), |j| (((cx.fp as u64 + 6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					if v32 {
						v46 = bsl_r(v31, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23) = (v31, v46);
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
		v26 = fla(cx.fp as u64 + 30720, 368);
		cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6656), iota(0), 368), &v0, 368);
		return ;
	}
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id177720e70836f5a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_print`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id17f8271e56188bb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	v1 = k;
	(v12, v13, v14) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(v13, a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v23, v13), 4);
					v31 = ib6d9e84d2bb02715(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v39 = bsl_r(v23, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14) = (v23, v39, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id18b44ea2dabf5fb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v73: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v131: bool;
	let mut v137: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v146: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: u64;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v210: R<1>;
	let mut v206: bool;
	let mut v171: R<1>;
	let mut v218: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v246: bool;
	let mut v309: R<2>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v228: u64;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v220: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v321: bool;
	let mut v315: bool;
	let mut v238: R<1>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v275: R<2>;
	let mut v276: u64;
	let mut v279: R<2>;
	let mut v282: u64;
	let mut v285: R<2>;
	let mut v286: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v353: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v412: u64;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v293: R<2>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v415: u32;
	let mut v438: bool;
	let mut v375: bool;
	let mut v417: u64;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v425: u32;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: i64;
	let mut v387: u64;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v467: u64;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v394: R<2>;
	let mut v478: R<2>;
	'b5: {
		v11 = k;
		v37 = fla(cx.fp as u64 + 1280, 24);
		zro(at((cx.fp as u64 + 1280), iota(0), 24), &v11, 24);
		{ let i = words1(iota(0)); stj_u64(v11, splat64(a1 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words1(iota(0)); stj_u32(v11, splat(a2 as u32), |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v42 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words1(iota(0)); stj_u32(v11, splat(a3 as u32), |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v44 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words1(iota(0)); stj_u8(v11, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v46 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v37);
		v49 = cne_r(v46, splat(1u32 as u32));
		v50 = and_r(v11, v49);
		v51 = bic_r(v11, v50);
		v52 = any(&v51);
		if v52 {
			'b7: {
				v54 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
				v55 = v54;
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, a0);
				v57 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v57)[last(&v51)] as u64));
				if v52 {
					v63 = 0u32;
					'l6: loop {
						v64 = a0.wrapping_add(80u64);
						v66 = v64.wrapping_add(((v63 as u64)));
						v67 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
						(((v66 as u64)) as *mut u8).write_unaligned((words1(v67)[last(&v51)] as u8));
						if v52 {
							v73 = v63.wrapping_add(1u32);
							if v52 {
								if ((v73 < 256u32)) {
									v63 = v73;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v52 {
					v81 = 0u32;
					'l14: loop {
						v82 = a0.wrapping_add(336u64);
						v85 = v82.wrapping_add((((v81 as u64)).wrapping_mul(4u64)));
						v86 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
						v88 = shr64(v86, (1u64 as u32) % 64);
						(((v85 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(eor_r(v88, sub64(R([vdupq_n_u32(0); 2]), and_r(v86, splat64(1u64 as u64)))))))[last(&v51)] as i32));
						if v52 {
							v107 = v81.wrapping_add(1u32);
							if v52 {
								if ((v107 < 256u32)) {
									v81 = v107;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v96 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
			v97 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v99 = ceq_r(v97, R([vdupq_n_u32(0); 1]));
			v100 = and_r(v51, v99);
			v101 = orr_r(v50, v100);
			v102 = bic_r(v51, v101);
			v103 = any(&v102);
			if v103 {
				'b30: {
					v116 = ceq_r(v55, splat(0u32 as u32));
					v117 = and_r(v102, v116);
					v118 = bic_r(v102, v116);
					v119 = any(&v117);
					if v119 {
						v123 = lt64(splat64(64u64 as u64), v96);
						v124 = and_r(v117, v123);
						v125 = orr_r(v101, v124);
						v126 = bic_r(v117, v125);
						v127 = any(&v126);
						if v127 {
							(v135, v136) = (v126, splat(0u32 as u32));
							'l31: loop {
								v137 = any(&v135);
								if v137 {
									v141 = lt64(cat_w(v136, R([vdupq_n_u32(0); 1])), v96);
									v142 = and_r(v135, v141);
									v143 = any(&v142);
									if v143 {
										v146 = a0.wrapping_add(1360u64);
										v149 = add64(splat64(v146 as u64), mul64(cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
										v150 = add64(v149, splat64(0u64 as u64));
										v151 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v142, v37);
										v153 = shr64(v151, (1u64 as u32) % 64);
										{ let i = words1(v136); stj_u64(v142, eor_r(v153, sub64(R([vdupq_n_u32(0); 2]), and_r(v151, splat64(1u64 as u64)))), |j| ((0u64.wrapping_add((v146 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v159 = add64(v149, splat64(8u64 as u64));
										v160 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v142, v37);
										{ let i = words1(v136); stj_u64(v142, v160, |j| ((0u64.wrapping_add((v146 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v163 = a0.wrapping_add(16u64);
										v164 = add_r(v136, splat(1u32 as u32));
										(((v163 as u64)) as *mut u64).write_unaligned((l64(cat_w(v164, R([vdupq_n_u32(0); 1])))[last(&v142)] as u64));
										v167 = bic_r(v142, v125);
										v168 = any(&v167);
										if v168 {
											v171 = bsl_r(v167, v164, v136);
											(v135, v136) = (v167, v171);
											continue 'l31;
										} else {
											v130 = v125;
											break 'b30;
										}
									} else {
										v130 = v125;
										break 'b30;
									}
								} else {
									v130 = v125;
									break 'b30;
								}
							}
						} else {
							v130 = v125;
							break 'b30;
						}
					} else {
						v130 = v101;
						break 'b30;
					}
				}
				'b38: {
					v131 = any(&v118);
					if v131 {
						'b43: {
							v175 = ceq_r(v55, splat(1u32 as u32));
							v176 = and_r(v118, v175);
							v177 = bic_r(v118, v175);
							v178 = any(&v176);
							if v178 {
								'b47: {
									v192 = a0.wrapping_add(24u64);
									v193 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v176, v37);
									v195 = shr64(v193, (1u64 as u32) % 64);
									(((v192 as u64)) as *mut i64).write_unaligned((l64(eor_r(v195, sub64(R([vdupq_n_u32(0); 2]), and_r(v193, splat64(1u64 as u64)))))[last(&v176)] as i64));
									if ((!a4)) {
										(v216, v217) = (v176, splat(0u32 as u32));
										'l46: loop {
											'b57: {
												v218 = any(&v216);
												if v218 {
													v223 = clt_r(v217, splat(4096u32 as u32));
													v224 = and_r(v216, v223);
													v225 = any(&v224);
													if v225 {
														v228 = a0.wrapping_add(2384u64);
														{ let i = words1(v217); stj_u32(v224, splat(0u32 as u32), |j| ((0u64.wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v233 = bic_r(v224, v130);
														v234 = any(&v233);
														if v234 {
															v238 = bsl_r(v233, add_r(v217, splat(1u32 as u32)), v217);
															(v216, v217) = (v233, v238);
															continue 'l46;
														} else {
															break 'b57;
														}
													} else {
														break 'b57;
													}
												} else {
													break 'b57;
												}
											}
											v220 = bic_r(v176, v130);
											v210 = v220;
											break 'b47;
										}
									} else {
										v210 = v176;
										break 'b47;
									}
								}
								v211 = a0.wrapping_add(32u64);
								v212 = a0.wrapping_add(40u64);
								if any(&v210) { (((v212 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v210) { (((v211 as u64)) as *mut u64).write_unaligned(0u64); }
								(v241, v242, v243, v244, v245) = (v210, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v130);
								'l52: loop {
									'b66: {
										v246 = any(&v241);
										if v246 {
											v254 = lt64(v242, v96);
											v255 = and_r(v241, v254);
											v256 = any(&v255);
											if v256 {
												'b80: {
													v259 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v255, v37);
													v261 = bsl_w(v255, add64(v243, v259), v243);
													v262 = lt64(splat64(0u64 as u64), v242);
													v264 = and_r(v262, eq64(v259, splat64(0u64 as u64)));
													v267 = orr_r(v264, ge64(v261, splat64(4096u64 as u64)));
													v268 = and_r(v255, v267);
													v269 = bsl_r(v268, splat(if false { u32::MAX } else { 0 }), v244);
													v270 = orr_r(v245, v268);
													v271 = bic_r(v255, v270);
													v272 = any(&v271);
													if v272 {
														v275 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v271, v37);
														v276 = a0.wrapping_add(2384u64);
														v279 = add64(splat64(v276 as u64), mul64(v261, splat64(4u64 as u64)));
														sta_u32(v279, v271, (lo::<1, 2>(v275)));
														v282 = (((v211 as u64)) as *const u64).read_unaligned();
														(((v211 as u64)) as *mut u64).write_unaligned(v282.wrapping_add(1u64));
														v285 = mul64(v275, v275);
														v286 = (((v212 as u64)) as *const u64).read_unaligned();
														(((v212 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v286 as u64), v285))[last(&v271)] as u64));
														break 'b80;
													} else {
														break 'b80;
													}
												}
												if v272 {
													v293 = bsl_w(v271, add64(v242, splat64(1u64 as u64)), v242);
													(v241, v242, v243, v244, v245) = (v271, v293, v261, v269, v270);
													continue 'l52;
												} else {
													(v248, v249) = (v270, v269);
													break 'b66;
												}
											} else {
												(v248, v249) = (v245, v244);
												break 'b66;
											}
										} else {
											(v248, v249) = (v245, v244);
											break 'b66;
										}
									}
									v250 = bic_r(v210, v248);
									v251 = any(&v250);
									if v251 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v204, v205) = (v249, v248);
										break 'b43;
									} else {
										(v204, v205) = (v249, v248);
										break 'b43;
									}
								}
							} else {
								(v204, v205) = (splat(if false { u32::MAX } else { 0 }), v130);
								break 'b43;
							}
						}
						v206 = any(&v177);
						if v206 {
							'b61: {
								v303 = ceq_r(v55, splat(2u32 as u32));
								v304 = and_r(v177, v303);
								v305 = bic_r(v177, v303);
								v306 = any(&v304);
								if v306 {
									v309 = fla(cx.fp as u64 + 2560, 24);
									cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 1280), iota(0), 24), &v304, 24);
									(v317, v318, v319, v320) = (v304, splat64(0u64 as u64), v204, v205);
									'l60: loop {
										'b77: {
											v321 = any(&v317);
											if v321 {
												v329 = lt64(v318, v96);
												v330 = and_r(v317, v329);
												v331 = any(&v330);
												if v331 {
													v334 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v330, v37);
													v335 = v334;
													v336 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v330, v37);
													v338 = v335;
													v339 = ge64s(v338, splat64((0i64 as i64) as u64));
													v344 = ceq_r(and_r(v339, lt64(v338, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
													v345 = and_r(v330, v344);
													v346 = bsl_r(v345, splat(if false { u32::MAX } else { 0 }), v319);
													v347 = orr_r(v320, v345);
													v348 = bic_r(v330, v347);
													v349 = any(&v348);
													if v349 {
														v353 = bsl_w(v348, add64(v318, splat64(1u64 as u64)), v318);
														(v317, v318, v319, v320) = (v348, v353, v346, v347);
														continue 'l60;
													} else {
														(v323, v324) = (v347, v346);
														break 'b77;
													}
												} else {
													(v323, v324) = (v320, v319);
													break 'b77;
												}
											} else {
												(v323, v324) = (v320, v319);
												break 'b77;
											}
										}
										v325 = bic_r(v304, v323);
										v326 = any(&v325);
										if v326 {
											v356 = lt64(splat64(1024u64 as u64), v96);
											v357 = v356;
											v358 = bic_r(v325, v357);
											v359 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v362 = orr_r(v356, ceq_r(v359, R([vdupq_n_u32(0); 1])));
											v363 = and_r(v325, v362);
											v364 = bsl_r(v363, splat(if false { u32::MAX } else { 0 }), v324);
											v365 = orr_r(v323, v363);
											v366 = bic_r(v325, v365);
											v367 = any(&v366);
											if v367 {
												i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v366, a0);
												(v373, v374) = (v366, splat64(0u64 as u64));
												'l95: loop {
													v375 = any(&v373);
													if v375 {
														v378 = lt64(v374, v96);
														v379 = and_r(v373, v378);
														v380 = any(&v379);
														if v380 {
															v383 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v379, v309);
															v384 = v383;
															v385 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v379, v309);
															v386 = (l64(v384)[first(&v379)] as i64);
															v387 = (l64(v385)[first(&v379)] as u64);
															i7e6adb458c0e2645(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v379, a0, v386, v387);
															v389 = bic_r(v379, v365);
															v390 = any(&v389);
															if v390 {
																v394 = bsl_w(v389, add64(v374, splat64(1u64 as u64)), v374);
																(v373, v374) = (v389, v394);
																continue 'l95;
															} else {
																(v313, v314) = (v364, v365);
																break 'b61;
															}
														} else {
															(v313, v314) = (v364, v365);
															break 'b61;
														}
													} else {
														(v313, v314) = (v364, v365);
														break 'b61;
													}
												}
											} else {
												(v313, v314) = (v364, v365);
												break 'b61;
											}
										} else {
											(v313, v314) = (v324, v323);
											break 'b61;
										}
									}
								} else {
									(v313, v314) = (v204, v205);
									break 'b61;
								}
							}
							v315 = any(&v305);
							if v315 {
								'b87: {
									v398 = ceq_r(v55, splat(3u32 as u32));
									v399 = and_r(v305, v398);
									v400 = bic_r(v305, v398);
									v401 = any(&v399);
									if v401 {
										'b94: {
											if ((!a4)) {
												v412 = (a0 as u64);
												if v401 {
													v415 = 0u32;
													'l96: loop {
														v417 = ((v412 as u64)).wrapping_add(51536u64);
														(((v417.wrapping_add((((v415 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v401 {
															v425 = v415.wrapping_add(1u32);
															if v401 {
																if ((v425 < 8192u32)) {
																	v415 = v425;
																	continue 'l96;
																} else {
																	(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
																	break 'b94;
																}
															} else {
																(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
																break 'b94;
															}
														} else {
															(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
															break 'b94;
														}
													}
												} else {
													(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
													break 'b94;
												}
											} else {
												(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
												break 'b94;
											}
										}
										'l94: loop {
											'b105: {
												v438 = any(&v433);
												if v438 {
													v446 = lt64(v434, v96);
													v447 = and_r(v433, v446);
													v448 = any(&v447);
													if v448 {
														'b118: {
															v451 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v447, v37);
															v453 = bsl_w(v447, add64(v435, v451), v435);
															v454 = lt64(splat64(0u64 as u64), v434);
															v456 = and_r(v454, eq64(v451, splat64(0u64 as u64)));
															v459 = orr_r(v456, ge64(v453, splat64(8192u64 as u64)));
															v460 = and_r(v447, v459);
															v461 = bsl_r(v460, splat(if false { u32::MAX } else { 0 }), v436);
															v462 = orr_r(v437, v460);
															v463 = bic_r(v447, v462);
															v464 = any(&v463);
															if v464 {
																v467 = a0.wrapping_add(51536u64);
																v470 = add64(splat64(v467 as u64), mul64(v453, splat64(4u64 as u64)));
																v471 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v463, v37);
																sta_u32(v470, v463, (lo::<1, 2>(v471)));
																break 'b118;
															} else {
																break 'b118;
															}
														}
														if v464 {
															v478 = bsl_w(v463, add64(v434, splat64(1u64 as u64)), v434);
															(v433, v434, v435, v436, v437) = (v463, v478, v453, v461, v462);
															continue 'l94;
														} else {
															(v440, v441) = (v462, v461);
															break 'b105;
														}
													} else {
														(v440, v441) = (v437, v436);
														break 'b105;
													}
												} else {
													(v440, v441) = (v437, v436);
													break 'b105;
												}
											}
											v442 = bic_r(v399, v440);
											v443 = any(&v442);
											if v443 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v407, v408) = (v441, v440);
												break 'b87;
											} else {
												(v407, v408) = (v441, v440);
												break 'b87;
											}
										}
									} else {
										(v407, v408) = (v313, v314);
										break 'b87;
									}
								}
								v409 = bsl_r(v400, splat(if false { u32::MAX } else { 0 }), v407);
								v410 = orr_r(v408, v400);
								(v181, v182) = (v410, v409);
								break 'b38;
							} else {
								(v181, v182) = (v314, v313);
								break 'b38;
							}
						} else {
							(v181, v182) = (v205, v204);
							break 'b38;
						}
					} else {
						(v181, v182) = (v130, splat(if false { u32::MAX } else { 0 }));
						break 'b38;
					}
				}
				v183 = bic_r(v102, v181);
				v184 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v185 = v184;
				v186 = and_r(v183, v185);
				v187 = ld_u32(((cx.fp as u64 + 1288)) as *const u8, iota(0), 24);
				v190 = bsl_r(v183, and_r(v184, ceq_r(v187, splat(a3 as u32))), v182);
				v61 = v190;
				break 'b5;
			} else {
				v61 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v61 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v61;
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1b23134f8181e7a(cx: Cx) {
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
	id2d8b1f7cba7760f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_past`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1dd0df613587eeb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(352u64 as u64));
			v19 = lda_u32(v18, v0);
			v20 = cne_r(v19, splat(4294967295u32 as u32));
			v21 = v20;
			v22 = and_r(v0, v21);
			v23 = any(&v22);
			if v23 {
				v29 = lda_u32(v18, v22);
				v30 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v22, a1, a2, v29);
				v32 = lda_u64(add64(a0, splat64(360u64 as u64)), v22);
				v34 = bsl_r(v22, ge64s(v30, v32), v20);
				v27 = v34;
				break 'b5;
			} else {
				v27 = v20;
				break 'b5;
			}
		} else {
			v25 = if404737abe4c6f5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1fd6a380084c613(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64 + 1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64 + 1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64 + 1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64 + 1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64 + 2560);
	{ let f = [(v18 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v45 as u64) as *mut u8, 24); }
	return ;
}

/// `merge_encruns_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id25004c5e3dc9a6f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = iefe74c4ecf458586(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id29e2870076fbeb1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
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
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v159: u32;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v197: u32;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<1>;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
									v148 = fla(cx.fp as u64 + 27904, 216);
									v149 = fla(cx.fp as u64 + 34816, 216);
									v150 = (l64(v146)[first(&v115)] as u64);
									v152 = eq64(v146, splat64(v150 as u64));
									v153 = bic_r(v115, v152);
									v154 = any(&v153);
									if v154 {
										i2330934dfd4f2c9c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, false);
										v163 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									} else {
										if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v150, v142, v145, false);
										v167 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									}
								}
								'b35: {
									cpy(at((cx.fp as u64 + 27904), iota(0), 216), at((cx.fp as u64 + 34816), iota(0), 216), &v115, 216);
									v171 = fla(cx.fp as u64 + 41728, 64);
									v172 = v142.wrapping_add(4u64);
									v173 = (((v172 as u64)) as *const u32).read_unaligned();
									v174 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v173 as u32));
									v175 = fla(cx.fp as u64 + 28116, 216);
									v176 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
									v177 = fla(cx.fp as u64 + 43776, 64);
									v178 = (l64(v174)[first(&v115)] as u64);
									v180 = eq64(v174, splat64(v178 as u64));
									v181 = bic_r(v115, v180);
									v182 = any(&v181);
									if v182 {
										iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v174, v176);
										v185 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									} else {
										i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v178, v176);
										v189 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									}
								}
								cpy(at((cx.fp as u64 + 41728), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v115, 64);
								v193 = (((v172 as u64)) as *const u32).read_unaligned();
								v194 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v193 as u32));
								v195 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
								v157 = v195;
								break 'b27;
							} else {
								v157 = splat(v44 as u32);
								break 'b27;
							}
						}
						v159 = (words1(bsl_r(v137, splat(0u32 as u32), v157))[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v159);
						if v62 {
							v197 = v85.wrapping_add(1u32);
							if v62 {
								if ((v197 < v47)) {
									v85 = v197;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}


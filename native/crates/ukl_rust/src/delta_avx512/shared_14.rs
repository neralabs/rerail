//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d6e50366ba48812(cx: Cx) {
	let mut v11: R<1>;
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
	let mut v40: u32;
	let mut v44: u64;
	let mut v45: u64;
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
		v11 = R([vdupq_n_u32(u32::MAX); 1]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v44 = (cx.tg as u64 + 0);
		v45 = (cx.tg as u64 + 272);
		v56 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v96 = (cx.fp as u64 + 71680);
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, v17, v15, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, v17, v15, v99);
			v107 = v13.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v14.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v16.wrapping_add(v116);
			v118 = v17.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v44.wrapping_add(0u64);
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
		v135 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b28: {
				v165 = fla(cx.fp as u64 + 29184, 216);
				v166 = fla(cx.fp as u64 + 36096, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, v93, v107, v110, true);
				v168 = fla(cx.fp as u64 + 74752, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 74752), iota(0), 216), &v11, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v11, 216);
				v171 = fla(cx.fp as u64 + 43008, 64);
				v172 = v107.wrapping_add(4u64);
				v173 = (((v172 as u64)) as *const u32).read_unaligned();
				v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, v93, v173);
				v175 = fla(cx.fp as u64 + 29396, 216);
				v176 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v177 = (((cx.fp as u64 + 29396).wrapping_add(first(&v11) as u64 * 216)) as *const u32).read_unaligned();
				v178 = fla(cx.fp as u64 + 45056, 64);
				v180 = splat(if ((v174 == v174)) { u32::MAX } else { 0 });
				v181 = bic_r(v11, v180);
				v182 = any(&v181);
				if v182 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, splat64(v174 as u64), splat(v177 as u32));
					v185 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v11, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, v174, v177);
					v189 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v11, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v11, 64);
				v193 = (((v172 as u64)) as *const u32).read_unaligned();
				v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, v93, v193);
				v195 = fla(cx.fp as u64 + 47360, 104);
				v197 = (((v107.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, v93, v197);
				v199 = fla(cx.fp as u64 + 54784, 64);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v11, 64);
				v201 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v202 = (((cx.fp as u64 + 54784).wrapping_add(first(&v11) as u64 * 64)) as *const u64).read_unaligned();
				v204 = (((v202.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v205 = fla(cx.fp as u64 + 50688, 104);
				v207 = splat(if ((v198 == v198)) { u32::MAX } else { 0 });
				v208 = bic_r(v11, v207);
				v209 = (l64(v165)[first(&v11)] as u64);
				v211 = eq64(v165, splat64(v209 as u64));
				v212 = bic_r(v11, v211);
				v213 = orr_r(v208, v212);
				v214 = any(&v213);
				if v214 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, splat64(v198 as u64), v165, splat(v204 as u32));
					v217 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v11, 104);
					break 'b31;
				} else {
					ida7d540a920baf6e(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v11, v198, v209, v204);
					v221 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v11, 104);
					break 'b31;
				}
			}
			'b35: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v11, 104);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v11, 64);
				v226 = fla(cx.fp as u64 + 60416, 64);
				cpy(at((cx.fp as u64 + 60416), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v11, 64);
				v228 = ld_u64(((cx.fp as u64 + 60416)) as *const u8, iota(0), 64);
				v229 = (((cx.fp as u64 + 60416).wrapping_add(first(&v11) as u64 * 64)) as *const u64).read_unaligned();
				v231 = (((v229.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v231)) {
					(v234, v235) = (0u32, 0u32);
					'l34: loop {
						'b49: {
							v236 = add_r(splat(v234 as u32), v91);
							v238 = clt_r(v236, splat(v231 as u32));
							v239 = bic_r(v11, v238);
							v240 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
							v241 = fla(cx.fp as u64 + 54836, 64);
							v242 = ld_u32(((cx.fp as u64 + 54836)) as *const u8, iota(0), 64);
							v243 = mul_r(splat(4u32 as u32), v236);
							v247 = lda_u32(add64(v240, cat_w(add_r(v242, v243), R([vdupq_n_u32(0); 1]))), v238);
							v248 = bsl_r(v239, splat(0u32 as u32), v247);
							v249 = fla(cx.fp as u64 + 59392, 8);
							v250 = and_r(v91, splat(15));
							v251 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-4))));
							v252 = v92.checked_div(16u32).unwrap_or(0);
							if ((v252 <= 1u32)) {
								v263 = fla(cx.fp as u64 + 62464, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(16 * r), v.0[r]); } }
								(v268, v269) = (v248, 1u32);
								'l40: loop {
									v270 = { let v = words1(v268); let l = words1(splat(v269 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v271 = iota(cx.lid0 % 32);
									v273 = cge_r(v271, splat(v269 as u32));
									v274 = bic_r(v11, v273);
									v275 = bsl_r(v274, v268, v270);
									v277 = cge_r(v250, splat(v269 as u32));
									v279 = bsl_r(v277, add_r(v268, v275), v268);
									v280 = v269.wrapping_shl(1u32 as u32);
									if ((v280 < 16u32)) {
										(v268, v269) = (v279, v280);
										continue 'l40;
									} else {
										v284 = { let v = words1(v279); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v284; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(16 * r), v.0[r]); } }
										v286 = fla(cx.fp as u64 + 62208, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v279, v248), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v289 = fla(cx.fp as u64 + 62212, 8);
										v290 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
										v291 = (((cx.fp as u64 + 62464).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v291 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v293 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v11, 8);
										break 'b49;
									}
								}
							} else {
								v266 = fla(cx.fp as u64 + 62464, 4);
								(v302, v303) = (v248, 1u32);
								'l41: loop {
									v304 = { let v = words1(v302); let l = words1(splat(v303 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v305 = iota(cx.lid0 % 32);
									v307 = cge_r(v305, splat(v303 as u32));
									v308 = bic_r(v11, v307);
									v309 = bsl_r(v308, v302, v304);
									v311 = cge_r(v250, splat(v303 as u32));
									v313 = bsl_r(v311, add_r(v302, v309), v302);
									v314 = v303.wrapping_shl(1u32 as u32);
									if ((v314 < 16u32)) {
										(v302, v303) = (v313, v314);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<1> = v313; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(16 * r), v.0[r]); } }
											v320 = ceq_r(v250, splat(15u32 as u32));
											v321 = any(&v320);
											if v321 {
												v325 = add64(splat64(v44 as u64), mul64(cat_w(v251, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v326 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
												{ let i = words1(v251); stj_u32(v320, v326, |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v252 <= 16u32)) {
												v334 = clt_r(v250, splat(v252 as u32));
												v335 = bic_r(v11, v334);
												v339 = ld_u32(base_on(&v334, 0u64.wrapping_add((v44 as u64))), ix_on(v334, v250), 4);
												v340 = bsl_r(v335, splat(0u32 as u32), v339);
												(v348, v349) = (v340, 1u32);
												'l70: loop {
													v350 = { let v = words1(v348); let l = words1(splat(v349 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v352 = cge_r(v305, splat(v349 as u32));
													v353 = bic_r(v11, v352);
													v354 = bsl_r(v353, v348, v350);
													v356 = cge_r(v250, splat(v349 as u32));
													v358 = bsl_r(v356, add_r(v348, v354), v348);
													v359 = v349.wrapping_shl(1u32 as u32);
													if ((v359 < 16u32)) {
														(v348, v349) = (v358, v359);
														continue 'l70;
													} else {
														v363 = fla(cx.fp as u64 + 62208, 8);
														v364 = sub_r(v358, v340);
														v366 = { let v = words1(v364); let l = words1(and_r(v251, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v367 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v366, v367), v248), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v371 = fla(cx.fp as u64 + 62212, 8);
														v372 = { let v = words1(v358); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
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
																		v398 = v44.wrapping_add((((v394 as u64)).wrapping_mul(4u64)));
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
														(((v44.wrapping_add((((v252 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v403);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v378 = fla(cx.fp as u64 + 62208, 8);
												v382 = ld_u32((0u64.wrapping_add((v44 as u64))) as *const u8, v251, 4);
												v383 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v382, v383), v248), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v387 = fla(cx.fp as u64 + 62212, 8);
												v391 = (((v44.wrapping_add((((v252 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v391 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b81;
											}
										}
										v344 = fla(cx.fp as u64 + 62208, 8);
										v345 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v11, 8);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v296 = fla(cx.fp as u64 + 63488, 8);
							v297 = fla(cx.fp as u64 + 59648, 8);
							cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 63488), iota(0), 8), &v11, 8);
							cpy(at((cx.fp as u64 + 59392), iota(0), 8), at((cx.fp as u64 + 59648), iota(0), 8), &v11, 8);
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
						v430 = (((cx.fp as u64 + 59396).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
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
				v258 = bic_r(v11, v257);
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
					v478 = i0a0519719b1b5acb(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v258, v194, v118, 1u32, ((v476 as u32)), v255);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v11, 64);
				v482 = fla(cx.fp as u64 + 56832, 104);
				cpy(at((cx.fp as u64 + 56832), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v11, 104);
				v484 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v11, 64);
				v486 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v487 = (((cx.fp as u64 + 64000).wrapping_add(first(&v11) as u64 * 64)) as *const u64).read_unaligned();
				v489 = (((v487.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v492 = v489.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v492)) {
					(v495, v496) = (0u32, 0u64);
					'l52: loop {
						v497 = add_r(splat(v495 as u32), v91);
						v499 = clt_r(v497, splat(v492 as u32));
						v500 = bic_r(v11, v499);
						v501 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
						v502 = fla(cx.fp as u64 + 56844, 104);
						v503 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
						v504 = mul_r(splat(8u32 as u32), v497);
						v508 = lda_u64(add64(v501, cat_w(add_r(v503, v504), R([vdupq_n_u32(0); 1]))), v499);
						v509 = bsl_w(v500, splat64(0u64 as u64), v508);
						v510 = fla(cx.fp as u64 + 62208, 16);
						v511 = and_r(v91, splat(15));
						v512 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-4))));
						v513 = v92.checked_div(16u32).unwrap_or(0);
						(v519, v520) = (v509, 1u32);
						'l57: loop {
							v521 = lo::<1, 2>(v519);
							v522 = { let v = words1(v521); let l = words1(splat(v520 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v523 = iota(cx.lid0 % 32);
							v525 = cge_r(v523, splat(v520 as u32));
							v526 = bic_r(v11, v525);
							v527 = bsl_r(v526, v521, v522);
							v529 = lo::<1, 2>(shr64(v519, (32u64 as u32) % 64));
							v530 = { let v = words1(v529); let l = words1(splat(v520 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v533 = shl64(cat_w(bsl_r(v526, v529, v530), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v535 = orr_r(v533, cat_w(v527, R([vdupq_n_u32(0); 1])));
							v537 = cge_r(v511, splat(v520 as u32));
							v539 = bsl_w(v537, add64(v519, v535), v519);
							v540 = v520.wrapping_shl(1u32 as u32);
							if ((v540 < 16u32)) {
								(v519, v520) = (v539, v540);
								continue 'l57;
							} else {
								'b80: {
									v545 = ceq_r(v511, splat(15u32 as u32));
									v546 = any(&v545);
									if v546 {
										v548 = mul_r(splat(2u32 as u32), v512);
										v551 = add64(splat64(v45 as u64), mul64(cat_w(v548, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v548); stj_u32(v545, (lo::<1, 2>(v539)), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v554 = add_r(v548, splat(1u32 as u32));
										v557 = add64(splat64(v45 as u64), mul64(cat_w(v554, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v554); stj_u32(v545, (lo::<1, 2>(shr64(v539, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v574 = (((v45.wrapping_add((((v569.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v576 = ((v574 as u64)).wrapping_shl(32u64 as u32);
											v580 = (((v45.wrapping_add((((v569 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v582 = (v576 | ((v580 as u64)));
											v584 = clt_r(splat(v566 as u32), v512);
											v585 = bic_r(v11, v584);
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
									cpy(at((cx.fp as u64 + 67072), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v11, 16);
									v603 = fla(cx.fp as u64 + 62720, 16);
									cpy(at((cx.fp as u64 + 62720), iota(0), 16), at((cx.fp as u64 + 67072), iota(0), 16), &v11, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 62720), iota(0), 16), &v11, 16);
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
								v625 = (((cx.fp as u64 + 62216).wrapping_add(first(&v11) as u64 * 16)) as *const u64).read_unaligned();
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

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1db3d8d457601319(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v34), 1);
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
							v47 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v44), 1);
							v29 = v47;
							break 'b6;
						} else {
							v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v55 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v52), 1);
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v18), 1);
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1dd3c9e5d99bfdc8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = icd0d9ae554e49802(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), splat(a3 as u32));
	return v10;
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e1d40ff1f57badc(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v24: bool;
	let mut v33: i64;
	let mut v34: bool;
	let mut v37: bool;
	let mut v26: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: bool;
	let mut v49: i64;
	let mut v50: bool;
	let mut v53: bool;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v13 = ((v11 as u32)).wrapping_sub(1u32);
		v15 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, ((a1 as u64)));
		v17 = (((v15 as u32)) & v13);
		v18 = a0.wrapping_add(18768u64);
		v22 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
		v23 = (((v22 as u64)) as *const i64).read_unaligned();
		v24 = (v23 != (-1i64 as i64));
		if v24 {
			v33 = (((v22 as u64)) as *const i64).read_unaligned();
			v34 = (v33 != a1);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v24;
			break 'b3;
		}
	}
	'b7: {
		if v37 {
			v26 = v17;
			'l6: loop {
				v28 = (v26.wrapping_add(1u32) & v13);
				v29 = any(&v1);
				if v29 {
					'b12: {
						v44 = v18.wrapping_add((((v28 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						v46 = (v45 != (-1i64 as i64));
						if v46 {
							v49 = (((v44 as u64)) as *const i64).read_unaligned();
							v50 = (v49 != a1);
							v53 = v50;
							break 'b12;
						} else {
							v53 = v46;
							break 'b12;
						}
					}
					if v53 {
						v26 = v28;
						continue 'l6;
					} else {
						v31 = v28;
						break 'b7;
					}
				} else {
					v31 = v28;
					break 'b7;
				}
			}
		} else {
			v31 = v17;
			break 'b7;
		}
	}
	return v31;
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e739990b5320af2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v124: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v125: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = add_r(a2, splat(4u32 as u32));
		v34 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v31), 1);
		v35 = i62f59a8eab5620f6(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, v24, v34);
		v36 = add_r(a2, splat(12u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v36), 1);
		v41 = and_r(R(core::array::from_fn(|r| vshlq_u32(v39.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v42 = fla(cx.fp as u64 + 10752, 280);
		v43 = a0.wrapping_add(208u64);
		v44 = add_r(a1, splat(24u32 as u32));
		v46 = add64(splat64(v26 as u64), cat_w(v44, R([vdupq_n_u32(0); 1])));
		v47 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v44), 1);
		v48 = fla(cx.fp as u64 + 19712, 280);
		i7d62b813ba1fcb53(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, a0, v26, v24, v28, v30, v43, v47, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
		v50 = fla(cx.fp as u64 + 81920, 280);
		cpy(at((cx.fp as u64 + 19712), iota(0), 280), at((cx.fp as u64 + 81920), iota(0), 280), &v2, 280);
		cpy(at((cx.fp as u64 + 10752), iota(0), 280), at((cx.fp as u64 + 19712), iota(0), 280), &v2, 280);
		v54 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v28.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v54.wrapping_mul(v30).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v63 = i52d1e92cd3421eb6(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, v42, v35, v41, splat(((v61 as i32)) as u32));
		v65 = ceq_r(v63, splat(4294967295u32 as u32));
		v66 = and_r(v2, v65);
		v67 = bic_r(v2, v66);
		v68 = any(&v67);
		if v68 {
			v70 = ceq_r(v41, splat(4u32 as u32));
			v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v35), splat(2u32 as u32))));
			v77 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v67, v74), 1);
			v80 = and_r(v70, ceq_r(v77, splat(4294967295u32 as u32)));
			v81 = and_r(v67, v80);
			v82 = orr_r(v66, v81);
			v83 = bic_r(v67, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v89 = v70;
					v90 = and_r(v83, v89);
					v91 = bic_r(v83, v89);
					v92 = any(&v90);
					if v92 {
						v95 = ie10a1baa9a5ced86(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v90, a0, v77);
						v98 = v95;
						break 'b8;
					} else {
						v98 = splat(v22 as u32);
						break 'b8;
					}
				}
				'b11: {
					v99 = bsl_r(v91, splat(0u32 as u32), v98);
					v100 = fla(cx.fp as u64 + 29696, 368);
					v101 = fla(cx.fp as u64 + 41472, 368);
					v102 = (l64(v42)[first(&v83)] as u64);
					v104 = eq64(v42, splat64(v102 as u64));
					v105 = bic_r(v83, v104);
					v106 = any(&v105);
					if v106 {
						i8603e9ba6286fe03(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v83, v42, a2, v35, v63);
						v109 = fla(cx.fp as u64 + 97792, 368);
						cpy(at((cx.fp as u64 + 41472), iota(0), 368), at((cx.fp as u64 + 97792), iota(0), 368), &v83, 368);
						break 'b11;
					} else {
						ibd4e19bb254bc060(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v83, v102, a2, v35, v63);
						v113 = fla(cx.fp as u64 + 97792, 368);
						cpy(at((cx.fp as u64 + 41472), iota(0), 368), at((cx.fp as u64 + 97792), iota(0), 368), &v83, 368);
						break 'b11;
					}
				}
				cpy(at((cx.fp as u64 + 29696), iota(0), 368), at((cx.fp as u64 + 41472), iota(0), 368), &v83, 368);
				v117 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v83, v100);
				(v119, v120, v121) = (v83, v117, splat(0u32 as u32));
				'l12: loop {
					'b17: {
						v122 = any(&v119);
						if v122 {
							v128 = cne_r(v120, splat(4294967295u32 as u32));
							v129 = and_r(v119, v128);
							v130 = any(&v129);
							if v130 {
								'b22: {
									v133 = and_r(v129, v89);
									v134 = any(&v133);
									if v134 {
										'b23: {
											v137 = cge_r(v120, v99);
											v138 = v137;
											v139 = bic_r(v133, v138);
											v140 = any(&v139);
											if v140 {
												v150 = i87ce6192ca3d67fa(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v139, a0, v77, v120);
												v152 = bsl_r(v139, ceq_r(v150, R([vdupq_n_u32(0); 1])), v137);
												v155 = v152;
												break 'b23;
											} else {
												v155 = v137;
												break 'b23;
											}
										}
										v156 = bsl_r(v133, v155, v70);
										v143 = v156;
										break 'b22;
									} else {
										v143 = v70;
										break 'b22;
									}
								}
								'b28: {
									v144 = v143;
									v145 = and_r(v129, v144);
									v146 = bic_r(v129, v145);
									v147 = bic_r(v146, v82);
									v148 = any(&v147);
									if v148 {
										v158 = ie227fe46180e0335(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v147, v42, a2, v35, v63, v120);
										v160 = ceq_r(v158, R([vdupq_n_u32(0); 1]));
										v161 = and_r(v147, v160);
										v162 = orr_r(v145, v161);
										v163 = bic_r(v147, v162);
										v164 = bic_r(v163, v82);
										v165 = any(&v164);
										if v165 {
											v172 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v164, v44), 1);
											v173 = fla(cx.fp as u64 + 53504, 280);
											i8f170b1106d397ad(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v164, a0, v26, v24, v28, v30, v43, 4294967295u32, a2, v35, v63, v120, v172);
											cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 81920), iota(0), 280), &v164, 280);
											v177 = if8ea158872109fe9(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v164, v173, a1, false, splat64(a3 as u64), add_r(a4, v121));
											v179 = bsl_r(v164, add_r(v121, v177), v121);
											v168 = v179;
											break 'b28;
										} else {
											v168 = v121;
											break 'b28;
										}
									} else {
										v168 = v121;
										break 'b28;
									}
								}
								v169 = bic_r(v129, v82);
								v170 = any(&v169);
								if v170 {
									v182 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v169, v100);
									v183 = bsl_r(v169, v182, v120);
									(v119, v120, v121) = (v169, v183, v168);
									continue 'l12;
								} else {
									v124 = v168;
									break 'b17;
								}
							} else {
								v124 = v121;
								break 'b17;
							}
						} else {
							v124 = v121;
							break 'b17;
						}
					}
					v125 = bsl_r(v83, v124, splat(0u32 as u32));
					v87 = v125;
					break 'b5;
				}
			} else {
				v87 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v87 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v87;
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e7d79eab7a3b002(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: R<1>;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v80: R<1>;
	let mut v68: bool;
	let mut v70: u32;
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
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words1(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words1(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e92d830a1115c11(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1eaa0480cb9d1309(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: u64;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (cx.fp as u64 + 1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (cx.fp as u64 + 1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (cx.fp as u64 + 1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (cx.fp as u64 + 1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let a = at(0u64.wrapping_add((v45 as u64)), v46, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); let b = bits(&v41); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v59 = bsl_r(v54, and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32)), v42);
			if v55 {
				(v41, v42, v43) = (v54, v59, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `stats_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f6a6e7443c7653f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v69: u64;
	let mut v70: R<2>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	let mut v73: R<2>;
	'b3: {
		v4 = k;
		v19 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
		v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v4);
		v22 = fla(cx.fp as u64 + 7168, 288);
		v23 = add64(v22, splat64(40u64 as u64));
		v24 = fla(cx.fp as u64 + 16640, 248);
		v25 = (l64(a0)[first(&v4)] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = (l64(a1)[first(&v4)] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v4, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			icc878032b313769c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
			v37 = fla(cx.fp as u64 + 51712, 248);
			cpy(at((cx.fp as u64 + 16640), iota(0), 248), at((cx.fp as u64 + 51712), iota(0), 248), &v4, 248);
			break 'b3;
		} else {
			ib1aa2fb3e3fd58f0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v25, v29);
			v41 = fla(cx.fp as u64 + 51712, 248);
			cpy(at((cx.fp as u64 + 16640), iota(0), 248), at((cx.fp as u64 + 51712), iota(0), 248), &v4, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 7168).wrapping_add(40u64), iota(0), 288), at((cx.fp as u64 + 16640), iota(0), 248), &v4, 248);
	v46 = lda_u64(add64(a1, splat64(336u64 as u64)), v4);
	{ let i = words1(iota(0)); stj_u32(v4, (lo::<1, 2>(v46)), |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 7172, 288);
	v51 = lda_u64(add64(a1, splat64(344u64 as u64)), v4);
	{ let i = words1(iota(0)); stj_u32(v4, (lo::<1, 2>(v51)), |j| (((cx.fp as u64 + 7172)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v54 = fla(cx.fp as u64 + 7176, 288);
	v56 = lda_u64(add64(a1, splat64(352u64 as u64)), v4);
	{ let i = words1(iota(0)); stj_u32(v4, (lo::<1, 2>(v56)), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v59 = fla(cx.fp as u64 + 7180, 288);
	{ let i = words1(iota(0)); stj_u32(v4, v21, |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v61 = fla(cx.fp as u64 + 7184, 288);
	{ let i = words1(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v63 = fla(cx.fp as u64 + 7188, 288);
	{ let i = words1(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v66 = 0u32;
	'l4: loop {
		'b7: {
			v67 = add64(v22, splat64(24u64 as u64));
			v69 = ((v66 as u64)).wrapping_mul(4u64);
			v70 = add64(v67, splat64(v69 as u64));
			if ((v66 == 0u32)) {
				v76 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v86 = v76;
				break 'b7;
			} else {
				v79 = ld_u32(((cx.fp as u64 + 7168).wrapping_add((v69 as u64))) as *const u8, iota(0), 288);
				v84 = lda_u32(add64(a1, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v86 = v84;
				break 'b7;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v86, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64 + 7168).wrapping_add(24u64).wrapping_add((v69 as u64))).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
			v91 = any(&v4);
			if v91 {
				v93 = v66.wrapping_add(1u32);
				if v91 {
					if ((v93 < 3u32)) {
						v66 = v93;
						continue 'l4;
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
		v73 = fla(cx.fp as u64 + 25088, 288);
		cpy(at((cx.fp as u64 + 25088), iota(0), 288), at((cx.fp as u64 + 7168), iota(0), 288), &v4, 288);
		return ;
	}
}

/// `wv_crows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f78e07c8ea099b8(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i200204d3dfb0423e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v60: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 1]);
	v21 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v23 = (((v21.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
	v24 = v23.wrapping_sub(1u32);
	v25 = idda98ac68ce6d201(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a4, a5, a6);
	v26 = and_r(v25, splat(v24 as u32));
	(v28, v29, v30, v31) = (v2, splat(0u32 as u32), v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(v29, splat(v24 as u32));
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = a3.wrapping_add(328u64);
					v41 = mul_r(splat(4u32 as u32), v30);
					v43 = add64(splat64(v40 as u64), cat_w(v41, R([vdupq_n_u32(0); 1])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let a = at(0u64.wrapping_add((v40 as u64)), v41, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v45); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
							v53 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i1467f1b6bc7369a9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v50, splat64(a5 as u64), a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let a = at(0u64.wrapping_add((v40 as u64)), v41, 1); let xs = words1(a8); let ys = [0; 16]; let b = bits(&v68); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let a = at(0u64.wrapping_add((v40 as u64)), v41, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); let b = bits(&v46); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v98 = bsl_r(v94, add_r(v29, splat(1u32 as u32)), v29);
					(v28, v29, v30, v31) = (v94, v98, v93, v88);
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

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2015d8fddc062cf6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(v20, a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v20), R([vdupq_n_u32(0); 1]))), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 1]));
						v39 = bsl_w(v26, orr_r(v21, shlv64(v34, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v20), R([vdupq_n_u32(0); 1]))), splat(63)))), v21);
						if v27 {
							v43 = bsl_r(v26, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21) = (v26, v43, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = ibb9bd657ad9d6f03(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2019e4f14f9d48ff(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v72: bool;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v74: R<1>;
	let mut v56: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v198: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v204: R<1>;
	let mut v206: u64;
	let mut v207: R<1>;
	let mut v231: R<1>;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		if ((0u32 < a1)) {
			v22 = 0u32;
			'l3: loop {
				'b8: {
					v23 = fla(cx.fp as u64 + 18944, 8);
					v24 = (v22 as u64);
					v26 = a0.wrapping_add(v24.wrapping_mul(80u64));
					v27 = fla(cx.fp as u64 + 19200, 8);
					v29 = splat(if ((v26 == v26)) { u32::MAX } else { 0 });
					v30 = bic_r(v3, v29);
					v31 = any(&v30);
					if v31 {
						i3a7f1d668744cf65(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, splat64(v26 as u64), a2);
						v36 = fla(cx.fp as u64 + 23552, 8);
						cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
						break 'b8;
					} else {
						i021bea9f54707b6d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v26, a2);
						v40 = fla(cx.fp as u64 + 23552, 8);
						cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 18944), iota(0), 8), at((cx.fp as u64 + 19200), iota(0), 8), &v3, 8);
				v44 = fla(cx.fp as u64 + 1536, 260);
				v45 = v24.wrapping_mul(4u64);
				v46 = add64(v44, splat64(v45 as u64));
				v47 = ld_u32(((cx.fp as u64 + 18944)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v47, |j| (((cx.fp as u64 + 1536).wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v49 = fla(cx.fp as u64 + 9984, 260);
				v50 = add64(v49, splat64(v45 as u64));
				v51 = fla(cx.fp as u64 + 18948, 8);
				v52 = ld_u32(((cx.fp as u64 + 18948)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v52, |j| (((cx.fp as u64 + 9984).wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v54 = any(&v3);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						if ((v56 < a1)) {
							v22 = v56;
							continue 'l3;
						} else {
							(v64, v65, v66, v67) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
							break 'b4;
						}
					} else {
						(v64, v65, v66, v67) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
						break 'b4;
					}
				} else {
					(v64, v65, v66, v67) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
					break 'b4;
				}
			}
		} else {
			(v64, v65, v66, v67) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
			break 'b4;
		}
	}
	'l4: loop {
		(v69, v70, v71) = (v64, splat(0u32 as u32), splat(4294967295u32 as u32));
		'l7: loop {
			'b15: {
				v72 = any(&v69);
				if v72 {
					v85 = clt_r(v70, splat(a1 as u32));
					v86 = and_r(v69, v85);
					v87 = any(&v86);
					if v87 {
						'b26: {
							v90 = fla(cx.fp as u64 + 1536, 260);
							v91 = cat_w(v70, R([vdupq_n_u32(0); 1]));
							v92 = mul64(v91, splat64(4u64 as u64));
							v93 = add64(v90, v92);
							v94 = lda_u32(v93, v86);
							v95 = fla(cx.fp as u64 + 9984, 260);
							v97 = lda_u32(add64(v95, v92), v86);
							v98 = clt_r(v94, v97);
							v99 = v98;
							v100 = and_r(v86, v99);
							v101 = any(&v100);
							if v101 {
								'b30: {
									v104 = ceq_r(v71, splat(4294967295u32 as u32));
									v105 = v104;
									v106 = bic_r(v100, v105);
									v107 = any(&v106);
									if v107 {
										v118 = add64(splat64(a0 as u64), mul64(v91, splat64(80u64 as u64)));
										v119 = lda_u32(v93, v106);
										v120 = cat_w(v71, R([vdupq_n_u32(0); 1]));
										v122 = add64(splat64(a0 as u64), mul64(v120, splat64(80u64 as u64)));
										v125 = lda_u32(add64(v90, mul64(v120, splat64(4u64 as u64))), v106);
										v126 = icd7a167b8f94d984(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v106, v118, v119, v122, v125);
										v127 = bsl_r(v106, v126, v104);
										v130 = v127;
										break 'b30;
									} else {
										v130 = v104;
										break 'b30;
									}
								}
								v131 = bsl_r(v100, v130, v98);
								v110 = v131;
								break 'b26;
							} else {
								v110 = v98;
								break 'b26;
							}
						}
						v111 = v110;
						v112 = and_r(v86, v111);
						v113 = bsl_r(v112, v70, v71);
						v114 = bic_r(v86, v65);
						v115 = any(&v114);
						if v115 {
							v134 = bsl_r(v114, add_r(v70, splat(1u32 as u32)), v70);
							(v69, v70, v71) = (v114, v134, v113);
							continue 'l7;
						} else {
							v74 = v113;
							break 'b15;
						}
					} else {
						v74 = v71;
						break 'b15;
					}
				} else {
					v74 = v71;
					break 'b15;
				}
			}
			'b29: {
				v75 = bic_r(v64, v65);
				v77 = ceq_r(v74, splat(4294967295u32 as u32));
				v78 = and_r(v75, v77);
				v79 = bsl_r(v78, v66, v67);
				v80 = orr_r(v65, v78);
				v81 = bic_r(v75, v80);
				v82 = any(&v81);
				if v82 {
					'b35: {
						v137 = fla(cx.fp as u64 + 1536, 260);
						v138 = cat_w(v74, R([vdupq_n_u32(0); 1]));
						v140 = add64(v137, mul64(v138, splat64(4u64 as u64)));
						v141 = lda_u32(v140, v81);
						sta_u32(v140, v81, add_r(v141, splat(1u32 as u32)));
						v145 = add64(splat64(a0 as u64), mul64(v138, splat64(80u64 as u64)));
						v147 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v81, v74), 80), R([vdupq_n_u32(0); 1]));
						v148 = v147;
						v149 = and_r(v81, v148);
						v150 = any(&v149);
						if v150 {
							'b38: {
								v157 = fla(cx.fp as u64 + 19968, 80);
								cpy(at((cx.fp as u64 + 19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v74, 80), &v149, 80);
								v159 = fla(cx.fp as u64 + 20028, 80);
								v160 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v149, v162);
								v164 = any(&v163);
								if v164 {
									v174 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
									v175 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v163, v157, v141, v174);
									v176 = bsl_w(v163, v175, splat64((0i64 as i64) as u64));
									v179 = v176;
									break 'b38;
								} else {
									v179 = splat64((0i64 as i64) as u64);
									break 'b38;
								}
							}
							v181 = bsl_r(v149, ne64(v179, a2), v147);
							v167 = v181;
							break 'b35;
						} else {
							v167 = v147;
							break 'b35;
						}
					}
					v168 = v167;
					v169 = and_r(v81, v168);
					v170 = bic_r(v81, v169);
					v171 = bic_r(v170, v80);
					v172 = any(&v171);
					if v172 {
						v183 = i06e69637c7ecef27(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v171, splat64(a0 as u64), v74, a2, v141);
						v184 = v183;
						v185 = and_r(v171, v184);
						v186 = orr_r(v169, v185);
						v187 = bic_r(v171, v186);
						v188 = bic_r(v187, v80);
						v189 = any(&v188);
						if v189 {
							'b46: {
								if ((a3 != 0u64)) {
									(v200, v201) = (v188, splat(0u32 as u32));
									'l45: loop {
										'b51: {
											v202 = any(&v200);
											if v202 {
												v216 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v200, v74), 80);
												v218 = clt_r(v201, v216);
												v219 = and_r(v200, v218);
												v220 = any(&v219);
												if v220 {
													v223 = add_r(a4, v66);
													v224 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, v145, v141, v201);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, splat64(a3 as u64), v223, v201, v224);
													v226 = bic_r(v219, v80);
													v227 = any(&v226);
													if v227 {
														v231 = bsl_r(v226, add_r(v201, splat(1u32 as u32)), v201);
														(v200, v201) = (v226, v231);
														continue 'l45;
													} else {
														break 'b51;
													}
												} else {
													break 'b51;
												}
											} else {
												break 'b51;
											}
										}
										v204 = add_r(a4, v66);
										v206 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v207 = mul_r(splat(4u32 as u32), v204);
										{ let i = words1(v207); stj_u32(v188, splat(a5 as u32), |j| ((0u64.wrapping_add((v206 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v188, splat64(a3 as u64), v204, splat(a5 as u32));
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v198 = bsl_r(v188, add_r(v66, splat(1u32 as u32)), v66);
							v153 = v198;
							break 'b29;
						} else {
							v153 = v66;
							break 'b29;
						}
					} else {
						v153 = v66;
						break 'b29;
					}
				} else {
					v153 = v66;
					break 'b29;
				}
			}
			v154 = bic_r(v64, v80);
			v155 = any(&v154);
			if v155 {
				(v64, v65, v66, v67) = (v154, v80, v153, v79);
				continue 'l4;
			} else {
				return v79;
			}
		}
	}
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i203f39aceddc9062(cx: Cx) {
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
	ia2334f4815fab3f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2080c4f4babcbf72(cx: Cx) {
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
	ic500ab6e125165b4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ix_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20994ae066bb28d5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v92: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v11 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v17 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(a2, mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i7776a42f358e6858(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v92 = bsl_r(v39, add_r(v31, splat(a4 as u32)), v31);
						(v30, v31, v32) = (v39, v92, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20b5fdd10db8c4f9(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v15: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	v0 = k;
	(v10, v11, v12) = (v0, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(v11, v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v30 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v11))));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v11.0[r], vdupq_n_u32(31))))))), v12);
					if v24 {
						v47 = bsl_r(v23, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v23, v47, v43);
						continue 'l1;
					} else {
						v15 = v43;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `merge_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2123616c5ba874a1(cx: Cx) {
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
	i6e8cfdae1018ea87(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_atomic_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2138b54a148b50bb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))));
				v35 = { let a = at(0u64.wrapping_add((v9 as u64)), v11, 1); let xs = words1(v19); let ys = words1(orr_r(v32, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))))))); let b = bits(&v27); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i214062a8b7b2e4ec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v39: R<1>;
	v0 = k;
	v15 = add_r(a8, splat(8u32 as u32));
	v18 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v15), 1);
	(v20, v21) = (v0, splat(0u32 as u32));
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(v21, v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(splat64(a9 as u64), mul64(cat_w(v21, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
				v33 = (words1(v21)[first(&v26)] as u32);
				v34 = i5e8073826e03baee(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v26, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v33);
				{ let i = words1(v21); stj_u64(v26, v34, |j| ((0u64.wrapping_add((a9 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				if v27 {
					v39 = bsl_r(v26, add_r(v21, splat(1u32 as u32)), v21);
					(v20, v21) = (v26, v39);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2186ed363fa02d62(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v3: R<1>;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	'b5: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(8u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v31 = add64(a0, splat64(44u64 as u64));
				v32 = lda_u32(v31, v0);
				v33 = ceq_r(v32, splat(4u32 as u32));
				v34 = v33;
				v35 = and_r(v0, v34);
				v37 = lda_u32(add64(a0, splat64(36u64 as u64)), v35);
				v40 = and_r(v33, ceq_r(v37, splat(1u32 as u32)));
				v41 = and_r(v0, v40);
				v42 = any(&v41);
				if v42 {
					v48 = ceq_r(v30, splat(1u32 as u32));
					v49 = v48;
					v50 = and_r(v41, v49);
					v51 = lda_u64(v22, v50);
					v57 = lda_u32(add64(v51, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v59 = lda_u32(add64(a0, splat64(40u64 as u64)), v50);
					v61 = and_r(v48, ceq_r(v57, v59));
					(v64, v65) = (v41, v61);
					break 'b6;
				} else {
					(v64, v65) = (v3, splat(if v13 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v66 = bic_r(v0, v64);
			v67 = lda_u32(v31, v66);
			v69 = ceq_r(v67, splat(4u32 as u32));
			v70 = and_r(v66, v69);
			v72 = bsl_r(v70, ceq_r(v30, splat(3u32 as u32)), v65);
			v73 = orr_r(v64, v70);
			v74 = bic_r(v66, v73);
			v76 = bsl_r(v74, ceq_r(v30, splat(0u32 as u32)), v72);
			v46 = v76;
			break 'b5;
		} else {
			v44 = iccb9d53608db0f82(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i218ad7361b77d541(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: i64;
	let mut v31: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v9, a1, a2);
			v31 = splat64(v14 as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 7936, 80);
				v17 = fla(cx.fp as u64 + 7424, 4);
				v18 = fla(cx.fp as u64 + 7680, 1);
				v19 = fla(cx.fp as u64 + 10496, 80);
				v20 = (l64(v17)[first(&v1)] as u64);
				v22 = eq64(v17, splat64(v20 as u64));
				v23 = bic_r(v1, v22);
				v24 = (l64(v18)[first(&v1)] as u64);
				v26 = eq64(v18, splat64(v24 as u64));
				v27 = bic_r(v1, v26);
				v28 = orr_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					iadafb1703bd84d2a(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, splat64(a0 as u64), splat(a1 as u32), v17, v18);
					v34 = fla(cx.fp as u64 + 30208, 80);
					cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v1, 80);
					break 'b6;
				} else {
					i2a17651a9f5df96c(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, v20, v24);
					v38 = fla(cx.fp as u64 + 30208, 80);
					cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v1, 80);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7936), iota(0), 80), at((cx.fp as u64 + 10496), iota(0), 80), &v1, 80);
				v42 = cne_r(ld_u8(((cx.fp as u64 + 7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = bic_r(v1, v43);
				v46 = any(&v44);
				if v46 {
					v48 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(16 * r))));
					v49 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v44, a0, v11, v48, a2);
					v52 = v49;
					break 'b9;
				} else {
					v52 = splat64(v7 as u64);
					break 'b9;
				}
			}
			v53 = any(&v45);
			if v53 {
				v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(16 * r))));
				v56 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v45, v16, v55, splat(a2 as u32));
				v57 = bsl_w(v45, v56, v52);
				v31 = v57;
				break 'b3;
			} else {
				v31 = v52;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21b08fc9f7f3810f(cx: Cx) {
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
	i4363b574f32f25a4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `row_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21d9aef8cfaa646b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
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
	let mut v47: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (((v14.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(v19, splat(v16 as u32));
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i3b8e78dc23f88a1a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a1, a2, v19);
					v36 = ib9d0e9168dc671fd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v42, v47, v40, v41);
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

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2202bf09c9b36511(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `semi_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i221f2eace0449770(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	'b3: {
		v2 = k;
		v11 = i7deaceb8b0e46f4e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i7deaceb8b0e46f4e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}


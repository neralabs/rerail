//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id513d7fafd5e9618(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v58: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v88: u32;
	let mut v93: u32;
	let mut v111: u32;
	let mut v115: u64;
	let mut v118: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v132: u64;
	let mut v137: u32;
	let mut v138: bool;
	let mut v152: R<1>;
	let mut v149: u32;
	let mut v150: bool;
	let mut v143: u32;
	let mut v144: bool;
	let mut v153: bool;
	let mut v161: R<1>;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v191: u32;
	let mut v193: u32;
	let mut v194: u32;
	let mut v169: u32;
	let mut v163: i32;
	let mut v165: R<1>;
	let mut v196: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v207: u32;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: u32;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v315: u64;
	let mut v316: u32;
	let mut v317: R<1>;
	let mut v319: u64;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v324: u64;
	let mut v325: R<1>;
	let mut v326: u32;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: i64;
	let mut v335: R<1>;
	let mut v294: bool;
	let mut v228: u32;
	let mut v235: u32;
	let mut v230: u32;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v283: u32;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v342: R<2>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v350: R<1>;
	let mut v364: u32;
	let mut v284: u32;
	let mut v250: bool;
	let mut v355: R<1>;
	let mut v365: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v358: u32;
	let mut v371: bool;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v374: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v278: R<1>;
	let mut v377: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v655: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v389: u32;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v637: u32;
	let mut v647: R<2>;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v653: bool;
	let mut v656: R<1>;
	let mut v657: u64;
	let mut v711: bool;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v675: R<1>;
	let mut v664: u32;
	let mut v669: u32;
	let mut v670: u64;
	let mut v671: R<1>;
	let mut v672: u32;
	let mut v673: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v407: R<2>;
	let mut v676: u32;
	let mut v684: u64;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v692: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v411: R<1>;
	let mut v412: u32;
	let mut v425: R<1>;
	let mut v453: R<2>;
	let mut v700: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v428: R<2>;
	let mut v431: R<2>;
	let mut v432: R<1>;
	let mut v433: u32;
	let mut v435: R<2>;
	let mut v456: R<1>;
	let mut v457: u32;
	let mut v470: R<1>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v703: u32;
	let mut v725: u32;
	let mut v729: R<1>;
	let mut v731: R<2>;
	let mut v732: u32;
	let mut v735: u64;
	let mut v736: u32;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v440: u32;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v601: u32;
	let mut v605: R<1>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v610: u64;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v749: R<1>;
	let mut v745: u32;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v765: R<1>;
	let mut v479: u32;
	let mut v489: R<2>;
	let mut v490: R<1>;
	let mut v618: R<2>;
	let mut v620: u64;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<1>;
	let mut v624: u32;
	let mut v625: R<1>;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v629: u32;
	let mut v755: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v758: u32;
	let mut v515: R<1>;
	let mut v516: u32;
	let mut v529: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v530: R<2>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v538: R<2>;
	let mut v539: R<1>;
	let mut v580: u32;
	let mut v555: R<2>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v564: R<2>;
	let mut v568: u32;
	let mut v544: u32;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v571: u32;
	let mut v572: u32;
	let mut v575: u64;
	let mut v576: u32;
	let mut v578: u32;
	let mut v591: u32;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = R([vdupq_n_u32(0); 1]);
		v50 = (cx.tg as u64 + 0);
		v51 = (cx.tg as u64 + 528);
		v58 = 0u32;
		v64 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v70 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v74 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v70 >= v74)) {
				return;
			} else {
				v79 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v84 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v79 >= v84)) {
					return;
				} else {
					v88 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v93 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v88 >= v93)) {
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
	v98 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v99 = iota(cx.lid0);
	v100 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v101 = (cx.fp as u64 + 16896);
	v102 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v104 = (cx.fp as u64 + 61952);
	{ let f = [(v104 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v102 as u64) as *mut u8, 176); }
	{ let f = [(v102 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v101 as u64) as *mut u8, 176); }
	v107 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v21, v19, v98);
	if ((v107 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v111 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v21, v19, v107);
			v115 = v17.wrapping_add((((v107.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v118 = v18.wrapping_add(((v107.wrapping_mul(v66) as u64)));
			v124 = ((v107.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v125 = v20.wrapping_add(v124);
			v126 = v21.wrapping_add(v124);
			v127 = v98.wrapping_sub(v111);
			v129 = ceq_r(v99, splat(0u32 as u32));
			v130 = any(&v129);
			if v130 {
				'b17: {
					v132 = v50.wrapping_add(0u64);
					v137 = (((v125.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v138 = (v127 >= v137);
					if v138 {
						v152 = splat(if v138 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v149 = (((v126.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v150 = (v149 != 0u32);
							if v150 {
								v161 = splat(if v150 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v157 = (((v126.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v159 = bsl_r(v129, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), splat(if v150 { u32::MAX } else { 0 }));
								v161 = v159;
								break 'b24;
							}
						}
						v163 = (words1(and_r(v161, splat(1)))[first(&v129)] as i32);
						v165 = bsl_r(v129, splat(if ((v163 != 0)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
						v152 = v165;
						break 'b17;
					}
				}
				'b26: {
					v153 = (words1(v152)[first(&v129)] != 0);
					if v153 {
						v169 = 1u32;
						break 'b26;
					} else {
						v169 = 0u32;
						break 'b26;
					}
				}
				(((v132 as u64)) as *mut u32).write_unaligned(v169);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v143 = (((v50.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v144 = (v143 != 0u32);
		if v144 {
			return;
		} else {
			v174 = (((v115.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v101, v174);
			v176 = (cx.fp as u64 + 45056);
			{ let f = [(v101 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v176 as u64) as *mut u8, 176); }
			v178 = (((v118 as u64)) as *const u64).read_unaligned();
			v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(51712), ..cx }, v15, v176, ((v178 as u32)));
			v182 = (((v115.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v101, v182);
			v185 = (((v180.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v186 = (v185 as u32);
			v191 = (((v175.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v186)) as u64))) as u64)) as *const u32).read_unaligned();
			(v193, v194) = (0u32, 4294967295u32);
			'l25: loop {
				v196 = ((v193 < v191));
				if v196 {
					'b33: {
						v198 = add_r(splat(v193 as u32), v99);
						v199 = clt_r(v198, splat(v191 as u32));
						v200 = v199;
						v201 = any(&v200);
						if v201 {
							v207 = 420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32)));
							v211 = add_r(splat(v207 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v198), splat(0u32 as u32))));
							v214 = ld_u32((0u64.wrapping_add((v175 as u64))) as *const u8, ix_on(v200, v211), 1);
							v216 = bsl_r(v200, ceq_r(v214, splat(4294967295u32 as u32)), v199);
							v219 = v216;
							break 'b33;
						} else {
							v219 = v199;
							break 'b33;
						}
					}
					'b41: {
						v220 = v219;
						v221 = bic_r(v15, v220);
						v222 = bsl_r(v221, splat(4294967295u32 as u32), v198);
						v223 = and_r(v99, splat(7));
						v224 = R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-3))));
						v225 = v100.checked_div(8u32).unwrap_or(0);
						if ((v225 <= 1u32)) {
							v228 = { let v = words1(v222); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							v235 = v228;
							break 'b41;
						} else {
							'b48: {
								v230 = { let v = words1(v222); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v232 = ceq_r(v223, splat(0u32 as u32));
								v233 = any(&v232);
								if v233 {
									{ let i = words1(v224); stj_u32(v232, splat(v230 as u32), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v245 = fla(cx.fp as u64 + 47104, 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 47104)) as *mut u32).add(8 * r), v.0[r]); } }
							(v248, v249) = (v15, v223);
							'l52: loop {
								'b64: {
									v250 = any(&v248);
									if v250 {
										v257 = clt_r(v249, splat(v225 as u32));
										v258 = and_r(v248, v257);
										v259 = any(&v258);
										if v259 {
											v264 = add64(splat64(v50 as u64), mul64(cat_w(v249, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v265 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v258, v249), 4);
											v266 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
											v268 = clt_r(v265, v266);
											v269 = and_r(v258, v268);
											v270 = bic_r(v258, v268);
											v271 = ld_u32(base_on(&v269, 0u64.wrapping_add((v50 as u64))), ix_on(v269, v249), 4);
											v272 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v258, bsl_r(v270, v272, v271), |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v259 {
												v278 = bsl_r(v258, add_r(v249, splat(8u32 as u32)), v249);
												(v248, v249) = (v258, v278);
												continue 'l52;
											} else {
												break 'b64;
											}
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v252 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
								v253 = { let v = words1(v252); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v235 = v253;
								break 'b41;
							}
						}
					}
					'b51: {
						if ((v235 < v194)) {
							v283 = v235;
							break 'b51;
						} else {
							v283 = v194;
							break 'b51;
						}
					}
					v284 = v193.wrapping_add(v100);
					(v193, v194) = (v284, v283);
					continue 'l25;
				} else {
					'b36: {
						if ((v194 != 4294967295u32)) {
							v287 = cne_r(v99, splat(0u32 as u32));
							v288 = bic_r(v15, v287);
							v289 = any(&v288);
							if v289 {
								v296 = fla(cx.fp as u64 + 38912, 4);
								{ let i = words1(iota(0)); stj_u32(v288, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 38912)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v298 = fla(cx.fp as u64 + 30720, 248);
								v299 = fla(cx.fp as u64 + 38656, 4);
								v300 = i5eb461a2956a73a5(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v288, splat64(v101 as u64), v115, v118, splat(v194 as u32), v298, v299);
								v301 = fla(cx.fp as u64 + 39424, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v288, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v288, 36);
								{ let i = words1(iota(0)); stj_u32(v288, splat(0u32 as u32), |j| (((cx.fp as u64 + 39424)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v305 = fla(cx.fp as u64 + 39460, 152);
								zro(at((cx.fp as u64 + 39460), iota(0), 152), &v288, 36);
								{ let i = words1(iota(0)); stj_u32(v288, splat(0u32 as u32), |j| (((cx.fp as u64 + 39460)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v308 = fla(cx.fp as u64 + 39496, 152);
								zro(at((cx.fp as u64 + 39496), iota(0), 152), &v288, 72);
								{ let i = words1(iota(0)); stj_u64(v288, splat64(0u64 as u64), |j| (((cx.fp as u64 + 39496)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v311 = fla(cx.fp as u64 + 39568, 152);
								{ let i = words1(iota(0)); stj_u8(v288, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 39568)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v313 = fla(cx.fp as u64 + 39572, 152);
								{ let i = words1(iota(0)); stj_u32(v288, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 39572)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v315 = v175.wrapping_add(328u64);
								v316 = (words1(v300)[first(&v288)] as u32);
								v317 = i2b9fea660ddc9dd5(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v288, v298, v301, splat(v316 as u32), v296);
								(((v315 as u64)) as *mut u32).write_unaligned((words1(v317)[last(&v288)] as u32));
								v319 = v175.wrapping_add(320u64);
								v320 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38912)) as *const u32).add(8 * r))));
								v321 = (((cx.fp as u64 + 38912).wrapping_add(first(&v288) as u64 * 4)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u64).write_unaligned(((v321 as u64)));
								v324 = v175.wrapping_add(332u64);
								v325 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38656)) as *const u32).add(8 * r))));
								v326 = (((cx.fp as u64 + 38656).wrapping_add(first(&v288) as u64 * 4)) as *const u32).read_unaligned();
								(((v324 as u64)) as *mut u32).write_unaligned(v326);
								v328 = v175.wrapping_add(344u64);
								v329 = fla(cx.fp as u64 + 30888, 248);
								v330 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 248);
								v331 = (((cx.fp as u64 + 30888).wrapping_add(first(&v288) as u64 * 248)) as *const i64).read_unaligned();
								(((v328 as u64)) as *mut i64).write_unaligned(v331);
								(((v126.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v335 = orr_r(v287, v288);
								(v292, v293) = (v49, v335);
								break 'b36;
							} else {
								(v292, v293) = (v288, v287);
								break 'b36;
							}
						} else {
							(v292, v293) = (v15, v49);
							break 'b36;
						}
					}
					v294 = any(&v292);
					if v294 {
						'b50: {
							if v294 {
								(v340, v341) = (v292, splat(0u32 as u32));
								'l49: loop {
									v342 = fla(cx.fp as u64 + 30720, 36);
									sta_u32(add64(v342, mul64(cat_w(v341, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v340, splat(0u32 as u32));
									v347 = bic_r(v340, v293);
									v348 = any(&v347);
									if v348 {
										v355 = bsl_r(v347, add_r(v341, splat(1u32 as u32)), v341);
										if v348 {
											v358 = (words1(v355)[first(&v347)] as u32);
											if ((v358 < 9u32)) {
												(v340, v341) = (v347, v355);
												continue 'l49;
											} else {
												break 'b50;
											}
										} else {
											break 'b50;
										}
									} else {
										break 'b50;
									}
								}
							} else {
								break 'b50;
							}
						}
						v350 = bic_r(v292, v293);
						v364 = 0u32;
						'l55: loop {
							'b69: {
								v365 = any(&v350);
								if v365 {
									v371 = ((v364 < v191));
									if v371 {
										'b77: {
											v374 = add_r(splat(v364 as u32), v99);
											if v365 {
												v377 = 0u32;
												'l76: loop {
													'b88: {
														v379 = clt_r(v374, splat(v191 as u32));
														v380 = and_r(v350, v379);
														v381 = bic_r(v350, v379);
														v382 = any(&v380);
														if v382 {
															v389 = 420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32)));
															v393 = add_r(splat(v389 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v374), splat(v377 as u32))));
															v396 = ld_u32((0u64.wrapping_add((v175 as u64))) as *const u8, ix_on(v380, v393), 1);
															v399 = v396;
															break 'b88;
														} else {
															v399 = splat(v58 as u32);
															break 'b88;
														}
													}
													'b110: {
														v400 = bsl_r(v381, splat(0u32 as u32), v399);
														v401 = fla(cx.fp as u64 + 33024, 8);
														v402 = and_r(v99, splat(7));
														v403 = R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-3))));
														v404 = v100.checked_div(8u32).unwrap_or(0);
														if ((v404 <= 1u32)) {
															'b107: {
																v407 = fla(cx.fp as u64 + 47104, 4);
																{ let i = words1(iota(0)); stj_u32(v350, splat(0u32 as u32), |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v365 {
																	(v411, v412) = (v400, 1u32);
																	'l106: loop {
																		v413 = { let v = words1(v411); let l = words1(splat(v412 as u32)); let b = bits(&v350); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v414 = iota(cx.lid0 % 32);
																		v416 = cge_r(v414, splat(v412 as u32));
																		v417 = bic_r(v350, v416);
																		v418 = bsl_r(v417, v411, v413);
																		v420 = cge_r(v402, splat(v412 as u32));
																		v421 = and_r(v350, v420);
																		v423 = bsl_r(v421, add_r(v411, v418), v411);
																		if v365 {
																			v440 = v412.wrapping_shl(1u32 as u32);
																			if v365 {
																				if ((v440 < 8u32)) {
																					(v411, v412) = (v423, v440);
																					continue 'l106;
																				} else {
																					v425 = v423;
																					break 'b107;
																				}
																			} else {
																				v425 = v423;
																				break 'b107;
																			}
																		} else {
																			v425 = v423;
																			break 'b107;
																		}
																	}
																} else {
																	v425 = v400;
																	break 'b107;
																}
															}
															v426 = { let v = words1(v425); let l = words1(splat(7u32 as u32)); let b = bits(&v350); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stj_u32(v350, v426, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v428 = fla(cx.fp as u64 + 46848, 8);
															{ let i = words1(iota(0)); stj_u32(v350, sub_r(v425, v400), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v431 = fla(cx.fp as u64 + 46852, 8);
															v432 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
															v433 = (((cx.fp as u64 + 47104).wrapping_add(first(&v350) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stj_u32(v350, splat(v433 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v435 = fla(cx.fp as u64 + 48128, 8);
															cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v350, 8);
															break 'b110;
														} else {
															if v365 {
																'b118: {
																	v453 = fla(cx.fp as u64 + 47104, 4);
																	if v365 {
																		(v456, v457) = (v400, 1u32);
																		'l117: loop {
																			v458 = { let v = words1(v456); let l = words1(splat(v457 as u32)); let b = bits(&v350); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																			v459 = iota(cx.lid0 % 32);
																			v461 = cge_r(v459, splat(v457 as u32));
																			v462 = bic_r(v350, v461);
																			v463 = bsl_r(v462, v456, v458);
																			v465 = cge_r(v402, splat(v457 as u32));
																			v466 = and_r(v350, v465);
																			v468 = bsl_r(v466, add_r(v456, v463), v456);
																			if v365 {
																				v479 = v457.wrapping_shl(1u32 as u32);
																				if v365 {
																					if ((v479 < 8u32)) {
																						(v456, v457) = (v468, v479);
																						continue 'l117;
																					} else {
																						v470 = v468;
																						break 'b118;
																					}
																				} else {
																					v470 = v468;
																					break 'b118;
																				}
																			} else {
																				v470 = v468;
																				break 'b118;
																			}
																		}
																	} else {
																		v470 = v400;
																		break 'b118;
																	}
																}
																'b139: {
																	{ let i = words1(iota(0)); stj_u32(v350, v470, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v473 = ceq_r(v402, splat(7u32 as u32));
																	v474 = and_r(v350, v473);
																	v475 = any(&v474);
																	if v475 {
																		v489 = add64(splat64(v50 as u64), mul64(cat_w(v403, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v490 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
																		{ let i = words1(v403); stj_u32(v474, v490, |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v404 <= 8u32)) {
																		'b161: {
																			v498 = clt_r(v402, splat(v404 as u32));
																			v499 = and_r(v350, v498);
																			v500 = bic_r(v350, v498);
																			v504 = ld_u32(base_on(&v499, 0u64.wrapping_add((v50 as u64))), ix_on(v499, v402), 4);
																			v505 = bsl_r(v500, splat(0u32 as u32), v504);
																			if v365 {
																				(v515, v516) = (v505, 1u32);
																				'l160: loop {
																					v517 = { let v = words1(v515); let l = words1(splat(v516 as u32)); let b = bits(&v350); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v518 = iota(cx.lid0 % 32);
																					v520 = cge_r(v518, splat(v516 as u32));
																					v521 = bic_r(v350, v520);
																					v522 = bsl_r(v521, v515, v517);
																					v524 = cge_r(v402, splat(v516 as u32));
																					v525 = and_r(v350, v524);
																					v527 = bsl_r(v525, add_r(v515, v522), v515);
																					if v365 {
																						v544 = v516.wrapping_shl(1u32 as u32);
																						if v365 {
																							if ((v544 < 8u32)) {
																								(v515, v516) = (v527, v544);
																								continue 'l160;
																							} else {
																								v529 = v527;
																								break 'b161;
																							}
																						} else {
																							v529 = v527;
																							break 'b161;
																						}
																					} else {
																						v529 = v527;
																						break 'b161;
																					}
																				}
																			} else {
																				v529 = v505;
																				break 'b161;
																			}
																		}
																		v530 = fla(cx.fp as u64 + 46848, 8);
																		v531 = sub_r(v529, v505);
																		v533 = { let v = words1(v531); let l = words1(and_r(v403, splat(7u32 as u32))); let b = bits(&v350); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v534 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
																		{ let i = words1(iota(0)); stj_u32(v350, sub_r(add_r(v533, v534), v400), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v538 = fla(cx.fp as u64 + 46852, 8);
																		v539 = { let v = words1(v529); let l = words1(splat(7u32 as u32)); let b = bits(&v350); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		{ let i = words1(iota(0)); stj_u32(v350, v539, |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		break 'b167;
																	} else {
																		'b164: {
																			v507 = and_r(v350, v129);
																			v508 = any(&v507);
																			if v508 {
																				'b170: {
																					if v508 {
																						if ((0u32 < v404)) {
																							(v571, v572) = (0u32, 0u32);
																							'l173: loop {
																								v575 = v50.wrapping_add((((v571 as u64)).wrapping_mul(4u64)));
																								v576 = (((v575 as u64)) as *const u32).read_unaligned();
																								(((v575 as u64)) as *mut u32).write_unaligned(v572);
																								v578 = v572.wrapping_add(v576);
																								if v508 {
																									v591 = v571.wrapping_add(1u32);
																									if v508 {
																										if ((v591 < v404)) {
																											(v571, v572) = (v591, v578);
																											continue 'l173;
																										} else {
																											v580 = v578;
																											break 'b170;
																										}
																									} else {
																										v580 = v578;
																										break 'b170;
																									}
																								} else {
																									v580 = v578;
																									break 'b170;
																								}
																							}
																						} else {
																							v580 = 0u32;
																							break 'b170;
																						}
																					} else {
																						v580 = 0u32;
																						break 'b170;
																					}
																				}
																				(((v50.wrapping_add((((v404 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v580);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v555 = fla(cx.fp as u64 + 46848, 8);
																		v559 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v350, v403), 4);
																		v560 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
																		{ let i = words1(iota(0)); stj_u32(v350, sub_r(add_r(v559, v560), v400), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v564 = fla(cx.fp as u64 + 46852, 8);
																		v568 = (((v50.wrapping_add((((v404 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stj_u32(v350, splat(v568 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		break 'b167;
																	}
																}
																v511 = fla(cx.fp as u64 + 46848, 8);
																v512 = fla(cx.fp as u64 + 48128, 8);
																cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v350, 8);
																break 'b110;
															} else {
																break 'b110;
															}
														}
													}
													'b133: {
														v448 = fla(cx.fp as u64 + 48128, 8);
														v449 = fla(cx.fp as u64 + 33280, 8);
														cpy(at((cx.fp as u64 + 33280), iota(0), 8), at((cx.fp as u64 + 48128), iota(0), 8), &v350, 8);
														cpy(at((cx.fp as u64 + 33024), iota(0), 8), at((cx.fp as u64 + 33280), iota(0), 8), &v350, 8);
														if v382 {
															v601 = 420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32)));
															v605 = add_r(splat(v601 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v374), splat(v377 as u32))));
															v607 = add64(splat64(v175 as u64), cat_w(v605, R([vdupq_n_u32(0); 1])));
															v608 = fla(cx.fp as u64 + 30720, 36);
															v610 = ((v377 as u64)).wrapping_mul(4u64);
															v612 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v610 as u64))) as *const u8, iota(0), 36);
															v613 = ld_u32(((cx.fp as u64 + 33024)) as *const u8, iota(0), 8);
															{ let i = words1(v605); stj_u32(v380, add_r(v612, v613), |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b133;
														} else {
															break 'b133;
														}
													}
													v618 = fla(cx.fp as u64 + 30720, 36);
													v620 = ((v377 as u64)).wrapping_mul(4u64);
													v621 = add64(v618, splat64(v620 as u64));
													v622 = fla(cx.fp as u64 + 33028, 8);
													v623 = ld_u32(((cx.fp as u64 + 33028)) as *const u8, iota(0), 8);
													v624 = (((cx.fp as u64 + 33028).wrapping_add(first(&v350) as u64 * 8)) as *const u32).read_unaligned();
													v625 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v620 as u64))) as *const u8, iota(0), 36);
													{ let i = words1(iota(0)); stj_u32(v350, add_r(v625, splat(v624 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v620 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
													if v365 {
														v629 = v377.wrapping_add(1u32);
														if v365 {
															if ((v629 < 9u32)) {
																v377 = v629;
																continue 'l76;
															} else {
																break 'b77;
															}
														} else {
															break 'b77;
														}
													} else {
														break 'b77;
													}
												}
											} else {
												break 'b77;
											}
										}
										if v365 {
											v637 = v364.wrapping_add(v100);
											v364 = v637;
											continue 'l55;
										} else {
											break 'b69;
										}
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							'b80: {
								v367 = and_r(v350, v129);
								v368 = any(&v367);
								if v368 {
									'b86: {
										if v368 {
											(v644, v645, v646) = (v367, splat(0u32 as u32), splat(0u32 as u32));
											'l85: loop {
												'b95: {
													v647 = fla(cx.fp as u64 + 30720, 36);
													v650 = add64(v647, mul64(cat_w(v645, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v651 = lda_u32(v650, v644);
													v653 = (words1(ceq_r(v651, splat(0u32 as u32)))[first(&v644)] != 0);
													if v653 {
														v675 = splat(0u32 as u32);
														break 'b95;
													} else {
														v664 = (words1(v645)[first(&v644)] as u32);
														v669 = (((base_on(&v644, (v115.wrapping_add((((4u32.wrapping_add(v664) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v670 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v644, v101, v669);
														v671 = lda_u32(v650, v644);
														v672 = (words1(v671)[first(&v644)] as u32);
														v673 = ic2ce3421db5bdc38(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v644, splat64(v670 as u64), v672);
														v675 = v673;
														break 'b95;
													}
												}
												v676 = (words1(v645)[first(&v644)] as u32);
												if any(&v644) { (((v51.wrapping_add((((v676 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words1(v675)[last(&v644)] as u32)); }
												v684 = v175.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v676)) as u64)));
												v686 = ceq_r(v675, splat(4294967295u32 as u32));
												v687 = bic_r(v644, v686);
												v688 = lda_u32(v650, v687);
												if any(&v644) { (((v684 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v687, add_r(v675, v688), splat(4294967295u32 as u32)))[last(&v644)] as u32)); }
												v692 = lda_u32(v650, v687);
												v695 = bsl_r(v644, add_r(v646, bsl_r(v687, v692, splat(0u32 as u32))), v646);
												v696 = bic_r(v644, v293);
												v697 = any(&v696);
												if v697 {
													v700 = bsl_r(v696, add_r(v645, splat(1u32 as u32)), v645);
													if v697 {
														v703 = (words1(v700)[first(&v696)] as u32);
														if ((v703 < 9u32)) {
															(v644, v645, v646) = (v696, v700, v695);
															continue 'l85;
														} else {
															v655 = v695;
															break 'b86;
														}
													} else {
														v655 = v695;
														break 'b86;
													}
												} else {
													v655 = v695;
													break 'b86;
												}
											}
										} else {
											v655 = splat(0u32 as u32);
											break 'b86;
										}
									}
									v656 = bic_r(v367, v293);
									v657 = v175.wrapping_add(336u64);
									if any(&v656) { (((v657 as u64)) as *mut u64).write_unaligned((l64(cat_w(v655, R([vdupq_n_u32(0); 1])))[last(&v656)] as u64)); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							(v709, v710) = (v350, v99);
							'l87: loop {
								v711 = any(&v709);
								if v711 {
									v714 = clt_r(v710, splat(v191 as u32));
									v715 = and_r(v709, v714);
									v716 = any(&v715);
									if v716 {
										'b114: {
											if v716 {
												(v721, v722) = (v715, splat(0u32 as u32));
												'l113: loop {
													'b134: {
														v725 = 420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32)));
														v729 = add_r(splat(v725 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v710), v722)));
														v731 = add64(splat64(v175 as u64), cat_w(v729, R([vdupq_n_u32(0); 1])));
														v732 = (words1(v722)[first(&v721)] as u32);
														v735 = v51.wrapping_add((((v732 as u64)).wrapping_mul(4u64)));
														v736 = (((base_on(&v721, (v735 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v736 == 4294967295u32)) {
															v749 = splat(4294967295u32 as u32);
															break 'b134;
														} else {
															v745 = (((base_on(&v721, (v735 as u64)) as u64)) as *const u32).read_unaligned();
															v746 = ld_u32(base_on(&v721, 0u64.wrapping_add((v175 as u64))), ix_on(v721, v729), 1);
															v747 = add_r(splat(v745 as u32), v746);
															v749 = v747;
															break 'b134;
														}
													}
													{ let i = words1(v729); stj_u32(v721, v749, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v751 = bic_r(v721, v293);
													v752 = any(&v751);
													if v752 {
														v755 = bsl_r(v751, add_r(v722, splat(1u32 as u32)), v722);
														if v752 {
															v758 = (words1(v755)[first(&v751)] as u32);
															if ((v758 < 9u32)) {
																(v721, v722) = (v751, v755);
																continue 'l113;
															} else {
																break 'b114;
															}
														} else {
															break 'b114;
														}
													} else {
														break 'b114;
													}
												}
											} else {
												break 'b114;
											}
										}
										v739 = bic_r(v715, v293);
										v740 = any(&v739);
										if v740 {
											v765 = bsl_r(v739, add_r(v710, splat(v100 as u32)), v710);
											(v709, v710) = (v739, v765);
											continue 'l87;
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5456000dca78c54(cx: Cx) {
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
	ib5fb7ffc12f72ada(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5655a7c157bc8d2(cx: Cx) {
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
	i644334d7ae332c05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id56fd7e828030437(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), a1, splat(v14 as u32));
				v17 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `cand_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id577d8c4b97ffb29(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	'b5: {
		v0 = k;
		v8 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a5)[first(&v0)] as u64);
		v27 = eq64(a5, splat64(v25 as u64));
		v28 = bic_r(v0, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v33 = lda_u32(add64(a1, splat64(16u64 as u64)), v0);
				v35 = clt_r(a4, v33);
				v36 = and_r(v0, v35);
				v37 = bic_r(v0, v35);
				v38 = any(&v36);
				if v38 {
					v44 = i3134b5dbea8ed02a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v36, a0, a1, a4);
					v47 = v44;
					break 'b6;
				} else {
					v47 = splat(v8 as u32);
					break 'b6;
				}
			}
			v48 = bsl_r(v37, splat(4294967295u32 as u32), v47);
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = bic_r(v0, v50);
			v52 = any(&v51);
			if v52 {
				v54 = i67ab9a4bde5139f5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v51, a0, a2, a3, v48, a5);
				v55 = bsl_r(v51, v54, splat((0i64 as i32) as u32));
				v42 = v55;
				break 'b5;
			} else {
				v42 = splat((0i64 as i32) as u32);
				break 'b5;
			}
		} else {
			v40 = ib0c3084a42fc7fd3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3, a4, v25);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58e615e387a9199(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v53: R<1>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v74: R<1>;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v28, a11);
		v30 = i6a70f7987b7b1a02(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = add_r(a8, splat(8u32 as u32));
			v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v40), 1);
			v45 = bsl_r(v33, ceq_r(v39, v43), v31);
			(v48, v49, v50) = (v1, splat(0u32 as u32), v45);
			break 'b3;
		} else {
			(v48, v49, v50) = (v1, splat(0u32 as u32), v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v51 = any(&v48);
			if v51 {
				v55 = add_r(a8, splat(8u32 as u32));
				v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v48, v55), 1);
				v61 = and_r(clt_r(v49, v58), v50);
				v62 = and_r(v48, v61);
				v63 = any(&v62);
				if v63 {
					v66 = (words1(v49)[first(&v62)] as u32);
					v67 = i4372b048686add20(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v66);
					v68 = i4372b048686add20(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a10, v29, v66);
					v70 = bsl_r(v62, eq64(v67, v68), v50);
					if v63 {
						v74 = bsl_r(v62, add_r(v49, splat(1u32 as u32)), v49);
						(v48, v49, v50) = (v62, v74, v70);
						continue 'l3;
					} else {
						v53 = v70;
						break 'b8;
					}
				} else {
					v53 = v50;
					break 'b8;
				}
			} else {
				v53 = v50;
				break 'b8;
			}
		}
		return v53;
	}
}

/// `clif_f16_end_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5ace152660437bf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i3d0a5fa516b47c71(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = i892752cbf1ff63b9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
			v25 = add_r(v22, (lo::<1, 2>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = ica99621b6c1e5852(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, v15, a3);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5bdd3a5f0dd8bc6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5e2a874f4f6da15(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i3eca41f20bd19522(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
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

/// `wv_claimant`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6054849d4dc62ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: u32, a10: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: u32;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = ic827bb72e975fea6(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a1, a4, a6, a8, a9);
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = (((v21 as u64)) as *const u32).read_unaligned();
			v51 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v47 as u32), a8), splat(0u32 as u32))));
			v54 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, v54, a9);
			v56 = i6a70f7987b7b1a02(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, a4, a6, a8, a9, a10);
			v57 = i8f6a4cf1d3bc3bd1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, v55, v56, a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ld_u32(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id60ebd1ae8c10ce5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v234: R<2>;
	let mut v274: u32;
	let mut v276: R<2>;
	let mut v281: R<2>;
	let mut v282: i32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v306: R<2>;
	let mut v307: u64;
	let mut v308: u32;
	let mut v309: u64;
	let mut v310: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v271: R<1>;
	let mut v322: R<2>;
	let mut v326: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v338: R<1>;
	let mut v342: u32;
	let mut v343: u64;
	let mut v345: u32;
	v8 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 48640);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v8, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v8, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v8, v99);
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
		v110 = and_r(v8, v109);
		v111 = bic_r(v8, v110);
		v112 = any(&v111);
		if v112 {
			v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v111, v64, v124);
			v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v111, v64, v127);
			v130 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = i7ac4a232de9cfedb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v111, splat64(v125 as u64), splat64(v128 as u64), v92, v130, v132);
			v134 = mul_r(splat(8u32 as u32), v92);
			v137 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v137), 1);
			v141 = ceq_r(v133, splat(4294967295u32 as u32));
			v144 = orr_r(v141, ceq_r(v140, splat(268435455u32 as u32)));
			v145 = and_r(v111, v144);
			v146 = orr_r(v110, v145);
			v147 = bic_r(v111, v146);
			v148 = any(&v147);
			if v148 {
				v153 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(5u32 as u32))));
				v155 = add64(splat64(v128 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
				v156 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v153), 1);
				v159 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(0u32 as u32))));
				v162 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v159), 1);
				v163 = mul_r(splat(8u32 as u32), v162);
				v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(2u32 as u32))));
				v169 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v166), 1);
				v172 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(1u32 as u32))));
				v175 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v172), 1);
				v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(1u32 as u32))));
				v181 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v178), 1);
				v182 = cne_r(v156, splat(6u32 as u32));
				v183 = ceq_r(v156, splat(6u32 as u32));
				v184 = ceq_r(v156, splat(7u32 as u32));
				v185 = orr_r(v183, v184);
				v186 = v184;
				v187 = and_r(v147, v186);
				v188 = bic_r(v147, v186);
				v191 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(6u32 as u32))));
				v194 = ld_u32(base_on(&v187, 0u64.wrapping_add((v128 as u64))), ix_on(v187, v191), 1);
				v195 = bsl_r(v188, v140, v194);
				v197 = ceq_r(v195, splat(268435455u32 as u32));
				v198 = and_r(v147, v197);
				v199 = orr_r(v146, v198);
				v200 = bic_r(v147, v199);
				v201 = any(&v200);
				if v201 {
					v204 = add_r(splat(2u32 as u32), v133);
					v208 = ld_u32((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v200, v204), 4);
					v209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v64, v208);
					(v212, v213) = (v200, splat(0u32 as u32));
					'l15: loop {
						'b20: {
							v214 = any(&v212);
							if v214 {
								v221 = clt_r(v213, v181);
								v222 = and_r(v212, v221);
								v223 = any(&v222);
								if v223 {
									'b25: {
										v226 = iab75c14131cc0640(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v64, v169, v175, v213);
										v227 = add_r(v213, splat(1u32 as u32));
										v229 = clt_r(v227, v181);
										v230 = and_r(v222, v229);
										v231 = any(&v230);
										if v231 {
											v234 = fla(cx.fp as u64 + 23808, 128);
											sta_u64(add64(v234, mul64(cat_w(v213, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v230, v226);
											break 'b25;
										} else {
											break 'b25;
										}
									}
									'b31: {
										v241 = v182;
										v242 = and_r(v222, v241);
										v243 = any(&v242);
										if v243 {
											ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v242, v209, v140, v213, v226);
											break 'b31;
										} else {
											break 'b31;
										}
									}
									'b37: {
										v248 = v185;
										v249 = and_r(v222, v248);
										v250 = any(&v249);
										if v250 {
											v253 = ceq_r(v227, v181);
											v254 = and_r(v249, v253);
											v255 = bic_r(v249, v253);
											v258 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(2u32 as u32))));
											v261 = ld_u32(base_on(&v254, 0u64.wrapping_add((v128 as u64))), ix_on(v254, v258), 1);
											ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v249, v209, v195, v213, bsl_w(v255, v226, cat_w(sub_r(splat(4294967295u32 as u32), v261), R([vdupq_n_u32(0); 1]))));
											break 'b37;
										} else {
											break 'b37;
										}
									}
									v268 = bic_r(v222, v199);
									v269 = any(&v268);
									if v269 {
										v271 = bsl_r(v268, v227, v213);
										(v212, v213) = (v268, v271);
										continue 'l15;
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						'b26: {
							v216 = v182;
							v217 = and_r(v200, v216);
							v218 = any(&v217);
							if v218 {
								v274 = ((-1i64 as i32) as u32);
								v276 = lda_u64(add64(v209, splat64(600u64 as u64)), v217);
								v281 = add64(v209, add64(v276, cat_w(mul_r(splat(4u32 as u32), v140), R([vdupq_n_u32(0); 1]))));
								v282 = (v274 as i32);
								sta_u32(v281, v217, splat(v282 as u32));
								i6f53a26b360f1502(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v217, v209, v140, splat(v282 as u32));
								break 'b26;
							} else {
								break 'b26;
							}
						}
						'b32: {
							v287 = v185;
							v288 = and_r(v200, v287);
							v289 = any(&v288);
							if v289 {
								v292 = lda_u64(add64(v209, splat64(600u64 as u64)), v288);
								sta_u32(add64(v209, add64(v292, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 1])))), v288, splat((1i64 as i32) as u32));
								i6f53a26b360f1502(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v288, v209, v195, splat((1i64 as i32) as u32));
								break 'b32;
							} else {
								break 'b32;
							}
						}
						if ((v132 != 4u32)) {
							return ;
						} else {
							if v201 {
								'b44: {
									v306 = fla(cx.fp as u64 + 27904, 48);
									v307 = v78.wrapping_add(40u64);
									v308 = (((v307 as u64)) as *const u32).read_unaligned();
									v309 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v64, v308);
									v310 = fla(cx.fp as u64 + 29440, 48);
									v312 = splat(if ((v128 == v128)) { u32::MAX } else { 0 });
									v313 = bic_r(v200, v312);
									v315 = splat(if ((v309 == v309)) { u32::MAX } else { 0 });
									v316 = bic_r(v200, v315);
									v317 = orr_r(v313, v316);
									v318 = any(&v317);
									if v318 {
										i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v78, splat64(v128 as u64), splat64(v309 as u64), 2u32, v130, v132);
										v322 = fla(cx.fp as u64 + 34816, 48);
										cpy(at((cx.fp as u64 + 29440), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v200, 48);
										break 'b44;
									} else {
										ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v78, v128, v309, 2u32, v130, v132);
										v326 = (cx.fp as u64 + 34816);
										cpy(at((cx.fp as u64 + 29440), iota(0), 48), [(v326 as u64); 8], &v200, 48);
										break 'b44;
									}
								}
								cpy(at((cx.fp as u64 + 27904), iota(0), 48), at((cx.fp as u64 + 29440), iota(0), 48), &v200, 48);
								v330 = (((v307 as u64)) as *const u32).read_unaligned();
								v331 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, v64, v330);
								v332 = fla(cx.fp as u64 + 23808, 128);
								v333 = sub_r(v181, splat(1u32 as u32));
								v334 = R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
								i1b28531ee8f27f7a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v200, splat64(v64 as u64), splat64(v125 as u64), v306, splat64(v331 as u64), v133, v332, v333, splat(if true { u32::MAX } else { 0 }), orr_r(v334, add_r(v195, splat(1u32 as u32))));
								v338 = bic_r(v200, v287);
								{ let i = words1(v153); stj_u32(v200, bsl_r(v338, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v289 {
									v342 = (((v307 as u64)) as *const u32).read_unaligned();
									v343 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v288, v64, v342);
									v345 = (((v128.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									if616296da448ce73(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v288, splat64(v343 as u64), splat(v345 as u32), v133, v209, v195);
									return ;
								} else {
									return ;
								}
							} else {
								return ;
							}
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

/// `change_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id617b4816d49b976(cx: Cx) {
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
	i6247a7507c60878f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id62e037623f57ef3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v122: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u64(a0, v3);
			v30 = add64(a0, splat64(8u64 as u64));
			v31 = lda_u32(v30, v3);
			v35 = lda_u32(add64(v29, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v36 = lda_u64(a0, v3);
			v37 = lda_u32(v30, v3);
			v41 = lda_u32(add64(v36, cat_w(add_r(v37, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v42 = add_r(v35, v41);
			v43 = lda_u64(a0, v3);
			v44 = lda_u32(v30, v3);
			v48 = lda_u32(add64(v43, cat_w(add_r(v44, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v49 = lda_u32(v30, v3);
			v50 = add_r(v49, splat(80u32 as u32));
			v53 = and_r(v50, splat(((!7u32)) as u32));
			v54 = lda_u64(a0, v3);
			v57 = lda_u32(add64(v54, cat_w(v50, R([vdupq_n_u32(0); 1]))), v3);
			v60 = add_r(v53, mul_r(v57, splat((8i64 as i32) as u32)));
			v62 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v64 = and_r((lo::<1, 2>(a2)), v48);
			(v70, v71, v72, v73) = (v3, v64, splat(v17 as u32), v7);
			'l3: loop {
				'b9: {
					v74 = lda_u64(a0, v70);
					v76 = add_r(v60, mul_r(splat(8u32 as u32), v71));
					v79 = lda_u32(add64(v74, cat_w(v76, R([vdupq_n_u32(0); 1]))), v70);
					v81 = ceq_r(v79, splat(0u32 as u32));
					v82 = and_r(v70, v81);
					v83 = bsl_r(v82, splat(4294967295u32 as u32), v72);
					v84 = orr_r(v73, v82);
					v85 = bic_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						'b10: {
							v88 = sub_r(v79, splat(1u32 as u32));
							v89 = lda_u64(a0, v85);
							v93 = lda_u32(add64(v89, cat_w(add_r(v76, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v85);
							v94 = ceq_r(v93, v62);
							v96 = and_r(v94, cge_r(v88, v35));
							v98 = and_r(v96, clt_r(v88, v42));
							v99 = v98;
							v100 = and_r(v85, v99);
							v101 = any(&v100);
							if v101 {
								v110 = i1e481f0b6aca15e8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v100, a0, sub_r(v88, v35), a1);
								v111 = bsl_r(v100, v110, v98);
								v114 = v111;
								break 'b10;
							} else {
								v114 = v98;
								break 'b10;
							}
						}
						v115 = v114;
						v116 = and_r(v85, v115);
						v117 = bsl_r(v116, v88, v83);
						v118 = orr_r(v84, v116);
						(v104, v105) = (v118, v117);
						break 'b9;
					} else {
						(v104, v105) = (v84, v83);
						break 'b9;
					}
				}
				v106 = bic_r(v70, v104);
				v107 = any(&v106);
				if v107 {
					v122 = bsl_r(v106, and_r(add_r(v71, splat(1u32 as u32)), v48), v71);
					if v107 {
						(v70, v71, v72, v73) = (v106, v122, v105, v104);
						continue 'l3;
					} else {
						v68 = v105;
						break 'b4;
					}
				} else {
					v68 = v105;
					break 'b4;
				}
			}
		} else {
			v66 = icb4e47e16743d207(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v68 = v66;
			break 'b4;
		}
	}
	return v68;
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id68d83276d7ac1df(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = add_r(a1, splat(24u32 as u32));
			v17 = lda_u32(add64(a0, cat_w(v14, R([vdupq_n_u32(0); 1]))), v2);
			v19 = v17;
			v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
			v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
			v28 = lda_u32(add64(a0, cat_w(add_r(v23, splat(a2.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i93e654400e83ef09(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1, a2);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id69f7c9568c41b95(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `one_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a02d9d4e07add7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v14: bool;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v83: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v78: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v118: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v111: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v153: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v209: bool;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v211: R<1>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add64(a0, splat64(184u64 as u64));
			v30 = lda_u64(v29, v3);
			v32 = lda_u32(add64(v30, splat64(0u64 as u64)), v3);
			v33 = sub_r(v32, splat(1u32 as u32));
			v34 = lda_u64(a1, v3);
			v35 = add64(a1, splat64(36u64 as u64));
			v36 = lda_u32(v35, v3);
			v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
			v42 = add_r(a2, splat(1u32 as u32));
			v43 = lda_u64(v29, v3);
			v44 = i2cbe70177ce67d27(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v3, v43, v33);
			(v50, v51) = (v3, a2);
			'l3: loop {
				'b9: {
					v52 = any(&v50);
					if v52 {
						'b10: {
							v54 = cgt_r(v51, splat(0u32 as u32));
							v55 = v54;
							v56 = and_r(v50, v55);
							v57 = any(&v56);
							if v57 {
								v60 = lda_u64(a1, v56);
								v61 = lda_u32(v35, v56);
								v67 = lda_u32(add64(v60, cat_w(add_r(v61, mul_r(splat(4u32 as u32), sub_r(v51, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
								v68 = i4021680d546d3725(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v56, a0, v44, v33, v67, v41);
								v69 = bsl_r(v56, v68, v54);
								v72 = v69;
								break 'b10;
							} else {
								v72 = v54;
								break 'b10;
							}
						}
						v73 = v72;
						v74 = and_r(v50, v73);
						v75 = any(&v74);
						if v75 {
							v78 = bsl_r(v74, sub_r(v51, splat(1u32 as u32)), v51);
							(v50, v51) = (v74, v78);
							continue 'l3;
						} else {
							(v81, v82) = (v3, v42);
							break 'b9;
						}
					} else {
						(v81, v82) = (v3, v42);
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v83 = any(&v81);
						if v83 {
							'b18: {
								v85 = lda_u64(a1, v81);
								v87 = lda_u32(add64(v85, splat64(0u64 as u64)), v81);
								v88 = clt_r(v82, v87);
								v89 = v88;
								v90 = and_r(v81, v89);
								v91 = any(&v90);
								if v91 {
									v94 = lda_u64(a1, v90);
									v95 = lda_u32(v35, v90);
									v100 = lda_u32(add64(v94, cat_w(add_r(v95, mul_r(splat(4u32 as u32), v82)), R([vdupq_n_u32(0); 1]))), v90);
									v101 = i4021680d546d3725(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v90, a0, v44, v33, v100, v41);
									v102 = bsl_r(v90, v101, v88);
									v105 = v102;
									break 'b18;
								} else {
									v105 = v88;
									break 'b18;
								}
							}
							v106 = v105;
							v107 = and_r(v81, v106);
							v108 = any(&v107);
							if v108 {
								v111 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
								(v81, v82) = (v107, v111);
								continue 'l9;
							} else {
								(v114, v115, v116, v117) = (v3, v51, splat(if v14 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v114, v115, v116, v117) = (v3, v51, splat(if v14 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v118 = any(&v114);
							if v118 {
								v126 = clt_r(v115, v82);
								v127 = and_r(v114, v126);
								v128 = any(&v127);
								if v128 {
									v131 = cne_r(v115, a2);
									v132 = v131;
									v133 = and_r(v127, v132);
									v134 = lda_u64(a1, v133);
									v136 = lda_u32(add64(a1, splat64(40u64 as u64)), v133);
									v141 = lda_u32(add64(v134, cat_w(add_r(v136, mul_r(splat(4u32 as u32), v115)), R([vdupq_n_u32(0); 1]))), v133);
									v144 = and_r(v131, ceq_r(v141, splat(1u32 as u32)));
									v145 = and_r(v127, v144);
									v146 = bsl_r(v145, splat(if false { u32::MAX } else { 0 }), v116);
									v147 = orr_r(v117, v145);
									v148 = bic_r(v127, v147);
									v149 = any(&v148);
									if v149 {
										v153 = bsl_r(v148, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116, v117) = (v148, v153, v146, v147);
										continue 'l17;
									} else {
										(v120, v121) = (v147, v146);
										break 'b25;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b25;
								}
							} else {
								(v120, v121) = (v117, v116);
								break 'b25;
							}
						}
						v122 = bic_r(v3, v120);
						v123 = any(&v122);
						if v123 {
							'b32: {
								v156 = fla(cx.fp as u64 + 10496, 368);
								v157 = add64(a0, splat64(208u64 as u64));
								v158 = lda_u32(v157, v122);
								v160 = lda_u64(add64(a0, splat64(176u64 as u64)), v122);
								v161 = fla(cx.fp as u64 + 22272, 368);
								v162 = (l64(a0)[first(&v122)] as u64);
								v164 = eq64(a0, splat64(v162 as u64));
								v165 = bic_r(v122, v164);
								v166 = (l64(v160)[first(&v122)] as u64);
								v168 = eq64(v160, splat64(v166 as u64));
								v169 = bic_r(v122, v168);
								v170 = orr_r(v165, v169);
								v171 = any(&v170);
								if v171 {
									ie6fd60e9b3025879(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, a0, v158, v160, v41, v44, v33);
									v175 = fla(cx.fp as u64 + 66560, 368);
									cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v122, 368);
									break 'b32;
								} else {
									i9404bc44c2bf2504(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, v162, v158, v166, v41, v44, v33);
									v179 = fla(cx.fp as u64 + 66560, 368);
									cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v122, 368);
									break 'b32;
								}
							}
							cpy(at((cx.fp as u64 + 10496), iota(0), 368), at((cx.fp as u64 + 22272), iota(0), 368), &v122, 368);
							v183 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, v156);
							(v185, v186, v187, v188) = (v122, v183, v120, v121);
							'l33: loop {
								'b38: {
									v189 = any(&v185);
									if v189 {
										v197 = cne_r(v186, splat(4294967295u32 as u32));
										v198 = and_r(v185, v197);
										v199 = any(&v198);
										if v199 {
											v202 = lda_u32(v157, v198);
											v203 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v198, a0, v202, v186, v33);
											(v206, v207, v208) = (v198, v51, splat(if false { u32::MAX } else { 0 }));
											'l39: loop {
												'b44: {
													v209 = any(&v206);
													if v209 {
														v221 = clt_r(v207, v82);
														v224 = and_r(v221, ceq_r(v208, R([vdupq_n_u32(0); 1])));
														v225 = and_r(v206, v224);
														v226 = any(&v225);
														if v226 {
															'b49: {
																v229 = lda_u64(a1, v225);
																v231 = lda_u32(add64(a1, splat64(40u64 as u64)), v225);
																v232 = mul_r(splat(4u32 as u32), v207);
																v236 = lda_u32(add64(v229, cat_w(add_r(v231, v232), R([vdupq_n_u32(0); 1]))), v225);
																v237 = cne_r(v236, splat(1u32 as u32));
																v238 = v237;
																v239 = and_r(v225, v238);
																v240 = any(&v239);
																if v240 {
																	v243 = lda_u64(a1, v239);
																	v244 = lda_u32(v35, v239);
																	v248 = lda_u32(add64(v243, cat_w(add_r(v244, v232), R([vdupq_n_u32(0); 1]))), v239);
																	v249 = if04a51433163d3e6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v239, a0, v248, v33);
																	v251 = bsl_r(v239, eq64(v249, v203), v237);
																	v254 = v251;
																	break 'b49;
																} else {
																	v254 = v237;
																	break 'b49;
																}
															}
															v255 = bsl_r(v225, v254, v208);
															v256 = bic_r(v225, v187);
															v257 = any(&v256);
															if v257 {
																v260 = bsl_r(v256, add_r(v207, splat(1u32 as u32)), v207);
																(v206, v207, v208) = (v256, v260, v255);
																continue 'l39;
															} else {
																v211 = v255;
																break 'b44;
															}
														} else {
															v211 = v208;
															break 'b44;
														}
													} else {
														v211 = v208;
														break 'b44;
													}
												}
												v212 = bic_r(v198, v187);
												v214 = ceq_r(v211, R([vdupq_n_u32(0); 1]));
												v215 = and_r(v212, v214);
												v216 = bsl_r(v215, splat(if false { u32::MAX } else { 0 }), v188);
												v217 = orr_r(v187, v215);
												v218 = bic_r(v198, v217);
												v219 = any(&v218);
												if v219 {
													v263 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v218, v156);
													v264 = bsl_r(v218, v263, v186);
													(v185, v186, v187, v188) = (v218, v264, v217, v216);
													continue 'l33;
												} else {
													(v191, v192) = (v217, v216);
													break 'b38;
												}
											}
										} else {
											(v191, v192) = (v187, v188);
											break 'b38;
										}
									} else {
										(v191, v192) = (v187, v188);
										break 'b38;
									}
								}
								v193 = bic_r(v122, v191);
								v194 = bsl_r(v193, splat(if true { u32::MAX } else { 0 }), v192);
								v48 = v194;
								break 'b4;
							}
						} else {
							v48 = v121;
							break 'b4;
						}
					}
				}
			}
		} else {
			v46 = i61969a44938efac5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v48 = v46;
			break 'b4;
		}
	}
	return v48;
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a1981a3f0faec3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a1edff7883c34b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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


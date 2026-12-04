//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf58abce2fcccc4d(cx: Cx) {
	let mut v14: R<1>;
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
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v50: u64;
	let mut v57: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v106: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v110: u32;
	let mut v114: u64;
	let mut v117: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v136: u32;
	let mut v137: bool;
	let mut v151: R<1>;
	let mut v148: u32;
	let mut v149: bool;
	let mut v142: u32;
	let mut v143: bool;
	let mut v152: bool;
	let mut v160: R<1>;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v168: u32;
	let mut v162: i32;
	let mut v164: R<1>;
	let mut v195: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v206: u32;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: u32;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v314: u64;
	let mut v315: u32;
	let mut v316: R<1>;
	let mut v318: u64;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v323: u64;
	let mut v324: R<1>;
	let mut v325: u32;
	let mut v327: u64;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: i64;
	let mut v334: R<1>;
	let mut v293: bool;
	let mut v227: u32;
	let mut v234: u32;
	let mut v229: u32;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v282: u32;
	let mut v244: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v341: R<2>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v349: R<1>;
	let mut v363: u32;
	let mut v283: u32;
	let mut v249: bool;
	let mut v354: R<1>;
	let mut v364: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v357: u32;
	let mut v370: bool;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v373: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v277: R<1>;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v654: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v388: u32;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v636: u32;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v652: bool;
	let mut v655: R<1>;
	let mut v656: u64;
	let mut v710: bool;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: u32;
	let mut v674: R<1>;
	let mut v663: u32;
	let mut v668: u32;
	let mut v669: u64;
	let mut v670: R<1>;
	let mut v671: u32;
	let mut v672: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v406: R<2>;
	let mut v675: u32;
	let mut v683: u64;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v691: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v410: R<1>;
	let mut v411: u32;
	let mut v424: R<1>;
	let mut v452: R<2>;
	let mut v699: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<1>;
	let mut v432: u32;
	let mut v434: R<2>;
	let mut v455: R<1>;
	let mut v456: u32;
	let mut v469: R<1>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v702: u32;
	let mut v724: u32;
	let mut v728: R<1>;
	let mut v730: R<2>;
	let mut v731: u32;
	let mut v734: u64;
	let mut v735: u32;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v439: u32;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v600: u32;
	let mut v604: R<1>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v609: u64;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v748: R<1>;
	let mut v744: u32;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v764: R<1>;
	let mut v478: u32;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v617: R<2>;
	let mut v619: u64;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<1>;
	let mut v623: u32;
	let mut v624: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v628: u32;
	let mut v754: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v757: u32;
	let mut v514: R<1>;
	let mut v515: u32;
	let mut v528: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v579: u32;
	let mut v554: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v563: R<2>;
	let mut v567: u32;
	let mut v543: u32;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v570: u32;
	let mut v571: u32;
	let mut v574: u64;
	let mut v575: u32;
	let mut v577: u32;
	let mut v590: u32;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 1]);
		v15 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as u64);
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v48 = R([vdupq_n_u32(0); 1]);
		v49 = (cx.tg as u64 + 0);
		v50 = (cx.tg as u64 + 272);
		v57 = 0u32;
		v63 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v18 as u64)) as *const u32).read_unaligned();
		if ((v42 != 0)) {
			v69 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v73 = (((v42.wrapping_add((((v43 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v69 >= v73)) {
				return;
			} else {
				v78 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v83 = (((v42.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v78 >= v83)) {
					return;
				} else {
					v87 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v92 = (((v42.wrapping_add((((v43.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v87 >= v92)) {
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
	v97 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v98 = iota(cx.lid0);
	v99 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v100 = (cx.fp as u64 + 16896);
	v101 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v15, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41);
	v103 = (cx.fp as u64 + 61952);
	{ let f = [(v103 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v101 as u64) as *mut u8, 176); }
	{ let f = [(v101 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v100 as u64) as *mut u8, 176); }
	v106 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v20, v18, v97);
	if ((v106 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v110 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v20, v18, v106);
			v114 = v16.wrapping_add((((v106.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v117 = v17.wrapping_add(((v106.wrapping_mul(v65) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = v19.wrapping_add(v123);
			v125 = v20.wrapping_add(v123);
			v126 = v97.wrapping_sub(v110);
			v128 = ceq_r(v98, splat(0u32 as u32));
			v129 = any(&v128);
			if v129 {
				'b17: {
					v131 = v49.wrapping_add(0u64);
					v136 = (((v124.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v137 = (v126 >= v136);
					if v137 {
						v151 = splat(if v137 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v148 = (((v125.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v149 = (v148 != 0u32);
							if v149 {
								v160 = splat(if v149 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v156 = (((v125.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v158 = bsl_r(v128, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), splat(if v149 { u32::MAX } else { 0 }));
								v160 = v158;
								break 'b24;
							}
						}
						v162 = (words1(and_r(v160, splat(1)))[first(&v128)] as i32);
						v164 = bsl_r(v128, splat(if ((v162 != 0)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
						v151 = v164;
						break 'b17;
					}
				}
				'b26: {
					v152 = (words1(v151)[first(&v128)] != 0);
					if v152 {
						v168 = 1u32;
						break 'b26;
					} else {
						v168 = 0u32;
						break 'b26;
					}
				}
				(((v131 as u64)) as *mut u32).write_unaligned(v168);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v142 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v143 = (v142 != 0u32);
		if v143 {
			return;
		} else {
			v173 = (((v114.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v100, v173);
			v175 = (cx.fp as u64 + 45056);
			{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v175 as u64) as *mut u8, 176); }
			v177 = (((v117 as u64)) as *const u64).read_unaligned();
			v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(51712), ..cx }, v14, v175, ((v177 as u32)));
			v181 = (((v114.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v100, v181);
			v184 = (((v179.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v185 = (v184 as u32);
			v190 = (((v174.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
			(v192, v193) = (0u32, 4294967295u32);
			'l25: loop {
				v195 = ((v192 < v190));
				if v195 {
					'b33: {
						v197 = add_r(splat(v192 as u32), v98);
						v198 = clt_r(v197, splat(v190 as u32));
						v199 = v198;
						v200 = any(&v199);
						if v200 {
							v206 = 420u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32)));
							v210 = add_r(splat(v206 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v197), splat(0u32 as u32))));
							v213 = ld_u32((0u64.wrapping_add((v174 as u64))) as *const u8, ix_on(v199, v210), 1);
							v215 = bsl_r(v199, ceq_r(v213, splat(4294967295u32 as u32)), v198);
							v218 = v215;
							break 'b33;
						} else {
							v218 = v198;
							break 'b33;
						}
					}
					'b41: {
						v219 = v218;
						v220 = bic_r(v14, v219);
						v221 = bsl_r(v220, splat(4294967295u32 as u32), v197);
						v222 = and_r(v98, splat(15));
						v223 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
						v224 = v99.checked_div(16u32).unwrap_or(0);
						if ((v224 <= 1u32)) {
							v227 = { let v = words1(v221); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							v234 = v227;
							break 'b41;
						} else {
							'b48: {
								v229 = { let v = words1(v221); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v231 = ceq_r(v222, splat(0u32 as u32));
								v232 = any(&v231);
								if v232 {
									{ let i = words1(v223); stj_u32(v231, splat(v229 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v244 = fla(cx.fp as u64 + 47104, 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 47104)) as *mut u32).add(16 * r), v.0[r]); } }
							(v247, v248) = (v14, v222);
							'l52: loop {
								'b64: {
									v249 = any(&v247);
									if v249 {
										v256 = clt_r(v248, splat(v224 as u32));
										v257 = and_r(v247, v256);
										v258 = any(&v257);
										if v258 {
											v263 = add64(splat64(v49 as u64), mul64(cat_w(v248, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v264 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v257, v248), 4);
											v265 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
											v267 = clt_r(v264, v265);
											v268 = and_r(v257, v267);
											v269 = bic_r(v257, v267);
											v270 = ld_u32(base_on(&v268, 0u64.wrapping_add((v49 as u64))), ix_on(v268, v248), 4);
											v271 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v257, bsl_r(v269, v271, v270), |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v258 {
												v277 = bsl_r(v257, add_r(v248, splat(16u32 as u32)), v248);
												(v247, v248) = (v257, v277);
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
								v251 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
								v252 = { let v = words1(v251); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v234 = v252;
								break 'b41;
							}
						}
					}
					'b51: {
						if ((v234 < v193)) {
							v282 = v234;
							break 'b51;
						} else {
							v282 = v193;
							break 'b51;
						}
					}
					v283 = v192.wrapping_add(v99);
					(v192, v193) = (v283, v282);
					continue 'l25;
				} else {
					'b36: {
						if ((v193 != 4294967295u32)) {
							v286 = cne_r(v98, splat(0u32 as u32));
							v287 = bic_r(v14, v286);
							v288 = any(&v287);
							if v288 {
								v295 = fla(cx.fp as u64 + 38912, 4);
								{ let i = words1(iota(0)); stj_u32(v287, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 38912)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v297 = fla(cx.fp as u64 + 30720, 248);
								v298 = fla(cx.fp as u64 + 38656, 4);
								v299 = i24f266406c075c3c(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v287, splat64(v100 as u64), v114, v117, splat(v193 as u32), v297, v298);
								v300 = fla(cx.fp as u64 + 39424, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v287, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v287, 36);
								{ let i = words1(iota(0)); stj_u32(v287, splat(0u32 as u32), |j| (((cx.fp as u64 + 39424)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v304 = fla(cx.fp as u64 + 39460, 152);
								zro(at((cx.fp as u64 + 39460), iota(0), 152), &v287, 36);
								{ let i = words1(iota(0)); stj_u32(v287, splat(0u32 as u32), |j| (((cx.fp as u64 + 39460)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v307 = fla(cx.fp as u64 + 39496, 152);
								zro(at((cx.fp as u64 + 39496), iota(0), 152), &v287, 72);
								{ let i = words1(iota(0)); stj_u64(v287, splat64(0u64 as u64), |j| (((cx.fp as u64 + 39496)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v310 = fla(cx.fp as u64 + 39568, 152);
								{ let i = words1(iota(0)); stj_u8(v287, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 39568)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v312 = fla(cx.fp as u64 + 39572, 152);
								{ let i = words1(iota(0)); stj_u32(v287, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 39572)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v314 = v174.wrapping_add(328u64);
								v315 = (words1(v299)[first(&v287)] as u32);
								v316 = ie730a2ffedcaa2f9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v287, v297, v300, splat(v315 as u32), v295);
								(((v314 as u64)) as *mut u32).write_unaligned((words1(v316)[last(&v287)] as u32));
								v318 = v174.wrapping_add(320u64);
								v319 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38912)) as *const u32).add(16 * r))));
								v320 = (((cx.fp as u64 + 38912).wrapping_add(first(&v287) as u64 * 4)) as *const u32).read_unaligned();
								(((v318 as u64)) as *mut u64).write_unaligned(((v320 as u64)));
								v323 = v174.wrapping_add(332u64);
								v324 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38656)) as *const u32).add(16 * r))));
								v325 = (((cx.fp as u64 + 38656).wrapping_add(first(&v287) as u64 * 4)) as *const u32).read_unaligned();
								(((v323 as u64)) as *mut u32).write_unaligned(v325);
								v327 = v174.wrapping_add(344u64);
								v328 = fla(cx.fp as u64 + 30888, 248);
								v329 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 248);
								v330 = (((cx.fp as u64 + 30888).wrapping_add(first(&v287) as u64 * 248)) as *const i64).read_unaligned();
								(((v327 as u64)) as *mut i64).write_unaligned(v330);
								(((v125.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v334 = orr_r(v286, v287);
								(v291, v292) = (v48, v334);
								break 'b36;
							} else {
								(v291, v292) = (v287, v286);
								break 'b36;
							}
						} else {
							(v291, v292) = (v14, v48);
							break 'b36;
						}
					}
					v293 = any(&v291);
					if v293 {
						'b50: {
							if v293 {
								(v339, v340) = (v291, splat(0u32 as u32));
								'l49: loop {
									v341 = fla(cx.fp as u64 + 30720, 36);
									sta_u32(add64(v341, mul64(cat_w(v340, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v339, splat(0u32 as u32));
									v346 = bic_r(v339, v292);
									v347 = any(&v346);
									if v347 {
										v354 = bsl_r(v346, add_r(v340, splat(1u32 as u32)), v340);
										if v347 {
											v357 = (words1(v354)[first(&v346)] as u32);
											if ((v357 < 9u32)) {
												(v339, v340) = (v346, v354);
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
						v349 = bic_r(v291, v292);
						v363 = 0u32;
						'l55: loop {
							'b69: {
								v364 = any(&v349);
								if v364 {
									v370 = ((v363 < v190));
									if v370 {
										'b77: {
											v373 = add_r(splat(v363 as u32), v98);
											if v364 {
												v376 = 0u32;
												'l76: loop {
													'b88: {
														v378 = clt_r(v373, splat(v190 as u32));
														v379 = and_r(v349, v378);
														v380 = bic_r(v349, v378);
														v381 = any(&v379);
														if v381 {
															v388 = 420u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32)));
															v392 = add_r(splat(v388 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v373), splat(v376 as u32))));
															v395 = ld_u32((0u64.wrapping_add((v174 as u64))) as *const u8, ix_on(v379, v392), 1);
															v398 = v395;
															break 'b88;
														} else {
															v398 = splat(v57 as u32);
															break 'b88;
														}
													}
													'b110: {
														v399 = bsl_r(v380, splat(0u32 as u32), v398);
														v400 = fla(cx.fp as u64 + 33024, 8);
														v401 = and_r(v98, splat(15));
														v402 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
														v403 = v99.checked_div(16u32).unwrap_or(0);
														if ((v403 <= 1u32)) {
															'b107: {
																v406 = fla(cx.fp as u64 + 47104, 4);
																{ let i = words1(iota(0)); stj_u32(v349, splat(0u32 as u32), |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v364 {
																	(v410, v411) = (v399, 1u32);
																	'l106: loop {
																		v412 = { let v = words1(v410); let l = words1(splat(v411 as u32)); let b = bits(&v349); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v413 = iota(cx.lid0 % 32);
																		v415 = cge_r(v413, splat(v411 as u32));
																		v416 = bic_r(v349, v415);
																		v417 = bsl_r(v416, v410, v412);
																		v419 = cge_r(v401, splat(v411 as u32));
																		v420 = and_r(v349, v419);
																		v422 = bsl_r(v420, add_r(v410, v417), v410);
																		if v364 {
																			v439 = v411.wrapping_shl(1u32 as u32);
																			if v364 {
																				if ((v439 < 16u32)) {
																					(v410, v411) = (v422, v439);
																					continue 'l106;
																				} else {
																					v424 = v422;
																					break 'b107;
																				}
																			} else {
																				v424 = v422;
																				break 'b107;
																			}
																		} else {
																			v424 = v422;
																			break 'b107;
																		}
																	}
																} else {
																	v424 = v399;
																	break 'b107;
																}
															}
															v425 = { let v = words1(v424); let l = words1(splat(15u32 as u32)); let b = bits(&v349); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stj_u32(v349, v425, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v427 = fla(cx.fp as u64 + 46848, 8);
															{ let i = words1(iota(0)); stj_u32(v349, sub_r(v424, v399), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v430 = fla(cx.fp as u64 + 46852, 8);
															v431 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
															v432 = (((cx.fp as u64 + 47104).wrapping_add(first(&v349) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stj_u32(v349, splat(v432 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v434 = fla(cx.fp as u64 + 48128, 8);
															cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v349, 8);
															break 'b110;
														} else {
															if v364 {
																'b118: {
																	v452 = fla(cx.fp as u64 + 47104, 4);
																	if v364 {
																		(v455, v456) = (v399, 1u32);
																		'l117: loop {
																			v457 = { let v = words1(v455); let l = words1(splat(v456 as u32)); let b = bits(&v349); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																			v458 = iota(cx.lid0 % 32);
																			v460 = cge_r(v458, splat(v456 as u32));
																			v461 = bic_r(v349, v460);
																			v462 = bsl_r(v461, v455, v457);
																			v464 = cge_r(v401, splat(v456 as u32));
																			v465 = and_r(v349, v464);
																			v467 = bsl_r(v465, add_r(v455, v462), v455);
																			if v364 {
																				v478 = v456.wrapping_shl(1u32 as u32);
																				if v364 {
																					if ((v478 < 16u32)) {
																						(v455, v456) = (v467, v478);
																						continue 'l117;
																					} else {
																						v469 = v467;
																						break 'b118;
																					}
																				} else {
																					v469 = v467;
																					break 'b118;
																				}
																			} else {
																				v469 = v467;
																				break 'b118;
																			}
																		}
																	} else {
																		v469 = v399;
																		break 'b118;
																	}
																}
																'b139: {
																	{ let i = words1(iota(0)); stj_u32(v349, v469, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v472 = ceq_r(v401, splat(15u32 as u32));
																	v473 = and_r(v349, v472);
																	v474 = any(&v473);
																	if v474 {
																		v488 = add64(splat64(v49 as u64), mul64(cat_w(v402, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v489 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
																		{ let i = words1(v402); stj_u32(v473, v489, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v403 <= 16u32)) {
																		'b161: {
																			v497 = clt_r(v401, splat(v403 as u32));
																			v498 = and_r(v349, v497);
																			v499 = bic_r(v349, v497);
																			v503 = ld_u32(base_on(&v498, 0u64.wrapping_add((v49 as u64))), ix_on(v498, v401), 4);
																			v504 = bsl_r(v499, splat(0u32 as u32), v503);
																			if v364 {
																				(v514, v515) = (v504, 1u32);
																				'l160: loop {
																					v516 = { let v = words1(v514); let l = words1(splat(v515 as u32)); let b = bits(&v349); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v517 = iota(cx.lid0 % 32);
																					v519 = cge_r(v517, splat(v515 as u32));
																					v520 = bic_r(v349, v519);
																					v521 = bsl_r(v520, v514, v516);
																					v523 = cge_r(v401, splat(v515 as u32));
																					v524 = and_r(v349, v523);
																					v526 = bsl_r(v524, add_r(v514, v521), v514);
																					if v364 {
																						v543 = v515.wrapping_shl(1u32 as u32);
																						if v364 {
																							if ((v543 < 16u32)) {
																								(v514, v515) = (v526, v543);
																								continue 'l160;
																							} else {
																								v528 = v526;
																								break 'b161;
																							}
																						} else {
																							v528 = v526;
																							break 'b161;
																						}
																					} else {
																						v528 = v526;
																						break 'b161;
																					}
																				}
																			} else {
																				v528 = v504;
																				break 'b161;
																			}
																		}
																		v529 = fla(cx.fp as u64 + 46848, 8);
																		v530 = sub_r(v528, v504);
																		v532 = { let v = words1(v530); let l = words1(and_r(v402, splat(15u32 as u32))); let b = bits(&v349); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v533 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v349, sub_r(add_r(v532, v533), v399), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v537 = fla(cx.fp as u64 + 46852, 8);
																		v538 = { let v = words1(v528); let l = words1(splat(15u32 as u32)); let b = bits(&v349); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		{ let i = words1(iota(0)); stj_u32(v349, v538, |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		break 'b167;
																	} else {
																		'b164: {
																			v506 = and_r(v349, v128);
																			v507 = any(&v506);
																			if v507 {
																				'b170: {
																					if v507 {
																						if ((0u32 < v403)) {
																							(v570, v571) = (0u32, 0u32);
																							'l173: loop {
																								v574 = v49.wrapping_add((((v570 as u64)).wrapping_mul(4u64)));
																								v575 = (((v574 as u64)) as *const u32).read_unaligned();
																								(((v574 as u64)) as *mut u32).write_unaligned(v571);
																								v577 = v571.wrapping_add(v575);
																								if v507 {
																									v590 = v570.wrapping_add(1u32);
																									if v507 {
																										if ((v590 < v403)) {
																											(v570, v571) = (v590, v577);
																											continue 'l173;
																										} else {
																											v579 = v577;
																											break 'b170;
																										}
																									} else {
																										v579 = v577;
																										break 'b170;
																									}
																								} else {
																									v579 = v577;
																									break 'b170;
																								}
																							}
																						} else {
																							v579 = 0u32;
																							break 'b170;
																						}
																					} else {
																						v579 = 0u32;
																						break 'b170;
																					}
																				}
																				(((v49.wrapping_add((((v403 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v579);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v554 = fla(cx.fp as u64 + 46848, 8);
																		v558 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v349, v402), 4);
																		v559 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v349, sub_r(add_r(v558, v559), v399), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v563 = fla(cx.fp as u64 + 46852, 8);
																		v567 = (((v49.wrapping_add((((v403 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stj_u32(v349, splat(v567 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		break 'b167;
																	}
																}
																v510 = fla(cx.fp as u64 + 46848, 8);
																v511 = fla(cx.fp as u64 + 48128, 8);
																cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v349, 8);
																break 'b110;
															} else {
																break 'b110;
															}
														}
													}
													'b133: {
														v447 = fla(cx.fp as u64 + 48128, 8);
														v448 = fla(cx.fp as u64 + 33280, 8);
														cpy(at((cx.fp as u64 + 33280), iota(0), 8), at((cx.fp as u64 + 48128), iota(0), 8), &v349, 8);
														cpy(at((cx.fp as u64 + 33024), iota(0), 8), at((cx.fp as u64 + 33280), iota(0), 8), &v349, 8);
														if v381 {
															v600 = 420u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32)));
															v604 = add_r(splat(v600 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v373), splat(v376 as u32))));
															v606 = add64(splat64(v174 as u64), cat_w(v604, R([vdupq_n_u32(0); 1])));
															v607 = fla(cx.fp as u64 + 30720, 36);
															v609 = ((v376 as u64)).wrapping_mul(4u64);
															v611 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v609 as u64))) as *const u8, iota(0), 36);
															v612 = ld_u32(((cx.fp as u64 + 33024)) as *const u8, iota(0), 8);
															{ let i = words1(v604); stj_u32(v379, add_r(v611, v612), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b133;
														} else {
															break 'b133;
														}
													}
													v617 = fla(cx.fp as u64 + 30720, 36);
													v619 = ((v376 as u64)).wrapping_mul(4u64);
													v620 = add64(v617, splat64(v619 as u64));
													v621 = fla(cx.fp as u64 + 33028, 8);
													v622 = ld_u32(((cx.fp as u64 + 33028)) as *const u8, iota(0), 8);
													v623 = (((cx.fp as u64 + 33028).wrapping_add(first(&v349) as u64 * 8)) as *const u32).read_unaligned();
													v624 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v619 as u64))) as *const u8, iota(0), 36);
													{ let i = words1(iota(0)); stj_u32(v349, add_r(v624, splat(v623 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v619 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
													if v364 {
														v628 = v376.wrapping_add(1u32);
														if v364 {
															if ((v628 < 9u32)) {
																v376 = v628;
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
										if v364 {
											v636 = v363.wrapping_add(v99);
											v363 = v636;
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
								v366 = and_r(v349, v128);
								v367 = any(&v366);
								if v367 {
									'b86: {
										if v367 {
											(v643, v644, v645) = (v366, splat(0u32 as u32), splat(0u32 as u32));
											'l85: loop {
												'b95: {
													v646 = fla(cx.fp as u64 + 30720, 36);
													v649 = add64(v646, mul64(cat_w(v644, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v650 = lda_u32(v649, v643);
													v652 = (words1(ceq_r(v650, splat(0u32 as u32)))[first(&v643)] != 0);
													if v652 {
														v674 = splat(0u32 as u32);
														break 'b95;
													} else {
														v663 = (words1(v644)[first(&v643)] as u32);
														v668 = (((base_on(&v643, (v114.wrapping_add((((4u32.wrapping_add(v663) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v669 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v643, v100, v668);
														v670 = lda_u32(v649, v643);
														v671 = (words1(v670)[first(&v643)] as u32);
														v672 = ic7b95621d69f7e22(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v643, splat64(v669 as u64), v671);
														v674 = v672;
														break 'b95;
													}
												}
												v675 = (words1(v644)[first(&v643)] as u32);
												if any(&v643) { (((v50.wrapping_add((((v675 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words1(v674)[last(&v643)] as u32)); }
												v683 = v174.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v675)) as u64)));
												v685 = ceq_r(v674, splat(4294967295u32 as u32));
												v686 = bic_r(v643, v685);
												v687 = lda_u32(v649, v686);
												if any(&v643) { (((v683 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v686, add_r(v674, v687), splat(4294967295u32 as u32)))[last(&v643)] as u32)); }
												v691 = lda_u32(v649, v686);
												v694 = bsl_r(v643, add_r(v645, bsl_r(v686, v691, splat(0u32 as u32))), v645);
												v695 = bic_r(v643, v292);
												v696 = any(&v695);
												if v696 {
													v699 = bsl_r(v695, add_r(v644, splat(1u32 as u32)), v644);
													if v696 {
														v702 = (words1(v699)[first(&v695)] as u32);
														if ((v702 < 9u32)) {
															(v643, v644, v645) = (v695, v699, v694);
															continue 'l85;
														} else {
															v654 = v694;
															break 'b86;
														}
													} else {
														v654 = v694;
														break 'b86;
													}
												} else {
													v654 = v694;
													break 'b86;
												}
											}
										} else {
											v654 = splat(0u32 as u32);
											break 'b86;
										}
									}
									v655 = bic_r(v366, v292);
									v656 = v174.wrapping_add(336u64);
									if any(&v655) { (((v656 as u64)) as *mut u64).write_unaligned((l64(cat_w(v654, R([vdupq_n_u32(0); 1])))[last(&v655)] as u64)); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							(v708, v709) = (v349, v98);
							'l87: loop {
								v710 = any(&v708);
								if v710 {
									v713 = clt_r(v709, splat(v190 as u32));
									v714 = and_r(v708, v713);
									v715 = any(&v714);
									if v715 {
										'b114: {
											if v715 {
												(v720, v721) = (v714, splat(0u32 as u32));
												'l113: loop {
													'b134: {
														v724 = 420u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32)));
														v728 = add_r(splat(v724 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v709), v721)));
														v730 = add64(splat64(v174 as u64), cat_w(v728, R([vdupq_n_u32(0); 1])));
														v731 = (words1(v721)[first(&v720)] as u32);
														v734 = v50.wrapping_add((((v731 as u64)).wrapping_mul(4u64)));
														v735 = (((base_on(&v720, (v734 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v735 == 4294967295u32)) {
															v748 = splat(4294967295u32 as u32);
															break 'b134;
														} else {
															v744 = (((base_on(&v720, (v734 as u64)) as u64)) as *const u32).read_unaligned();
															v745 = ld_u32(base_on(&v720, 0u64.wrapping_add((v174 as u64))), ix_on(v720, v728), 1);
															v746 = add_r(splat(v744 as u32), v745);
															v748 = v746;
															break 'b134;
														}
													}
													{ let i = words1(v728); stj_u32(v720, v748, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v750 = bic_r(v720, v292);
													v751 = any(&v750);
													if v751 {
														v754 = bsl_r(v750, add_r(v721, splat(1u32 as u32)), v721);
														if v751 {
															v757 = (words1(v754)[first(&v750)] as u32);
															if ((v757 < 9u32)) {
																(v720, v721) = (v750, v754);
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
										v738 = bic_r(v714, v292);
										v739 = any(&v738);
										if v739 {
											v764 = bsl_r(v738, add_r(v709, splat(v99 as u32)), v709);
											(v708, v709) = (v738, v764);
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

/// `pl_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf6231ef3ef9fbc9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v2: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v60: u32;
	let mut v64: R<2>;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v88: R<1>;
	let mut v99: bool;
	let mut v101: u32;
	v2 = k;
	v23 = (l64(a0)[first(&v2)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v2, v25);
	v27 = any(&v26);
	if v27 {
		sta_u64(add64(a0, cat_w(add_r(a1, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
		sta_u64(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
		sta_u64(add64(a0, cat_w(add_r(a1, splat(408u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
		sta_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		sta_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		sta_u32(add64(a0, cat_w(add_r(a1, splat(416u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		sta_u32(add64(a0, cat_w(add_r(a1, splat(420u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		v60 = 0u32;
		'l3: loop {
			v64 = add64(a0, cat_w(add_r(add_r(a1, splat(24u32 as u32)), splat(v60 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u8(v64, v2, splat(((v60 as u8)) as u32));
			sta_u8(add64(a0, cat_w(add_r(add_r(a1, splat(88u32 as u32)), splat(v60 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u8 as u32));
			v72 = add_r(a1, splat(152u32 as u32));
			v73 = 4u32.wrapping_mul(v60);
			sta_u32(add64(a0, cat_w(add_r(v72, splat(v73 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
			sta_u32(add64(a0, cat_w(add_r(add_r(a1, splat(424u32 as u32)), splat(v73 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
			sta_u32(add64(a0, cat_w(add_r(add_r(a1, splat(680u32 as u32)), splat(v73 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
			v88 = add_r(a1, splat(936u32 as u32));
			sta_u64(add64(a0, cat_w(add_r(v88, splat(8u32.wrapping_mul(v60) as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
			sta_u32(add64(a0, cat_w(add_r(add_r(a1, splat(1448u32 as u32)), splat(v73 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(4294967295u32 as u32));
			v99 = any(&v2);
			if v99 {
				v101 = v60.wrapping_add(1u32);
				if v99 {
					if ((v101 < 64u32)) {
						v60 = v101;
						continue 'l3;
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
		i2cdb5af35c9e1034(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, a1);
		return ;
	}
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf7fb655ab208ab8(cx: Cx) {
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
	i77675234299c1d51(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfa45af4d1d4770f(cx: Cx) {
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
	i854b6550eb610b64(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfda3fd9cd8cfe9f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b5: {
		v2 = k;
		v6 = (l64(a0)[first(&v2)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v2, v8);
		v10 = (l64(a1)[first(&v2)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i8c16680285e2643e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a1, a2);
			v18 = lda_u64(a1, v2);
			v20 = lda_u32(add64(v18, splat64(424u64 as u64)), v2);
			v22 = ne64(v17, cat_w(v20, R([vdupq_n_u32(0); 1])));
			v23 = v22;
			v24 = and_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				v31 = lda_u64(a1, v24);
				v33 = lda_u32(add64(v31, splat64(420u64 as u64)), v24);
				v36 = bsl_r(v24, ne64(v17, cat_w(v33, R([vdupq_n_u32(0); 1]))), v22);
				v29 = v36;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = i35fd4b14a465bd68(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v6, v10, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic001057aa562fc5a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v91: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 1]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						}
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i8de4ce011f2a9a5b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i8fe7637f231bb536(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 1]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 1]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = i8de4ce011f2a9a5b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i8fe7637f231bb536(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = icc4a5fbeeda64121(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `wave_semi_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0462be5c3c540a0(cx: Cx) {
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
	i3dd64bde7d113219(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic09ab5c86bfe1315(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v66: R<1>;
	'b4: {
		v2 = k;
		v15 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v16 = add_r(v15, splat(4u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v16), 1);
		v20 = add_r(v15, splat(8u32 as u32));
		v21 = add_r(v20, splat(0u32 as u32));
		v24 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v21), 1);
		v26 = i2bf3038d91243947(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v24);
		v28 = cgt_r(v19, splat(1u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			(v38, v39, v40) = (v29, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v41 = any(&v38);
					if v41 {
						v49 = clt_r(v39, v19);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							v54 = add_r(v20, v39);
							v57 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v50, v54), 1);
							v59 = i2bf3038d91243947(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, a0, a3, v57);
							v61 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, 0u64, 0u32, v40, v59);
							v62 = bsl_w(v50, v61, v40);
							if v51 {
								v66 = bsl_r(v50, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40) = (v50, v66, v62);
								continue 'l3;
							} else {
								v43 = v62;
								break 'b9;
							}
						} else {
							v43 = v40;
							break 'b9;
						}
					} else {
						v43 = v40;
						break 'b9;
					}
				}
				v44 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v29, 0u64, 0u32, v43, 24301u64);
				v46 = bsl_w(v29, v44, v26);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = v26;
			break 'b4;
		}
	}
	v36 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v34);
	return v36;
}

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic09cf7dd0b444d32(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic18e96fb0b877668(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v36: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
			v22 = add_r(v21, splat(112u32 as u32));
			v25 = cat_w(and_r(v22, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v28 = lda_u32(add64(a0, cat_w(v22, R([vdupq_n_u32(0); 1]))), v2);
			v32 = lo::<1, 2>(add64(v25, mul64(sx64(v28), splat64((8i64 as i64) as u64))));
			v34 = add_r(v32, mul_r(a2, splat(120u32 as u32)));
			v38 = v34;
			break 'b3;
		} else {
			v36 = i021c0209f99900d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1966bf68aac5a23(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i18bf3199e3bc03f9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i08c537deb3d1bd5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1ab0a8d0e7f446d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v145 = ia7ddac99170739d8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_runs_cap`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d2aee8a5db0905(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = i73416d4a4770efb4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `wv_below`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d647d3b9caef6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: i64;
	'b3: {
		v1 = k;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v20 = cne_r(a3, splat(4294967295u32 as u32));
		v21 = v20;
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = a0.wrapping_add(208u64);
			v26 = fla(cx.fp as u64 + 10240, 48);
			cpy(at((cx.fp as u64 + 10240), iota(0), 48), [(v25 as u64); 16], &v22, 48);
			v28 = fla(cx.fp as u64 + 10284, 48);
			v29 = ld_u32(((cx.fp as u64 + 10284)) as *const u8, iota(0), 48);
			v30 = ceq_r(v29, splat(4u32 as u32));
			v31 = v30;
			v32 = and_r(v22, v31);
			v33 = fla(cx.fp as u64 + 10276, 48);
			v34 = ld_u32(((cx.fp as u64 + 10276)) as *const u8, iota(0), 48);
			v37 = bsl_r(v22, and_r(v30, ceq_r(v34, splat(1u32 as u32))), v20);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v20;
			break 'b3;
		}
	}
	v41 = v40;
	v42 = and_r(v1, v41);
	v43 = any(&v42);
	if v43 {
		v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32))));
		v51 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v42, v48), 1);
		v52 = sub_r(v51, splat(1u32 as u32));
		v54 = ((v19 as i64)).wrapping_add((1i64 as i64));
		(((a1.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned((words1(v52)[last(&v42)] as u32));
		(((a1.wrapping_add(360u64) as u64)) as *mut i64).write_unaligned(v54);
		return ;
	} else {
		return ;
	}
}

/// `wv_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic23145bc93a8669e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v37: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	v1 = k;
	v17 = R([vdupq_n_u32(0); 1]);
	v21 = 0u32;
	v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v24 = v23.wrapping_sub(1u32);
	v25 = ieeec7fafc57227f3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, splat(v24 as u32));
	(v28, v29, v30, v31, v32) = (v1, splat(0u32 as u32), v26, splat(v21 as u32), v17);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(v29, splat(v24 as u32));
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
						v52 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v42, v49), 1);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = i0cea95ab0770810d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v58, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v81 = bsl_r(v77, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31, v32) = (v77, v81, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic242d795c6467f29(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v83: bool;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v85: R<1>;
	let mut v67: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v209: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v215: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v242: R<1>;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (l64(a0)[first(&v3)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				if ((0u32 < a1)) {
					v32 = 0u32;
					'l6: loop {
						'b11: {
							v33 = fla(cx.fp as u64 + 18944, 8);
							v34 = (v32 as u64);
							v36 = add64(a0, splat64(v34.wrapping_mul(80u64) as u64));
							v37 = fla(cx.fp as u64 + 19200, 8);
							v38 = (l64(v36)[first(&v3)] as u64);
							v40 = eq64(v36, splat64(v38 as u64));
							v41 = bic_r(v3, v40);
							v42 = any(&v41);
							if v42 {
								i3a7f1d668744cf65(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v36, a2);
								v47 = fla(cx.fp as u64 + 23552, 8);
								cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
								break 'b11;
							} else {
								i021bea9f54707b6d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v38, a2);
								v51 = fla(cx.fp as u64 + 23552, 8);
								cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
								break 'b11;
							}
						}
						cpy(at((cx.fp as u64 + 18944), iota(0), 8), at((cx.fp as u64 + 19200), iota(0), 8), &v3, 8);
						v55 = fla(cx.fp as u64 + 1536, 260);
						v56 = v34.wrapping_mul(4u64);
						v57 = add64(v55, splat64(v56 as u64));
						v58 = ld_u32(((cx.fp as u64 + 18944)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v58, |j| (((cx.fp as u64 + 1536).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v60 = fla(cx.fp as u64 + 9984, 260);
						v61 = add64(v60, splat64(v56 as u64));
						v62 = fla(cx.fp as u64 + 18948, 8);
						v63 = ld_u32(((cx.fp as u64 + 18948)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v63, |j| (((cx.fp as u64 + 9984).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v65 = any(&v3);
						if v65 {
							v67 = v32.wrapping_add(1u32);
							if v65 {
								if ((v67 < a1)) {
									v32 = v67;
									continue 'l6;
								} else {
									(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
									break 'b7;
								}
							} else {
								(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
								break 'b7;
							}
						} else {
							(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
							break 'b7;
						}
					}
				} else {
					(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
					break 'b7;
				}
			}
			'l7: loop {
				(v80, v81, v82) = (v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l10: loop {
					'b18: {
						v83 = any(&v80);
						if v83 {
							v96 = clt_r(v81, splat(a1 as u32));
							v97 = and_r(v80, v96);
							v98 = any(&v97);
							if v98 {
								'b29: {
									v101 = fla(cx.fp as u64 + 1536, 260);
									v102 = cat_w(v81, R([vdupq_n_u32(0); 1]));
									v103 = mul64(v102, splat64(4u64 as u64));
									v104 = add64(v101, v103);
									v105 = lda_u32(v104, v97);
									v106 = fla(cx.fp as u64 + 9984, 260);
									v108 = lda_u32(add64(v106, v103), v97);
									v109 = clt_r(v105, v108);
									v110 = v109;
									v111 = and_r(v97, v110);
									v112 = any(&v111);
									if v112 {
										'b33: {
											v115 = ceq_r(v82, splat(4294967295u32 as u32));
											v116 = v115;
											v117 = bic_r(v111, v116);
											v118 = any(&v117);
											if v118 {
												v129 = add64(a0, mul64(v102, splat64(80u64 as u64)));
												v130 = lda_u32(v104, v117);
												v131 = cat_w(v82, R([vdupq_n_u32(0); 1]));
												v133 = add64(a0, mul64(v131, splat64(80u64 as u64)));
												v136 = lda_u32(add64(v101, mul64(v131, splat64(4u64 as u64))), v117);
												v137 = icd7a167b8f94d984(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v117, v129, v130, v133, v136);
												v138 = bsl_r(v117, v137, v115);
												v141 = v138;
												break 'b33;
											} else {
												v141 = v115;
												break 'b33;
											}
										}
										v142 = bsl_r(v111, v141, v109);
										v121 = v142;
										break 'b29;
									} else {
										v121 = v109;
										break 'b29;
									}
								}
								v122 = v121;
								v123 = and_r(v97, v122);
								v124 = bsl_r(v123, v81, v82);
								v125 = bic_r(v97, v76);
								v126 = any(&v125);
								if v126 {
									v145 = bsl_r(v125, add_r(v81, splat(1u32 as u32)), v81);
									(v80, v81, v82) = (v125, v145, v124);
									continue 'l10;
								} else {
									v85 = v124;
									break 'b18;
								}
							} else {
								v85 = v82;
								break 'b18;
							}
						} else {
							v85 = v82;
							break 'b18;
						}
					}
					'b32: {
						v86 = bic_r(v75, v76);
						v88 = ceq_r(v85, splat(4294967295u32 as u32));
						v89 = and_r(v86, v88);
						v90 = bsl_r(v89, v77, v78);
						v91 = orr_r(v76, v89);
						v92 = bic_r(v86, v91);
						v93 = any(&v92);
						if v93 {
							'b38: {
								v148 = fla(cx.fp as u64 + 1536, 260);
								v149 = cat_w(v85, R([vdupq_n_u32(0); 1]));
								v151 = add64(v148, mul64(v149, splat64(4u64 as u64)));
								v152 = lda_u32(v151, v92);
								sta_u32(v151, v92, add_r(v152, splat(1u32 as u32)));
								v156 = add64(a0, mul64(v149, splat64(80u64 as u64)));
								v158 = cne_r(lda_u8(add64(v156, splat64(64u64 as u64)), v92), R([vdupq_n_u32(0); 1]));
								v159 = v158;
								v160 = and_r(v92, v159);
								v161 = any(&v160);
								if v161 {
									'b41: {
										v168 = fla(cx.fp as u64 + 19968, 80);
										cpy(at((cx.fp as u64 + 19968), iota(0), 80), l64(v156), &v160, 80);
										v170 = fla(cx.fp as u64 + 20028, 80);
										v171 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
										v173 = ceq_r(v171, splat(4294967295u32 as u32));
										v174 = bic_r(v160, v173);
										v175 = any(&v174);
										if v175 {
											v185 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
											v186 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v174, v168, v152, v185);
											v187 = bsl_w(v174, v186, splat64((0i64 as i64) as u64));
											v190 = v187;
											break 'b41;
										} else {
											v190 = splat64((0i64 as i64) as u64);
											break 'b41;
										}
									}
									v192 = bsl_r(v160, ne64(v190, a2), v158);
									v178 = v192;
									break 'b38;
								} else {
									v178 = v158;
									break 'b38;
								}
							}
							v179 = v178;
							v180 = and_r(v92, v179);
							v181 = bic_r(v92, v180);
							v182 = bic_r(v181, v91);
							v183 = any(&v182);
							if v183 {
								v194 = i06e69637c7ecef27(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v182, a0, v85, a2, v152);
								v195 = v194;
								v196 = and_r(v182, v195);
								v197 = orr_r(v180, v196);
								v198 = bic_r(v182, v197);
								v199 = bic_r(v198, v91);
								v200 = any(&v199);
								if v200 {
									'b49: {
										if ((a3 != 0u64)) {
											(v211, v212) = (v199, splat(0u32 as u32));
											'l48: loop {
												'b54: {
													v213 = any(&v211);
													if v213 {
														v227 = lda_u32(add64(v156, splat64(56u64 as u64)), v211);
														v229 = clt_r(v212, v227);
														v230 = and_r(v211, v229);
														v231 = any(&v230);
														if v231 {
															v234 = add_r(a4, v77);
															v235 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v156, v152, v212);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, splat64(a3 as u64), v234, v212, v235);
															v237 = bic_r(v230, v91);
															v238 = any(&v237);
															if v238 {
																v242 = bsl_r(v237, add_r(v212, splat(1u32 as u32)), v212);
																(v211, v212) = (v237, v242);
																continue 'l48;
															} else {
																break 'b54;
															}
														} else {
															break 'b54;
														}
													} else {
														break 'b54;
													}
												}
												v215 = add_r(a4, v77);
												v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
												v218 = mul_r(splat(4u32 as u32), v215);
												{ let i = words1(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, splat64(a3 as u64), v215, splat(a5 as u32));
												break 'b49;
											}
										} else {
											break 'b49;
										}
									}
									v209 = bsl_r(v199, add_r(v77, splat(1u32 as u32)), v77);
									v164 = v209;
									break 'b32;
								} else {
									v164 = v77;
									break 'b32;
								}
							} else {
								v164 = v77;
								break 'b32;
							}
						} else {
							v164 = v77;
							break 'b32;
						}
					}
					v165 = bic_r(v75, v91);
					v166 = any(&v165);
					if v166 {
						(v75, v76, v77, v78) = (v165, v91, v164, v90);
						continue 'l7;
					} else {
						v30 = v90;
						break 'b5;
					}
				}
			}
		} else {
			v28 = i2019e4f14f9d48ff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `enc_region`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic26e976d970a92a0(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	v0 = k;
	v20 = (l64(a0)[first(&v0)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = any(&v23);
	if v24 {
		v26 = lda_u64(a0, v0);
		v27 = add64(a0, splat64(60u64 as u64));
		v28 = lda_u32(v27, v0);
		v31 = lda_u32(add64(v26, cat_w(v28, R([vdupq_n_u32(0); 1]))), v0);
		v32 = lda_u32(v27, v0);
		v33 = add_r(v32, splat(64u32 as u32));
		v35 = add_r(v33, mul_r(v31, splat(32u32 as u32)));
		v36 = lda_u64(a0, v0);
		sta_u32(add64(v36, cat_w(v35, R([vdupq_n_u32(0); 1]))), v0, splat(a1 as u32));
		v40 = lda_u64(a0, v0);
		sta_u32(add64(v40, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a2 as u32));
		v45 = lda_u64(a0, v0);
		v48 = add64(v45, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v49 = lda_u64(a0, v0);
		v50 = lda_u32(v27, v0);
		v54 = lda_u32(add64(v49, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v48, v0, v54);
		v56 = lda_u64(a0, v0);
		sta_u32(add64(v56, cat_w(add_r(v35, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a3 as u32));
		v61 = lda_u64(a0, v0);
		sta_u32(add64(v61, cat_w(add_r(v35, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a4 as u32));
		v66 = lda_u64(a0, v0);
		sta_u32(add64(v66, cat_w(add_r(v35, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a5 as u32));
		v71 = lda_u64(a0, v0);
		sta_u32(add64(v71, cat_w(add_r(v35, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a6 as u32));
		v76 = lda_u64(a0, v0);
		sta_u32(add64(v76, cat_w(add_r(v35, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a7 as u32));
		v81 = lda_u64(a0, v0);
		v82 = lda_u32(v27, v0);
		v84 = add64(v81, cat_w(v82, R([vdupq_n_u32(0); 1])));
		sta_u32(v84, v0, add_r(v31, splat(1u32 as u32)));
		v87 = lda_u64(a0, v0);
		v88 = lda_u32(v27, v0);
		v91 = add64(v87, cat_w(add_r(v88, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
		v92 = lda_u32(v91, v0);
		sta_u32(v91, v0, add_r(v92, splat(a2 as u32)));
		return ;
	} else {
		i4692f053c9659bd6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2b7e497f33d5675(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v141: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v197: R<1>;
	let mut v200: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v22 = (l64(a0)[first(&v3)] as u64);
	v24 = eq64(a0, splat64(v22 as u64));
	v25 = bic_r(v3, v24);
	v26 = (l64(a1)[first(&v3)] as u64);
	v28 = eq64(a1, splat64(v26 as u64));
	v29 = bic_r(v3, v28);
	v30 = orr_r(v25, v29);
	v31 = (l64(a2)[first(&v3)] as u64);
	v33 = eq64(a2, splat64(v31 as u64));
	v34 = bic_r(v3, v33);
	v35 = orr_r(v30, v34);
	v36 = any(&v35);
	if v36 {
		v38 = fla(cx.fp as u64 + 3584, 480);
		cpy(at((cx.fp as u64 + 3584), iota(0), 480), l64(a2), &v3, 480);
		v40 = fla(cx.fp as u64 + 3804, 480);
		v41 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
		v42 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v41); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v43 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
		v44 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v43); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v45 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 480);
		v47 = cge_r(v42, v45);
		v48 = and_r(v3, v47);
		v49 = bic_r(v3, v48);
		v50 = any(&v49);
		if v50 {
			v54 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v49, a0, v38, v42);
			v55 = fla(cx.fp as u64 + 22784, 480);
			cpy(at((cx.fp as u64 + 22784), iota(0), 480), at((cx.fp as u64 + 3584), iota(0), 480), &v49, 480);
			v57 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v49, a0, v55, v42);
			v61 = lda_u32(add64(a0, cat_w(add_r(v57, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v49);
			v63 = cne_r(v61, splat(0u32 as u32));
			v64 = and_r(v49, v63);
			v65 = orr_r(v48, v64);
			v66 = bic_r(v49, v65);
			v67 = any(&v66);
			if v67 {
				v70 = lda_u64(a1, v66);
				v75 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v66);
				v76 = lda_u64(a1, v66);
				v77 = add64(a1, splat64(20u64 as u64));
				v78 = lda_u32(v77, v66);
				v83 = lda_u64(add64(v76, cat_w(add_r(v78, mul_r(splat(8u32 as u32), v75)), R([vdupq_n_u32(0); 1]))), v66);
				v84 = add_r(v54, splat(32u32 as u32));
				v85 = (!3u32);
				v87 = cat_w(and_r(v84, splat(v85 as u32)), R([vdupq_n_u32(0); 1]));
				v90 = lda_u32(add64(a0, cat_w(v84, R([vdupq_n_u32(0); 1]))), v66);
				v94 = lo::<1, 2>(add64(v87, mul64(sx64(v90), splat64((4i64 as i64) as u64))));
				v95 = lo::<1, 2>(v83);
				v96 = fla(cx.fp as u64 + 3812, 480);
				v97 = ld_u32(((cx.fp as u64 + 3812)) as *const u8, iota(0), 480);
				v104 = lda_u32(add64(a0, cat_w(add_r(v94, mul_r(splat(4u32 as u32), and_r(v95, sub_r(v97, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v66);
				v106 = lo::<1, 2>(shr64(v83, (32u64 as u32) % 64));
				v107 = (!1u32);
				v108 = and_r(v106, splat(v107 as u32));
				(v111, v112, v113) = (v66, v44, v9);
				'l7: loop {
					v114 = any(&v111);
					if v114 {
						v116 = cgt_r(v112, v104);
						v120 = and_r(v116, cgt_r(add_r(v112, splat(8u32 as u32)), v44));
						v121 = and_r(v111, v120);
						v122 = any(&v121);
						if v122 {
							'b16: {
								v125 = lda_u64(a1, v121);
								v126 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
								v134 = lda_u32(add64(v125, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v42, v126), v112), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v121);
								v135 = lda_u64(a1, v121);
								v136 = lda_u32(v77, v121);
								v141 = lda_u64(add64(v135, cat_w(add_r(v136, mul_r(splat(8u32 as u32), v134)), R([vdupq_n_u32(0); 1]))), v121);
								v146 = cne_r(and_r((lo::<1, 2>(shr64(v141, (32u64 as u32) % 64))), splat(v107 as u32)), v108);
								v147 = and_r(v121, v146);
								v148 = bic_r(v121, v113);
								v149 = bic_r(v148, v147);
								v150 = bic_r(v149, v65);
								v151 = any(&v150);
								if v151 {
									'b17: {
										v154 = add64(v38, splat64(232u64 as u64));
										v155 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
										v156 = bsl_r(v150, { let w0 = words1(v134); let w1 = words1(v155); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v157 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
										v158 = bsl_r(v150, { let w0 = words1(v75); let w1 = words1(v157); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v159 = add64(v38, splat64(56u64 as u64));
										v160 = cat_w(v42, R([vdupq_n_u32(0); 1]));
										v162 = add64(v159, mul64(v160, splat64(32u64 as u64)));
										v163 = add64(v38, splat64(16u64 as u64));
										v166 = lda_u32(add64(v163, mul64(v160, splat64(4u64 as u64))), v150);
										v167 = ib666ccfa175c7b14(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v150, v154, v156, v158, v162, v166);
										v168 = v167;
										v169 = and_r(v150, v168);
										v170 = any(&v169);
										if v170 {
											v178 = add_r(v54, splat(48u32 as u32));
											v180 = cat_w(and_r(v178, splat(v85 as u32)), R([vdupq_n_u32(0); 1]));
											v183 = lda_u32(add64(a0, cat_w(v178, R([vdupq_n_u32(0); 1]))), v169);
											v187 = lo::<1, 2>(add64(v180, mul64(sx64(v183), splat64((4i64 as i64) as u64))));
											v191 = add64(a0, cat_w(add_r(v187, mul_r(splat(4u32 as u32), v44)), R([vdupq_n_u32(0); 1])));
											v192 = lda_u32(v191, v169);
											sta_u32(v191, v169, orr_r(v192, splat(1u32 as u32)));
											break 'b17;
										} else {
											break 'b17;
										}
									}
									v197 = orr_r(v113, v150);
									v173 = v197;
									break 'b16;
								} else {
									v173 = v113;
									break 'b16;
								}
							}
							v174 = bic_r(v121, v173);
							v175 = bic_r(v174, v65);
							v176 = any(&v175);
							if v176 {
								v200 = bsl_r(v175, sub_r(v112, splat(1u32 as u32)), v112);
								(v111, v112, v113) = (v175, v200, v173);
								continue 'l7;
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
		ibc0c165dd7ee1cdb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v22, v26, v31, a3, a4);
		return ;
	}
}

/// `ix_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2e48b63c3424461(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = and_r(a2, splat(((!63u32)) as u32));
			v16 = add_r(v15, splat(64u32 as u32));
			v18 = clt_r(v16, a1);
			v19 = bic_r(v1, v18);
			v20 = bsl_r(v19, a1, v16);
			(v26, v27, v28) = (v1, v15, v15);
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v32 = clt_r(v27, v20);
					v33 = and_r(v26, v32);
					v34 = any(&v33);
					if v34 {
						'b11: {
							v37 = cne_r(v27, a2);
							v38 = v37;
							v39 = and_r(v33, v38);
							v40 = any(&v39);
							if v40 {
								v43 = ife76e3b66385c0dc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v39, a0, v27, a2);
								v44 = bsl_r(v39, v43, v37);
								v47 = v44;
								break 'b11;
							} else {
								v47 = v37;
								break 'b11;
							}
						}
						v48 = v47;
						v49 = bic_r(v33, v48);
						v52 = bsl_r(v33, add_r(v28, bsl_r(v49, splat(0u32 as u32), splat(1u32 as u32))), v28);
						if v34 {
							v55 = bsl_r(v33, add_r(v27, splat(1u32 as u32)), v27);
							(v26, v27, v28) = (v33, v55, v52);
							continue 'l3;
						} else {
							v24 = v52;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = ib9bed8670c6b7e27(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3358d6d7b1af138(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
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
				v15 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), splat(a1 as u32), splat(v14 as u32));
				v17 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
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
	v21 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}


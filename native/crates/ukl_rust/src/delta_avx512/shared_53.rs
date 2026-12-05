//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7cf2353b6ce27e5(cx: Cx) {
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
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: bool;
	let mut v66: i32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v112: u32;
	let mut v93: u32;
	let mut v98: u32;
	let mut v116: u32;
	let mut v120: u64;
	let mut v123: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v157: R<1>;
	let mut v154: u32;
	let mut v155: bool;
	let mut v148: u32;
	let mut v149: bool;
	let mut v158: bool;
	let mut v166: R<1>;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v189: u32;
	let mut v191: u32;
	let mut v174: u32;
	let mut v168: i32;
	let mut v170: R<1>;
	let mut v196: u32;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v211: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v231: u64;
	let mut v232: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v727: u64;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v731: u64;
	let mut v732: u32;
	let mut v733: i64;
	let mut v737: i64;
	let mut v735: i64;
	let mut v248: u64;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v739: u64;
	let mut v741: u32;
	let mut v744: u64;
	let mut v747: u64;
	let mut v268: u32;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v271: u64;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: u64;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v345: R<2>;
	let mut v350: R<1>;
	let mut v351: u32;
	let mut v352: R<1>;
	let mut v348: R<2>;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v397: R<1>;
	let mut v287: u32;
	let mut v295: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: u32;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: u32;
	let mut v297: u64;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: u64;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v368: R<1>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v377: R<2>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v314: u32;
	let mut v322: u32;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v420: R<2>;
	let mut v421: R<1>;
	let mut v324: u64;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v522: u32;
	let mut v529: u32;
	let mut v530: R<1>;
	let mut v524: u32;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v337: u32;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v448: R<1>;
	let mut v581: u32;
	let mut v540: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v459: u32;
	let mut v582: bool;
	let mut v546: bool;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v503: u32;
	let mut v478: R<2>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v487: R<2>;
	let mut v491: u32;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v548: R<1>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v494: u32;
	let mut v495: u32;
	let mut v591: R<1>;
	let mut v561: R<2>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v549: R<1>;
	let mut v550: u32;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: u32;
	let mut v593: u32;
	let mut v600: u32;
	let mut v595: u32;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v576: R<1>;
	let mut v514: u32;
	let mut v601: u32;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v645: R<1>;
	let mut v647: R<2>;
	let mut v648: u64;
	let mut v649: u32;
	let mut v650: R<2>;
	let mut v655: R<1>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<1>;
	let mut v664: R<1>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<1>;
	let mut v673: R<1>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v682: R<1>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<1>;
	let mut v691: R<1>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<1>;
	let mut v700: R<1>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<1>;
	let mut v709: R<1>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<1>;
	let mut v610: R<2>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v720: u32;
	let mut v721: u32;
	let mut v722: u32;
	let mut v615: bool;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v617: R<1>;
	let mut v618: u32;
	let mut v637: R<1>;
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
		v48 = (cx.tg as u64 + 0);
		v49 = 0u32;
		v59 = false;
		v66 = 0i32;
		v69 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v18.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v18 as u64)) as *const u32).read_unaligned();
		if ((v42 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v42.wrapping_add((((v43 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v42.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v42.wrapping_add((((v43.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
	v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v104 = iota(cx.lid0);
	v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v106 = (cx.fp as u64 + 16896);
	v107 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v15, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41);
	v109 = (cx.fp as u64 + 52736);
	{ let f = [(v109 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v107 as u64) as *mut u8, 176); }
	{ let f = [(v107 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v106 as u64) as *mut u8, 176); }
	v112 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v20, v18, v103);
	if ((v112 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v116 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v20, v18, v112);
			v120 = v16.wrapping_add((((v112.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v123 = v17.wrapping_add(((v112.wrapping_mul(v71) as u64)));
			v129 = ((v112.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v130 = v19.wrapping_add(v129);
			v131 = v20.wrapping_add(v129);
			v132 = v103.wrapping_sub(v116);
			v134 = ceq_r(v104, splat(0u32 as u32));
			v135 = any(&v134);
			if v135 {
				'b17: {
					v137 = v48.wrapping_add(0u64);
					v142 = (((v130.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v143 = (v132 >= v142);
					if v143 {
						v157 = splat(if v143 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v154 = (((v131.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v155 = (v154 != 0u32);
							if v155 {
								v166 = splat(if v155 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v162 = (((v131.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v164 = bsl_r(v134, splat(if ((v162 != 0u32)) { u32::MAX } else { 0 }), splat(if v155 { u32::MAX } else { 0 }));
								v166 = v164;
								break 'b24;
							}
						}
						v168 = (words1(and_r(v166, splat(1)))[first(&v134)] as i32);
						v170 = bsl_r(v134, splat(if ((v168 != 0)) { u32::MAX } else { 0 }), splat(if v143 { u32::MAX } else { 0 }));
						v157 = v170;
						break 'b17;
					}
				}
				'b27: {
					v158 = (words1(v157)[first(&v134)] != 0);
					if v158 {
						v174 = 1u32;
						break 'b27;
					} else {
						v174 = 0u32;
						break 'b27;
					}
				}
				(((v137 as u64)) as *mut u32).write_unaligned(v174);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v148 = (((v48.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v149 = (v148 != 0u32);
		if v149 {
			return;
		} else {
			'b28: {
				v178 = (cx.fp as u64 + 29184);
				{ let f = [(v123 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v178 as u64) as *mut u8, 24); }
				v181 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v106, v181);
				v184 = (((v120.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v185 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v106, v184);
				v186 = (((v178 as u64)) as *const u64).read_unaligned();
				v187 = (v186 as u32);
				v189 = (((v182.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v191 = (((v182.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v189 < v191)) {
					v196 = v189;
					break 'b28;
				} else {
					v196 = v191;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v196)) {
					(v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210, v211, v212, v213) = (0u32, splat(v66 as u32), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), 4294967295u32, splat(v49 as u32), 0u32, 0u32);
					'l31: loop {
						'b37: {
							v214 = add_r(splat(v199 as u32), v104);
							v215 = clt_r(v214, splat(v196 as u32));
							v216 = v215;
							v217 = any(&v216);
							if v217 {
								v231 = (((v182.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v232 = mul_r(splat(4u32 as u32), v214);
								v237 = ld_u32((0u64.wrapping_add((v231 as u64)).wrapping_add((v182 as u64))) as *const u8, ix_on(v216, v232), 1);
								v238 = bsl_r(v216, v237, v200);
								v240 = bsl_r(v216, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v238.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v215);
								(v243, v244) = (v240, v238);
								break 'b37;
							} else {
								(v243, v244) = (v215, v200);
								break 'b37;
							}
						}
						'b45: {
							v245 = v243;
							v246 = any(&v245);
							if v246 {
								'b47: {
									v248 = (cx.fp as u64 + 29196);
									v249 = (((v248 as u64)) as *const u32).read_unaligned();
									v250 = fla(cx.fp as u64 + 32256, 12);
									v251 = fla(cx.fp as u64 + 35840, 176);
									cpy(at((cx.fp as u64 + 35840), iota(0), 176), [(v106 as u64); 16], &v245, 176);
									if v246 {
										v268 = 0u32;
										'l46: loop {
											v269 = fla(cx.fp as u64 + 42752, 32);
											v271 = ((v268 as u64)).wrapping_mul(8u64);
											v272 = add64(v269, splat64(v271 as u64));
											v274 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v245, v182, v214, v249.wrapping_add(v268));
											{ let i = words1(iota(0)); stj_u64(v245, v274, |j| (((cx.fp as u64 + 42752).wrapping_add((v271 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v246 {
												v287 = v268.wrapping_add(1u32);
												if v246 {
													if ((v287 < 4u32)) {
														v268 = v287;
														continue 'l46;
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											} else {
												break 'b47;
											}
										}
									} else {
										break 'b47;
									}
								}
								'b59: {
									v277 = fla(cx.fp as u64 + 42752, 32);
									v278 = i645c462de298a623(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v245, v251, splat(v187 as u32), v277, v250);
									v279 = bsl_r(v245, v278, splat(if false { u32::MAX } else { 0 }));
									v280 = (cx.fp as u64 + 29200);
									v281 = (((v280 as u64)) as *const u32).read_unaligned();
									v282 = fla(cx.fp as u64 + 32768, 12);
									cpy(at((cx.fp as u64 + 35840), iota(0), 176), [(v106 as u64); 16], &v245, 176);
									if v246 {
										v295 = 0u32;
										'l58: loop {
											v297 = ((v295 as u64)).wrapping_mul(8u64);
											v298 = add64(v277, splat64(v297 as u64));
											v300 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v245, v182, v214, v281.wrapping_add(v295));
											{ let i = words1(iota(0)); stj_u64(v245, v300, |j| (((cx.fp as u64 + 42752).wrapping_add((v297 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v246 {
												v314 = v295.wrapping_add(1u32);
												if v246 {
													if ((v314 < 4u32)) {
														v295 = v314;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								'b76: {
									v303 = i645c462de298a623(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v245, v251, splat(v187 as u32), v277, v282);
									v304 = bsl_r(v245, v303, v201);
									v306 = bsl_r(v245, and_r(v304, v279), splat(if false { u32::MAX } else { 0 }));
									v307 = (cx.fp as u64 + 29204);
									v308 = (((v307 as u64)) as *const u32).read_unaligned();
									v309 = fla(cx.fp as u64 + 33280, 12);
									cpy(at((cx.fp as u64 + 35840), iota(0), 176), [(v106 as u64); 16], &v245, 176);
									if v246 {
										v322 = 0u32;
										'l75: loop {
											v324 = ((v322 as u64)).wrapping_mul(8u64);
											v325 = add64(v277, splat64(v324 as u64));
											v327 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v245, v182, v214, v308.wrapping_add(v322));
											{ let i = words1(iota(0)); stj_u64(v245, v327, |j| (((cx.fp as u64 + 42752).wrapping_add((v324 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v246 {
												v337 = v322.wrapping_add(1u32);
												if v246 {
													if ((v337 < 4u32)) {
														v322 = v337;
														continue 'l75;
													} else {
														break 'b76;
													}
												} else {
													break 'b76;
												}
											} else {
												break 'b76;
											}
										}
									} else {
										break 'b76;
									}
								}
								v330 = i645c462de298a623(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v245, v251, splat(v187 as u32), v277, v309);
								v331 = bsl_r(v245, v330, v202);
								v333 = bsl_r(v245, and_r(v331, v306), splat(if false { u32::MAX } else { 0 }));
								(v255, v256, v257) = (v333, v304, v331);
								break 'b45;
							} else {
								(v255, v256, v257) = (splat(if false { u32::MAX } else { 0 }), v201, v202);
								break 'b45;
							}
						}
						'b70: {
							v258 = fla(cx.fp as u64 + 34304, 8);
							v259 = v255;
							v260 = bic_r(v14, v259);
							v262 = bsl_r(v260, splat(0u32 as u32), bsl_r(v259, splat(1u32 as u32), v203));
							v263 = and_r(v104, splat(15));
							v264 = R(core::array::from_fn(|r| vshlq_u32(v104.0[r], vdupq_n_s32(-4))));
							v265 = v105.checked_div(16u32).unwrap_or(0);
							v266 = (v265 <= 1u32);
							if v266 {
								v345 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v350, v351, v352) = (v262, 1u32, v204);
								'l54: loop {
									v353 = { let v = words1(v350); let l = words1(splat(v351 as u32)); let b = bits(&v14); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v354 = iota(cx.lid0 % 32);
									v356 = cge_r(v354, splat(v351 as u32));
									v357 = bic_r(v14, v356);
									v359 = bsl_r(v357, v350, bsl_r(v356, v353, v352));
									v361 = cge_r(v263, splat(v351 as u32));
									v363 = bsl_r(v361, add_r(v350, v359), v350);
									v364 = v351.wrapping_shl(1u32 as u32);
									if ((v364 < 16u32)) {
										(v350, v351, v352) = (v363, v364, v359);
										continue 'l54;
									} else {
										v368 = { let v = words1(v363); let l = words1(splat(15u32 as u32)); let b = bits(&v14); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v368; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
										v370 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v363, v262), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v373 = fla(cx.fp as u64 + 37636, 8);
										v374 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
										v375 = (((cx.fp as u64 + 37888).wrapping_add(first(&v14) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v375 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v377 = fla(cx.fp as u64 + 38912, 8);
										cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 37632), &v14, 8);
										(v380, v381, v382, v383) = (v359, v205, v206, v207);
										break 'b70;
									}
								}
							} else {
								v348 = fla(cx.fp as u64 + 37888, 4);
								(v395, v396, v397) = (v262, 1u32, v205);
								'l55: loop {
									v398 = { let v = words1(v395); let l = words1(splat(v396 as u32)); let b = bits(&v14); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v399 = iota(cx.lid0 % 32);
									v401 = cge_r(v399, splat(v396 as u32));
									v402 = bic_r(v14, v401);
									v404 = bsl_r(v402, v395, bsl_r(v401, v398, v397));
									v406 = cge_r(v263, splat(v396 as u32));
									v408 = bsl_r(v406, add_r(v395, v404), v395);
									v409 = v396.wrapping_shl(1u32 as u32);
									if ((v409 < 16u32)) {
										(v395, v396, v397) = (v408, v409, v404);
										continue 'l55;
									} else {
										'b79: {
											{ let v: R<1> = v408; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
											v415 = ceq_r(v263, splat(15u32 as u32));
											v416 = any(&v415);
											if v416 {
												v420 = add64(splat64(v48 as u64), mul64(cat_w(v264, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v421 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(v264); stj_u32(v415, v421, |j| ((0u64.wrapping_add((v48 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b79;
											} else {
												break 'b79;
											}
										}
										'b110: {
											if ((v265 <= 16u32)) {
												v429 = clt_r(v263, splat(v265 as u32));
												v430 = bic_r(v14, v429);
												v434 = ld_u32(base_on(&v429, 0u64.wrapping_add((v48 as u64))), ix_on(v429, v263), 4);
												v436 = bsl_r(v430, splat(0u32 as u32), bsl_r(v429, v434, v206));
												(v446, v447, v448) = (v436, 1u32, v207);
												'l94: loop {
													v449 = { let v = words1(v446); let l = words1(splat(v447 as u32)); let b = bits(&v14); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v451 = cge_r(v399, splat(v447 as u32));
													v452 = bic_r(v14, v451);
													v454 = bsl_r(v452, v446, bsl_r(v451, v449, v448));
													v456 = cge_r(v263, splat(v447 as u32));
													v458 = bsl_r(v456, add_r(v446, v454), v446);
													v459 = v447.wrapping_shl(1u32 as u32);
													if ((v459 < 16u32)) {
														(v446, v447, v448) = (v458, v459, v454);
														continue 'l94;
													} else {
														v463 = fla(cx.fp as u64 + 37632, 8);
														v464 = sub_r(v458, v436);
														v466 = { let v = words1(v464); let l = words1(and_r(v264, splat(15u32 as u32))); let b = bits(&v14); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v467 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v466, v467), v262), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v471 = fla(cx.fp as u64 + 37636, 8);
														v472 = { let v = words1(v458); let l = words1(splat(15u32 as u32)); let b = bits(&v14); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v472, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v439, v440) = (v436, v454);
														break 'b110;
													}
												}
											} else {
												'b105: {
													if v135 {
														'b113: {
															if v135 {
																if ((0u32 < v265)) {
																	(v494, v495) = (0u32, 0u32);
																	'l118: loop {
																		v498 = v48.wrapping_add((((v494 as u64)).wrapping_mul(4u64)));
																		v499 = (((v498 as u64)) as *const u32).read_unaligned();
																		(((v498 as u64)) as *mut u32).write_unaligned(v495);
																		v501 = v495.wrapping_add(v499);
																		if v135 {
																			v514 = v494.wrapping_add(1u32);
																			if v135 {
																				if ((v514 < v265)) {
																					(v494, v495) = (v514, v501);
																					continue 'l118;
																				} else {
																					v503 = v501;
																					break 'b113;
																				}
																			} else {
																				v503 = v501;
																				break 'b113;
																			}
																		} else {
																			v503 = v501;
																			break 'b113;
																		}
																	}
																} else {
																	v503 = 0u32;
																	break 'b113;
																}
															} else {
																v503 = 0u32;
																break 'b113;
															}
														}
														(((v48.wrapping_add((((v265 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v503);
														break 'b105;
													} else {
														break 'b105;
													}
												}
												v478 = fla(cx.fp as u64 + 37632, 8);
												v482 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, v264, 4);
												v483 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v482, v483), v262), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v487 = fla(cx.fp as u64 + 37636, 8);
												v491 = (((v48.wrapping_add((((v265 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v491 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v439, v440) = (v206, v207);
												break 'b110;
											}
										}
										v442 = fla(cx.fp as u64 + 37632, 8);
										v443 = fla(cx.fp as u64 + 38912, 8);
										cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 37632), &v14, 8);
										(v380, v381, v382, v383) = (v204, v404, v439, v440);
										break 'b70;
									}
								}
							}
						}
						'b84: {
							v384 = fla(cx.fp as u64 + 38912, 8);
							v385 = fla(cx.fp as u64 + 34560, 8);
							cpyb((cx.fp as u64 + 34560), (cx.fp as u64 + 38912), &v14, 8);
							cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 34560), &v14, 8);
							v390 = and_r(v243, ceq_r(v255, R([vdupq_n_u32(0); 1])));
							v391 = bic_r(v14, v390);
							v393 = bsl_r(v391, splat(4294967295u32 as u32), bsl_r(v390, v214, v208));
							if v266 {
								v522 = { let v = words1(v393); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v529, v530) = (v522, v209);
								break 'b84;
							} else {
								'b93: {
									v524 = { let v = words1(v393); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v526 = ceq_r(v263, splat(0u32 as u32));
									v527 = any(&v526);
									if v527 {
										{ let i = words1(v264); stj_u32(v526, splat(v524 as u32), |j| ((0u64.wrapping_add((v48 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b93;
									} else {
										break 'b93;
									}
								}
								v540 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v543, v544, v545) = (v14, v263, v209);
								'l100: loop {
									'b117: {
										v546 = any(&v543);
										if v546 {
											v554 = clt_r(v544, splat(v265 as u32));
											v555 = and_r(v543, v554);
											v556 = any(&v555);
											if v556 {
												v561 = add64(splat64(v48 as u64), mul64(cat_w(v544, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v562 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v555, v544), 4);
												v563 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												v565 = clt_r(v562, v563);
												v566 = and_r(v555, v565);
												v567 = bic_r(v555, v565);
												v568 = ld_u32(base_on(&v566, 0u64.wrapping_add((v48 as u64))), ix_on(v566, v544), 4);
												v569 = bsl_r(v566, v568, v545);
												v570 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												v571 = bsl_r(v567, v570, v569);
												{ let i = words1(iota(0)); stj_u32(v555, v571, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v556 {
													v576 = bsl_r(v555, add_r(v544, splat(16u32 as u32)), v544);
													(v543, v544, v545) = (v555, v576, v571);
													continue 'l100;
												} else {
													v548 = v571;
													break 'b117;
												}
											} else {
												v548 = v545;
												break 'b117;
											}
										} else {
											v548 = v545;
											break 'b117;
										}
									}
									v549 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v550 = { let v = words1(v549); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									(v529, v530) = (v550, v548);
									break 'b84;
								}
							}
						}
						'b99: {
							if ((v529 < v210)) {
								v581 = v529;
								break 'b99;
							} else {
								v581 = v210;
								break 'b99;
							}
						}
						'b114: {
							v582 = any(&v259);
							if v582 {
								v584 = fla(cx.fp as u64 + 33288, 12);
								v585 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v587 = bsl_r(v259, R(core::array::from_fn(|r| vshlq_u32(v585.0[r], vdupq_n_s32(-3)))), v211);
								v590 = v587;
								break 'b114;
							} else {
								v590 = v211;
								break 'b114;
							}
						}
						'b125: {
							v591 = bsl_r(v260, splat(0u32 as u32), v590);
							if v266 {
								v593 = { let v = words1(v591); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v600 = v593;
								break 'b125;
							} else {
								'b132: {
									v595 = { let v = words1(v591); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v597 = ceq_r(v263, splat(0u32 as u32));
									v598 = any(&v597);
									if v598 {
										{ let i = words1(v264); stj_u32(v597, splat(v595 as u32), |j| ((0u64.wrapping_add((v48 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b132;
									} else {
										break 'b132;
									}
								}
								v610 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v613, v614) = (v14, v263);
								'l136: loop {
									'b143: {
										v615 = any(&v613);
										if v615 {
											v622 = clt_r(v614, splat(v265 as u32));
											v623 = and_r(v613, v622);
											v624 = any(&v623);
											if v624 {
												v630 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v623, v614), 4);
												v631 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v623, add_r(v631, v630), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v624 {
													v637 = bsl_r(v623, add_r(v614, splat(16u32 as u32)), v614);
													(v613, v614) = (v623, v637);
													continue 'l136;
												} else {
													break 'b143;
												}
											} else {
												break 'b143;
											}
										} else {
											break 'b143;
										}
									}
									v617 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v618 = { let v = words1(v617); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v600 = v618;
									break 'b125;
								}
							}
						}
						'b135: {
							v601 = v212.wrapping_add(v600);
							if v582 {
								v640 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v642 = mul_r(splat(8u32 as u32), add_r(splat(v213 as u32), v640));
								v645 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v642, splat(0u32 as u32))));
								v647 = add64(splat64(v185 as u64), cat_w(v645, R([vdupq_n_u32(0); 1])));
								v648 = (cx.fp as u64 + 29192);
								v649 = (((v648 as u64)) as *const u32).read_unaligned();
								v650 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v259, v182, v214, v649);
								{ let i = words1(v645); stj_u64(v259, v650, |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v655 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v642, splat(1u32 as u32))));
								v657 = add64(splat64(v185 as u64), cat_w(v655, R([vdupq_n_u32(0); 1])));
								v658 = fla(cx.fp as u64 + 32256, 12);
								v659 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words1(v655); stj_u64(v259, cat_w(v659, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v664 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v642, splat(2u32 as u32))));
								v666 = add64(splat64(v185 as u64), cat_w(v664, R([vdupq_n_u32(0); 1])));
								v667 = fla(cx.fp as u64 + 32768, 12);
								v668 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words1(v664); stj_u64(v259, cat_w(v668, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v673 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v642, splat(3u32 as u32))));
								v675 = add64(splat64(v185 as u64), cat_w(v673, R([vdupq_n_u32(0); 1])));
								v676 = fla(cx.fp as u64 + 33280, 12);
								v677 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words1(v673); stj_u64(v259, cat_w(v677, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v682 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v642, splat(4u32 as u32))));
								v684 = add64(splat64(v185 as u64), cat_w(v682, R([vdupq_n_u32(0); 1])));
								v685 = fla(cx.fp as u64 + 32260, 12);
								v686 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words1(v682); stj_u64(v259, cat_w(v686, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v691 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v642, splat(5u32 as u32))));
								v693 = add64(splat64(v185 as u64), cat_w(v691, R([vdupq_n_u32(0); 1])));
								v694 = fla(cx.fp as u64 + 32264, 12);
								v695 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words1(v691); stj_u64(v259, cat_w(v695, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v700 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v642, splat(6u32 as u32))));
								v702 = add64(splat64(v185 as u64), cat_w(v700, R([vdupq_n_u32(0); 1])));
								v703 = fla(cx.fp as u64 + 32772, 12);
								v704 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words1(v700); stj_u64(v259, cat_w(v704, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v709 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v642, splat(7u32 as u32))));
								v711 = add64(splat64(v185 as u64), cat_w(v709, R([vdupq_n_u32(0); 1])));
								v712 = fla(cx.fp as u64 + 32776, 12);
								v713 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words1(v709); stj_u64(v259, cat_w(v713, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b135;
							} else {
								break 'b135;
							}
						}
						v718 = fla(cx.fp as u64 + 34308, 8);
						v719 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v720 = (((cx.fp as u64 + 34308).wrapping_add(first(&v14) as u64 * 8)) as *const u32).read_unaligned();
						v721 = v213.wrapping_add(v720);
						v722 = v199.wrapping_add(v105);
						if ((v722 < v196)) {
							(v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210, v211, v212, v213) = (v722, v244, v256, v257, v262, v380, v381, v382, v383, v393, v530, v581, v591, v601, v721);
							continue 'l31;
						} else {
							(v219, v220, v221) = (v581, v721, v601);
							break 'b32;
						}
					}
				} else {
					(v219, v220, v221) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v224 = cne_r(v104, splat(0u32 as u32));
			v225 = bic_r(v14, v224);
			v226 = any(&v225);
			if v226 {
				'b42: {
					v727 = v185.wrapping_add(336u64);
					if ((v219 != 4294967295u32)) {
						v731 = (cx.fp as u64 + 29192);
						v732 = (((v731 as u64)) as *const u32).read_unaligned();
						v733 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v225, v182, v219, v732);
						v737 = v733;
						break 'b42;
					} else {
						v735 = (9223372036854775808u64 as i64);
						v737 = v735;
						break 'b42;
					}
				}
				(((v727 as u64)) as *mut i64).write_unaligned(v737);
				v739 = v185.wrapping_add(320u64);
				v741 = 32u32.wrapping_add(64u32.wrapping_mul(v220));
				(((v739 as u64)) as *mut u64).write_unaligned(((v741 as u64)));
				v744 = v185.wrapping_add(328u64);
				(((v744 as u64)) as *mut u64).write_unaligned(((v220 as u64)));
				v747 = v185.wrapping_add(344u64);
				(((v747 as u64)) as *mut u64).write_unaligned(((v221 as u64)));
				(((v131.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v741);
				return;
			} else {
				return;
			}
		}
	}
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8595db465a092c5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b5: {
		v3 = k;
		v12 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v13 = id51bdd7ac8ed395a(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				if ((v12 == 4294967295u32)) {
					v28 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v26 = i82ebf66fbd34da23(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v17, a3, a4, v12);
					v28 = v26;
					break 'b6;
				}
			}
			(v30, v31, v32, v33) = (v17, a1, splat(if false { u32::MAX } else { 0 }), v16);
			'l7: loop {
				'b12: {
					v34 = any(&v30);
					if v34 {
						v40 = cne_r(v31, a2);
						v41 = and_r(v30, v40);
						v42 = any(&v41);
						if v42 {
							v45 = fla(cx.fp as u64 + 9472, 80);
							v46 = fla(cx.fp as u64 + 12032, 80);
							i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, a0, v31);
							v48 = fla(cx.fp as u64 + 24064, 80);
							cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 24064), &v41, 80);
							cpyb((cx.fp as u64 + 9472), (cx.fp as u64 + 12032), &v41, 80);
							v51 = ie444a3e06210c729(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, v45, splat64(a3 as u64), v28, a4);
							v52 = v51;
							v53 = and_r(v41, v52);
							v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v32);
							v55 = orr_r(v33, v53);
							v56 = bic_r(v41, v55);
							v57 = fla(cx.fp as u64 + 9524, 80);
							v58 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 80);
							v59 = bsl_r(v56, v58, v31);
							(v30, v31, v32, v33) = (v56, v59, v54, v55);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v36 = bic_r(v17, v33);
				v37 = bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v37;
				break 'b5;
			}
		} else {
			v23 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v23;
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib85b7b6ec7992587(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v42: bool;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v148: u32;
	v6 = k;
	v35 = 0u32;
	v42 = false;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(v65, v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					(v76, v77, v78) = (0u32, splat(if v42 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, v118, v77);
								v121 = bsl_r(v57, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v121, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v77);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v126 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v57, v108);
							if v110 {
								v136 = a2.wrapping_add(((v76.wrapping_mul(v47) as u64)));
								v137 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v139 = i4b0d18586a6da961(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v137, splat64(v136 as u64));
								v140 = bsl_r(v109, v139, v78);
								v143 = v140;
								break 'b25;
							} else {
								v143 = v78;
								break 'b25;
							}
						}
						v144 = bsl_r(v132, splat(0u32 as u32), v143);
						v145 = (words1(v144)[first(&v57)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v85, a3, v145);
						if v58 {
							v148 = v76.wrapping_add(1u32);
							if v58 {
								if ((v148 < v45)) {
									(v76, v77, v78) = (v148, v107, v144);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ix_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8cf1adf5fc403b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v100: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v139: R<1>;
	'b5: {
		v0 = k;
		v19 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(256u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0 as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v35 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v36 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = cne_r(v35, v36);
		v39 = and_r(v0, v38);
		v40 = clt_r(v35, v36);
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v45 = cge_r(v35, splat(v21 as u32));
				v46 = and_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					v53 = i85c735d2cff0fb8f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v23, sub_r(v35, splat(v21 as u32)));
					v54 = a0.wrapping_add(40u64);
					v56 = i557ed13c48582ede(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v58 = i557ed13c48582ede(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v60 = ne64(v56, v58);
					v61 = bic_r(v46, v60);
					v63 = and_r(lt64s(v56, v58), splat(1));
					v68 = bsl_r(v46, cne_r(bsl_r(v61, and_r(clt_r(a1, a2), splat(1)), v63), R([vdupq_n_u32(0); 1])), v40);
					v69 = orr_r(v39, v46);
					(v72, v73) = (v69, v68);
					break 'b6;
				} else {
					(v72, v73) = (v39, v40);
					break 'b6;
				}
			}
			v74 = bic_r(v41, v72);
			v75 = any(&v74);
			if v75 {
				'b12: {
					v78 = cge_r(v35, splat(v25 as u32));
					v79 = and_r(v74, v78);
					v80 = any(&v79);
					if v80 {
						v84 = add_r(splat(v27 as u32), mul_r(v35, splat(120u32 as u32)));
						v85 = add_r(v84, splat(0u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v79, v85), 1);
						(v96, v97, v98, v99) = (v79, splat(0u32 as u32), v73, v72);
						'l11: loop {
							'b19: {
								v100 = any(&v96);
								if v100 {
									v110 = clt_r(v97, v88);
									v111 = and_r(v96, v110);
									v112 = any(&v111);
									if v112 {
										v117 = add64(add64(splat64(v29 as u64), cat_w(v84, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, cat_w(mul_r(splat(2u32 as u32), v97), R([vdupq_n_u32(0); 1]))), v111);
										v122 = v121;
										v123 = a0.wrapping_add(40u64);
										v125 = i557ed13c48582ede(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v127 = i557ed13c48582ede(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v129 = ne64(v125, v127);
										v130 = and_r(v111, v129);
										v132 = bsl_r(v130, lt64s(v125, v127), v98);
										v133 = orr_r(v99, v130);
										v134 = bic_r(v111, v133);
										v135 = any(&v134);
										if v135 {
											v139 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
											(v96, v97, v98, v99) = (v134, v139, v132, v133);
											continue 'l11;
										} else {
											(v102, v103) = (v133, v132);
											break 'b19;
										}
									} else {
										(v102, v103) = (v99, v98);
										break 'b19;
									}
								} else {
									(v102, v103) = (v99, v98);
									break 'b19;
								}
							}
							v104 = bic_r(v79, v102);
							v106 = bsl_r(v104, clt_r(a1, a2), v103);
							v107 = orr_r(v102, v104);
							(v91, v92) = (v107, v106);
							break 'b12;
						}
					} else {
						(v91, v92) = (v72, v73);
						break 'b12;
					}
				}
				v93 = bic_r(v74, v91);
				v94 = any(&v93);
				if v94 {
					v143 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a1));
					v146 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v143), 1);
					v148 = and_r((lo::<1, 2>(v146)), splat(v34 as u32));
					v150 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a2));
					v153 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v150), 1);
					v155 = and_r((lo::<1, 2>(v153)), splat(v34 as u32));
					v157 = cne_r(v148, v155);
					v158 = and_r(v93, v157);
					v160 = bsl_r(v158, clt_r(v148, v155), v92);
					v161 = orr_r(v91, v158);
					v162 = bic_r(v93, v161);
					v164 = bsl_r(v162, clt_r(a1, a2), v160);
					v50 = v164;
					break 'b5;
				} else {
					v50 = v92;
					break 'b5;
				}
			} else {
				v50 = v73;
				break 'b5;
			}
		} else {
			v50 = v40;
			break 'b5;
		}
	}
	return v50;
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib901185dec0f0b94(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v107: bool;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v157: R<1>;
	let mut v188: R<1>;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 1]);
	v26 = 0u64;
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v43 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<1, 2>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 1])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, v51, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))));
				v73 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v70, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v74 = cat_w(v32, R([vdupq_n_u32(0); 1]));
				v75 = shlv64(v73, and_r(lo::<1, 2>(v74), splat(63)));
				v77 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 1]));
				v82 = bsl_w(v53, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v70), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v55);
				v85 = bsl_w(v53, add64(v75, mul64(v77, v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					v98 = bsl_w(v89, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v57);
					v99 = lo::<1, 2>(v98);
					(v102, v103, v104, v105, v106) = (v89, splat(0u32 as u32), v58, v59, v60);
					'l7: loop {
						'b15: {
							v107 = any(&v102);
							if v107 {
								v116 = clt_r(v103, v36);
								v117 = and_r(v102, v116);
								v118 = any(&v117);
								if v118 {
									'b20: {
										v122 = add_r(v47, mul_r(v103, splat(776u32 as u32)));
										v123 = add_r(v122, splat(0u32 as u32));
										v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v117, v123), 1);
										v127 = mul_r(v99, v126);
										v129 = cge_r(v127, splat(16384u32 as u32));
										v130 = and_r(v117, v129);
										v131 = bic_r(v117, v129);
										v133 = bsl_r(v131, splat(64u32 as u32), bsl_r(v130, splat(16384u32 as u32), v104));
										v134 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v117, a1, a2, v127, v133);
										v136 = ceq_r(v134, splat(4294967295u32 as u32));
										v137 = and_r(v117, v136);
										v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v105);
										v139 = orr_r(v106, v137);
										v140 = bic_r(v117, v139);
										v141 = any(&v140);
										if v141 {
											v144 = add_r(v122, splat(8u32 as u32));
											v146 = add_r(v144, mul_r(splat(8u32 as u32), v54));
											v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
											v149 = cat_w(v134, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v146); stj_u64(v140, sub64(v149, cat_w(v122, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v141 {
										v157 = bsl_r(v140, add_r(v103, splat(1u32 as u32)), v103);
										(v102, v103, v104, v105, v106) = (v140, v157, v133, v138, v139);
										continue 'l7;
									} else {
										(v109, v110, v111) = (v139, v133, v138);
										break 'b15;
									}
								} else {
									(v109, v110, v111) = (v106, v104, v105);
									break 'b15;
								}
							} else {
								(v109, v110, v111) = (v106, v104, v105);
								break 'b15;
							}
						}
						'b21: {
							v112 = bic_r(v89, v109);
							v113 = any(&v112);
							if v113 {
								v160 = add_r(v54, splat(1u32 as u32));
								{ let i = words1(v48); stj_u32(v112, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v162 = add_r(v28, splat(4u32 as u32));
								v164 = add64(splat64(a0 as u64), cat_w(v162, R([vdupq_n_u32(0); 1])));
								v165 = R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-2))));
								v169 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v165, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<1, 2>(v74), splat(63)));
								v171 = cat_w(and_r(v160, splat(3)), R([vdupq_n_u32(0); 1]));
								v176 = bsl_w(v112, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v165), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v61);
								v179 = bsl_w(v112, add64(v169, mul64(v171, v176)), v62);
								{ let i = words1(v162); stj_u32(v112, (lo::<1, 2>(v179)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v184, v185) = (v176, v179);
								break 'b21;
							} else {
								(v184, v185) = (v61, v62);
								break 'b21;
							}
						}
						if v113 {
							v188 = bsl_r(v112, add_r(v54, splat(1u32 as u32)), v54);
							(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v112, v188, v82, v85, v98, v110, v111, v109, v184, v185);
							continue 'l1;
						} else {
							(v65, v66) = (v109, v111);
							break 'b6;
						}
					}
				} else {
					(v65, v66) = (v60, v59);
					break 'b6;
				}
			} else {
				(v65, v66) = (v60, v59);
				break 'b6;
			}
		}
		'b12: {
			v67 = bic_r(v4, v65);
			v68 = any(&v67);
			if v68 {
				v191 = add_r(v28, splat(0u32 as u32));
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 1])));
				v194 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v191), 1);
				{ let i = words1(v191); stj_u32(v67, add_r(v194, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v197 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
				v200 = v197;
				break 'b12;
			} else {
				v200 = v66;
				break 'b12;
			}
		}
		return v200;
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib932c819933aba60(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v120: R<1>;
	v1 = k;
	v24 = (l64(a0)[first(&v1)] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(128u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(32u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla(cx.fp as u64 + 3328, 32);
					zrob((cx.fp as u64 + 3328), &v42, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v50 = fla(cx.fp as u64 + 3332, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3332)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v52 = fla(cx.fp as u64 + 3336, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v54 = fla(cx.fp as u64 + 3340, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3340)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v56 = fla(cx.fp as u64 + 3344, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3344)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v58 = fla(cx.fp as u64 + 3348, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3348)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v60 = fla(cx.fp as u64 + 3352, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3352)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v62 = fla(cx.fp as u64 + 3356, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3356)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v65 = ld_u32(((cx.fp as u64 + 3328).wrapping_add((v36 as u64))) as *const u8, iota(0), 32);
					v66 = add64(a0, splat64(64u64 as u64));
					v68 = add64(v66, splat64(v35.wrapping_mul(8u64) as u64));
					v69 = lda_u64(v68, v42);
					v70 = lda_u32(v37, v42);
					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v69, v70, splat(0u32 as u32), a2);
					v72 = lda_u64(v68, v42);
					v73 = lda_u32(v37, v42);
					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v72, v73, splat(1u32 as u32), a3);
					v76 = cgt_r(v65, splat(2u32 as u32));
					v77 = and_r(v42, v76);
					v78 = any(&v77);
					if v78 {
						v86 = lda_u64(v68, v77);
						v87 = lda_u32(v37, v77);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v77, v86, v87, splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v92 = cgt_r(v65, splat(3u32 as u32));
					v93 = and_r(v42, v92);
					v94 = any(&v93);
					if v94 {
						v96 = lda_u64(v68, v93);
						v97 = lda_u32(v37, v93);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v96, v97, splat(3u32 as u32), splat64(a5 as u64));
						v99 = lda_u64(v68, v93);
						v100 = lda_u32(v37, v93);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v99, v100, splat(4u32 as u32), a6);
						v102 = lda_u64(v68, v93);
						v103 = lda_u32(v37, v93);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v102, v103, splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v107 = lda_u64(v68, v42);
				v108 = lda_u32(v37, v42);
				v110 = lda_u32(add64(a0, splat64(132u64 as u64)), v42);
				v112 = lda_u64(add64(v107, splat64(600u64 as u64)), v42);
				sta_u32(add64(v107, add64(v112, cat_w(mul_r(splat(4u32 as u32), v108), R([vdupq_n_u32(0); 1])))), v42, v110);
				ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v42, v107, v108, v110);
				v120 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v120, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v81 = add64(a0, splat64(v36 as u64));
		v82 = lda_u32(v81, v1);
		sta_u32(v81, v1, add_r(v82, splat(1u32 as u32)));
		return ;
	} else {
		i6680ee9b546f16a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib960de01780819e2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = i82e5974530b66cce(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v8, v6);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9719786c3964c3a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v159: R<2>;
	let mut v163: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v183: R<1>;
	let mut v185: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 41472);
	{ let f = [(v61 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v10, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v10, v103);
		v105 = bic_r(v10, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i8d37d02e8d83fdbe(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, splat64(v119 as u64), splat64(v125 as u64), splat64(v122 as u64), v86, v126, 5u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				'b15: {
					v136 = fla(cx.fp as u64 + 20736, 48);
					v137 = v72.wrapping_add(24u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v138);
					v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v141);
					v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v147 = fla(cx.fp as u64 + 22272, 48);
					v149 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v150 = bic_r(v132, v149);
					v152 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
					v153 = bic_r(v132, v152);
					v154 = orr_r(v150, v153);
					v155 = any(&v154);
					if v155 {
						ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, splat64(v139 as u64), splat64(v142 as u64), 8u32, v144, v146);
						v159 = fla(cx.fp as u64 + 27648, 48);
						cpyb((cx.fp as u64 + 22272), (cx.fp as u64 + 27648), &v132, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
						v163 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v163 as u64); 16], &v132, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22272), &v132, 48);
				v168 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v168);
				v171 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v172 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v171);
				v173 = (((v123 as u64)) as *const u32).read_unaligned();
				v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v173);
				v175 = (((v137 as u64)) as *const u32).read_unaligned();
				v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v175);
				v177 = i462b41c7bf29c1b4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, splat64(v58 as u64), splat64(v119 as u64), splat64(v169 as u64), splat64(v172 as u64), splat64(v174 as u64), splat64(v176 as u64), v136, splat64(v122 as u64), v86, v127, 5u32, splat64(0u64 as u64), splat(0u32 as u32));
				v179 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v183 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v179 as u32), v86), splat(3u32 as u32))));
				v185 = add64(splat64(v122 as u64), cat_w(v183, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v183); stj_u32(v132, orr_r(splat(1342177280u32 as u32), v177), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib986c8192331e61b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 352);
	v8 = fla(cx.fp as u64 + 18176, 352);
	id7558402f8d5fcf2(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = fla(cx.fp as u64 + 58368, 352);
	cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
	cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v0, 352);
	v13 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v0, 352);
	return ;
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98cd0dd727bba00(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib993168b7cf23b9e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v50: R<2>;
	let mut v58: bool;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v84: R<1>;
	'b5: {
		v2 = k;
		v10 = 0u32;
		v15 = (l64(a0)[first(&v2)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = (l64(a1)[first(&v2)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v27 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v31 = lda_u32(add64(a1, cat_w(add_r(v27, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v32 = add_r(v27, splat(8u32 as u32));
				v36 = lda_u8(add64(a1, cat_w(add_r(v32, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v38 = i48e5d89b3a37064c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v36);
				v40 = cgt_r(v31, splat(1u32 as u32));
				v41 = and_r(v2, v40);
				v42 = any(&v41);
				if v42 {
					(v54, v55, v56, v57) = (v41, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
					'l6: loop {
						'b12: {
							v58 = any(&v54);
							if v58 {
								v66 = clt_r(v55, v31);
								v67 = and_r(v54, v66);
								v68 = any(&v67);
								if v68 {
									v74 = lda_u8(add64(a1, cat_w(add_r(v32, v55), R([vdupq_n_u32(0); 1]))), v67);
									v76 = bsl_r(v67, v74, v57);
									v77 = i48e5d89b3a37064c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, a0, a3, v76);
									v79 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, 0u64, 0u32, v56, v77);
									v80 = bsl_w(v67, v79, v56);
									if v68 {
										v84 = bsl_r(v67, add_r(v55, splat(1u32 as u32)), v55);
										(v54, v55, v56, v57) = (v67, v84, v80, v76);
										continue 'l6;
									} else {
										v60 = v80;
										break 'b12;
									}
								} else {
									v60 = v56;
									break 'b12;
								}
							} else {
								v60 = v56;
								break 'b12;
							}
						}
						v61 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, 0u64, 0u32, v60, 24301u64);
						v63 = bsl_w(v41, v61, v38);
						v50 = v63;
						break 'b7;
					}
				} else {
					v50 = v38;
					break 'b7;
				}
			}
			v52 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v50);
			v46 = v52;
			break 'b5;
		} else {
			v44 = i0c1885994195dc9e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, a2, a3);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9eb7e5df3c8910b(cx: Cx, k: R<1>, a0: u64) {
	let mut v5: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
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
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba5ed152979fbb8e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				id2c4ef9403624ad4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `src_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba687d4c21ccbc34(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v40: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v108: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v77: R<1>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = mul_r(a4, splat(16u32 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v14); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v14);
	v18 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v20 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(a3, v16), v14);
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, v14), a3);
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), a4);
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, a4), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(a2, mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = i18c343e36bcd00b5(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, a0, v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v108 = bsl_r(v44, add_r(v34, a4), v34);
						(v33, v34, v35, v36, v37) = (v44, v108, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba6abee67fa98c09(cx: Cx) {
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
	iaafa910476b439cd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa1f3032b42310e(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v9 = fla(cx.fp as u64 + 6912, 352);
		v10 = fla(cx.fp as u64 + 18176, 352);
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			i2f1e6dac8d2a6c50(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v1, a0, splat(a1 as u32));
			v18 = fla(cx.fp as u64 + 58368, 352);
			cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v1, 352);
			break 'b3;
		} else {
			ibbf0c3036f5b2256(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v1, v11, a1);
			v22 = (cx.fp as u64 + 58368);
			cpy(at((cx.fp as u64 + 18176), iota(0), 352), [(v22 as u64); 16], &v1, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v1, 352);
	v26 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 7192, 352);
	v29 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v29 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 7176, 352);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 7184, 352);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v1, 352);
	return ;
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibade030280f0f528(cx: Cx) {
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
	i1357927324a321c4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaf48d9589b74baa(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	'b4: {
		v1 = k;
		v8 = 0i64;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v1);
			v19 = lda_u32(add64(v17, splat64(8u64 as u64)), v1);
			v20 = lda_u64(v16, v1);
			v21 = i18bf3199e3bc03f9(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v20);
			(v27, v28, v29, v30) = (v1, v19, v21, splat64(v8 as u64));
			'l3: loop {
				'b9: {
					v31 = any(&v27);
					if v31 {
						v39 = clt_r(v28, v29);
						v40 = and_r(v27, v39);
						v41 = any(&v40);
						if v41 {
							v45 = R(core::array::from_fn(|r| vshlq_u32(add_r(v28, v29).0[r], vdupq_n_s32(-1))));
							v46 = lda_u64(v16, v40);
							v47 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, v46, 0u32, v45, splat(0u32 as u32), 0u64);
							v49 = bsl_w(v40, v47, v30);
							v51 = lt64s(v49, a1);
							v52 = and_r(v40, v51);
							v53 = bic_r(v40, v51);
							v55 = bsl_r(v52, add_r(v45, splat(1u32 as u32)), v28);
							v56 = bsl_r(v53, v45, v29);
							(v27, v28, v29, v30) = (v40, v55, v56, v49);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v33 = clt_r(v28, v21);
					v34 = v33;
					v35 = and_r(v1, v34);
					v36 = any(&v35);
					if v36 {
						v59 = lda_u64(v16, v35);
						v60 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, v59, 0u32, v28, splat(0u32 as u32), 0u64);
						v63 = bsl_r(v35, eq64(v60, a1), v33);
						v66 = v63;
						break 'b12;
					} else {
						v66 = v33;
						break 'b12;
					}
				}
				v67 = v66;
				v68 = bic_r(v1, v67);
				v69 = bsl_r(v68, splat(4294967295u32 as u32), v28);
				v25 = v69;
				break 'b4;
			}
		} else {
			v23 = if04cad934be4a327(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `atoms_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3286920a987ed7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb4b53729ba110d4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				id2c4ef9403624ad4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb5883fa488f4ad4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = ifd3e8c2a9215eed4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb6003859fa024e9(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}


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
pub(super) unsafe fn id6d585c04e0f5151(cx: Cx) {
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
	let mut v49: u64;
	let mut v50: u32;
	let mut v65: i32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v111: u32;
	let mut v92: u32;
	let mut v97: u32;
	let mut v115: u32;
	let mut v119: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v141: u32;
	let mut v142: bool;
	let mut v156: R<1>;
	let mut v153: u32;
	let mut v154: bool;
	let mut v147: u32;
	let mut v148: bool;
	let mut v157: bool;
	let mut v165: R<1>;
	let mut v161: u32;
	let mut v163: R<1>;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u32;
	let mut v190: u32;
	let mut v173: u32;
	let mut v167: i32;
	let mut v169: R<1>;
	let mut v195: u32;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: u32;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u32;
	let mut v218: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v228: u64;
	let mut v229: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v657: u64;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v661: u64;
	let mut v662: u32;
	let mut v663: i64;
	let mut v667: i64;
	let mut v665: i64;
	let mut v245: u64;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v669: u64;
	let mut v671: u32;
	let mut v674: u64;
	let mut v677: u64;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v273: bool;
	let mut v275: R<2>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v282: R<1>;
	let mut v278: R<2>;
	let mut v325: R<1>;
	let mut v326: u32;
	let mut v327: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: u32;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: u32;
	let mut v298: R<1>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v307: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v452: u32;
	let mut v459: u32;
	let mut v460: R<1>;
	let mut v454: u32;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v376: R<1>;
	let mut v377: u32;
	let mut v378: R<1>;
	let mut v511: u32;
	let mut v470: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v512: bool;
	let mut v476: bool;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v433: u32;
	let mut v408: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v417: R<2>;
	let mut v421: u32;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v478: R<1>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v424: u32;
	let mut v425: u32;
	let mut v521: R<1>;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v479: R<1>;
	let mut v480: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v431: u32;
	let mut v523: u32;
	let mut v530: u32;
	let mut v525: u32;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v506: R<1>;
	let mut v444: u32;
	let mut v531: u32;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v577: R<2>;
	let mut v578: u64;
	let mut v579: u32;
	let mut v580: R<2>;
	let mut v585: R<1>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<1>;
	let mut v594: R<1>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<1>;
	let mut v603: R<1>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<1>;
	let mut v612: R<1>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<1>;
	let mut v621: R<1>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<1>;
	let mut v630: R<1>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<1>;
	let mut v540: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v648: R<2>;
	let mut v649: R<1>;
	let mut v650: u32;
	let mut v651: u32;
	let mut v652: u32;
	let mut v545: bool;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v547: R<1>;
	let mut v548: u32;
	let mut v567: R<1>;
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
		v49 = (cx.tg as u64 + 0);
		v50 = 0u32;
		v65 = 0i32;
		v68 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v74 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v78 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v74 >= v78)) {
				return;
			} else {
				v83 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v88 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v83 >= v88)) {
					return;
				} else {
					v92 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v97 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v92 >= v97)) {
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
	v102 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v103 = iota(cx.lid0);
	v104 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v105 = (cx.fp as u64 + 16896);
	v106 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v108 = (cx.fp as u64 + 52736);
	{ let f = [(v108 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v106 as u64) as *mut u8, 176); }
	{ let f = [(v106 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v105 as u64) as *mut u8, 176); }
	v111 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v102);
	if ((v111 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v115 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v111);
			v119 = v17.wrapping_add((((v111.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v122 = v18.wrapping_add(((v111.wrapping_mul(v70) as u64)));
			v128 = ((v111.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v129 = v20.wrapping_add(v128);
			v130 = v21.wrapping_add(v128);
			v131 = v102.wrapping_sub(v115);
			v133 = ceq_r(v103, splat(0u32 as u32));
			v134 = any(&v133);
			if v134 {
				'b17: {
					v136 = v49.wrapping_add(0u64);
					v141 = (((v129.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v142 = (v131 >= v141);
					if v142 {
						v156 = splat(if v142 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v153 = (((v130.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v154 = (v153 != 0u32);
							if v154 {
								v165 = splat(if v154 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v161 = (((v130.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v163 = bsl_r(v133, splat(if ((v161 != 0u32)) { u32::MAX } else { 0 }), splat(if v154 { u32::MAX } else { 0 }));
								v165 = v163;
								break 'b24;
							}
						}
						v167 = (words1(and_r(v165, splat(1)))[first(&v133)] as i32);
						v169 = bsl_r(v133, splat(if ((v167 != 0)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
						v156 = v169;
						break 'b17;
					}
				}
				'b27: {
					v157 = (words1(v156)[first(&v133)] != 0);
					if v157 {
						v173 = 1u32;
						break 'b27;
					} else {
						v173 = 0u32;
						break 'b27;
					}
				}
				(((v136 as u64)) as *mut u32).write_unaligned(v173);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v147 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v148 = (v147 != 0u32);
		if v148 {
			return;
		} else {
			'b28: {
				v177 = (cx.fp as u64 + 29184);
				{ let f = [(v122 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v177 as u64) as *mut u8, 24); }
				v180 = (((v119.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v105, v180);
				v183 = (((v119.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v184 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v105, v183);
				v185 = (((v177 as u64)) as *const u64).read_unaligned();
				v186 = (v185 as u32);
				v188 = (((v181.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v190 = (((v181.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v188 < v190)) {
					v195 = v188;
					break 'b28;
				} else {
					v195 = v190;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v195)) {
					(v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (0u32, splat(v65 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), 4294967295u32, splat(v50 as u32), 0u32, 0u32);
					'l31: loop {
						'b37: {
							v211 = add_r(splat(v198 as u32), v103);
							v212 = clt_r(v211, splat(v195 as u32));
							v213 = v212;
							v214 = any(&v213);
							if v214 {
								v228 = (((v181.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v229 = mul_r(splat(4u32 as u32), v211);
								v234 = ld_u32((0u64.wrapping_add((v228 as u64)).wrapping_add((v181 as u64))) as *const u8, ix_on(v213, v229), 1);
								v235 = bsl_r(v213, v234, v199);
								v237 = bsl_r(v213, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v235.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v212);
								(v240, v241) = (v237, v235);
								break 'b37;
							} else {
								(v240, v241) = (v212, v199);
								break 'b37;
							}
						}
						'b43: {
							v242 = v240;
							v243 = any(&v242);
							if v243 {
								v245 = (cx.fp as u64 + 29196);
								v246 = (((v245 as u64)) as *const u32).read_unaligned();
								v247 = fla(cx.fp as u64 + 32256, 12);
								v248 = i0b2027197cb23c4b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, splat64(v105 as u64), v186, v181, v211, v246, v247);
								v249 = bsl_r(v242, v248, splat(if false { u32::MAX } else { 0 }));
								v250 = (cx.fp as u64 + 29200);
								v251 = (((v250 as u64)) as *const u32).read_unaligned();
								v252 = fla(cx.fp as u64 + 32768, 12);
								v253 = i0b2027197cb23c4b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, splat64(v105 as u64), v186, v181, v211, v251, v252);
								v255 = bsl_r(v242, and_r(v253, v249), splat(if false { u32::MAX } else { 0 }));
								v256 = (cx.fp as u64 + 29204);
								v257 = (((v256 as u64)) as *const u32).read_unaligned();
								v258 = fla(cx.fp as u64 + 33280, 12);
								v259 = i0b2027197cb23c4b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, splat64(v105 as u64), v186, v181, v211, v257, v258);
								v261 = bsl_r(v242, and_r(v259, v255), splat(if false { u32::MAX } else { 0 }));
								v264 = v261;
								break 'b43;
							} else {
								v264 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v265 = fla(cx.fp as u64 + 34304, 8);
							v266 = v264;
							v267 = bic_r(v15, v266);
							v269 = bsl_r(v267, splat(0u32 as u32), bsl_r(v266, splat(1u32 as u32), v200));
							v270 = and_r(v103, splat(15));
							v271 = R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-4))));
							v272 = v104.checked_div(16u32).unwrap_or(0);
							v273 = (v272 <= 1u32);
							if v273 {
								v275 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v280, v281, v282) = (v269, 1u32, v201);
								'l46: loop {
									v283 = { let v = words1(v280); let l = words1(splat(v281 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v284 = iota(cx.lid0 % 32);
									v286 = cge_r(v284, splat(v281 as u32));
									v287 = bic_r(v15, v286);
									v289 = bsl_r(v287, v280, bsl_r(v286, v283, v282));
									v291 = cge_r(v270, splat(v281 as u32));
									v293 = bsl_r(v291, add_r(v280, v289), v280);
									v294 = v281.wrapping_shl(1u32 as u32);
									if ((v294 < 16u32)) {
										(v280, v281, v282) = (v293, v294, v289);
										continue 'l46;
									} else {
										v298 = { let v = words1(v293); let l = words1(splat(15u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v298; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
										v300 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v293, v269), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v303 = fla(cx.fp as u64 + 37636, 8);
										v304 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
										v305 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v305 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v307 = fla(cx.fp as u64 + 38912, 8);
										cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 37632), &v15, 8);
										(v310, v311, v312, v313) = (v289, v202, v203, v204);
										break 'b52;
									}
								}
							} else {
								v278 = fla(cx.fp as u64 + 37888, 4);
								(v325, v326, v327) = (v269, 1u32, v202);
								'l47: loop {
									v328 = { let v = words1(v325); let l = words1(splat(v326 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v329 = iota(cx.lid0 % 32);
									v331 = cge_r(v329, splat(v326 as u32));
									v332 = bic_r(v15, v331);
									v334 = bsl_r(v332, v325, bsl_r(v331, v328, v327));
									v336 = cge_r(v270, splat(v326 as u32));
									v338 = bsl_r(v336, add_r(v325, v334), v325);
									v339 = v326.wrapping_shl(1u32 as u32);
									if ((v339 < 16u32)) {
										(v325, v326, v327) = (v338, v339, v334);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<1> = v338; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
											v345 = ceq_r(v270, splat(15u32 as u32));
											v346 = any(&v345);
											if v346 {
												v350 = add64(splat64(v49 as u64), mul64(cat_w(v271, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v351 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(v271); stj_u32(v345, v351, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v272 <= 16u32)) {
												v359 = clt_r(v270, splat(v272 as u32));
												v360 = bic_r(v15, v359);
												v364 = ld_u32(base_on(&v359, 0u64.wrapping_add((v49 as u64))), ix_on(v359, v270), 4);
												v366 = bsl_r(v360, splat(0u32 as u32), bsl_r(v359, v364, v203));
												(v376, v377, v378) = (v366, 1u32, v204);
												'l66: loop {
													v379 = { let v = words1(v376); let l = words1(splat(v377 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v381 = cge_r(v329, splat(v377 as u32));
													v382 = bic_r(v15, v381);
													v384 = bsl_r(v382, v376, bsl_r(v381, v379, v378));
													v386 = cge_r(v270, splat(v377 as u32));
													v388 = bsl_r(v386, add_r(v376, v384), v376);
													v389 = v377.wrapping_shl(1u32 as u32);
													if ((v389 < 16u32)) {
														(v376, v377, v378) = (v388, v389, v384);
														continue 'l66;
													} else {
														v393 = fla(cx.fp as u64 + 37632, 8);
														v394 = sub_r(v388, v366);
														v396 = { let v = words1(v394); let l = words1(and_r(v271, splat(15u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v397 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v396, v397), v269), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v401 = fla(cx.fp as u64 + 37636, 8);
														v402 = { let v = words1(v388); let l = words1(splat(15u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v402, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v369, v370) = (v366, v384);
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v134 {
														'b83: {
															if v134 {
																if ((0u32 < v272)) {
																	(v424, v425) = (0u32, 0u32);
																	'l88: loop {
																		v428 = v49.wrapping_add((((v424 as u64)).wrapping_mul(4u64)));
																		v429 = (((v428 as u64)) as *const u32).read_unaligned();
																		(((v428 as u64)) as *mut u32).write_unaligned(v425);
																		v431 = v425.wrapping_add(v429);
																		if v134 {
																			v444 = v424.wrapping_add(1u32);
																			if v134 {
																				if ((v444 < v272)) {
																					(v424, v425) = (v444, v431);
																					continue 'l88;
																				} else {
																					v433 = v431;
																					break 'b83;
																				}
																			} else {
																				v433 = v431;
																				break 'b83;
																			}
																		} else {
																			v433 = v431;
																			break 'b83;
																		}
																	}
																} else {
																	v433 = 0u32;
																	break 'b83;
																}
															} else {
																v433 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v272 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v433);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v408 = fla(cx.fp as u64 + 37632, 8);
												v412 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v271, 4);
												v413 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v412, v413), v269), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v417 = fla(cx.fp as u64 + 37636, 8);
												v421 = (((v49.wrapping_add((((v272 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v421 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v369, v370) = (v203, v204);
												break 'b80;
											}
										}
										v372 = fla(cx.fp as u64 + 37632, 8);
										v373 = fla(cx.fp as u64 + 38912, 8);
										cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 37632), &v15, 8);
										(v310, v311, v312, v313) = (v201, v334, v369, v370);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v314 = fla(cx.fp as u64 + 38912, 8);
							v315 = fla(cx.fp as u64 + 34560, 8);
							cpyb((cx.fp as u64 + 34560), (cx.fp as u64 + 38912), &v15, 8);
							cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 34560), &v15, 8);
							v320 = and_r(v240, ceq_r(v264, R([vdupq_n_u32(0); 1])));
							v321 = bic_r(v15, v320);
							v323 = bsl_r(v321, splat(4294967295u32 as u32), bsl_r(v320, v211, v205));
							if v273 {
								v452 = { let v = words1(v323); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v459, v460) = (v452, v206);
								break 'b58;
							} else {
								'b65: {
									v454 = { let v = words1(v323); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v456 = ceq_r(v270, splat(0u32 as u32));
									v457 = any(&v456);
									if v457 {
										{ let i = words1(v271); stj_u32(v456, splat(v454 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v470 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v473, v474, v475) = (v15, v270, v206);
								'l70: loop {
									'b87: {
										v476 = any(&v473);
										if v476 {
											v484 = clt_r(v474, splat(v272 as u32));
											v485 = and_r(v473, v484);
											v486 = any(&v485);
											if v486 {
												v491 = add64(splat64(v49 as u64), mul64(cat_w(v474, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v492 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v485, v474), 4);
												v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												v495 = clt_r(v492, v493);
												v496 = and_r(v485, v495);
												v497 = bic_r(v485, v495);
												v498 = ld_u32(base_on(&v496, 0u64.wrapping_add((v49 as u64))), ix_on(v496, v474), 4);
												v499 = bsl_r(v496, v498, v475);
												v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												v501 = bsl_r(v497, v500, v499);
												{ let i = words1(iota(0)); stj_u32(v485, v501, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v486 {
													v506 = bsl_r(v485, add_r(v474, splat(16u32 as u32)), v474);
													(v473, v474, v475) = (v485, v506, v501);
													continue 'l70;
												} else {
													v478 = v501;
													break 'b87;
												}
											} else {
												v478 = v475;
												break 'b87;
											}
										} else {
											v478 = v475;
											break 'b87;
										}
									}
									v479 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v480 = { let v = words1(v479); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									(v459, v460) = (v480, v478);
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v459 < v207)) {
								v511 = v459;
								break 'b69;
							} else {
								v511 = v207;
								break 'b69;
							}
						}
						'b84: {
							v512 = any(&v266);
							if v512 {
								v514 = fla(cx.fp as u64 + 33288, 12);
								v515 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v517 = bsl_r(v266, R(core::array::from_fn(|r| vshlq_u32(v515.0[r], vdupq_n_s32(-3)))), v208);
								v520 = v517;
								break 'b84;
							} else {
								v520 = v208;
								break 'b84;
							}
						}
						'b95: {
							v521 = bsl_r(v267, splat(0u32 as u32), v520);
							if v273 {
								v523 = { let v = words1(v521); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v530 = v523;
								break 'b95;
							} else {
								'b102: {
									v525 = { let v = words1(v521); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v527 = ceq_r(v270, splat(0u32 as u32));
									v528 = any(&v527);
									if v528 {
										{ let i = words1(v271); stj_u32(v527, splat(v525 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v540 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v543, v544) = (v15, v270);
								'l106: loop {
									'b113: {
										v545 = any(&v543);
										if v545 {
											v552 = clt_r(v544, splat(v272 as u32));
											v553 = and_r(v543, v552);
											v554 = any(&v553);
											if v554 {
												v560 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v553, v544), 4);
												v561 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v553, add_r(v561, v560), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v554 {
													v567 = bsl_r(v553, add_r(v544, splat(16u32 as u32)), v544);
													(v543, v544) = (v553, v567);
													continue 'l106;
												} else {
													break 'b113;
												}
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									}
									v547 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v548 = { let v = words1(v547); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v530 = v548;
									break 'b95;
								}
							}
						}
						'b105: {
							v531 = v209.wrapping_add(v530);
							if v512 {
								v570 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v572 = mul_r(splat(8u32 as u32), add_r(splat(v210 as u32), v570));
								v575 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(0u32 as u32))));
								v577 = add64(splat64(v184 as u64), cat_w(v575, R([vdupq_n_u32(0); 1])));
								v578 = (cx.fp as u64 + 29192);
								v579 = (((v578 as u64)) as *const u32).read_unaligned();
								v580 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v266, v181, v211, v579);
								{ let i = words1(v575); stj_u64(v266, v580, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v585 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(1u32 as u32))));
								v587 = add64(splat64(v184 as u64), cat_w(v585, R([vdupq_n_u32(0); 1])));
								v588 = fla(cx.fp as u64 + 32256, 12);
								v589 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words1(v585); stj_u64(v266, cat_w(v589, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v594 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(2u32 as u32))));
								v596 = add64(splat64(v184 as u64), cat_w(v594, R([vdupq_n_u32(0); 1])));
								v597 = fla(cx.fp as u64 + 32768, 12);
								v598 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words1(v594); stj_u64(v266, cat_w(v598, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v603 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(3u32 as u32))));
								v605 = add64(splat64(v184 as u64), cat_w(v603, R([vdupq_n_u32(0); 1])));
								v606 = fla(cx.fp as u64 + 33280, 12);
								v607 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words1(v603); stj_u64(v266, cat_w(v607, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v612 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(4u32 as u32))));
								v614 = add64(splat64(v184 as u64), cat_w(v612, R([vdupq_n_u32(0); 1])));
								v615 = fla(cx.fp as u64 + 32260, 12);
								v616 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words1(v612); stj_u64(v266, cat_w(v616, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v621 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(5u32 as u32))));
								v623 = add64(splat64(v184 as u64), cat_w(v621, R([vdupq_n_u32(0); 1])));
								v624 = fla(cx.fp as u64 + 32264, 12);
								v625 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words1(v621); stj_u64(v266, cat_w(v625, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v630 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(6u32 as u32))));
								v632 = add64(splat64(v184 as u64), cat_w(v630, R([vdupq_n_u32(0); 1])));
								v633 = fla(cx.fp as u64 + 32772, 12);
								v634 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words1(v630); stj_u64(v266, cat_w(v634, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v639 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(7u32 as u32))));
								v641 = add64(splat64(v184 as u64), cat_w(v639, R([vdupq_n_u32(0); 1])));
								v642 = fla(cx.fp as u64 + 32776, 12);
								v643 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words1(v639); stj_u64(v266, cat_w(v643, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v648 = fla(cx.fp as u64 + 34308, 8);
						v649 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v650 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v651 = v210.wrapping_add(v650);
						v652 = v198.wrapping_add(v104);
						if ((v652 < v195)) {
							(v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (v652, v241, v269, v310, v311, v312, v313, v323, v460, v511, v521, v531, v651);
							continue 'l31;
						} else {
							(v216, v217, v218) = (v511, v651, v531);
							break 'b32;
						}
					}
				} else {
					(v216, v217, v218) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v221 = cne_r(v103, splat(0u32 as u32));
			v222 = bic_r(v15, v221);
			v223 = any(&v222);
			if v223 {
				'b42: {
					v657 = v184.wrapping_add(336u64);
					if ((v216 != 4294967295u32)) {
						v661 = (cx.fp as u64 + 29192);
						v662 = (((v661 as u64)) as *const u32).read_unaligned();
						v663 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v222, v181, v216, v662);
						v667 = v663;
						break 'b42;
					} else {
						v665 = (9223372036854775808u64 as i64);
						v667 = v665;
						break 'b42;
					}
				}
				(((v657 as u64)) as *mut i64).write_unaligned(v667);
				v669 = v184.wrapping_add(320u64);
				v671 = 32u32.wrapping_add(64u32.wrapping_mul(v217));
				(((v669 as u64)) as *mut u64).write_unaligned(((v671 as u64)));
				v674 = v184.wrapping_add(328u64);
				(((v674 as u64)) as *mut u64).write_unaligned(((v217 as u64)));
				v677 = v184.wrapping_add(344u64);
				(((v677 as u64)) as *mut u64).write_unaligned(((v218 as u64)));
				(((v130.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v671);
				return;
			} else {
				return;
			}
		}
	}
}

/// `blooms_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id71bf637ff8772eb(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `row_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id736fda84985791a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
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
					v35 = i1463d9cda3663f51(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a1, a2, v19);
					v36 = i48e35d80661a6b13(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, a3, v19);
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

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id74848c6f3d0447d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v43: R<1>;
	v1 = k;
	v13 = (l64(a0)[first(&v1)] as u64);
	v15 = eq64(a0, splat64(v13 as u64));
	v16 = bic_r(v1, v15);
	v17 = (l64(a1)[first(&v1)] as u64);
	v19 = eq64(a1, splat64(v17 as u64));
	v20 = bic_r(v1, v19);
	v21 = orr_r(v16, v20);
	v22 = (l64(a2)[first(&v1)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v1, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v30 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
		v32 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
		v35 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v32, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
		(v39, v40) = (v1, splat(1u32 as u32));
		'l3: loop {
			'b8: {
				v41 = any(&v39);
				if v41 {
					v49 = clt_r(v40, v35);
					v50 = and_r(v39, v49);
					v51 = any(&v50);
					if v51 {
						v55 = bsl_r(v50, mul_r(v40, splat(2u32 as u32)), v40);
						(v39, v40) = (v50, v55);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v43 = i31d0e2a4b4c52667(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v1, a1, v30, v40, a3);
			sta_u64(add64(a1, cat_w(v43, R([vdupq_n_u32(0); 1]))), v1, splat64(0u64 as u64));
			return ;
		}
	} else {
		id9301904f1ddcf87(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3);
		return ;
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7558402f8d5fcf2(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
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
	v9 = fla(cx.fp as u64 + 5888, 352);
	cpy(at((cx.fp as u64 + 5888), iota(0), 352), [(a0 as u64); 16], &v3, 176);
	v11 = fla(cx.fp as u64 + 6192, 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6196, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6200, 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6188, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6204, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6208, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6212, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6216, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6220, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6224, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6064, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6184, 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6152, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6160, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6168, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6176, 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 17408, 352);
	cpyb((cx.fp as u64 + 17408), (cx.fp as u64 + 5888), &v3, 352);
	return ;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7833793323fe525(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v9 = add_r(splat(v7 as u32), mul_r(splat(4u32 as u32), a1));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(v12, splat(20u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	return v16;
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7b5b3db6f8c8e66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v82: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v19, v21);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v37);
		v39 = fla(cx.fp as u64 + 39424, 64);
		cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v2, 64);
		v41 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = fla(cx.fp as u64 + 39424, 208);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 7424), &v46, 208);
				v51 = fla(cx.fp as u64 + 39608, 208);
				v52 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v46);
				v55 = add_r(v54, splat(8u32 as u32));
				v56 = fla(cx.fp as u64 + 25088, 216);
				v57 = (l64(v10)[first(&v46)] as u64);
				v59 = eq64(v10, splat64(v57 as u64));
				v60 = bic_r(v46, v59);
				v61 = any(&v60);
				if v61 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v67 = fla(cx.fp as u64 + 54784, 216);
					cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v46, 216);
					break 'b9;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v71 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v71 as u64); 16], &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v74 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v75 = fla(cx.fp as u64 + 32000, 216);
				if v61 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v78 = fla(cx.fp as u64 + 54784, 216);
					cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v46, 216);
					break 'b12;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v82 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v82 as u64); 16], &v46, 216);
					break 'b12;
				}
			}
			v86 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v87 = add_r(v74, v86);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v46, 64);
			v89 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v46);
			v92 = mul_r(v87, v91);
			v94 = cgt_r(v55, v92);
			v95 = bic_r(v46, v94);
			v97 = bsl_r(v46, bsl_r(v95, v92, v55), splat(0u32 as u32));
			v64 = v97;
			break 'b8;
		} else {
			v64 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v64;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7fb8f96af5ebd32(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7fe0f23533938da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: u64;
	let mut v173: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v265: bool;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v250: u32;
	let mut v251: bool;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v325: bool;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: u32;
	let mut v300: bool;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v381: bool;
	let mut v310: R<1>;
	let mut v354: u32;
	let mut v355: bool;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v424: bool;
	let mut v319: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v402: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v376: R<1>;
	let mut v412: R<1>;
	let mut v459: u32;
	let mut v460: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v482: bool;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v629: bool;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v602: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v665: R<1>;
	let mut v666: R<2>;
	let mut v667: R<1>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<2>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v696: u32;
	let mut v697: bool;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v1094: u64;
	let mut v1096: u32;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v582: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v725: bool;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v1104: u64;
	let mut v588: u32;
	let mut v589: u32;
	let mut v590: bool;
	let mut v591: R<1>;
	let mut v594: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v598: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v1052: R<1>;
	let mut v595: R<1>;
	let mut v733: R<1>;
	let mut v735: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: bool;
	let mut v783: R<1>;
	let mut v785: R<2>;
	let mut v786: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v803: bool;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v831: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v805: R<1>;
	let mut v1048: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v806: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v819: R<2>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v858: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v894: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v895: bool;
	let mut v971: bool;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: bool;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v903: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v914: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1003: R<1>;
	let mut v1006: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v920: u32;
	let mut v921: u32;
	let mut v922: bool;
	let mut v923: R<1>;
	let mut v926: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: bool;
	let mut v1015: R<1>;
	let mut v1016: u32;
	let mut v1017: u32;
	let mut v1018: bool;
	let mut v1019: R<1>;
	let mut v1022: R<1>;
	let mut v1039: R<1>;
	let mut v1041: R<2>;
	let mut v1042: R<1>;
	let mut v927: R<1>;
	let mut v930: R<1>;
	let mut v932: R<1>;
	let mut v938: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1026: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v939: bool;
	let mut v1036: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v947: R<1>;
	let mut v949: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v959: R<1>;
	let mut v961: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(16u32) as u32), a28);
			v126 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v121, splat(v126 as u32));
			v128 = v127;
			v129 = bic_r(v28, v128);
			v130 = any(&v129);
			if v130 {
				'b8: {
					v133 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v134 = (v133 != 0u32);
					if v134 {
						v149 = splat(if v134 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v145 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v147 = bsl_r(v129, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v149 = v147;
						break 'b8;
					}
				}
				v150 = bsl_r(v129, v149, v127);
				v137 = v150;
				break 'b7;
			} else {
				v137 = v127;
				break 'b7;
			}
		}
		v138 = v137;
		v139 = and_r(v28, v138);
		v140 = bic_r(v28, v139);
		v141 = any(&v140);
		if v141 {
			v153 = cne_r(v121, splat(0u32 as u32));
			v154 = and_r(v140, v153);
			v155 = orr_r(v139, v154);
			v156 = bic_r(v140, v155);
			v157 = any(&v156);
			if v157 {
				'b15: {
					v160 = fla(cx.fp as u64 + 19968, 208);
					v161 = fla(cx.fp as u64 + 26624, 208);
					v163 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
					v164 = bic_r(v156, v163);
					v165 = any(&v164);
					if v165 {
						ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
						v169 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v169 as u64); 16], &v156, 208);
						break 'b15;
					} else {
						ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
						v173 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v173 as u64); 16], &v156, 208);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v156, 208);
				v178 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v178);
				v180 = i0e58bccb124c2b33(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
				v182 = (((v179.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v184 = (((v179.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v186 = (((v179.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v187 = v179.wrapping_add(504u64);
				v188 = (((v187 as u64)) as *const u32).read_unaligned();
				(v190, v191, v192) = (v156, splat(0u32 as u32), splat(v58 as u32));
				'l16: loop {
					'b21: {
						v193 = any(&v190);
						if v193 {
							v196 = clt_r(v191, splat(v180 as u32));
							v197 = and_r(v190, v196);
							v198 = any(&v197);
							if v198 {
								'b28: {
									v202 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v191));
									v205 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v202), 1);
									v206 = add_r(v202, splat(4u32 as u32));
									v209 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v206), 1);
									v210 = add_r(v202, splat(12u32 as u32));
									v213 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v210), 1);
									v214 = ceq_r(v213, splat(0u32 as u32));
									v217 = and_r(v214, cgt_r(v209, splat(0u32 as u32)));
									v218 = and_r(v197, v217);
									v219 = any(&v218);
									if v219 {
										'b32: {
											v223 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v205));
											v226 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v223), 1);
											v227 = add_r(v226, splat(20u32 as u32));
											v230 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v227), 1);
											v231 = cne_r(v230, splat(0u32 as u32));
											v232 = v231;
											v233 = and_r(v218, v232);
											v234 = any(&v233);
											if v234 {
												v250 = (words1(v226)[first(&v233)] as u32);
												v251 = ie400200122a37830(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v233, v179, v250);
												v252 = bsl_r(v233, splat(if v251 { u32::MAX } else { 0 }), v231);
												v255 = v252;
												break 'b32;
											} else {
												v255 = v231;
												break 'b32;
											}
										}
										v256 = bsl_r(v218, v255, splat(if false { u32::MAX } else { 0 }));
										v237 = v256;
										break 'b28;
									} else {
										v237 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v238 = add_r(v202, splat(8u32 as u32));
								v240 = add64(splat64(v179 as u64), cat_w(v238, R([vdupq_n_u32(0); 1])));
								v241 = v237;
								v242 = and_r(v197, v241);
								v243 = bic_r(v197, v241);
								v245 = bsl_r(v243, splat(0u32 as u32), bsl_r(v242, splat(1u32 as u32), v192));
								{ let i = words1(v238); stj_u32(v197, v245, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v247 = bic_r(v197, v155);
								v248 = any(&v247);
								if v248 {
									v259 = bsl_r(v247, add_r(v191, splat(1u32 as u32)), v191);
									(v190, v191, v192) = (v247, v259, v245);
									continue 'l16;
								} else {
									(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
									break 'b21;
								}
							} else {
								(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
								break 'b21;
							}
						} else {
							(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
							break 'b21;
						}
					}
					'l21: loop {
						'b31: {
							v265 = any(&v262);
							if v265 {
								v268 = clt_r(v263, splat(v180 as u32));
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									'b39: {
										v274 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v263));
										v275 = add_r(v274, splat(8u32 as u32));
										v277 = add64(splat64(v179 as u64), cat_w(v275, R([vdupq_n_u32(0); 1])));
										v278 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v269, v275), 1);
										v280 = cne_r(and_r(v278, splat(1u32 as u32)), splat(0u32 as u32));
										v281 = v280;
										v282 = and_r(v269, v281);
										v283 = any(&v282);
										if v283 {
											v288 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v274), 1);
											v290 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v288));
											v293 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v290), 1);
											v294 = add_r(v293, splat(8u32 as u32));
											v297 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v294), 1);
											v298 = bsl_r(v282, v297, v264);
											v299 = (words1(v298)[first(&v282)] as u32);
											v300 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v282, v179, v180, v186, v299, v299);
											v301 = bsl_r(v282, splat(if v300 { u32::MAX } else { 0 }), v280);
											(v304, v305) = (v301, v298);
											break 'b39;
										} else {
											(v304, v305) = (v280, v264);
											break 'b39;
										}
									}
									'b49: {
										v306 = v304;
										v307 = and_r(v269, v306);
										v308 = any(&v307);
										if v308 {
											v310 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v307, v275), 1);
											{ let i = words1(v275); stj_u32(v307, orr_r(v310, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v315 = bic_r(v269, v155);
									v316 = any(&v315);
									if v316 {
										v319 = bsl_r(v315, add_r(v263, splat(1u32 as u32)), v263);
										(v262, v263, v264) = (v315, v319, v305);
										continue 'l21;
									} else {
										(v322, v323, v324) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b31;
									}
								} else {
									(v322, v323, v324) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b31;
								}
							} else {
								(v322, v323, v324) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b31;
							}
						}
						'l31: loop {
							'b42: {
								v325 = any(&v322);
								if v325 {
									v328 = clt_r(v323, splat(v180 as u32));
									v329 = and_r(v322, v328);
									v330 = any(&v329);
									if v330 {
										'b50: {
											v334 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v323));
											v335 = add_r(v334, splat(12u32 as u32));
											v338 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v329, v335), 1);
											v339 = ceq_r(v338, splat(0u32 as u32));
											v340 = v339;
											v341 = and_r(v329, v340);
											v342 = add_r(v334, splat(4u32 as u32));
											v345 = ld_u32(base_on(&v341, 0u64.wrapping_add((v179 as u64))), ix_on(v341, v342), 1);
											v348 = bsl_r(v329, and_r(v339, cgt_r(v345, splat(0u32 as u32))), v324);
											v349 = v348;
											v350 = and_r(v329, v349);
											v351 = any(&v350);
											if v351 {
												v354 = (words1(v323)[first(&v350)] as u32);
												v355 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v350, v179, v180, v186, v354);
												v356 = bsl_r(v350, splat(if v355 { u32::MAX } else { 0 }), v348);
												v359 = v356;
												break 'b50;
											} else {
												v359 = v348;
												break 'b50;
											}
										}
										'b62: {
											v360 = v359;
											v361 = and_r(v329, v360);
											v362 = any(&v361);
											if v362 {
												v364 = add_r(v334, splat(8u32 as u32));
												v366 = add64(splat64(v179 as u64), cat_w(v364, R([vdupq_n_u32(0); 1])));
												v367 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v361, v364), 1);
												{ let i = words1(v364); stj_u32(v361, orr_r(v367, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v372 = bic_r(v329, v155);
										v373 = any(&v372);
										if v373 {
											v376 = bsl_r(v372, add_r(v323, splat(1u32 as u32)), v323);
											(v322, v323, v324) = (v372, v376, v348);
											continue 'l31;
										} else {
											(v379, v380) = (v156, splat(0u32 as u32));
											break 'b42;
										}
									} else {
										(v379, v380) = (v156, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v379, v380) = (v156, splat(0u32 as u32));
									break 'b42;
								}
							}
							'l42: loop {
								'b53: {
									v381 = any(&v379);
									if v381 {
										v384 = clt_r(v380, splat(v180 as u32));
										v385 = and_r(v379, v384);
										v386 = any(&v385);
										if v386 {
											'b63: {
												v390 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v380));
												v391 = add_r(v390, splat(8u32 as u32));
												v394 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v385, v391), 1);
												v397 = cne_r(and_r(v394, splat(8u32 as u32)), splat(0u32 as u32));
												v398 = and_r(v385, v397);
												v399 = any(&v398);
												if v399 {
													v402 = add_r(v390, splat(12u32 as u32));
													{ let i = words1(v402); stj_u32(v398, splat(9u32 as u32), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v408 = bic_r(v385, v155);
											v409 = any(&v408);
											if v409 {
												v412 = bsl_r(v408, add_r(v380, splat(1u32 as u32)), v380);
												(v379, v380) = (v408, v412);
												continue 'l42;
											} else {
												(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v424 = any(&v415);
										if v424 {
											v433 = clt_r(v416, splat(v180 as u32));
											v434 = and_r(v415, v433);
											v435 = any(&v434);
											if v435 {
												'b76: {
													v439 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v416));
													v442 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v434, v439), 1);
													v443 = add_r(v439, splat(4u32 as u32));
													v446 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v434, v443), 1);
													v447 = add_r(v439, splat(12u32 as u32));
													v450 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v434, v447), 1);
													v452 = cne_r(v450, splat(0u32 as u32));
													v453 = and_r(v434, v452);
													v454 = bic_r(v434, v453);
													v455 = bic_r(v454, v155);
													v456 = any(&v455);
													if v456 {
														v459 = (words1(v416)[first(&v455)] as u32);
														v460 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v455, v179, v180, v186, v459);
														(v473, v474, v475, v476, v477, v478, v479, v480, v481) = (v455, splat(0u32 as u32), v417, v418, v419, v420, v421, v422, v423);
														'l75: loop {
															v482 = any(&v473);
															if v482 {
																v485 = clt_r(v474, v446);
																v486 = and_r(v473, v485);
																v487 = any(&v486);
																if v487 {
																	'b95: {
																		v492 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(v442, v474)));
																		v495 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v486, v492), 1);
																		v496 = add_r(v495, splat(20u32 as u32));
																		v499 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v486, v496), 1);
																		v501 = ceq_r(v499, splat(0u32 as u32));
																		v502 = and_r(v486, v501);
																		v503 = bsl_r(v502, splat(0u32 as u32), v475);
																		v504 = bic_r(v486, v502);
																		v506 = ceq_r(v499, splat(2u32 as u32));
																		v507 = and_r(v504, v506);
																		v508 = bsl_r(v507, splat(3u32 as u32), v503);
																		v509 = orr_r(v502, v507);
																		v510 = bic_r(v504, v509);
																		v511 = add_r(v495, splat(16u32 as u32));
																		v514 = ld_u32(base_on(&v510, 0u64.wrapping_add((v179 as u64))), ix_on(v510, v511), 1);
																		v516 = ceq_r(v514, splat(4294967295u32 as u32));
																		v517 = and_r(v510, v516);
																		v518 = bic_r(v510, v516);
																		v520 = bsl_r(v518, splat(2u32 as u32), bsl_r(v517, splat(1u32 as u32), v476));
																		v521 = bsl_r(v510, v520, v508);
																		if v460 {
																			v525 = bsl_r(v486, ceq_r(v521, splat(3u32 as u32)), splat(if v460 { u32::MAX } else { 0 }));
																			v528 = v525;
																			break 'b95;
																		} else {
																			v528 = splat(if v460 { u32::MAX } else { 0 });
																			break 'b95;
																		}
																	}
																	'b106: {
																		v529 = v528;
																		v530 = and_r(v486, v529);
																		v531 = bic_r(v486, v530);
																		v532 = bic_r(v531, v155);
																		v533 = any(&v532);
																		if v533 {
																			'b113: {
																				v536 = ceq_r(v521, splat(0u32 as u32));
																				v537 = and_r(v532, v536);
																				v538 = bic_r(v532, v536);
																				v540 = bsl_r(v537, add_r(v477, splat(1u32 as u32)), v477);
																				v542 = ceq_r(v521, splat(1u32 as u32));
																				v543 = and_r(v538, v542);
																				v544 = bic_r(v538, v542);
																				v546 = bsl_r(v543, add_r(v478, splat(1u32 as u32)), v478);
																				v547 = ceq_r(v521, splat(2u32 as u32));
																				v548 = v547;
																				v549 = and_r(v544, v548);
																				v550 = bic_r(v544, v548);
																				v552 = bsl_r(v549, add_r(v479, splat(1u32 as u32)), v479);
																				v554 = bsl_r(v550, add_r(v480, splat(1u32 as u32)), v480);
																				v555 = and_r(v532, v548);
																				v556 = any(&v555);
																				if v556 {
																					'b120: {
																						v568 = add_r(add_r(v495, splat(48u32 as u32)), splat(4u32 as u32));
																						v571 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v555, v568), 1);
																						v572 = add_r(v495, splat(8u32 as u32));
																						v575 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v555, v572), 1);
																						v576 = ceq_r(v571, v575);
																						v577 = v576;
																						v578 = bic_r(v555, v577);
																						v579 = any(&v578);
																						if v579 {
																							v588 = (words1(v571)[first(&v578)] as u32);
																							v589 = (words1(v575)[first(&v578)] as u32);
																							v590 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v578, v179, v180, v186, v588, v589);
																							v591 = bsl_r(v578, splat(if v590 { u32::MAX } else { 0 }), v576);
																							v594 = v591;
																							break 'b120;
																						} else {
																							v594 = v576;
																							break 'b120;
																						}
																					}
																					v595 = bsl_r(v555, v594, v547);
																					v582 = v595;
																					break 'b113;
																				} else {
																					v582 = v547;
																					break 'b113;
																				}
																			}
																			v583 = v582;
																			v584 = and_r(v532, v583);
																			v586 = bsl_r(v584, add_r(v481, splat(1u32 as u32)), v481);
																			(v559, v560, v561, v562, v563) = (v540, v546, v552, v554, v586);
																			break 'b106;
																		} else {
																			(v559, v560, v561, v562, v563) = (v477, v478, v479, v480, v481);
																			break 'b106;
																		}
																	}
																	v564 = bic_r(v486, v155);
																	v565 = any(&v564);
																	if v565 {
																		v598 = bsl_r(v564, add_r(v474, splat(1u32 as u32)), v474);
																		(v473, v474, v475, v476, v477, v478, v479, v480, v481) = (v564, v598, v521, v520, v559, v560, v561, v562, v563);
																		continue 'l75;
																	} else {
																		(v463, v464, v465, v466, v467, v468, v469) = (v521, v520, v559, v560, v561, v562, v563);
																		break 'b76;
																	}
																} else {
																	(v463, v464, v465, v466, v467, v468, v469) = (v475, v476, v477, v478, v479, v480, v481);
																	break 'b76;
																}
															} else {
																(v463, v464, v465, v466, v467, v468, v469) = (v475, v476, v477, v478, v479, v480, v481);
																break 'b76;
															}
														}
													} else {
														(v463, v464, v465, v466, v467, v468, v469) = (v417, v418, v419, v420, v421, v422, v423);
														break 'b76;
													}
												}
												v470 = bic_r(v434, v155);
												v471 = any(&v470);
												if v471 {
													v602 = bsl_r(v470, add_r(v416, splat(1u32 as u32)), v416);
													(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v470, v602, v463, v464, v465, v466, v467, v468, v469);
													continue 'l53;
												} else {
													(v426, v427, v428, v429, v430) = (v465, v466, v467, v469, v468);
													break 'b66;
												}
											} else {
												(v426, v427, v428, v429, v430) = (v419, v420, v421, v423, v422);
												break 'b66;
											}
										} else {
											(v426, v427, v428, v429, v430) = (v419, v420, v421, v423, v422);
											break 'b66;
										}
									}
									if v157 {
										v606 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v426));
										v608 = add_r(v606, mul_r(splat(4u32 as u32), v427));
										v610 = add_r(v608, mul_r(splat(4u32 as u32), v428));
										(v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628) = (v156, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v429, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v629 = any(&v613);
												if v629 {
													v640 = clt_r(v614, splat(v180 as u32));
													v641 = and_r(v613, v640);
													v642 = any(&v641);
													if v642 {
														'b96: {
															v646 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v614));
															v649 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v641, v646), 1);
															v650 = add_r(v646, splat(4u32 as u32));
															v653 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v641, v650), 1);
															v654 = add_r(v646, splat(12u32 as u32));
															v657 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v641, v654), 1);
															v659 = cne_r(v657, splat(0u32 as u32));
															v660 = and_r(v641, v659);
															v661 = any(&v660);
															if v661 {
																v665 = bsl_r(v660, add_r(v615, splat(1u32 as u32)), v615);
																v666 = fla(cx.fp as u64 + 20144, 208);
																v667 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v668 = i321d6cce1407f050(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v660, v93, v667, v614, 0u32);
																v669 = lo::<1, 2>(v668);
																v670 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v671 = i321d6cce1407f050(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v660, v93, v670, v614, 1u32);
																v672 = lo::<1, 2>(v671);
																v673 = ceq_r(v616, splat(0u32 as u32));
																v675 = orr_r(v673, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v669.0[r]), vreinterpretq_s32_u32(v617.0[r])))));
																v676 = ceq_r(v669, v617);
																v680 = orr_r(v675, and_r(v676, clt_r(v672, v618)));
																v681 = and_r(v660, v680);
																v682 = bsl_r(v681, v669, v617);
																v683 = bsl_r(v681, v672, v618);
																v684 = bsl_r(v681, v657, v616);
																(v687, v688, v689, v690, v691) = (v660, v665, v684, v682, v683);
																break 'b96;
															} else {
																(v687, v688, v689, v690, v691) = (v60, v615, v616, v617, v618);
																break 'b96;
															}
														}
														'b108: {
															v692 = bic_r(v641, v687);
															v693 = bic_r(v692, v155);
															v694 = any(&v693);
															if v694 {
																v696 = (words1(v614)[first(&v693)] as u32);
																v697 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v693, v179, v180, v186, v696);
																(v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724) = (v693, splat(0u32 as u32), v619, v620, v621, v622, v623, v624, v625, v626, v627, v628);
																'l107: loop {
																	v725 = any(&v713);
																	if v725 {
																		v728 = clt_r(v714, v653);
																		v729 = and_r(v713, v728);
																		v730 = any(&v729);
																		if v730 {
																			'b125: {
																				v733 = add_r(v649, v714);
																				v735 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v733));
																				v738 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v729, v735), 1);
																				v739 = add_r(v738, splat(24u32 as u32));
																				v742 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v729, v739), 1);
																				v743 = add_r(v738, splat(48u32 as u32));
																				v744 = add_r(v738, splat(20u32 as u32));
																				v747 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v729, v744), 1);
																				v749 = ceq_r(v747, splat(0u32 as u32));
																				v750 = and_r(v729, v749);
																				v751 = bsl_r(v750, splat(0u32 as u32), v715);
																				v752 = bic_r(v729, v750);
																				v754 = ceq_r(v747, splat(2u32 as u32));
																				v755 = and_r(v752, v754);
																				v756 = bsl_r(v755, splat(3u32 as u32), v751);
																				v757 = orr_r(v750, v755);
																				v758 = bic_r(v752, v757);
																				v759 = add_r(v738, splat(16u32 as u32));
																				v762 = ld_u32(base_on(&v758, 0u64.wrapping_add((v179 as u64))), ix_on(v758, v759), 1);
																				v764 = ceq_r(v762, splat(4294967295u32 as u32));
																				v765 = and_r(v758, v764);
																				v766 = bic_r(v758, v764);
																				v768 = bsl_r(v766, splat(2u32 as u32), bsl_r(v765, splat(1u32 as u32), v716));
																				v769 = bsl_r(v758, v768, v756);
																				if v697 {
																					v773 = bsl_r(v729, ceq_r(v769, splat(3u32 as u32)), splat(if v697 { u32::MAX } else { 0 }));
																					v776 = v773;
																					break 'b125;
																				} else {
																					v776 = splat(if v697 { u32::MAX } else { 0 });
																					break 'b125;
																				}
																			}
																			'b129: {
																				v777 = v776;
																				v778 = and_r(v729, v777);
																				v779 = bic_r(v729, v778);
																				v780 = bic_r(v779, v155);
																				v781 = any(&v780);
																				if v781 {
																					v783 = add_r(v738, splat(8u32 as u32));
																					v785 = add64(splat64(v179 as u64), cat_w(v783, R([vdupq_n_u32(0); 1])));
																					v786 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v780, v783), 1);
																					(v800, v801, v802) = (v780, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l128: loop {
																						'b136: {
																							v803 = any(&v800);
																							if v803 {
																								v831 = clt_r(v801, splat(8u32 as u32));
																								v834 = and_r(v831, ceq_r(v802, splat(4294967295u32 as u32)));
																								v835 = and_r(v800, v834);
																								v836 = any(&v835);
																								if v836 {
																									v839 = cne_r(v786, splat(0u32 as u32));
																									v840 = v839;
																									v841 = and_r(v835, v840);
																									v844 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v801)));
																									v847 = ld_u32(base_on(&v841, 0u64.wrapping_add((v179 as u64))), ix_on(v841, v844), 1);
																									v850 = and_r(v839, ceq_r(v847, v786));
																									v851 = and_r(v835, v850);
																									v852 = bsl_r(v851, v801, v802);
																									v853 = bic_r(v835, v155);
																									v854 = any(&v853);
																									if v854 {
																										v858 = bsl_r(v853, add_r(v801, splat(1u32 as u32)), v801);
																										(v800, v801, v802) = (v853, v858, v852);
																										continue 'l128;
																									} else {
																										v805 = v852;
																										break 'b136;
																									}
																								} else {
																									v805 = v802;
																									break 'b136;
																								}
																							} else {
																								v805 = v802;
																								break 'b136;
																							}
																						}
																						'b141: {
																							v806 = add_r(v738, splat(44u32 as u32));
																							{ let i = words1(v806); stj_u32(v780, v805, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v810 = ceq_r(v805, splat(4294967295u32 as u32));
																							v811 = ceq_r(v769, splat(0u32 as u32));
																							v813 = and_r(v810, v811);
																							v814 = and_r(v780, v813);
																							v816 = bsl_r(v814, add_r(v717, splat(1u32 as u32)), v717);
																							v817 = add_r(v738, splat(28u32 as u32));
																							v819 = add64(splat64(v179 as u64), cat_w(v817, R([vdupq_n_u32(0); 1])));
																							v820 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v780, v817), 1);
																							v822 = cgt_r(v820, v718);
																							v823 = and_r(v780, v822);
																							v824 = ld_u32(base_on(&v823, 0u64.wrapping_add((v179 as u64))), ix_on(v823, v817), 1);
																							v825 = bsl_r(v823, v824, v718);
																							v826 = v811;
																							v827 = and_r(v780, v826);
																							v828 = bic_r(v780, v826);
																							v829 = any(&v827);
																							if v829 {
																								v862 = bsl_r(v827, add_r(v719, splat(1u32 as u32)), v719);
																								v864 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v719));
																								{ let i = words1(v864); stj_u32(v827, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v870 = v862;
																								break 'b141;
																							} else {
																								v870 = v719;
																								break 'b141;
																							}
																						}
																						'b146: {
																							v871 = any(&v828);
																							if v871 {
																								'b147: {
																									v874 = ceq_r(v769, splat(1u32 as u32));
																									v875 = and_r(v828, v874);
																									v876 = bic_r(v828, v874);
																									v877 = any(&v875);
																									if v877 {
																										v886 = bsl_r(v875, add_r(v720, splat(1u32 as u32)), v720);
																										v888 = add_r(v606, mul_r(splat(4u32 as u32), v720));
																										{ let i = words1(v888); stj_u32(v875, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v894 = v886;
																										break 'b147;
																									} else {
																										v894 = v720;
																										break 'b147;
																									}
																								}
																								v895 = any(&v876);
																								if v895 {
																									'b160: {
																										v897 = ceq_r(v769, splat(2u32 as u32));
																										v898 = v897;
																										v899 = and_r(v876, v898);
																										v900 = any(&v899);
																										if v900 {
																											'b165: {
																												v903 = add_r(v743, splat(4u32 as u32));
																												v906 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v899, v903), 1);
																												v907 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v899, v783), 1);
																												v908 = ceq_r(v906, v907);
																												v909 = v908;
																												v910 = bic_r(v899, v909);
																												v911 = any(&v910);
																												if v911 {
																													v920 = (words1(v906)[first(&v910)] as u32);
																													v921 = (words1(v907)[first(&v910)] as u32);
																													v922 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v910, v179, v180, v186, v920, v921);
																													v923 = bsl_r(v910, splat(if v922 { u32::MAX } else { 0 }), v908);
																													v926 = v923;
																													break 'b165;
																												} else {
																													v926 = v908;
																													break 'b165;
																												}
																											}
																											v927 = bsl_r(v899, v926, v897);
																											v914 = v927;
																											break 'b160;
																										} else {
																											v914 = v897;
																											break 'b160;
																										}
																									}
																									'b169: {
																										v915 = v914;
																										v916 = and_r(v876, v915);
																										v917 = bic_r(v876, v915);
																										v918 = any(&v916);
																										if v918 {
																											v930 = bsl_r(v916, add_r(v721, splat(1u32 as u32)), v721);
																											v932 = add_r(v608, mul_r(splat(4u32 as u32), v721));
																											{ let i = words1(v932); stj_u32(v916, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v938 = v930;
																											break 'b169;
																										} else {
																											v938 = v721;
																											break 'b169;
																										}
																									}
																									v939 = any(&v917);
																									if v939 {
																										'b176: {
																											v941 = and_r(v917, v898);
																											v942 = bic_r(v917, v898);
																											v943 = any(&v941);
																											if v943 {
																												v947 = bsl_r(v941, add_r(v722, splat(1u32 as u32)), v722);
																												v949 = add_r(v608, mul_r(splat(4u32 as u32), v722));
																												{ let i = words1(v949); stj_u32(v941, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v955 = v947;
																												break 'b176;
																											} else {
																												v955 = v722;
																												break 'b176;
																											}
																										}
																										v956 = any(&v942);
																										if v956 {
																											v959 = bsl_r(v942, add_r(v723, splat(1u32 as u32)), v723);
																											v961 = add_r(v610, mul_r(splat(4u32 as u32), v723));
																											{ let i = words1(v961); stj_u32(v942, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v880, v881, v882, v883) = (v894, v938, v955, v959);
																											break 'b146;
																										} else {
																											(v880, v881, v882, v883) = (v894, v938, v955, v723);
																											break 'b146;
																										}
																									} else {
																										(v880, v881, v882, v883) = (v894, v938, v722, v723);
																										break 'b146;
																									}
																								} else {
																									(v880, v881, v882, v883) = (v894, v721, v722, v723);
																									break 'b146;
																								}
																							} else {
																								(v880, v881, v882, v883) = (v720, v721, v722, v723);
																								break 'b146;
																							}
																						}
																						(v967, v968, v969, v970) = (v780, splat(0u32 as u32), v743, v724);
																						'l148: loop {
																							'b157: {
																								v971 = any(&v967);
																								if v971 {
																									v977 = clt_r(v968, v742);
																									v978 = and_r(v967, v977);
																									v979 = any(&v978);
																									if v979 {
																										'b168: {
																											v984 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v969), 1);
																											v985 = add_r(v969, splat(4u32 as u32));
																											v988 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v985), 1);
																											v989 = add_r(v969, splat(8u32 as u32));
																											v992 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v989), 1);
																											v993 = add_r(v969, splat(12u32 as u32));
																											v996 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v993), 1);
																											v997 = add_r(v969, splat(28u32 as u32));
																											v1000 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v997), 1);
																											v1001 = cne_r(v984, splat(5u32 as u32));
																											v1003 = and_r(v1001, cne_r(v984, splat(7u32 as u32)));
																											v1006 = and_r(v1003, ceq_r(and_r(v996, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1008 = and_r(v1006, cne_r(v1000, splat(0u32 as u32)));
																											v1009 = v1008;
																											v1010 = and_r(v978, v1009);
																											v1011 = any(&v1010);
																											if v1011 {
																												v1015 = orr_r(v992, R(core::array::from_fn(|r| vshlq_u32(v1000.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1016 = (words1(v988)[first(&v1010)] as u32);
																												v1017 = (words1(v1015)[first(&v1010)] as u32);
																												v1018 = ic54616cb27ebf801(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1010, v179, v182, v184, v1016, v1017);
																												v1019 = bsl_r(v1010, splat(if v1018 { u32::MAX } else { 0 }), v1008);
																												v1022 = v1019;
																												break 'b168;
																											} else {
																												v1022 = v1008;
																												break 'b168;
																											}
																										}
																										v1023 = v1022;
																										v1024 = and_r(v978, v1023);
																										v1026 = bsl_r(v1024, add_r(v970, splat(1u32 as u32)), v970);
																										v1031 = bsl_r(v978, add_r(v969, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v992)))), v969);
																										v1032 = bic_r(v978, v155);
																										v1033 = any(&v1032);
																										if v1033 {
																											v1036 = bsl_r(v1032, add_r(v968, splat(1u32 as u32)), v968);
																											(v967, v968, v969, v970) = (v1032, v1036, v1031, v1026);
																											continue 'l148;
																										} else {
																											(v973, v974) = (v1031, v1026);
																											break 'b157;
																										}
																									} else {
																										(v973, v974) = (v969, v970);
																										break 'b157;
																									}
																								} else {
																									(v973, v974) = (v969, v970);
																									break 'b157;
																								}
																							}
																							if v697 {
																								v1039 = add_r(v973, splat(12u32 as u32));
																								v1041 = add64(splat64(v179 as u64), cat_w(v1039, R([vdupq_n_u32(0); 1])));
																								v1042 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v780, v1039), 1);
																								{ let i = words1(v1039); stj_u32(v780, orr_r(v1042, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v789, v790, v791, v792, v793, v794, v795, v796) = (v816, v825, v870, v880, v881, v882, v883, v974);
																								break 'b129;
																							} else {
																								(v789, v790, v791, v792, v793, v794, v795, v796) = (v816, v825, v870, v880, v881, v882, v883, v974);
																								break 'b129;
																							}
																						}
																					}
																				} else {
																					(v789, v790, v791, v792, v793, v794, v795, v796) = (v717, v718, v719, v720, v721, v722, v723, v724);
																					break 'b129;
																				}
																			}
																			v797 = bic_r(v729, v155);
																			v798 = any(&v797);
																			if v798 {
																				v1048 = bsl_r(v797, add_r(v714, splat(1u32 as u32)), v714);
																				(v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724) = (v797, v1048, v769, v768, v789, v790, v791, v792, v793, v794, v795, v796);
																				continue 'l107;
																			} else {
																				(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v769, v768, v789, v790, v791, v792, v793, v794, v795, v796);
																				break 'b108;
																			}
																		} else {
																			(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v715, v716, v717, v718, v719, v720, v721, v722, v723, v724);
																			break 'b108;
																		}
																	} else {
																		(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v715, v716, v717, v718, v719, v720, v721, v722, v723, v724);
																		break 'b108;
																	}
																}
															} else {
																(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v619, v620, v621, v622, v623, v624, v625, v626, v627, v628);
																break 'b108;
															}
														}
														v710 = bic_r(v641, v155);
														v711 = any(&v710);
														if v711 {
															v1052 = bsl_r(v710, add_r(v614, splat(1u32 as u32)), v614);
															(v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628) = (v710, v1052, v688, v689, v690, v691, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709);
															continue 'l77;
														} else {
															(v631, v632, v633, v634, v635, v636, v637) = (v709, v688, v703, v702, v689, v690, v691);
															break 'b88;
														}
													} else {
														(v631, v632, v633, v634, v635, v636, v637) = (v628, v615, v622, v621, v616, v617, v618);
														break 'b88;
													}
												} else {
													(v631, v632, v633, v634, v635, v636, v637) = (v628, v615, v622, v621, v616, v617, v618);
													break 'b88;
												}
											}
											if v157 {
												'b103: {
													(((v179.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v631)[last(&v156)] as u32));
													(((v179.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v632)[last(&v156)] as u32));
													(((v179.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v633)[last(&v156)] as u32));
													(((v179.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v426)[last(&v156)] as u32));
													(((v187 as u64)) as *mut u32).write_unaligned(v188);
													(((v179.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v427)[last(&v156)] as u32));
													(((v179.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v606)[last(&v156)] as u32));
													(((v179.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v428)[last(&v156)] as u32));
													(((v179.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v608)[last(&v156)] as u32));
													(((v179.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v156)] as u32));
													(((v179.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v610)[last(&v156)] as u32));
													(((v179.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v634)[last(&v156)] as u32));
													(((v179.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v156)] as u32));
													v1081 = cne_r(v635, splat(0u32 as u32));
													v1082 = and_r(v156, v1081);
													v1083 = any(&v1082);
													if v1083 {
														(((v179.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v635)[last(&v1082)] as u32));
														(((v179.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v636)[last(&v1082)] as i32));
														(((v179.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v637)[last(&v1082)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1094 = v118.wrapping_add(408u64);
												v1096 = (((v179.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1094 as u64)) as *mut u32).write_unaligned(v1096.wrapping_sub(320u32));
												v1100 = cne_r(v632, splat(0u32 as u32));
												v1101 = and_r(v156, v1100);
												v1102 = any(&v1101);
												if v1102 {
													v1104 = v118.wrapping_add(360u64);
													(((v1104 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v635))[last(&v1101)] as u32));
													return ;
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
							}
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}


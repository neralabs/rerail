//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85c735d2cff0fb8f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v24: R<1>;
	let mut v62: R<1>;
	v1 = k;
	v5 = 0u32;
	v6 = R([vdupq_n_u32(0); 1]);
	(v13, v14, v15, v16, v17, v18) = (v1, splat(0u32 as u32), splat(v5 as u32), a1, splat(v5 as u32), v6);
	'l1: loop {
		'b6: {
			v19 = any(&v13);
			if v19 {
				v28 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v30 = clt_r(v14, splat(v28 as u32));
				v31 = and_r(v13, v30);
				v32 = any(&v31);
				if v32 {
					v36 = add_r(splat(64u32 as u32), mul_r(v14, splat(16u32 as u32)));
					v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v36), 1);
					v40 = bsl_r(v31, v39, v15);
					v41 = ceq_r(v40, splat(32u32 as u32));
					v42 = v41;
					v43 = and_r(v31, v42);
					v45 = bsl_r(v43, sub_r(v16, splat(1u32 as u32)), v16);
					v48 = bsl_r(v43, ceq_r(v16, splat(0u32 as u32)), v41);
					v49 = and_r(v31, v48);
					v50 = add_r(v36, splat(8u32 as u32));
					v53 = ld_u8(base_on(&v49, 0u64.wrapping_add((a0 as u64))), ix_on(v49, v50), 1);
					v55 = bsl_r(v49, v53, v17);
					v56 = orr_r(v18, v49);
					v57 = bic_r(v31, v56);
					v58 = any(&v57);
					if v58 {
						v62 = bsl_r(v57, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16, v17, v18) = (v57, v62, v40, v45, v55, v56);
						continue 'l1;
					} else {
						(v21, v22, v23) = (v56, v45, v55);
						break 'b6;
					}
				} else {
					(v21, v22, v23) = (v18, v16, v17);
					break 'b6;
				}
			} else {
				(v21, v22, v23) = (v18, v16, v17);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v21);
		return bsl_r(v24, v22, v23);
	}
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85f795ecf4d279f4(cx: Cx) {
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
								v248 = i7bf4044b4330f5e7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, splat64(v105 as u64), v186, v181, v211, v246, v247);
								v249 = bsl_r(v242, v248, splat(if false { u32::MAX } else { 0 }));
								v250 = (cx.fp as u64 + 29200);
								v251 = (((v250 as u64)) as *const u32).read_unaligned();
								v252 = fla(cx.fp as u64 + 32768, 12);
								v253 = i7bf4044b4330f5e7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, splat64(v105 as u64), v186, v181, v211, v251, v252);
								v255 = bsl_r(v242, and_r(v253, v249), splat(if false { u32::MAX } else { 0 }));
								v256 = (cx.fp as u64 + 29204);
								v257 = (((v256 as u64)) as *const u32).read_unaligned();
								v258 = fla(cx.fp as u64 + 33280, 12);
								v259 = i7bf4044b4330f5e7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, splat64(v105 as u64), v186, v181, v211, v257, v258);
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
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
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
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v310, v311, v312, v313) = (v201, v334, v369, v370);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v314 = fla(cx.fp as u64 + 38912, 8);
							v315 = fla(cx.fp as u64 + 34560, 8);
							cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 38912), iota(0), 8), &v15, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 34560), iota(0), 8), &v15, 8);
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

/// `clif_f16_end_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8627711412e7969a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
			v22 = idece3e8ee54aac7f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = i1555b3f4dfa66682(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
			v25 = add_r(v22, (lo::<1, 2>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = id6adde619f48f9da(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, v15, a3);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8641b19562770ca8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i27be8286e5cd6e77(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia5242986eef19fca(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865357d8bb63f540(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: i64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v169: bool;
	let mut v159: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v171: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v199: bool;
	let mut v353: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: u64;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: u64;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v373: R<1>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<1>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v389: R<1>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v396: R<1>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v410: R<1>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v305: R<2>;
	let mut v309: u64;
	let mut v346: R<1>;
	let mut v438: R<1>;
	let mut v313: R<2>;
	let mut v314: u64;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v322: R<2>;
	let mut v326: u64;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v342: R<1>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v33 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v37 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v38 = a0.wrapping_add(240u64);
	v39 = (((v38 as u64)) as *const u64).read_unaligned();
	v40 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v33 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v41 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v33 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v42 = i845a633be13f91c8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v38, v35, v40);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = and_r(v6, v44);
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		'b5: {
			v49 = fla(cx.fp as u64 + 12288, 32);
			if ((v37 == 2u32)) {
				v54 = R(core::array::from_fn(|r| vshlq_u32(mul_r(v41, splat(128u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v57 = v54;
				break 'b5;
			} else {
				v57 = splat(0u32 as u32);
				break 'b5;
			}
		}
		'b8: {
			v58 = fla(cx.fp as u64 + 13312, 32);
			i2c9c1b01c7db8c9a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, v38, v40, 0u32, v57);
			v60 = fla(cx.fp as u64 + 41984, 32);
			cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 41984), iota(0), 32), &v46, 32);
			cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 13312), iota(0), 32), &v46, 32);
			v63 = mul_r(v41, splat(128u32 as u32));
			v64 = fla(cx.fp as u64 + 12304, 32);
			v65 = ld_u32(((cx.fp as u64 + 12304)) as *const u8, iota(0), 32);
			v66 = sub_r(v63, v65);
			v67 = fla(cx.fp as u64 + 12308, 32);
			v68 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v69 = add_r(v66, splat(128u32 as u32));
			v71 = clt_r(v68, v69);
			v72 = bic_r(v46, v71);
			v73 = bsl_r(v72, v69, v68);
			v74 = ceq_r(v42, splat(6u32 as u32));
			v75 = id3c27423d54afaf6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32));
			v76 = i1bec79c671a95793(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32), v74);
			v77 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v79 = id3c27423d54afaf6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v77, splat(1u32 as u32)));
			v80 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v82 = i1bec79c671a95793(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v80, splat(1u32 as u32)), v74);
			v83 = cgt_r(v66, splat(0u32 as u32));
			v84 = v83;
			v85 = and_r(v46, v84);
			v86 = bic_r(v46, v84);
			v87 = any(&v85);
			if v87 {
				v90 = id3c27423d54afaf6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)));
				v93 = v90;
				break 'b8;
			} else {
				v93 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v94 = bsl_w(v86, splat64((0i64 as i64) as u64), v93);
			if v87 {
				v97 = i1bec79c671a95793(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)), v74);
				v100 = v97;
				break 'b11;
			} else {
				v100 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v101 = bsl_w(v86, splat64((0i64 as i64) as u64), v100);
		(v103, v104) = (v46, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v105 = any(&v103);
				if v105 {
					v108 = clt_r(v104, v42);
					v109 = and_r(v103, v108);
					v110 = any(&v109);
					if v110 {
						v113 = fla(cx.fp as u64 + 15104, 48);
						v114 = cat_w(v104, R([vdupq_n_u32(0); 1]));
						v115 = mul64(v114, splat64(8u64 as u64));
						v116 = add64(v113, v115);
						v117 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v75, v76);
						sta_u64(v116, v109, v117);
						v119 = fla(cx.fp as u64 + 16640, 48);
						v120 = add64(v119, v115);
						v121 = lda_u64(v116, v109);
						v122 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v79, v82);
						v123 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
						v124 = i0e4750cc3f51e36b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v121, v122, v123);
						sta_u64(v120, v109, v124);
						v126 = fla(cx.fp as u64 + 18176, 48);
						sta_u64(add64(v126, v115), v109, splat64((9223372036854775807i64 as i64) as u64));
						v129 = fla(cx.fp as u64 + 19712, 48);
						v130 = add64(v129, v115);
						v131 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v130, v109, splat64(v131 as u64));
						v133 = fla(cx.fp as u64 + 21248, 48);
						v134 = add64(v133, v115);
						v135 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v94, v101);
						sta_u64(v134, v109, v135);
						v137 = fla(cx.fp as u64 + 22784, 48);
						v138 = add64(v137, v115);
						sta_u64(v138, v109, splat64(((!0u64)) as u64));
						v141 = fla(cx.fp as u64 + 25856, 48);
						sta_u64(add64(v141, v115), v109, splat64((9223372036854775807i64 as i64) as u64));
						v144 = fla(cx.fp as u64 + 24320, 48);
						sta_u64(add64(v144, v115), v109, splat64(0u64 as u64));
						v147 = fla(cx.fp as u64 + 27392, 48);
						sta_u64(add64(v147, v115), v109, splat64(v131 as u64));
						v150 = fla(cx.fp as u64 + 28928, 24);
						sta_u32(add64(v150, mul64(v114, splat64(4u64 as u64))), v109, splat(0u32 as u32));
						v154 = bic_r(v109, v45);
						v155 = any(&v154);
						if v155 {
							v159 = bsl_r(v154, add_r(v104, splat(1u32 as u32)), v104);
							(v103, v104) = (v154, v159);
							continue 'l12;
						} else {
							(v162, v163, v164, v165, v166, v167, v168) = (v46, v66, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v83, splat(v10 as u32));
							break 'b17;
						}
					} else {
						(v162, v163, v164, v165, v166, v167, v168) = (v46, v66, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v83, splat(v10 as u32));
						break 'b17;
					}
				} else {
					(v162, v163, v164, v165, v166, v167, v168) = (v46, v66, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v83, splat(v10 as u32));
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v169 = any(&v162);
					if v169 {
						v174 = clt_r(v163, v73);
						v175 = and_r(v162, v174);
						v176 = any(&v175);
						if v176 {
							v179 = id3c27423d54afaf6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163);
							v180 = i1bec79c671a95793(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163, v74);
							v181 = v179;
							v184 = sub64(v181, v180);
							v185 = eor_r(v179, v180);
							v191 = bsl_r(v175, orr_r(v164, and_r(v74, lt64s(and_r(v185, eor_r(v179, v184)), splat64((0i64 as i64) as u64)))), v164);
							(v194, v195, v196, v197, v198) = (v175, splat(0u32 as u32), v165, v166, v168);
							'l25: loop {
								'b33: {
									v199 = any(&v194);
									if v199 {
										v209 = clt_r(v195, v42);
										v210 = and_r(v194, v209);
										v211 = any(&v210);
										if v211 {
											'b42: {
												v214 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v195, v179, v180);
												v215 = fla(cx.fp as u64 + 18176, 48);
												v216 = cat_w(v195, R([vdupq_n_u32(0); 1]));
												v217 = mul64(v216, splat64(8u64 as u64));
												v218 = add64(v215, v217);
												v219 = lda_u64(v218, v210);
												v221 = lt64s(v214, v219);
												v222 = and_r(v210, v221);
												v223 = bic_r(v210, v221);
												v224 = bsl_w(v222, v214, v196);
												v225 = lda_u64(v218, v223);
												v226 = bsl_w(v223, v225, v224);
												sta_u64(v218, v210, v226);
												v228 = fla(cx.fp as u64 + 19712, 48);
												v229 = add64(v228, v217);
												v230 = lda_u64(v229, v210);
												v232 = lt64s(v230, v214);
												v233 = and_r(v210, v232);
												v234 = bic_r(v210, v232);
												v235 = bsl_w(v233, v214, v197);
												v236 = lda_u64(v229, v234);
												v237 = bsl_w(v234, v236, v235);
												sta_u64(v229, v210, v237);
												v239 = fla(cx.fp as u64 + 28928, 24);
												v241 = add64(v239, mul64(v216, splat64(4u64 as u64)));
												v242 = ceq_r(v167, R([vdupq_n_u32(0); 1]));
												v243 = v242;
												v244 = bic_r(v210, v243);
												v245 = fla(cx.fp as u64 + 21248, 48);
												v246 = add64(v245, v217);
												v247 = lda_u64(v246, v244);
												v250 = orr_r(v242, ne64(v214, v247));
												v251 = and_r(v210, v250);
												v252 = bic_r(v210, v250);
												v254 = bsl_r(v252, splat(0u32 as u32), bsl_r(v251, splat(1u32 as u32), v198));
												v255 = lda_u32(v241, v210);
												sta_u32(v241, v210, add_r(v255, v254));
												sta_u64(v246, v210, v214);
												v259 = fla(cx.fp as u64 + 33280, 16);
												v260 = fla(cx.fp as u64 + 15104, 48);
												v262 = lda_u64(add64(v260, v217), v210);
												v263 = fla(cx.fp as u64 + 16640, 48);
												v265 = lda_u64(add64(v263, v217), v210);
												v266 = fla(cx.fp as u64 + 33792, 16);
												i8ffa4da3da22818e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v214, v262, v163, v265);
												v268 = fla(cx.fp as u64 + 41472, 16);
												cpy(at((cx.fp as u64 + 33792), iota(0), 16), at((cx.fp as u64 + 41472), iota(0), 16), &v210, 16);
												cpy(at((cx.fp as u64 + 33280), iota(0), 16), at((cx.fp as u64 + 33792), iota(0), 16), &v210, 16);
												v271 = fla(cx.fp as u64 + 34304, 16);
												v272 = fla(cx.fp as u64 + 22784, 48);
												v273 = add64(v272, v217);
												v274 = lda_u64(v273, v210);
												{ let i = words1(iota(0)); stj_u64(v210, v274, |j| (((cx.fp as u64 + 34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v276 = fla(cx.fp as u64 + 34312, 16);
												v277 = fla(cx.fp as u64 + 25856, 48);
												v278 = add64(v277, v217);
												v279 = lda_u64(v278, v210);
												{ let i = words1(iota(0)); stj_u64(v210, v279, |j| (((cx.fp as u64 + 34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v281 = fla(cx.fp as u64 + 34816, 16);
												v282 = fla(cx.fp as u64 + 24320, 48);
												v283 = add64(v282, v217);
												v284 = lda_u64(v283, v210);
												{ let i = words1(iota(0)); stj_u64(v210, v284, |j| (((cx.fp as u64 + 34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v286 = fla(cx.fp as u64 + 34824, 16);
												v287 = fla(cx.fp as u64 + 27392, 48);
												v288 = add64(v287, v217);
												v289 = lda_u64(v288, v210);
												{ let i = words1(iota(0)); stj_u64(v210, v289, |j| (((cx.fp as u64 + 34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v291 = fla(cx.fp as u64 + 35328, 16);
												v292 = (l64(v271)[first(&v210)] as u64);
												v294 = eq64(v271, splat64(v292 as u64));
												v295 = bic_r(v210, v294);
												v296 = (l64(v259)[first(&v210)] as u64);
												v298 = eq64(v259, splat64(v296 as u64));
												v299 = bic_r(v210, v298);
												v300 = orr_r(v295, v299);
												v301 = any(&v300);
												if v301 {
													ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v271, v259);
													v305 = fla(cx.fp as u64 + 38400, 16);
													cpy(at((cx.fp as u64 + 35328), iota(0), 16), at((cx.fp as u64 + 38400), iota(0), 16), &v210, 16);
													break 'b42;
												} else {
													i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v292, v296);
													v309 = (cx.fp as u64 + 38400);
													cpy(at((cx.fp as u64 + 35328), iota(0), 16), [(v309 as u64); 16], &v210, 16);
													break 'b42;
												}
											}
											'b45: {
												cpy(at((cx.fp as u64 + 34304), iota(0), 16), at((cx.fp as u64 + 35328), iota(0), 16), &v210, 16);
												v313 = fla(cx.fp as u64 + 35840, 16);
												v314 = (l64(v281)[first(&v210)] as u64);
												v316 = eq64(v281, splat64(v314 as u64));
												v317 = bic_r(v210, v316);
												v318 = orr_r(v317, v299);
												v319 = any(&v318);
												if v319 {
													i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v281, v259);
													v322 = fla(cx.fp as u64 + 38400, 16);
													cpy(at((cx.fp as u64 + 35840), iota(0), 16), at((cx.fp as u64 + 38400), iota(0), 16), &v210, 16);
													break 'b45;
												} else {
													iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v314, v296);
													v326 = (cx.fp as u64 + 38400);
													cpy(at((cx.fp as u64 + 35840), iota(0), 16), [(v326 as u64); 16], &v210, 16);
													break 'b45;
												}
											}
											cpy(at((cx.fp as u64 + 34816), iota(0), 16), at((cx.fp as u64 + 35840), iota(0), 16), &v210, 16);
											v330 = ld_u64(((cx.fp as u64 + 34304)) as *const u8, iota(0), 16);
											sta_u64(v273, v210, v330);
											v332 = ld_u64(((cx.fp as u64 + 34312)) as *const u8, iota(0), 16);
											sta_u64(v278, v210, v332);
											v334 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 16);
											sta_u64(v283, v210, v334);
											v336 = ld_u64(((cx.fp as u64 + 34824)) as *const u8, iota(0), 16);
											sta_u64(v288, v210, v336);
											v338 = bic_r(v210, v45);
											v339 = any(&v338);
											if v339 {
												v342 = bsl_r(v338, add_r(v195, splat(1u32 as u32)), v195);
												(v194, v195, v196, v197, v198) = (v338, v342, v226, v237, v254);
												continue 'l25;
											} else {
												(v201, v202, v203) = (v226, v237, v254);
												break 'b33;
											}
										} else {
											(v201, v202, v203) = (v196, v197, v198);
											break 'b33;
										}
									} else {
										(v201, v202, v203) = (v196, v197, v198);
										break 'b33;
									}
								}
								v204 = bic_r(v175, v45);
								v205 = bsl_r(v204, splat(if true { u32::MAX } else { 0 }), v167);
								v206 = any(&v204);
								if v206 {
									v346 = bsl_r(v204, add_r(v163, splat(1u32 as u32)), v163);
									(v162, v163, v164, v165, v166, v167, v168) = (v204, v346, v191, v201, v202, v205, v203);
									continue 'l17;
								} else {
									v171 = v191;
									break 'b24;
								}
							}
						} else {
							v171 = v164;
							break 'b24;
						}
					} else {
						v171 = v164;
						break 'b24;
					}
				}
				(v349, v350, v351, v352) = (v46, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
				'l26: loop {
					v353 = any(&v349);
					if v353 {
						v356 = clt_r(v350, v42);
						v357 = and_r(v349, v356);
						v358 = any(&v357);
						if v358 {
							v361 = fla(cx.fp as u64 + 36864, 104);
							cpy(at((cx.fp as u64 + 36864), iota(0), 104), [(v38 as u64); 16], &v357, 104);
							v363 = fla(cx.fp as u64 + 36900, 104);
							v364 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 104);
							v365 = fla(cx.fp as u64 + 36952, 104);
							v366 = ld_u32(((cx.fp as u64 + 36952)) as *const u8, iota(0), 104);
							v373 = bsl_r(v357, add_r(v364, mul_r(add_r(mul_r(add_r(mul_r(v40, v366), v41), splat(6u32 as u32)), v350), splat(64u32 as u32))), v351);
							v375 = add64(splat64(v39 as u64), cat_w(v373, R([vdupq_n_u32(0); 1])));
							v376 = fla(cx.fp as u64 + 18176, 48);
							v377 = cat_w(v350, R([vdupq_n_u32(0); 1]));
							v378 = mul64(v377, splat64(8u64 as u64));
							v380 = lda_u64(add64(v376, v378), v357);
							{ let i = words1(v373); stj_u64(v357, v380, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v382 = add_r(v373, splat(8u32 as u32));
							v384 = add64(splat64(v39 as u64), cat_w(v382, R([vdupq_n_u32(0); 1])));
							v385 = fla(cx.fp as u64 + 19712, 48);
							v387 = lda_u64(add64(v385, v378), v357);
							{ let i = words1(v382); stj_u64(v357, v387, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v389 = add_r(v373, splat(16u32 as u32));
							v391 = add64(splat64(v39 as u64), cat_w(v389, R([vdupq_n_u32(0); 1])));
							v392 = fla(cx.fp as u64 + 22784, 48);
							v394 = lda_u64(add64(v392, v378), v357);
							{ let i = words1(v389); stj_u64(v357, v394, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v396 = add_r(v373, splat(24u32 as u32));
							v398 = add64(splat64(v39 as u64), cat_w(v396, R([vdupq_n_u32(0); 1])));
							v399 = fla(cx.fp as u64 + 25856, 48);
							v401 = lda_u64(add64(v399, v378), v357);
							{ let i = words1(v396); stj_u64(v357, v401, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v403 = add_r(v373, splat(32u32 as u32));
							v405 = add64(splat64(v39 as u64), cat_w(v403, R([vdupq_n_u32(0); 1])));
							v406 = fla(cx.fp as u64 + 24320, 48);
							v408 = lda_u64(add64(v406, v378), v357);
							{ let i = words1(v403); stj_u64(v357, v408, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v410 = add_r(v373, splat(40u32 as u32));
							v412 = add64(splat64(v39 as u64), cat_w(v410, R([vdupq_n_u32(0); 1])));
							v413 = fla(cx.fp as u64 + 27392, 48);
							v415 = lda_u64(add64(v413, v378), v357);
							{ let i = words1(v410); stj_u64(v357, v415, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v417 = add_r(v373, splat(56u32 as u32));
							v419 = add64(splat64(v39 as u64), cat_w(v417, R([vdupq_n_u32(0); 1])));
							v420 = fla(cx.fp as u64 + 28928, 24);
							v423 = lda_u32(add64(v420, mul64(v377, splat64(4u64 as u64))), v357);
							v426 = and_r(ceq_r(v350, splat(0u32 as u32)), v171);
							v427 = and_r(v357, v426);
							v428 = bic_r(v357, v426);
							v430 = bsl_r(v428, splat(0u32 as u32), bsl_r(v427, splat(65536u32 as u32), v352));
							{ let i = words1(v417); stj_u32(v357, orr_r(v423, v430), |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v433 = bic_r(v357, v45);
							v434 = any(&v433);
							if v434 {
								v438 = bsl_r(v433, add_r(v350, splat(1u32 as u32)), v350);
								(v349, v350, v351, v352) = (v433, v438, v373, v430);
								continue 'l26;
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
		}
	} else {
		return ;
	}
}

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86942cf624766f80(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v18 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = mul_r(splat(4u32 as u32), a2);
		v32 = add_r(splat(v20 as u32), v31);
		v35 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ibbeb7e0fc4d758a8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, v22, v35);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v45); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v56); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v64 = and_r(v52, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
		v65 = v64;
		v66 = and_r(v2, v65);
		v68 = (((base_on(&v66, (v28.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
		v70 = and_r(v64, splat(if ((v68 != 0u32)) { u32::MAX } else { 0 }));
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			v75 = id817b883d6ec2a41(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v72, a0, a1, a2);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 1])), v70);
			v80 = v77;
			break 'b9;
		} else {
			v80 = v70;
			break 'b9;
		}
	}
	'b12: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v82); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	{ let i = words1(v89); stj_u32(v2, bsl_r(v93, splat(4294967295u32 as u32), v36), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86b4a26934529dfb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v92: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v211: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v253: R<2>;
	let mut v254: u64;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v315: u32;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v351: bool;
	let mut v370: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v361: R<2>;
	let mut v366: R<1>;
	v12 = k;
	v42 = 0u32;
	v57 = (l64(a3)[first(&v12)] as u64);
	v59 = eq64(a3, splat64(v57 as u64));
	v60 = bic_r(v12, v59);
	v61 = any(&v60);
	if v61 {
		v63 = (cx.fp as u64 + 7936);
		v64 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v66 = (cx.fp as u64 + 41984);
		{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v64 as u64) as *mut u8, 176); }
		{ let f = [(v64 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v63 as u64) as *mut u8, 176); }
		v69 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
		v71 = ceq_r(v69, splat(4294967295u32 as u32));
		v72 = and_r(v12, v71);
		v73 = bic_r(v12, v72);
		v74 = any(&v73);
		if v74 {
			'b7: {
				v78 = (words1(v69)[first(&v73)] as u32);
				v79 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v73, a5, a3, v78);
				v81 = lda_u32(add64(a3, splat64(12u64 as u64)), v73);
				v86 = bsl_w(v73, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v69, v81), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v88 = lda_u32(add64(a3, splat64(16u64 as u64)), v73);
				v92 = bsl_w(v73, add64(splat64(a2 as u64), cat_w(mul_r(v69, v88), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v98 = mul64(cat_w(mul_r(v69, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v100 = bsl_w(v73, add64(splat64(a4 as u64), v98), splat64(a4 as u64));
				v102 = bsl_w(v73, add64(splat64(a5 as u64), v98), splat64(a5 as u64));
				v105 = add_r(mul_r(sub_r(splat(a27 as u32), v79), splat(16u32 as u32)), a28);
				v106 = lda_u32(a3, v73);
				v111 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(0u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v73);
				v112 = cge_r(v105, v111);
				v113 = v112;
				v114 = bic_r(v73, v113);
				v115 = any(&v114);
				if v115 {
					v119 = lda_u32(add64(v102, splat64(360u64 as u64)), v114);
					v120 = cne_r(v119, splat(0u32 as u32));
					v121 = v120;
					v122 = bic_r(v114, v121);
					v124 = lda_u32(add64(v102, splat64(364u64 as u64)), v122);
					v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v112);
					v130 = v127;
					break 'b7;
				} else {
					v130 = v112;
					break 'b7;
				}
			}
			v131 = v130;
			v132 = and_r(v73, v131);
			v133 = orr_r(v72, v132);
			v134 = bic_r(v73, v133);
			v135 = any(&v134);
			if v135 {
				v138 = lda_u32(add64(v86, splat64(0u64 as u64)), v134);
				v139 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v138);
				v141 = lda_u32(add64(v86, splat64(4u64 as u64)), v134);
				v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v141);
				v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v134);
				v146 = lda_u32(add64(v139, splat64(496u64 as u64)), v134);
				v147 = add_r(splat(4u32 as u32), v146);
				v148 = lda_u32(v92, v134);
				(v151, v152, v153, v154, v155, v156, v157) = (v134, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v158 = any(&v151);
						if v158 {
							v165 = clt_r(v152, v144);
							v166 = and_r(v151, v165);
							v167 = any(&v166);
							if v167 {
								'b20: {
									v171 = lda_u32(add64(v142, splat64(324u64 as u64)), v166);
									v172 = bsl_r(v166, v171, v153);
									v177 = bsl_r(v166, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v172, v152), splat(3u32 as u32)))), v154);
									v180 = lda_u32(add64(v142, cat_w(v177, R([vdupq_n_u32(0); 1]))), v166);
									v183 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v180.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v184 = and_r(v166, v183);
									v185 = bic_r(v166, v184);
									v186 = bic_r(v185, v133);
									v187 = any(&v186);
									if v187 {
										v190 = (words1(v148)[first(&v186)] as u32);
										v191 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v186, v139, v142, v152, v190);
										v192 = v191;
										v193 = and_r(v186, v192);
										v194 = bic_r(v186, v192);
										v195 = and_r(v180, splat(268435455u32 as u32));
										v197 = bsl_r(v193, add_r(v155, v195), v155);
										v199 = bsl_r(v194, add_r(v156, v195), v156);
										v201 = bsl_r(v194, add_r(v157, splat(1u32 as u32)), v157);
										(v204, v205, v206) = (v197, v199, v201);
										break 'b20;
									} else {
										(v204, v205, v206) = (v155, v156, v157);
										break 'b20;
									}
								}
								v207 = bic_r(v166, v133);
								v208 = any(&v207);
								if v208 {
									v211 = bsl_r(v207, add_r(v152, splat(1u32 as u32)), v152);
									(v151, v152, v153, v154, v155, v156, v157) = (v207, v211, v172, v177, v204, v205, v206);
									continue 'l10;
								} else {
									(v160, v161, v162) = (v205, v204, v206);
									break 'b15;
								}
							} else {
								(v160, v161, v162) = (v156, v155, v157);
								break 'b15;
							}
						} else {
							(v160, v161, v162) = (v156, v155, v157);
							break 'b15;
						}
					}
					if v135 {
						'b25: {
							v215 = lda_u32(add64(v92, splat64(4u64 as u64)), v134);
							v217 = cne_r(v215, splat(0u32 as u32));
							v218 = bic_r(v134, v217);
							v219 = any(&v218);
							if v219 {
								v223 = lda_u32(add64(v86, splat64(16u64 as u64)), v218);
								v224 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v218, v63, v223);
								v226 = lda_u32(add64(v224, splat64(320u64 as u64)), v218);
								v227 = bsl_r(v218, v226, splat(0u32 as u32));
								v230 = v227;
								break 'b25;
							} else {
								v230 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v231 = add64(v86, splat64(28u64 as u64));
						v232 = lda_u32(v231, v134);
						v233 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v232);
						v235 = lda_u32(add64(v233, splat64(320u64 as u64)), v134);
						v236 = mul_r(splat(4u32 as u32), v147);
						v240 = cat_w(add_r(splat(384u32 as u32), mul_r(v236, add_r(v230, v160))), R([vdupq_n_u32(0); 1]));
						v241 = (l64(v102)[first(&v134)] as u64);
						v242 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v241, 4u32, v240);
						v244 = ceq_r(v242, R([vdupq_n_u32(0); 1]));
						v245 = and_r(v134, v244);
						v246 = orr_r(v133, v245);
						v247 = bic_r(v134, v246);
						v248 = any(&v247);
						if v248 {
							v253 = cat_w(add_r(splat(384u32 as u32), mul_r(v236, add_r(v235, v161))), R([vdupq_n_u32(0); 1]));
							v254 = (l64(v102)[first(&v247)] as u64);
							v255 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v254, 7u32, v253);
							v257 = ceq_r(v255, R([vdupq_n_u32(0); 1]));
							v258 = and_r(v247, v257);
							v259 = orr_r(v246, v258);
							v260 = bic_r(v247, v259);
							v261 = any(&v260);
							if v261 {
								v265 = lda_u32(add64(v86, splat64(16u64 as u64)), v260);
								v266 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v265);
								v267 = lda_u32(v231, v260);
								v268 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v267);
								v270 = lda_u32(add64(v86, splat64(24u64 as u64)), v260);
								v271 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v270);
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v260, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), v235, splat(v42 as u32), splat(v42 as u32), v230);
								'l30: loop {
									'b35: {
										v284 = any(&v274);
										if v284 {
											v290 = clt_r(v275, v144);
											v291 = and_r(v274, v290);
											v292 = any(&v291);
											if v292 {
												'b42: {
													v295 = add64(v142, splat64(324u64 as u64));
													v296 = lda_u32(v295, v291);
													v297 = bsl_r(v291, v296, v276);
													v302 = bsl_r(v291, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v297, v275), splat(3u32 as u32)))), v277);
													v305 = lda_u32(add64(v142, cat_w(v302, R([vdupq_n_u32(0); 1]))), v291);
													v308 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v305.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
													v309 = and_r(v291, v308);
													v310 = bic_r(v291, v309);
													v311 = bic_r(v310, v259);
													v312 = any(&v311);
													if v312 {
														'b43: {
															v315 = (words1(v148)[first(&v311)] as u32);
															v316 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v311, v139, v142, v275, v315);
															v317 = v316;
															v318 = and_r(v311, v317);
															v319 = bic_r(v311, v317);
															v320 = any(&v318);
															if v320 {
																v332 = lda_u32(v295, v318);
																v333 = bsl_r(v318, v332, v278);
																v338 = bsl_r(v318, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v333, v275), splat(3u32 as u32)))), v279);
																v340 = add64(v142, cat_w(v338, R([vdupq_n_u32(0); 1])));
																sta_u32(v340, v318, orr_r(splat(805306368u32 as u32), v280));
																v345 = bsl_r(v318, add_r(v280, and_r(v305, splat(268435455u32 as u32))), v280);
																(v348, v349, v350) = (v333, v338, v345);
																break 'b43;
															} else {
																(v348, v349, v350) = (v278, v279, v280);
																break 'b43;
															}
														}
														v351 = any(&v319);
														if v351 {
															v353 = lda_u32(v295, v319);
															v354 = bsl_r(v319, v353, v281);
															v359 = bsl_r(v319, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v354, v275), splat(3u32 as u32)))), v282);
															v361 = add64(v142, cat_w(v359, R([vdupq_n_u32(0); 1])));
															sta_u32(v361, v319, orr_r(splat(805306368u32 as u32), v283));
															v366 = bsl_r(v319, add_r(v283, and_r(v305, splat(268435455u32 as u32))), v283);
															(v323, v324, v325, v326, v327, v328) = (v348, v349, v350, v354, v359, v366);
															break 'b42;
														} else {
															(v323, v324, v325, v326, v327, v328) = (v348, v349, v350, v281, v282, v283);
															break 'b42;
														}
													} else {
														(v323, v324, v325, v326, v327, v328) = (v278, v279, v280, v281, v282, v283);
														break 'b42;
													}
												}
												v329 = bic_r(v291, v259);
												v330 = any(&v329);
												if v330 {
													v370 = bsl_r(v329, add_r(v275, splat(1u32 as u32)), v275);
													(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v329, v370, v297, v302, v323, v324, v325, v326, v327, v328);
													continue 'l30;
												} else {
													(v286, v287) = (v328, v325);
													break 'b35;
												}
											} else {
												(v286, v287) = (v283, v280);
												break 'b35;
											}
										} else {
											(v286, v287) = (v283, v280);
											break 'b35;
										}
									}
									if v261 {
										sta_u32(add64(v266, splat64(320u64 as u64)), v260, v286);
										sta_u32(add64(v266, splat64(324u64 as u64)), v260, v147);
										sta_u32(add64(v268, splat64(320u64 as u64)), v260, v287);
										sta_u32(add64(v268, splat64(324u64 as u64)), v260, v147);
										v381 = add64(v271, splat64(336u64 as u64));
										v382 = cat_w(v162, R([vdupq_n_u32(0); 1]));
										v383 = lda_u64(v381, v260);
										sta_u64(v381, v260, add64(v383, v382));
										return ;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ibdb8b0e9cf716bc3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, a0, a1, a2, v57, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `phase_pstarts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86b5f200477be1a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 1])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i7f5347f1bd8e4a28(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = i7f5347f1bd8e4a28(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	{ let i = words1(v12); stj_u32(v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86f2dd5ef38c4d1e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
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
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = ie094f5493c6b5387(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
				v33 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
				v40 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v42 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v40.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = any(&v44);
				if v45 {
					v51 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v44, a0, a1, a2, a3, a4);
					v53 = bsl_r(v44, ceq_r(v51, splat(4294967295u32 as u32)), v42);
					v56 = v53;
					break 'b6;
				} else {
					v56 = v42;
					break 'b6;
				}
			}
			v57 = v56;
			v58 = bic_r(v1, v57);
			v60 = orr_r(v31, bsl_r(v58, splat(0u32 as u32), splat(2147483648u32 as u32)));
			v49 = v60;
			break 'b5;
		} else {
			v47 = ibe14e65ffb0b2d41(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i872216a27d00f737(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `kept_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i873d80d83c705acd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v55: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v61: u32;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v96: R<1>;
	let mut v103: R<1>;
	let mut v82: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 352);
	v24 = fla(cx.fp as u64 + 19456, 352);
	i0dc98b8be465136f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 61440, 352);
	cpy(at((cx.fp as u64 + 19456), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
	cpy(at((cx.fp as u64 + 8192), iota(0), 352), at((cx.fp as u64 + 19456), iota(0), 352), &v2, 352);
	v29 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = i380c9c10a4bbba4c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(splat(a7 as u32), v33);
													v63 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, a0, v22, v32, v61);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v66 = add_r(splat(a7 as u32), v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words1(v69); stj_u32(v48, splat(a5 as u32), |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v48, splat64(a6 as u64), v66, splat(a5 as u32));
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b25: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v96 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v33)));
										{ let i = words1(v96); stj_u64(v48, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b25;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							v103 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v103;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v105 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, v23);
						v106 = bsl_r(v40, v105, v32);
						(v31, v32, v33) = (v40, v106, v55);
						continue 'l1;
					} else {
						v36 = v55;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i878fdf0ef71f8178(cx: Cx) {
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
	i7213dd19d437e075(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87a0ee76edd6f381(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v14: i32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v78: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = 0i32;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			(v32, v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), splat(v8 as u32), splat(v14 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v38 = any(&v32);
					if v38 {
						v46 = clt_r(v33, a3);
						v47 = and_r(v32, v46);
						v48 = any(&v47);
						if v48 {
							v52 = lda_u64(add64(a0, splat64(280u64 as u64)), v47);
							v58 = bsl_r(v47, and_r((lo::<1, 2>(shrv64(v52, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v33), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v34);
							v59 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a1, a2, v58);
							v60 = (words1(v33)[first(&v47)] as u32);
							v61 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a0, v60);
							v63 = ne64(v59, v61);
							v64 = and_r(v47, v63);
							v66 = lt64s(v59, v61);
							v67 = and_r(v64, v66);
							v68 = bic_r(v64, v66);
							v70 = bsl_r(v68, splat((1i64 as i32) as u32), bsl_r(v67, splat((-1i64 as i32) as u32), v35));
							v71 = bsl_r(v64, v70, v36);
							v72 = orr_r(v37, v64);
							v73 = bic_r(v47, v72);
							v74 = any(&v73);
							if v74 {
								v78 = bsl_r(v73, add_r(v33, splat(1u32 as u32)), v33);
								(v32, v33, v34, v35, v36, v37) = (v73, v78, v58, v70, v71, v72);
								continue 'l3;
							} else {
								(v40, v41) = (v72, v71);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat((0i64 as i32) as u32), v41);
				v30 = v43;
				break 'b4;
			}
		} else {
			v28 = i7792a04f82d30dd4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, a3);
			v30 = v28;
			break 'b4;
		}
	}
	return v30;
}


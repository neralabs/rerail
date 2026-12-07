//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `numericBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3a3852a1fe6c1b18(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<2>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v71: R<2>;
	let mut v78: bool;
	let mut v84: bool;
	let mut v80: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v82: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: u32;
	'b5: {
		v2 = k;
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = and_r(v2, v51);
	v53 = bic_r(v2, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = cat_w(v49, R([vdupq_n_u32(0); 2]));
			v59 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v53, v49), 8);
			v61 = add64(splat64(v6 as u64), mul64(v56, splat64(4u64 as u64)));
			v64 = eq64(v59, splat64(((9223372036854775808u64 as i64)) as u64));
			v65 = bic_r(v53, v64);
			v66 = any(&v65);
			if v66 {
				(v74, v75, v76, v77) = (v65, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v78 = any(&v74);
						if v78 {
							'b21: {
								v84 = (v75 < 32u32);
								if v84 {
									v88 = bsl_r(v74, clt_r(v76, v77), splat(if v84 { u32::MAX } else { 0 }));
									v91 = v88;
									break 'b21;
								} else {
									v91 = splat(if v84 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v92 = v91;
							v93 = and_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v97 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v101 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v93, v97), 8);
								v103 = lt64s(v101, v59);
								v104 = and_r(v93, v103);
								v105 = bic_r(v93, v103);
								v107 = bsl_r(v104, add_r(v97, splat(1u32 as u32)), v76);
								v108 = bsl_r(v105, v97, v77);
								if v94 {
									v111 = v75.wrapping_add(1u32);
									(v74, v75, v76, v77) = (v93, v111, v107, v108);
									continue 'l14;
								} else {
									v80 = v107;
									break 'b20;
								}
							} else {
								v80 = v76;
								break 'b20;
							}
						} else {
							v80 = v76;
							break 'b20;
						}
					}
					v82 = bsl_r(v65, add_r(splat(v18 as u32), v80), splat(0u32 as u32));
					v71 = v82;
					break 'b15;
				}
			} else {
				v71 = splat(0u32 as u32);
				break 'b15;
			}
		}
		{ let v: R<2> = v71; for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v53.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `countFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4551ba9b3c17e97d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: bool;
	let mut v126: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: bool;
	let mut v153: u64;
	let mut v154: i16;
	let mut v159: u64;
	let mut v160: i16;
	let mut v193: u64;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v167: u64;
	let mut v168: i32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v213: u8;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u8;
	let mut v217: u32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v175: u64;
	let mut v176: i32;
	let mut v226: u64;
	let mut v230: i16;
	let mut v234: u32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v183: u64;
	let mut v184: i32;
	let mut v220: bool;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v248: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v244: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v357: u64;
	let mut v358: i16;
	let mut v373: bool;
	let mut v374: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v365: u64;
	let mut v366: i16;
	let mut v367: u32;
	let mut v369: u32;
	let mut v263: i16;
	let mut v278: bool;
	let mut v279: u32;
	let mut v376: u32;
	let mut v377: i16;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v428: u64;
	let mut v432: u64;
	let mut v437: u32;
	let mut v439: u32;
	let mut v270: u64;
	let mut v271: i16;
	let mut v272: u32;
	let mut v274: u32;
	let mut v391: u64;
	let mut v392: i16;
	let mut v281: u32;
	let mut v282: i16;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v290: u64;
	let mut v291: u32;
	let mut v333: u64;
	let mut v337: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v397: u64;
	let mut v398: i16;
	let mut v296: u64;
	let mut v297: i16;
	let mut v403: u64;
	let mut v404: i32;
	let mut v405: u64;
	let mut v406: i32;
	let mut v302: u64;
	let mut v303: i16;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
	let mut v308: u64;
	let mut v309: i32;
	let mut v310: u64;
	let mut v311: i32;
	let mut v419: u64;
	let mut v420: i32;
	let mut v421: u64;
	let mut v422: i32;
	let mut v316: u64;
	let mut v317: i32;
	let mut v318: u64;
	let mut v319: i32;
	let mut v324: u64;
	let mut v325: i32;
	let mut v326: u64;
	let mut v327: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 2]);
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v20 = (cx.tg as u64).wrapping_add(0);
		v21 = (cx.tg as u64).wrapping_add(128);
		v22 = (cx.tg as u64).wrapping_add(160);
		v36 = (((v7 as u64)) as *const u32).read_unaligned();
		v38 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v71 >= v36)) {
		return;
	} else {
		'b14: {
			v75 = (v71 as u64);
			v77 = v9.wrapping_add(v75.wrapping_mul(28u64));
			v78 = (fp as u64).wrapping_add(10496);
			core::ptr::write_bytes((v78 as u64) as *mut u8, 0, 32);
			(((v78 as u64)) as *mut u32).write_unaligned(0u32);
			v81 = (fp as u64).wrapping_add(10500);
			(((v81 as u64)) as *mut u32).write_unaligned(0u32);
			v83 = (fp as u64).wrapping_add(10504);
			(((v83 as u64)) as *mut u32).write_unaligned(0u32);
			v85 = (fp as u64).wrapping_add(10508);
			(((v85 as u64)) as *mut u32).write_unaligned(0u32);
			v87 = (fp as u64).wrapping_add(10512);
			(((v87 as u64)) as *mut u32).write_unaligned(0u32);
			v89 = (fp as u64).wrapping_add(10516);
			(((v89 as u64)) as *mut u32).write_unaligned(0u32);
			v91 = (fp as u64).wrapping_add(10520);
			(((v91 as u64)) as *mut i32).write_unaligned((0i64 as i32));
			v93 = (fp as u64).wrapping_add(10524);
			(((v93 as u64)) as *mut u32).write_unaligned(0u32);
			v96 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v103 = v97;
				break 'b14;
			} else {
				v100 = (((v77 as u64)) as *const u32).read_unaligned();
				v101 = (v100 < v40);
				if v101 {
					v106 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 > 0u32);
					v103 = v107;
					break 'b14;
				} else {
					v103 = v101;
					break 'b14;
				}
			}
		}
		'b19: {
			if v103 {
				v114 = v103;
				break 'b19;
			} else {
				v111 = (((v77 as u64)) as *const u32).read_unaligned();
				v112 = (v111 > 31u32);
				v114 = v112;
				break 'b19;
			}
		}
		'b24: {
			if ((!v114)) {
				'b25: {
					v120 = v10.wrapping_add((((v71.wrapping_mul(v38) as u64)).wrapping_mul(8u64)));
					v121 = (((v77 as u64)) as *const u32).read_unaligned();
					v122 = (v121 > 0u32);
					if v122 {
						v131 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = (v131 > 0u32);
						v135 = v132;
						break 'b25;
					} else {
						v135 = v122;
						break 'b25;
					}
				}
				'b30: {
					if v135 {
						v138 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
						v142 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v141 as u64) as *const u8, (v142 as u64) as *mut u8, 40);
						v144 = (fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((v145 == 0u32)) {
							v149 = false;
							break 'b30;
						} else {
							v153 = (fp as u64).wrapping_add(18436);
							v154 = (((v153 as u64)) as *const i16).read_unaligned();
							if ((((v154 as i32)) < (0i64 as i32))) {
								v149 = false;
								break 'b30;
							} else {
								v159 = (fp as u64).wrapping_add(18438);
								v160 = (((v159 as u64)) as *const i16).read_unaligned();
								if ((((v160 as i32)) < (0i64 as i32))) {
									v149 = false;
									break 'b30;
								} else {
									v165 = (fp as u64).wrapping_add(18448);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									v167 = (fp as u64).wrapping_add(18460);
									v168 = (((v167 as u64)) as *const i32).read_unaligned();
									if ((v166.wrapping_add(v168) == (0i64 as i32))) {
										v149 = false;
										break 'b30;
									} else {
										v173 = (fp as u64).wrapping_add(18440);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										v175 = (fp as u64).wrapping_add(18452);
										v176 = (((v175 as u64)) as *const i32).read_unaligned();
										if ((v174.wrapping_add(v176) == (0i64 as i32))) {
											v149 = false;
											break 'b30;
										} else {
											v181 = (fp as u64).wrapping_add(18444);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											v183 = (fp as u64).wrapping_add(18456);
											v184 = (((v183 as u64)) as *const i32).read_unaligned();
											if ((v182.wrapping_add(v184) == (0i64 as i32))) {
												v149 = false;
												break 'b30;
											} else {
												v149 = true;
												break 'b30;
											}
										}
									}
								}
							}
						}
					} else {
						v149 = v135;
						break 'b30;
					}
				}
				if ((!v149)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v193 = v20.wrapping_add(0u64);
					v195 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v193 as u64)) as *mut u32).write_unaligned(v195);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v202, v203, v204, v205, v206) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l37: loop {
						'b50: {
							'b55: {
								v207 = v202.wrapping_sub(1u32);
								v208 = (v207 as u64);
								v211 = (((v20.wrapping_add(v208.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v213 = (((v21.wrapping_add(v208) as u64)) as *const u8).read_unaligned();
								v214 = (v213 as u32);
								v215 = v22.wrapping_add(v208);
								v216 = (((v215 as u64)) as *const u8).read_unaligned();
								v217 = (v216 as u32);
								if ((v217 == 0u32)) {
									v226 = (v211 as u64);
									v230 = (((v11.wrapping_add(v226.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v234 = (((v8.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v234 & 65535u32)) == 65535u32)) {
										(v220, v221, v222, v223, v224) = (false, v203, v205, v204, v206);
										break 'b50;
									} else {
										'b58: {
											v248 = v203.wrapping_add(1u32);
											if ((((v234.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v253 = v204.wrapping_add(1u32);
												v256 = v253;
												break 'b58;
											} else {
												v256 = v204;
												break 'b58;
											}
										}
										'b72: {
											(((v215 as u64)) as *mut u8).write_unaligned(1u8);
											v259 = v12.wrapping_add(v226.wrapping_mul(4u64));
											v260 = v214.wrapping_add(1u32);
											if ((v260 < v121)) {
												v263 = (((v259 as u64)) as *const i16).read_unaligned();
												if ((((v263 as i32)) >= (0i64 as i32))) {
													v270 = v120.wrapping_add((((v260 as u64)).wrapping_mul(8u64)));
													v271 = (((v259 as u64)) as *const i16).read_unaligned();
													v272 = (v271 as u32);
													v274 = (((v270.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v272 < v274)) {
														v281 = (((v270 as u64)) as *const u32).read_unaligned();
														v282 = (((v259 as u64)) as *const i16).read_unaligned();
														v284 = v281.wrapping_add(((v282 as u32)));
														v287 = v11.wrapping_add((((v284 as u64)).wrapping_mul(40u64)));
														v288 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v287 as u64) as *const u8, (v288 as u64) as *mut u8, 40);
														v290 = (fp as u64).wrapping_add(18464);
														v291 = (((v290 as u64)) as *const u32).read_unaligned();
														if ((v291 == 0u32)) {
															(v278, v279) = (false, v284);
															break 'b72;
														} else {
															v296 = (fp as u64).wrapping_add(18436);
															v297 = (((v296 as u64)) as *const i16).read_unaligned();
															if ((((v297 as i32)) < (0i64 as i32))) {
																(v278, v279) = (false, v284);
																break 'b72;
															} else {
																v302 = (fp as u64).wrapping_add(18438);
																v303 = (((v302 as u64)) as *const i16).read_unaligned();
																if ((((v303 as i32)) < (0i64 as i32))) {
																	(v278, v279) = (false, v284);
																	break 'b72;
																} else {
																	v308 = (fp as u64).wrapping_add(18448);
																	v309 = (((v308 as u64)) as *const i32).read_unaligned();
																	v310 = (fp as u64).wrapping_add(18460);
																	v311 = (((v310 as u64)) as *const i32).read_unaligned();
																	if ((v309.wrapping_add(v311) == (0i64 as i32))) {
																		(v278, v279) = (false, v284);
																		break 'b72;
																	} else {
																		v316 = (fp as u64).wrapping_add(18440);
																		v317 = (((v316 as u64)) as *const i32).read_unaligned();
																		v318 = (fp as u64).wrapping_add(18452);
																		v319 = (((v318 as u64)) as *const i32).read_unaligned();
																		if ((v317.wrapping_add(v319) == (0i64 as i32))) {
																			(v278, v279) = (false, v284);
																			break 'b72;
																		} else {
																			v324 = (fp as u64).wrapping_add(18444);
																			v325 = (((v324 as u64)) as *const i32).read_unaligned();
																			v326 = (fp as u64).wrapping_add(18456);
																			v327 = (((v326 as u64)) as *const i32).read_unaligned();
																			if ((v325.wrapping_add(v327) == (0i64 as i32))) {
																				(v278, v279) = (false, v284);
																				break 'b72;
																			} else {
																				(v278, v279) = (true, v284);
																				break 'b72;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v278, v279) = (false, 0u32);
														break 'b72;
													}
												} else {
													(v278, v279) = (false, 0u32);
													break 'b72;
												}
											} else {
												(v278, v279) = (false, 0u32);
												break 'b72;
											}
										}
										if v278 {
											v333 = (v202 as u64);
											(((v20.wrapping_add(v333.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v279);
											v337 = v21.wrapping_add(v333);
											(((v337 as u64)) as *mut u8).write_unaligned(((v260 as u8)));
											(((v22.wrapping_add(v333) as u64)) as *mut u8).write_unaligned(0u8);
											v342 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v342, v248, v256, v205, v206);
											break 'b55;
										} else {
											v344 = v205.wrapping_add(1u32);
											if ((v260 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v260);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v206);
												break 'b55;
											}
										}
									}
								} else {
									if ((v217 == 1u32)) {
										'b61: {
											(((v215 as u64)) as *mut u8).write_unaligned(2u8);
											v352 = v12.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
											v353 = v214.wrapping_add(1u32);
											if ((v353 < v121)) {
												v357 = v352.wrapping_add(2u64);
												v358 = (((v357 as u64)) as *const i16).read_unaligned();
												if ((((v358 as i32)) >= (0i64 as i32))) {
													v365 = v120.wrapping_add((((v353 as u64)).wrapping_mul(8u64)));
													v366 = (((v357 as u64)) as *const i16).read_unaligned();
													v367 = (v366 as u32);
													v369 = (((v365.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v367 < v369)) {
														v376 = (((v365 as u64)) as *const u32).read_unaligned();
														v377 = (((v357 as u64)) as *const i16).read_unaligned();
														v379 = v376.wrapping_add(((v377 as u32)));
														v382 = v11.wrapping_add((((v379 as u64)).wrapping_mul(40u64)));
														v383 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v382 as u64) as *const u8, (v383 as u64) as *mut u8, 40);
														v385 = (fp as u64).wrapping_add(18464);
														v386 = (((v385 as u64)) as *const u32).read_unaligned();
														if ((v386 == 0u32)) {
															(v373, v374) = (false, v379);
															break 'b61;
														} else {
															v391 = (fp as u64).wrapping_add(18436);
															v392 = (((v391 as u64)) as *const i16).read_unaligned();
															if ((((v392 as i32)) < (0i64 as i32))) {
																(v373, v374) = (false, v379);
																break 'b61;
															} else {
																v397 = (fp as u64).wrapping_add(18438);
																v398 = (((v397 as u64)) as *const i16).read_unaligned();
																if ((((v398 as i32)) < (0i64 as i32))) {
																	(v373, v374) = (false, v379);
																	break 'b61;
																} else {
																	v403 = (fp as u64).wrapping_add(18448);
																	v404 = (((v403 as u64)) as *const i32).read_unaligned();
																	v405 = (fp as u64).wrapping_add(18460);
																	v406 = (((v405 as u64)) as *const i32).read_unaligned();
																	if ((v404.wrapping_add(v406) == (0i64 as i32))) {
																		(v373, v374) = (false, v379);
																		break 'b61;
																	} else {
																		v411 = (fp as u64).wrapping_add(18440);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (fp as u64).wrapping_add(18452);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v373, v374) = (false, v379);
																			break 'b61;
																		} else {
																			v419 = (fp as u64).wrapping_add(18444);
																			v420 = (((v419 as u64)) as *const i32).read_unaligned();
																			v421 = (fp as u64).wrapping_add(18456);
																			v422 = (((v421 as u64)) as *const i32).read_unaligned();
																			if ((v420.wrapping_add(v422) == (0i64 as i32))) {
																				(v373, v374) = (false, v379);
																				break 'b61;
																			} else {
																				(v373, v374) = (true, v379);
																				break 'b61;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v373, v374) = (false, 0u32);
														break 'b61;
													}
												} else {
													(v373, v374) = (false, 0u32);
													break 'b61;
												}
											} else {
												(v373, v374) = (false, 0u32);
												break 'b61;
											}
										}
										if v373 {
											v428 = (v202 as u64);
											(((v20.wrapping_add(v428.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v374);
											v432 = v21.wrapping_add(v428);
											(((v432 as u64)) as *mut u8).write_unaligned(((v353 as u8)));
											(((v22.wrapping_add(v428) as u64)) as *mut u8).write_unaligned(0u8);
											v437 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v437, v203, v204, v205, v206);
											break 'b55;
										} else {
											v439 = v205.wrapping_add(1u32);
											if ((v353 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v353);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v206);
												break 'b55;
											}
										}
									} else {
										(v240, v241, v242, v243, v244) = (v207, v203, v204, v205, v206);
										break 'b55;
									}
								}
							}
							if ((v240 > 0u32)) {
								(v202, v203, v204, v205, v206) = (v240, v241, v242, v243, v244);
								continue 'l37;
							} else {
								(v220, v221, v222, v223, v224) = (true, v241, v243, v242, v244);
								break 'b50;
							}
						}
						if v220 {
							(((v81 as u64)) as *mut u32).write_unaligned(v221);
							(((v85 as u64)) as *mut u32).write_unaligned(v222);
							(((v89 as u64)) as *mut u32).write_unaligned(v223);
							(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v224)));
							break 'b24;
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v126 = v13.wrapping_add(v75.wrapping_mul(32u64));
		core::ptr::copy((v78 as u64) as *const u8, (v126 as u64) as *mut u8, 32);
		return;
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4715f530821d8fbe(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v5: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v124: u32;
	'b5: {
		v5 = k;
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 2]);
		v21 = (((v6 as u64)) as *const u32).read_unaligned();
		v23 = (((v6.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v6.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0)) {
			v28 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v32 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v28 >= v32)) {
				return;
			} else {
				v37 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v42 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v37 >= v42)) {
					return;
				} else {
					v46 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v51 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v46 >= v51)) {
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
	v56 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = cge_r(v56, splat(v23.wrapping_mul(v25) as u32));
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b16: {
			v64 = bsl_r(v61, { let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v66 = mul_r(bsl_r(v61, { let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v71 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v66.0[r], v61.0[r]); r += 1; } R(_o) };
			v73 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v66.0[r], v61.0[r]); r += 1; } R(_o) };
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = bsl_r(v76, { let w0 = words2(v80); let w1 = words2(v71); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
				if v77 {
					(v86, v87, v88, v89) = (v76, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v90 = add_r(v81, splat(v87 as u32));
							v91 = cge_r(v90, splat(v21 as u32));
							v92 = mul_r(v90, v71);
							v96 = orr_r(v91, cge_r(v92, add_r(v80, splat(32u32 as u32))));
							v97 = and_r(v86, v96);
							v98 = orr_r(v88, v97);
							v99 = bic_r(v86, v98);
							v100 = bic_r(v99, v60);
							v101 = any(&v100);
							if v101 {
								v105 = v92;
								v107 = sub_r(v105, v80);
								v108 = i6ddc4d2583c04f44(cx, fp.wrapping_add(11264), v100, v69, v90);
								v110 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v111 = bic_r(v100, v110);
								v113 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v107).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v113)), v89);
								v122 = v119;
								break 'b22;
							} else {
								v122 = v89;
								break 'b22;
							}
						}
						if v101 {
							v124 = v87.wrapping_add(1u32);
							if v101 {
								if ((v124 < 34u32)) {
									(v86, v87, v88, v89) = (v100, v124, v98, v122);
									continue 'l17;
								} else {
									v84 = v122;
									break 'b16;
								}
							} else {
								v84 = v122;
								break 'b16;
							}
						} else {
							v84 = v122;
							break 'b16;
						}
					}
				} else {
					v84 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v62 {
			{ let v: R<2> = v84; for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v61.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `categoricalBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49c934420ec8e8b3(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = and_r(v1, v46);
	v48 = bic_r(v1, v47);
	v49 = any(&v48);
	if v49 {
		v52 = mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v54 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(4 * r), v48.0[r]); r += 1; } R(_o) };
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v59.0[r], v48.0[r]); r += 1; } R(_o) };
		{ let v: R<2> = v63; for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v48.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c896dc50acbc090(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<2>;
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
	let mut v20: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v82: R<2>;
	let mut v72: u32;
	let mut v77: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v91: u32;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v115: u16;
	let mut v117: u16;
	let mut v118: u32;
	let mut v120: u32;
	let mut v124: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v149: u64;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: bool;
	let mut v170: u32;
	let mut v179: bool;
	let mut v164: bool;
	let mut v468: u32;
	let mut v183: u32;
	let mut v184: u32;
	let mut v200: u32;
	let mut v186: u32;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v201: bool;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v208: bool;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u16;
	let mut v214: i32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v461: u64;
	let mut v465: R<2>;
	let mut v278: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v291: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v342: R<2>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v356: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: u32;
	let mut v380: u32;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: u32;
	let mut v385: u32;
	let mut v386: u32;
	let mut v388: u32;
	let mut v370: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v397: R<2>;
	let mut v398: u32;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v442: u32;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v419: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<2>;
	let mut v431: R<2>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v438: R<2>;
	'b5: {
		v2 = k;
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v38 = 0u32;
		v45 = (((v3 as u64)) as *const u32).read_unaligned();
		v47 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v52 = (v19 != 0);
		if v52 {
			v54 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v58 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v54 >= v58)) {
				return;
			} else {
				v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v68 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v63 >= v68)) {
					return;
				} else {
					v72 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v77 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v72 >= v77)) {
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
	'b12: {
		v82 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v52 {
			v87 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v89 = v87.wrapping_mul(v88);
			v93 = v89;
			break 'b12;
		} else {
			v91 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v93 = v91;
			break 'b12;
		}
	}
	v94 = iota(cx.lid0);
	v95 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v95 >= v45)) {
		return;
	} else {
		v99 = (v95 as u64);
		v100 = v99.wrapping_mul(28u64);
		v101 = v5.wrapping_add(v100);
		v103 = (((v101.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v103 != 0u32)) {
			return;
		} else {
			v108 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v108 == 0u32)) {
				return;
			} else {
				v112 = v4.wrapping_add(v100);
				v113 = (((v101 as u64)) as *const u32).read_unaligned();
				v115 = (v113.wrapping_sub(1u32) as u16);
				v117 = (((v112.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v118 = (v117 as u32);
				v120 = v47.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v124 = v6.wrapping_add((((v95.wrapping_mul(v47) as u64)).wrapping_mul(2u64)));
				v128 = v7.wrapping_add((((v95.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
				v130 = v8.wrapping_add(v99.wrapping_mul(4u64));
				v134 = v9.wrapping_add((((v95.wrapping_mul(v120) as u64)).wrapping_mul(16u64)));
				v136 = (v95.wrapping_mul(v49) as u64);
				v137 = v10.wrapping_add(v136);
				v139 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = v11.wrapping_add((((v139 as u64)).wrapping_mul(40u64)));
				v144 = v13.wrapping_add(v136.wrapping_mul(8u64));
				v149 = v18.wrapping_add((((v118.wrapping_mul(v47).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v151 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v82.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }).0[0]); vst1q_u32(_ka.as_mut_ptr(), v2.0[0]); splat(if _ka[0] != 0 { _a[0] } else { 0 }) };
				v152 = v93.checked_div(8u32).unwrap_or(0);
				v154 = v47.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v155 = (words2(v151)[first(&v2) & 7] as u32);
				if ((v155 < v154)) {
					v158 = v155;
					'l21: loop {
						'b27: {
							'b26: {
								v160 = (((v115 as u32)) != 0u32);
								if v160 {
									v170 = (((v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v170.wrapping_shr(((v158 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							}
							v179 = any(&v2);
							if v179 {
								'b37: {
									if v179 {
										(v183, v184) = (0u32, 0u32);
										'l36: loop {
											'b44: {
												v186 = v158.wrapping_mul(32u32).wrapping_add(v183);
												v187 = add_r(splat(v186 as u32), v94);
												v188 = clt_r(v187, splat(v47 as u32));
												v189 = v188;
												v190 = and_r(v2, v189);
												v191 = bic_r(v2, v189);
												v194 = add64(splat64(v124 as u64), mul64(cat_w(v187, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64)));
												v195 = ld_i16(base_on(&v190, 0u64.wrapping_add((v124 as u64))), ix_on(v190, v187), 2);
												v198 = and_r(bsl_r(v191, splat(0u32 as u32), v195), splat(0xffff));
												if v160 {
													v206 = v198;
													v210 = v206;
													break 'b44;
												} else {
													'b50: {
														v208 = any(&v190);
														if v208 {
															v221 = mul_r(splat(2u32 as u32), v187);
															v225 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v221.0[r], v190.0[r]); r += 1; } R(_o) };
															v226 = v225;
															v227 = and_r(v226, splat((2147483647i64 as i32) as u32));
															v228 = add_r(v221, splat(1u32 as u32));
															v232 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v228.0[r], v190.0[r]); r += 1; } R(_o) };
															v233 = v232;
															v237 = bsl_r(v190, ceq_r(orr_r(v227, and_r(v233, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v188);
															v240 = v237;
															break 'b50;
														} else {
															v240 = v188;
															break 'b50;
														}
													}
													v241 = v240;
													v242 = bic_r(v2, v241);
													v245 = bsl_r(v242, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
													v210 = v245;
													break 'b44;
												}
											}
											'b55: {
												v211 = and_r(v210, splat(0xffff));
												v212 = v211;
												v213 = ((-1i64 as i32) as u16);
												v214 = (v213 as i32);
												v217 = and_r(v188, cne_r(v212, splat(v214 as u32)));
												v218 = and_r(v2, v217);
												v219 = any(&v218);
												if v219 {
													v249 = add64(splat64(v144 as u64), mul64(cat_w(v211, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
													v250 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v218, v211), 8);
													v252 = ld_u32((0u64.wrapping_add((v144 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v218, v211), 8);
													v253 = ceq_r(v250, splat((-1i64 as i32) as u32));
													v256 = orr_r(v253, ceq_r(v252, splat((-1i64 as i32) as u32)));
													v257 = and_r(v218, v256);
													v258 = bic_r(v218, v256);
													v259 = bsl_r(v257, splat(v213 as u32), v211);
													v260 = any(&v258);
													if v260 {
														'b62: {
															v278 = add64(splat64(v142 as u64), mul64(cat_w(v259, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
															v280 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v258, v259), 40);
															v281 = and_r(v280, splat(65535u32 as u32));
															v282 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v280.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v284 = mul64(cat_w(v281, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
															v286 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v281.0[r], v258.0[r]); r += 1; } R(_o) };
															v288 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v281.0[r], v258.0[r]); r += 1; } R(_o) };
															v291 = add64(splat64(v14 as u64), mul64(cat_w(v288, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v293 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v281.0[r], v258.0[r]); r += 1; } R(_o) };
															v294 = mul_r(v293, v187);
															v295 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v294.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v296 = and_r(v294, splat(31u32 as u32));
															v300 = lda_u32(add64(v291, mul64(cat_w(v295, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v258);
															v301 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v300.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v296.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
															v304 = cgt_r(add_r(v296, v293), splat(32u32 as u32));
															v305 = and_r(v258, v304);
															v310 = lda_u32(add64(v291, mul64(cat_w(add_r(v295, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v305);
															v314 = bsl_r(v305, orr_r(v301, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v310.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v296).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v301);
															v317 = and_r(v314, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v293.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)));
															v319 = ceq_r(v286, splat(1u32 as u32));
															v320 = bic_r(v258, v319);
															v322 = and_r(cge_r(v317, v282), splat(1));
															v323 = any(&v320);
															if v323 {
																'b64: {
																	v327 = ceq_r(v286, splat(2u32 as u32));
																	v328 = and_r(v320, v327);
																	v329 = bic_r(v320, v327);
																	v330 = any(&v328);
																	if v330 {
																		v342 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v328, v259), 40);
																		v346 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v342, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v348 = and_r(v317, splat(0xffff));
																		v349 = clt_r(v348, splat(512u32 as u32));
																		v350 = v349;
																		v351 = and_r(v328, v350);
																		v356 = lda_u32(add64(v346, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v348.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v351);
																		v363 = and_r(ceq_r(and_r(v349, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v356.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v348, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 2])), splat(1));
																		v366 = v363;
																		break 'b64;
																	} else {
																		v366 = splat(v38 as u32);
																		break 'b64;
																	}
																}
																v370 = bsl_r(v320, bsl_r(v329, and_r(cne_r(v317, v282), splat(1)), v366), v322);
																v333 = v370;
																break 'b62;
															} else {
																v333 = v322;
																break 'b62;
															}
														}
														v335 = cne_r(v333, R([vdupq_n_u32(0); 2]));
														v336 = bic_r(v258, v335);
														v339 = bsl_r(v258, and_r(bsl_r(v336, v250, v252), splat(0xffff)), v259);
														v263 = v339;
														break 'b55;
													} else {
														v263 = v259;
														break 'b55;
													}
												} else {
													v263 = v211;
													break 'b55;
												}
											}
											'b63: {
												v264 = v263;
												v266 = and_r(v188, cne_r(v264, v212));
												v267 = cne_r(v264, splat(v214 as u32));
												v268 = and_r(v266, v267);
												v272 = and_r(v188, cne_r(v264, v198));
												v273 = and_r(v2, v272);
												v274 = any(&v273);
												if v274 {
													stj_u16(v273, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v263.0[r])))); r += 1; } R(_o) }), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(((((v186 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											'b69: {
												v377 = and_r(v188, v267);
												v378 = and_r(v2, v377);
												v379 = bits(&v378) as u32;
												v380 = (v184 | v379);
												v381 = v268;
												v382 = and_r(v2, v381);
												v383 = bits(&v382) as u32;
												v385 = (((v383 as i32)) as u32);
												v386 = (v385.count_ones() as u32);
												v388 = (((v386 as u16)) as u32);
												if ((v388 != 0u32)) {
													'b70: {
														v392 = ceq_r(v94, splat(0u32 as u32));
														v393 = and_r(v2, v392);
														v394 = any(&v393);
														if v394 {
															v397 = { let b = bits(&v393); let x = (v388 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
															v398 = (words2(v397)[first(&v393) & 7] as u32);
															v399 = bsl_r(v393, splat(v398 as u32), splat(0u32 as u32));
															v402 = v399;
															break 'b70;
														} else {
															v402 = splat(0u32 as u32);
															break 'b70;
														}
													}
													v403 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), v402.0[0]); vst1q_u32(_ka.as_mut_ptr(), v2.0[0]); splat(if _ka[0] != 0 { _a[0] } else { 0 }) };
													v409 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(and_r(splat(v385 as u32), sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v94, splat(0xffff)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
													v410 = any(&v382);
													if v410 {
														v414 = ld_u8((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v382, v263), 1);
														v415 = v414;
														v416 = add_r(v403, v409);
														v419 = add64(splat64(v134 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
														{ let i = words2(v416); stj_u32(v382, v187, |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words2(v416); stj_u16(v382, v263, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words2(v416); stj_u16(v382, v415, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v425 = add64(v419, splat64(8u64 as u64));
														v426 = add64(v425, splat64(0u64 as u64));
														v427 = mul_r(splat(2u32 as u32), v187);
														v431 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v427.0[r], v382.0[r]); r += 1; } R(_o) };
														{ let i = words2(v416); stj_u32(v382, v431, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v433 = add64(v425, splat64(4u64 as u64));
														v434 = add_r(v427, splat(1u32 as u32));
														v438 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v434.0[r], v382.0[r]); r += 1; } R(_o) };
														{ let i = words2(v416); stj_u32(v382, v438, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														break 'b69;
													} else {
														break 'b69;
													}
												} else {
													break 'b69;
												}
											}
											if v179 {
												v442 = v183.wrapping_add(8u32);
												if v179 {
													if ((v442 < 32u32)) {
														(v183, v184) = (v442, v380);
														continue 'l36;
													} else {
														v200 = v380;
														break 'b37;
													}
												} else {
													v200 = v380;
													break 'b37;
												}
											} else {
												v200 = v380;
												break 'b37;
											}
										}
									} else {
										v200 = 0u32;
										break 'b37;
									}
								}
								'b47: {
									v201 = (v200 == 0u32);
									if v201 {
										v450 = ceq_r(v94, splat(0u32 as u32));
										v453 = v450;
										break 'b47;
									} else {
										v453 = splat(if v201 { u32::MAX } else { 0 });
										break 'b47;
									}
								}
								v454 = v453;
								v455 = and_r(v2, v454);
								v456 = any(&v455);
								if v456 {
									v461 = v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
									{ let b = bits(&v455); let xs = words2(splat(((!1u32.wrapping_shl(((v158 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v461 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
									break 'b27;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v164 = any(&v2);
						if v164 {
							v468 = v158.wrapping_add(v152);
							if v164 {
								if ((v468 < v154)) {
									v158 = v468;
									continue 'l21;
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
				} else {
					return;
				}
			}
		}
	}
}

/// `fixupBucketsBatchKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i526cf9b909ee5965(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: u32;
	let mut v131: u64;
	let mut v133: u16;
	let mut v134: u32;
	let mut v136: u16;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v149: R<4>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v159: i32;
	let mut v160: i32;
	let mut v163: u64;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v166: i32;
	let mut v167: i32;
	let mut v170: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: i32;
	let mut v174: i32;
	let mut v179: u32;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v211: u64;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v233: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = bic_r(v1, v104);
					v106 = any(&v105);
					if v106 {
						v108 = v77.wrapping_mul(v30);
						v112 = v8.wrapping_add((((v108.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v113 = (v108 as u64);
						v115 = v9.wrapping_add(v113.wrapping_mul(12u64));
						v119 = v10.wrapping_add((((v108.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v120 = v113.wrapping_mul(2u64);
						v121 = v5.wrapping_add(v120);
						v122 = v6.wrapping_add(v120);
						v123 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
						v124 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v123.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
						v126 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v123, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
						if v106 {
							if ((v64 < v96)) {
								v129 = v64;
								'l27: loop {
									'b30: {
										v131 = ((v129 as u64)).wrapping_mul(2u64);
										v133 = (((v121.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v134 = (v133 as u32);
										v136 = (((v122.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v137 = (v136 as u32);
										v139 = ceq_r(v63, splat(0u32 as u32));
										v140 = and_r(v105, v139);
										v141 = any(&v140);
										if v141 {
											v149 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v115.wrapping_add((((v133 as u64)).wrapping_mul(12u64))) as u64); 8], &v140, 12);
											v156 = v115.wrapping_add((((v136 as u64)).wrapping_mul(12u64)));
											v157 = v156.wrapping_add(0u64);
											v158 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v159 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v160 = (((v157 as u64)) as *const i32).read_unaligned();
											(((v157 as u64)) as *mut i32).write_unaligned(v160.wrapping_sub(v159));
											v163 = v156.wrapping_add(4u64);
											v164 = fla((fp as u64).wrapping_add(14852), 12);
											v165 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v166 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v167 = (((v163 as u64)) as *const i32).read_unaligned();
											(((v163 as u64)) as *mut i32).write_unaligned(v167.wrapping_sub(v166));
											v170 = v156.wrapping_add(8u64);
											v171 = fla((fp as u64).wrapping_add(14856), 12);
											v172 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v173 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v174 = (((v170 as u64)) as *const i32).read_unaligned();
											(((v170 as u64)) as *mut i32).write_unaligned(v174.wrapping_sub(v173));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v179 = v134.wrapping_mul(v32);
										v180 = add_r(splat(v179 as u32), v124);
										v184 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v119 as u64))) as *const u32, v180.0[r], v105.0[r]); r += 1; } R(_o) };
										v187 = ceq_r(and_r(v184, v126), splat(0u32 as u32));
										v188 = and_r(v105, v187);
										v189 = bic_r(v105, v188);
										v190 = bic_r(v189, v104);
										v191 = any(&v190);
										if v191 {
											v193 = fla((fp as u64).wrapping_add(14848), 12);
											v195 = add_r(splat(v134.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v112 as u64)), v195, 12), &v190, 12);
											v200 = fla((fp as u64).wrapping_add(14856), 12);
											v201 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v203 = cne_r(v201, splat((0i64 as i32) as u32));
											v204 = and_r(v190, v203);
											v205 = any(&v204);
											if v205 {
												v211 = v112.wrapping_add((((v137.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v214 = add64(splat64(v211 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
												v215 = add64(v214, splat64(0u64 as u64));
												v216 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v217 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v217, v216), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v220 = add64(v214, splat64(4u64 as u64));
												v221 = fla((fp as u64).wrapping_add(14852), 12);
												v222 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v223 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v223, v222), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v226 = add64(v214, splat64(8u64 as u64));
												v227 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v228 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v228, v227), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v106 {
										v233 = v129.wrapping_add(v76);
										if v106 {
											if ((v233 < v96)) {
												v129 = v233;
												continue 'l27;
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
		}
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5f2d02e7772d7614(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v79: u64;
	let mut v58: R<2>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v164: u64;
	let mut v165: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v1 = (st.add(16) as *const R<2>).read_unaligned();
	v79 = (st.add(48) as *const u64).read_unaligned();
	v158 = ceq_r(v58, splat(0u32 as u32));
	v159 = and_r(v1, v158);
	v160 = any(&v159);
	if v160 {
		v164 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v165 = v79.wrapping_add(0u64);
		core::ptr::copy((v165 as u64) as *const u8, (v164 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(153, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i619b72ef3832553a(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v79: u64;
	let mut v58: R<2>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v160: u64;
	let mut v161: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v79 = (st.add(64) as *const u64).read_unaligned();
	v155 = ceq_r(v58, splat(0u32 as u32));
	v156 = any(&v155);
	if v156 {
		v160 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v161 = v79.wrapping_add(0u64);
		core::ptr::copy((v161 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `initBatchTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6839cd6c60452504(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v15: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v96: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v143: R<4>;
	let mut v141: u64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v169: u64;
	let mut v173: u64;
	let mut v184: u64;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v28 = (((v2 as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v38 = (((v2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v72 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v72 >= v28)) {
		return;
	} else {
		'b14: {
			v76 = fla((fp as u64).wrapping_add(14848), 12);
			zrob((fp as u64).wrapping_add(14848), &v1, 12);
			zro(at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 8);
			{ let i = words2(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v80 = fla((fp as u64).wrapping_add(14852), 12);
			{ let i = words2(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v82 = fla((fp as u64).wrapping_add(14856), 12);
			{ let i = words2(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v84 = (v72 as u64);
			v85 = v84.wrapping_mul(28u64);
			v88 = (((v3.wrapping_add(v85).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v90 = clt_r(v71, splat(v88 as u32));
			v91 = and_r(v1, v90);
			v92 = any(&v91);
			if v92 {
				v96 = add_r(splat(v72.wrapping_mul(v34).wrapping_mul(v32) as u32), v71);
				cpy(at(0u64.wrapping_add((v5 as u64)), v96, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v91, 12);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b17: {
			v105 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
			v106 = and_r(v1, v105);
			v107 = any(&v106);
			if v107 {
				v110 = v72.wrapping_mul(v34).wrapping_mul(v36);
				{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v106.0[r]); } }
				break 'b17;
			} else {
				break 'b17;
			}
		}
		'b20: {
			v119 = clt_r(v71, splat(v38 as u32));
			v120 = and_r(v1, v119);
			v121 = any(&v120);
			if v121 {
				v123 = v72.wrapping_mul(v38);
				{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v123 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v120.0[r]); } }
				break 'b20;
			} else {
				break 'b20;
			}
		}
		v132 = ceq_r(v71, splat(0u32 as u32));
		v133 = and_r(v1, v132);
		v134 = any(&v133);
		if v134 {
			'b25: {
				if ((v40 != 0u32)) {
					v143 = v76;
					break 'b25;
				} else {
					v141 = v4.wrapping_add(v84.wrapping_mul(12u64));
					v143 = splat64(v141 as u64);
					break 'b25;
				}
			}
			v147 = v6.wrapping_add((((v72.wrapping_mul(v34) as u64)).wrapping_mul(12u64)));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 7] as *const u8, (v147 as u64) as *mut u8, 12); }
			v150 = v11.wrapping_add(v84.wrapping_mul(12u64));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 7] as *const u8, (v150 as u64) as *mut u8, 12); }
			(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
			v155 = fla((fp as u64).wrapping_add(16128), 28);
			{ let i = words2(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v157 = fla((fp as u64).wrapping_add(16132), 28);
			{ let i = words2(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v159 = fla((fp as u64).wrapping_add(16136), 28);
			{ let i = words2(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v161 = fla((fp as u64).wrapping_add(16140), 28);
			{ let i = words2(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v163 = fla((fp as u64).wrapping_add(16144), 28);
			{ let i = words2(iota(0)); stj_u32(v133, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v165 = fla((fp as u64).wrapping_add(16148), 28);
			{ let i = words2(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v167 = fla((fp as u64).wrapping_add(16152), 28);
			{ let i = words2(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v169 = v10.wrapping_add(v85);
			{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v133) & 7] as *const u8, (v169 as u64) as *mut u8, 28); }
			if ((v72 == 0u32)) {
				v173 = v12.wrapping_add(0u64);
				(((v173 as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
				if ((v30 == 0u32)) {
					v184 = v13.wrapping_add(0u64);
					(((v184 as u64)) as *mut u32).write_unaligned(0u32);
					(((v184.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					return;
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

/// `copyContinuationBatchKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i69a23576860987da(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 2]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u32).read_unaligned();
		v21 = (((v1 as u64)) as *const u32).read_unaligned();
		v23 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v30 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v34 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 >= v34)) {
				return;
			} else {
				v39 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v44 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 >= v44)) {
					return;
				} else {
					v48 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v53 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 >= v53)) {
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
	v58 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v59 >= v21)) {
		return;
	} else {
		v65 = v2.wrapping_add((((v59 as u64)).wrapping_mul(28u64)));
		v67 = (((v65.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v67 == 0u32)) {
			return;
		} else {
			'b18: {
				v72 = (((v65.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v72 != 1u32)) {
					v75 = (((v65 as u64)) as *const u32).read_unaligned();
					if ((v75 >= v27)) {
						return;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v82 = clt_r(v58, splat(v23 as u32));
			v83 = any(&v82);
			v84 = bic_r(v0, v82);
			v85 = any(&v84);
			if v85 {
				'b25: {
					if v83 {
						v88 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
						v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
						v91 = add64(splat64(v6 as u64), v90);
						cpy(at(0u64.wrapping_add((v6 as u64)), v88, 2), at(0u64.wrapping_add((v3 as u64)), v88, 2), &v82, 2);
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v97 = clt_r(v58, splat(v67 as u32));
				v98 = any(&v97);
				if v98 {
					v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
					v103 = mul64(v102, splat64(12u64 as u64));
					v104 = add64(splat64(v7 as u64), v103);
					cpy(at(0u64.wrapping_add((v7 as u64)), v101, 12), at(0u64.wrapping_add((v4 as u64)), v101, 12), &v97, 12);
					v107 = mul64(v102, splat64(4u64 as u64));
					v108 = add64(splat64(v8 as u64), v107);
					cpy(at(0u64.wrapping_add((v8 as u64)), v101, 4), at(0u64.wrapping_add((v5 as u64)), v101, 4), &v97, 4);
					return;
				} else {
					return;
				}
			} else {
				v128 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
				v130 = mul64(cat_w(v128, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
				v131 = add64(splat64(v6 as u64), v130);
				cpy(at(0u64.wrapping_add((v6 as u64)), v128, 2), at(0u64.wrapping_add((v3 as u64)), v128, 2), &v0, 2);
				v135 = clt_r(v58, splat(v67 as u32));
				v136 = any(&v135);
				if v136 {
					v114 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v115 = cat_w(v114, R([vdupq_n_u32(0); 2]));
					v116 = mul64(v115, splat64(12u64 as u64));
					v117 = add64(splat64(v7 as u64), v116);
					cpy(at(0u64.wrapping_add((v7 as u64)), v114, 12), at(0u64.wrapping_add((v4 as u64)), v114, 12), &v135, 12);
					v120 = mul64(v115, splat64(4u64 as u64));
					v121 = add64(splat64(v8 as u64), v120);
					cpy(at(0u64.wrapping_add((v8 as u64)), v114, 4), at(0u64.wrapping_add((v5 as u64)), v114, 4), &v135, 4);
					return;
				} else {
					return;
				}
			}
		}
	}
}

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6ddc4d2583c04f44(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a5: R<2>) -> R<2> {
	let a1: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v10: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: i64;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v137: R<2>;
	let mut v144: bool;
	let mut v138: R<2>;
	let mut v150: bool;
	let mut v146: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v148: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: u32;
	'b3: {
		v10 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v27 = lda_u32(add64(a0, splat64(0u64 as u64)), v10);
		v29 = ceq_r(v27, splat(2u32 as u32));
		v30 = and_r(v10, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u32(add64(a0, splat64(8u64 as u64)), v30);
			v35 = add_r(v34, a5);
			v39 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v35.0[r], v30.0[r]); r += 1; } R(_o) };
			v41 = lda_u32(add64(a0, splat64(12u64 as u64)), v30);
			v43 = clt_r(v39, v41);
			v44 = bic_r(v30, v43);
			v46 = lda_u32(add64(a0, splat64(24u64 as u64)), v44);
			v47 = bsl_r(v44, v46, v39);
			(v50, v51) = (v30, v47);
			break 'b3;
		} else {
			(v50, v51) = (v18, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v52 = bic_r(v10, v50);
		v53 = any(&v52);
		if v53 {
			'b9: {
				v56 = ceq_r(v27, splat(1u32 as u32));
				v57 = and_r(v52, v56);
				v58 = any(&v57);
				if v58 {
					v64 = lda_u32(add64(a0, splat64(8u64 as u64)), v57);
					v65 = add_r(v64, a5);
					v69 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v65.0[r], v57.0[r]); r += 1; } R(_o) };
					v71 = lda_u32(add64(a0, splat64(16u64 as u64)), v57);
					v72 = add64(a0, splat64(12u64 as u64));
					v73 = lda_u32(v72, v57);
					v75 = clt_r(v69, v73);
					v76 = bic_r(v57, v75);
					v77 = lda_u32(v72, v76);
					v79 = add_r(v71, bsl_r(v76, v77, v69));
					v83 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a4 as u64))) as *const u32, v79.0[r], v57.0[r]); r += 1; } R(_o) };
					v84 = bsl_r(v57, v83, v51);
					v85 = orr_r(v50, v57);
					(v88, v89) = (v85, v84);
					break 'b9;
				} else {
					(v88, v89) = (v50, v51);
					break 'b9;
				}
			}
			v90 = bic_r(v52, v88);
			v91 = any(&v90);
			if v91 {
				'b15: {
					v94 = lda_u32(add64(a0, splat64(8u64 as u64)), v90);
					v95 = add_r(v94, a5);
					v99 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v90, v95), 8);
					v102 = lt64(splat64(9218868437227405312u64 as u64), and_r(v99, splat64(9223372036854775807u64 as u64)));
					v103 = and_r(v90, v102);
					v104 = (9223372036854775808u64 as i64);
					v105 = bic_r(v90, v103);
					v107 = eq64(v99, splat64(9223372036854775808u64 as u64));
					v108 = and_r(v105, v107);
					v110 = bsl_w(v108, splat64(0u64 as u64), v99);
					v112 = lt64s(v110, splat64((0i64 as i64) as u64));
					v113 = bic_r(v105, v112);
					v116 = bsl_w(v105, bsl_w(v113, v110, eor_r(v110, splat64((9223372036854775807i64 as i64) as u64))), splat64(v104 as u64));
					v118 = eq64(v116, splat64(v104 as u64));
					v119 = and_r(v90, v118);
					v120 = bic_r(v90, v118);
					v122 = lda_u32(add64(a0, splat64(24u64 as u64)), v119);
					v123 = any(&v120);
					if v123 {
						v127 = lda_u32(add64(a0, splat64(16u64 as u64)), v120);
						v130 = add64(splat64(a3 as u64), mul64(cat_w(v127, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
						v132 = lda_u32(add64(a0, splat64(12u64 as u64)), v120);
						v134 = lda_u32(add64(a0, splat64(20u64 as u64)), v120);
						(v140, v141, v142, v143) = (v120, 0u32, splat(0u32 as u32), v132);
						'l14: loop {
							'b20: {
								v144 = any(&v140);
								if v144 {
									'b21: {
										v150 = (v141 < 32u32);
										if v150 {
											v154 = bsl_r(v140, clt_r(v142, v143), splat(if v150 { u32::MAX } else { 0 }));
											v157 = v154;
											break 'b21;
										} else {
											v157 = splat(if v150 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									v158 = v157;
									v159 = and_r(v140, v158);
									v160 = any(&v159);
									if v160 {
										v163 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v142, v143).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
										v167 = lda_u64(add64(v130, mul64(cat_w(v163, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v159);
										v169 = lt64s(v167, v116);
										v170 = and_r(v159, v169);
										v171 = bic_r(v159, v169);
										v173 = bsl_r(v170, add_r(v163, splat(1u32 as u32)), v142);
										v174 = bsl_r(v171, v163, v143);
										if v160 {
											v177 = v141.wrapping_add(1u32);
											(v140, v141, v142, v143) = (v159, v177, v173, v174);
											continue 'l14;
										} else {
											v146 = v173;
											break 'b20;
										}
									} else {
										v146 = v142;
										break 'b20;
									}
								} else {
									v146 = v142;
									break 'b20;
								}
							}
							v148 = bsl_r(v120, add_r(v134, v146), v122);
							v137 = v148;
							break 'b15;
						}
					} else {
						v137 = v122;
						break 'b15;
					}
				}
				v138 = bsl_r(v90, v137, v89);
				v61 = v138;
				break 'b8;
			} else {
				v61 = v89;
				break 'b8;
			}
		} else {
			v61 = v51;
			break 'b8;
		}
	}
	return v61;
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i701a6fdf991dc019(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u16, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u16;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: i32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(splat(((a1 as u32)) as u32), a2);
		v14 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v13.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = (a1 as i32);
		v22 = { let (_a, _b) = (splat(v17 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(splat(v17 as u32), v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v30.0[r]); r += 1; } R(_o) };
			v38 = v23;
			v40 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v11 as u32);
			break 'b3;
		}
	}
	'b6: {
		v52 = any(&v31);
		if v52 {
			v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v31.0[r]); r += 1; } R(_o) };
			v58 = v23;
			v60 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v70.0[r], v31.0[r]); r += 1; } R(_o) };
			v75 = v26;
			v76 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v76, bsl_r(v79, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}


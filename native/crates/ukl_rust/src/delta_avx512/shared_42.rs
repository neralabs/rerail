//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i815d5999f9c4f73a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v73: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v121: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v137: u32;
	let mut v145: u32;
	let mut v140: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v158: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u64;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v190: u32;
	let mut v172: u32;
	let mut v198: u32;
	let mut v193: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v211: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v220: u64;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v239: u32;
	let mut v243: u32;
	let mut v225: u32;
	let mut v251: u32;
	let mut v246: u32;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v258: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v273: u64;
	let mut v286: u64;
	let mut v287: u32;
	let mut v288: u64;
	let mut v290: u32;
	let mut v292: u32;
	let mut v296: u32;
	let mut v278: u32;
	let mut v304: u32;
	let mut v299: u32;
	let mut v306: u32;
	let mut v307: u64;
	let mut v308: u32;
	let mut v311: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v317: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v326: u64;
	let mut v339: u64;
	let mut v340: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v345: u32;
	let mut v349: u32;
	let mut v331: u32;
	let mut v357: u32;
	let mut v352: u32;
	let mut v359: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v370: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v379: u64;
	let mut v392: u64;
	let mut v393: u32;
	let mut v394: u64;
	let mut v396: u32;
	let mut v398: u32;
	let mut v402: u32;
	let mut v384: u32;
	let mut v410: u32;
	let mut v405: u32;
	let mut v412: u32;
	let mut v413: u64;
	let mut v414: u32;
	let mut v417: u64;
	let mut v418: u32;
	let mut v419: u64;
	let mut v423: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v432: u64;
	let mut v445: u64;
	let mut v446: u32;
	let mut v447: u64;
	let mut v449: u32;
	let mut v451: u32;
	let mut v455: u32;
	let mut v437: u32;
	let mut v463: u32;
	let mut v458: u32;
	let mut v465: u32;
	let mut v466: u64;
	let mut v467: u32;
	let mut v470: u64;
	let mut v471: u32;
	let mut v472: u64;
	let mut v476: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v485: u64;
	let mut v498: u64;
	let mut v499: u32;
	let mut v500: u64;
	let mut v502: u32;
	let mut v504: u32;
	let mut v508: u32;
	let mut v490: u32;
	let mut v511: u32;
	let mut v513: u32;
	let mut v514: u64;
	let mut v515: u32;
	let mut v518: u64;
	let mut v519: u32;
	let mut v520: u64;
	let mut v524: u32;
	let mut v527: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v533: u64;
	let mut v538: u32;
	v10 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(37888);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20992), v10, v65.wrapping_sub(v66));
	v69 = fla((fp as u64).wrapping_add(7936), 176);
	v70 = (l64(v69)[first(&v10) & 15] as u64);
	core::ptr::copy((v70 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v73 = (((v65.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v74 = iaa5f307f01ec3341(cx, fp.wrapping_add(20992), v10, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v78 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20992), v10, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v63) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v95 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v96 = (v95 != 0u32);
			if v96 {
				v103 = v96;
				break 'b5;
			} else {
				v100 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v101 = (v100 != 0u32);
				v103 = v101;
				break 'b5;
			}
		}
		if v103 {
			return ;
		} else {
			v108 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(16u32) as u32), a28);
			v113 = (((v92.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v115 = cge_r(v108, splat(v113 as u32));
			v116 = and_r(v10, v115);
			v117 = bic_r(v10, v116);
			v118 = any(&v117);
			if v118 {
				'b14: {
					v120 = v85.wrapping_add(16u64);
					v121 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v121.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v127 = v82.wrapping_add(0u64);
							v128 = (((v127 as u64)) as *const u32).read_unaligned();
							v129 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v128);
							v131 = (((v129.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v133 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v131.wrapping_add(128u32.wrapping_mul(v133.wrapping_mul(8u32).wrapping_add(0u32)));
							if v118 {
								v145 = 0u32;
								'l15: loop {
									v147 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v148 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v147);
									v149 = 4u32.wrapping_mul(v145);
									v152 = v148.wrapping_add(((344u32.wrapping_add(v149) as u64)));
									v153 = (((v127 as u64)) as *const u32).read_unaligned();
									v154 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v153);
									v158 = (((v154.wrapping_add(((v137.wrapping_add(v149) as u64))) as u64)) as *const u32).read_unaligned();
									(((v152 as u64)) as *mut u32).write_unaligned(v158);
									if v118 {
										v172 = v145.wrapping_add(1u32);
										if v118 {
											if ((v172 < 32u32)) {
												v145 = v172;
												continue 'l15;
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
							} else {
								break 'b16;
							}
						}
						v161 = v82.wrapping_add(8u64);
						v162 = (((v161 as u64)) as *const u32).read_unaligned();
						v163 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v162);
						v164 = (((v161 as u64)) as *const u32).read_unaligned();
						v165 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v117, v73, v164);
						v167 = (((v165.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v117, v163, v167);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v140 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v140.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v180 = v82.wrapping_add(0u64);
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							v182 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v181);
							v184 = (((v182.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v186 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v190 = v184.wrapping_add(128u32.wrapping_mul(v186.wrapping_mul(8u32).wrapping_add(1u32)));
							if v118 {
								v198 = 0u32;
								'l26: loop {
									v200 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v201 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v200);
									v202 = 4u32.wrapping_mul(v198);
									v205 = v201.wrapping_add(((344u32.wrapping_add(v202) as u64)));
									v206 = (((v180 as u64)) as *const u32).read_unaligned();
									v207 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v206);
									v211 = (((v207.wrapping_add(((v190.wrapping_add(v202) as u64))) as u64)) as *const u32).read_unaligned();
									(((v205 as u64)) as *mut u32).write_unaligned(v211);
									if v118 {
										v225 = v198.wrapping_add(1u32);
										if v118 {
											if ((v225 < 32u32)) {
												v198 = v225;
												continue 'l26;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								}
							} else {
								break 'b27;
							}
						}
						v214 = v82.wrapping_add(12u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v215);
						v217 = (((v214 as u64)) as *const u32).read_unaligned();
						v218 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v117, v73, v217);
						v220 = (((v218.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v117, v216, v220);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v193 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v193.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v233 = v82.wrapping_add(0u64);
							v234 = (((v233 as u64)) as *const u32).read_unaligned();
							v235 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v234);
							v237 = (((v235.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v239 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v243 = v237.wrapping_add(128u32.wrapping_mul(v239.wrapping_mul(8u32).wrapping_add(2u32)));
							if v118 {
								v251 = 0u32;
								'l39: loop {
									v253 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v254 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v253);
									v255 = 4u32.wrapping_mul(v251);
									v258 = v254.wrapping_add(((344u32.wrapping_add(v255) as u64)));
									v259 = (((v233 as u64)) as *const u32).read_unaligned();
									v260 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v259);
									v264 = (((v260.wrapping_add(((v243.wrapping_add(v255) as u64))) as u64)) as *const u32).read_unaligned();
									(((v258 as u64)) as *mut u32).write_unaligned(v264);
									if v118 {
										v278 = v251.wrapping_add(1u32);
										if v118 {
											if ((v278 < 32u32)) {
												v251 = v278;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v267 = v82.wrapping_add(16u64);
						v268 = (((v267 as u64)) as *const u32).read_unaligned();
						v269 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v268);
						v270 = (((v267 as u64)) as *const u32).read_unaligned();
						v271 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v117, v73, v270);
						v273 = (((v271.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v117, v269, v273);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v246 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v246.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v286 = v82.wrapping_add(0u64);
							v287 = (((v286 as u64)) as *const u32).read_unaligned();
							v288 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v287);
							v290 = (((v288.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v292 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v296 = v290.wrapping_add(128u32.wrapping_mul(v292.wrapping_mul(8u32).wrapping_add(3u32)));
							if v118 {
								v304 = 0u32;
								'l52: loop {
									v306 = (((v82.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v307 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v306);
									v308 = 4u32.wrapping_mul(v304);
									v311 = v307.wrapping_add(((344u32.wrapping_add(v308) as u64)));
									v312 = (((v286 as u64)) as *const u32).read_unaligned();
									v313 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v312);
									v317 = (((v313.wrapping_add(((v296.wrapping_add(v308) as u64))) as u64)) as *const u32).read_unaligned();
									(((v311 as u64)) as *mut u32).write_unaligned(v317);
									if v118 {
										v331 = v304.wrapping_add(1u32);
										if v118 {
											if ((v331 < 32u32)) {
												v304 = v331;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v320 = v82.wrapping_add(20u64);
						v321 = (((v320 as u64)) as *const u32).read_unaligned();
						v322 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v321);
						v323 = (((v320 as u64)) as *const u32).read_unaligned();
						v324 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v117, v73, v323);
						v326 = (((v324.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v117, v322, v326);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v299 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v299.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v339 = v82.wrapping_add(0u64);
							v340 = (((v339 as u64)) as *const u32).read_unaligned();
							v341 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v340);
							v343 = (((v341.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v345 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v349 = v343.wrapping_add(128u32.wrapping_mul(v345.wrapping_mul(8u32).wrapping_add(4u32)));
							if v118 {
								v357 = 0u32;
								'l65: loop {
									v359 = (((v82.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v360 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v359);
									v361 = 4u32.wrapping_mul(v357);
									v364 = v360.wrapping_add(((344u32.wrapping_add(v361) as u64)));
									v365 = (((v339 as u64)) as *const u32).read_unaligned();
									v366 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v365);
									v370 = (((v366.wrapping_add(((v349.wrapping_add(v361) as u64))) as u64)) as *const u32).read_unaligned();
									(((v364 as u64)) as *mut u32).write_unaligned(v370);
									if v118 {
										v384 = v357.wrapping_add(1u32);
										if v118 {
											if ((v384 < 32u32)) {
												v357 = v384;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v373 = v82.wrapping_add(24u64);
						v374 = (((v373 as u64)) as *const u32).read_unaligned();
						v375 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v374);
						v376 = (((v373 as u64)) as *const u32).read_unaligned();
						v377 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v117, v73, v376);
						v379 = (((v377.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v117, v375, v379);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v352 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v352.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v392 = v82.wrapping_add(0u64);
							v393 = (((v392 as u64)) as *const u32).read_unaligned();
							v394 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v393);
							v396 = (((v394.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v398 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v402 = v396.wrapping_add(128u32.wrapping_mul(v398.wrapping_mul(8u32).wrapping_add(5u32)));
							if v118 {
								v410 = 0u32;
								'l78: loop {
									v412 = (((v82.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v413 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v412);
									v414 = 4u32.wrapping_mul(v410);
									v417 = v413.wrapping_add(((344u32.wrapping_add(v414) as u64)));
									v418 = (((v392 as u64)) as *const u32).read_unaligned();
									v419 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v418);
									v423 = (((v419.wrapping_add(((v402.wrapping_add(v414) as u64))) as u64)) as *const u32).read_unaligned();
									(((v417 as u64)) as *mut u32).write_unaligned(v423);
									if v118 {
										v437 = v410.wrapping_add(1u32);
										if v118 {
											if ((v437 < 32u32)) {
												v410 = v437;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v426 = v82.wrapping_add(28u64);
						v427 = (((v426 as u64)) as *const u32).read_unaligned();
						v428 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v427);
						v429 = (((v426 as u64)) as *const u32).read_unaligned();
						v430 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v117, v73, v429);
						v432 = (((v430.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v117, v428, v432);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v405 = (((v120 as u64)) as *const u32).read_unaligned();
					if ((((v405.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v445 = v82.wrapping_add(0u64);
							v446 = (((v445 as u64)) as *const u32).read_unaligned();
							v447 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v446);
							v449 = (((v447.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v451 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v455 = v449.wrapping_add(128u32.wrapping_mul(v451.wrapping_mul(8u32).wrapping_add(6u32)));
							if v118 {
								v463 = 0u32;
								'l91: loop {
									v465 = (((v82.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v466 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v465);
									v467 = 4u32.wrapping_mul(v463);
									v470 = v466.wrapping_add(((344u32.wrapping_add(v467) as u64)));
									v471 = (((v445 as u64)) as *const u32).read_unaligned();
									v472 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v471);
									v476 = (((v472.wrapping_add(((v455.wrapping_add(v467) as u64))) as u64)) as *const u32).read_unaligned();
									(((v470 as u64)) as *mut u32).write_unaligned(v476);
									if v118 {
										v490 = v463.wrapping_add(1u32);
										if v118 {
											if ((v490 < 32u32)) {
												v463 = v490;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v479 = v82.wrapping_add(32u64);
						v480 = (((v479 as u64)) as *const u32).read_unaligned();
						v481 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v480);
						v482 = (((v479 as u64)) as *const u32).read_unaligned();
						v483 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v117, v73, v482);
						v485 = (((v483.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v117, v481, v485);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v458 = (((v120 as u64)) as *const u32).read_unaligned();
				if ((((v458.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v498 = v82.wrapping_add(0u64);
						v499 = (((v498 as u64)) as *const u32).read_unaligned();
						v500 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v499);
						v502 = (((v500.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v504 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v508 = v502.wrapping_add(128u32.wrapping_mul(v504.wrapping_mul(8u32).wrapping_add(7u32)));
						if v118 {
							v511 = 0u32;
							'l103: loop {
								v513 = (((v82.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v514 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v513);
								v515 = 4u32.wrapping_mul(v511);
								v518 = v514.wrapping_add(((344u32.wrapping_add(v515) as u64)));
								v519 = (((v498 as u64)) as *const u32).read_unaligned();
								v520 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v519);
								v524 = (((v520.wrapping_add(((v508.wrapping_add(v515) as u64))) as u64)) as *const u32).read_unaligned();
								(((v518 as u64)) as *mut u32).write_unaligned(v524);
								if v118 {
									v538 = v511.wrapping_add(1u32);
									if v118 {
										if ((v538 < 32u32)) {
											v511 = v538;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v527 = v82.wrapping_add(36u64);
					v528 = (((v527 as u64)) as *const u32).read_unaligned();
					v529 = i69bb0c54529c180e(cx, fp.wrapping_add(20992), v117, v65, v528);
					v530 = (((v527 as u64)) as *const u32).read_unaligned();
					v531 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20992), v117, v73, v530);
					v533 = (((v531.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2dda5a281d7e32d9(cx, fp.wrapping_add(20992), v117, v529, v533);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i822b6fb71593b97e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic63ee9c0be8e23b3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i822d811b3fd72b67(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v188: u64;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v148: u32;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: u32;
	let mut v178: u32;
	let mut v182: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(54272);
	i9698089b3dd3cd53(cx, fp.wrapping_add(37376), v10, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v10) & 15] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = iaa5f307f01ec3341(cx, fp.wrapping_add(37376), v10, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = id1ba8af78dbc54b1(cx, fp.wrapping_add(37376), v10, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b13: {
					v109 = fla((fp as u64).wrapping_add(29696), 4);
					{ let p = ((fp as u64).wrapping_add(29696)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v106.0[r], v.0[r], o)); } }
					v111 = fla((fp as u64).wrapping_add(19968), 296);
					v112 = fla((fp as u64).wrapping_add(29440), 4);
					v188 = (fp as u64).wrapping_add(29440);
					v113 = i32a0b0907db5eb46(cx, fp.wrapping_add(37376), v106, splat64(v56 as u64), v71, v74, v97, v111, v188);
					v114 = fla((fp as u64).wrapping_add(30208), 152);
					zrob((fp as u64).wrapping_add(30208), &v106, 152);
					zro(at((fp as u64).wrapping_add(30208), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 152)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(30244), 152);
					zro(at((fp as u64).wrapping_add(30244), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30244)).wrapping_add(j as u64 * 152)) as *mut u8);
					v121 = fla((fp as u64).wrapping_add(30280), 152);
					zro(at((fp as u64).wrapping_add(30280), iota(0), 152), &v106, 72);
					stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(30280)).wrapping_add(j as u64 * 152)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(30352), 152);
					stj_u8(v106, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(30352)).wrapping_add(j as u64 * 152)) as *mut u8);
					v126 = fla((fp as u64).wrapping_add(30356), 152);
					stj_u32(v106, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30356)).wrapping_add(j as u64 * 152)) as *mut u8);
					v128 = i5fddcba42ee3ff5f(cx, fp.wrapping_add(37376), v106, v111, v114, v113, v109);
					v130 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = i69bb0c54529c180e(cx, fp.wrapping_add(37376), v106, v56, v130);
					v132 = (fp as u64).wrapping_add(37376);
					core::ptr::copy((v56 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
					v134 = (((v74 as u64)) as *const u64).read_unaligned();
					v136 = i69bb0c54529c180e(cx, fp.wrapping_add(44032), v106, v132, ((v134 as u32)));
					v138 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v139 = i69bb0c54529c180e(cx, fp.wrapping_add(37376), v106, v56, v138);
					v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v142 = (v141 as u32);
					if v107 {
						v145 = 0u32;
						'l12: loop {
							v148 = 428u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
							v152 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(v145 as u32))));
							v154 = add64(splat64(v131 as u64), cat_w(v152, R([vdupq_n_u32(0); 1])));
							v156 = ((v145 as u64)).wrapping_mul(4u64);
							v158 = ld_u32(((fp as u64).wrapping_add(30208).wrapping_add((v156 as u64))) as *const u8, iota(0), 152);
							{ let i = words1(v152); stj_u32(v106, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v107 {
								v168 = v145.wrapping_add(1u32);
								if v107 {
									if ((v168 < 9u32)) {
										v145 = v168;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v162 = cne_r(v128, splat(4294967295u32 as u32));
				v163 = and_r(v106, v162);
				v164 = any(&v163);
				if v164 {
					v178 = 428u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
					v182 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(0u32 as u32))));
					stg_u32_o((0u64.wrapping_add((v131 as u64))) as *mut u8, v182, 1, v163, splat(4294967295u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i823618dae3415c42(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v237: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v176: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v179: u32;
	let mut v180: u64;
	let mut v193: u32;
	let mut v196: u32;
	let mut v201: u32;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v206: R<1>;
	let mut v208: R<2>;
	let mut v210: u64;
	let mut v239: u64;
	let mut v212: R<1>;
	let mut v214: u32;
	let mut v221: u32;
	let mut v229: u32;
	v7 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(40448);
	i9698089b3dd3cd53(cx, fp.wrapping_add(23552), v7, v67.wrapping_sub(v68));
	v71 = fla((fp as u64).wrapping_add(7936), 176);
	v72 = (l64(v71)[first(&v7) & 15] as u64);
	core::ptr::copy((v72 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = iaa5f307f01ec3341(cx, fp.wrapping_add(23552), v7, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v78 = id1ba8af78dbc54b1(cx, fp.wrapping_add(23552), v7, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v65) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v95 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v96 = (v95 != 0u32);
			if v96 {
				v103 = v96;
				break 'b5;
			} else {
				v100 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v101 = (v100 != 0u32);
				v103 = v101;
				break 'b5;
			}
		}
		if v103 {
			return ;
		} else {
			v108 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(16u32) as u32), a28);
			v113 = (((v92.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v115 = cge_r(v108, splat(v113 as u32));
			v116 = and_r(v7, v115);
			v117 = bic_r(v7, v116);
			v118 = any(&v117);
			if v118 {
				'b12: {
					v120 = (fp as u64).wrapping_add(23808);
					core::ptr::copy((v67 as u64) as *const u8, (v120 as u64) as *mut u8, 176);
					v123 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = i69bb0c54529c180e(cx, fp.wrapping_add(30208), v117, v120, v123);
					v125 = (((v85 as u64)) as *const u64).read_unaligned();
					v127 = v124.wrapping_add(((v125 as u64)));
					v129 = (((v127.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v127.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					if ((v129 < v131)) {
						v137 = v129;
						break 'b12;
					} else {
						v137 = v131;
						break 'b12;
					}
				}
				v139 = cge_r(v108, splat(v137 as u32));
				v140 = and_r(v117, v139);
				v141 = orr_r(v116, v140);
				v142 = bic_r(v117, v141);
				v143 = any(&v142);
				if v143 {
					v145 = i8826a290274a605c(cx, fp.wrapping_add(23552), v142, v127, v108, 0u32);
					v147 = i7a377461558249a5(cx, fp.wrapping_add(23552), v142, v67, (lo::<1, 2>(v145)));
					v148 = i8826a290274a605c(cx, fp.wrapping_add(23552), v142, v127, v108, 1u32);
					v149 = lo::<1, 2>(v148);
					v150 = i8826a290274a605c(cx, fp.wrapping_add(23552), v142, v127, v108, 2u32);
					v151 = lo::<1, 2>(v150);
					v152 = fla((fp as u64).wrapping_add(20992), 4);
					v237 = (fp as u64).wrapping_add(20992);
					zrow((fp as u64).wrapping_add(20992), &v142, 32);
					{ let v = splat(1779033703u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v155 = fla((fp as u64).wrapping_add(21120), 4);
					{ let v = splat(3144134277u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(21248), 4);
					{ let v = splat(1013904242u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v159 = fla((fp as u64).wrapping_add(21376), 4);
					{ let v = splat(2773480762u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v161 = fla((fp as u64).wrapping_add(21504), 4);
					{ let v = splat(1359893119u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v163 = fla((fp as u64).wrapping_add(21632), 4);
					{ let v = splat(2600822924u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v165 = fla((fp as u64).wrapping_add(21760), 4);
					{ let v = splat(528734635u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v167 = fla((fp as u64).wrapping_add(21888), 4);
					{ let v = splat(1541459225u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v171 = R([{ let r = 0usize; vshlq_u32(add_r(add_r(v151, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
					(v174, v175) = (v142, 0u32);
					'l15: loop {
						'b20: {
							v176 = any(&v174);
							if v176 {
								v183 = clt_r(splat(v175 as u32), v171);
								v184 = and_r(v174, v183);
								v185 = any(&v184);
								if v185 {
									i404c3e94e4640906(cx, fp.wrapping_add(23552), v184, v237, v147, v149, v151, v175);
									v189 = bic_r(v184, v141);
									v190 = any(&v189);
									if v190 {
										v193 = v175.wrapping_add(1u32);
										(v174, v175) = (v189, v193);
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
						v179 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v180 = i69bb0c54529c180e(cx, fp.wrapping_add(23552), v142, v67, v179);
						if v143 {
							v196 = 0u32;
							'l25: loop {
								'b29: {
									if v143 {
										v201 = 0u32;
										'l28: loop {
											v203 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v108));
											v204 = 4u32.wrapping_mul(v196);
											v206 = add_r(add_r(v203, splat(v204 as u32)), splat(v201 as u32));
											v208 = add64(splat64(v180 as u64), cat_w(v206, R([vdupq_n_u32(0); 1])));
											v210 = ((v196 as u64)).wrapping_mul(4u64);
											v239 = v210.wrapping_shl(5u64 as u32);
											v212 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20992).wrapping_add((v239 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
											v214 = 24u32.wrapping_sub(8u32.wrapping_mul(v201));
											{ let i = words1(v206); stj_u8(v142, and_r(R([{ let r = 0usize; vshlq_u32(v212.0[r], vdupq_n_s32(-(((v214 as u32) % 32) as i32))) }]), splat(0xff)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v143 {
												v221 = v201.wrapping_add(1u32);
												if v143 {
													if ((v221 < 4u32)) {
														v201 = v221;
														continue 'l28;
													} else {
														break 'b29;
													}
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										}
									} else {
										break 'b29;
									}
								}
								if v143 {
									v229 = v196.wrapping_add(1u32);
									if v143 {
										if ((v229 < 8u32)) {
											v196 = v229;
											continue 'l25;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i823873672f839e76(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i13e0beafb24f06f5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i823ede99e0479d3d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	v1 = k;
	v14 = fla((fp as u64).wrapping_add(2816), 8);
	zrob((fp as u64).wrapping_add(2816), &v1, 8);
	v16 = add64(a0, splat64(44u64 as u64));
	v17 = lda_u32(v16, v1);
	stj_u32(v1, v17, |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(2820), 8);
	v20 = add64(a0, splat64(48u64 as u64));
	v21 = lda_u32(v20, v1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
	v24 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v25 = ceq_r(v24, splat(4294967295u32 as u32));
	v26 = v25;
	v27 = bic_r(v1, v26);
	v29 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v27), R([vdupq_n_u32(0); 1]));
	v31 = orr_r(v25, v29);
	v32 = and_r(v1, v31);
	v33 = fla((fp as u64).wrapping_add(4096), 8);
	v34 = add64(splat64(a2 as u64), v33);
	cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v32, 8);
	v36 = bic_r(v1, v32);
	v37 = any(&v36);
	if v37 {
		'b5: {
			v39 = i18620385e8963c94(cx, fp.wrapping_add(4608), v36, a0, a1);
			v41 = ceq_r(v39, splat(4294967295u32 as u32));
			v42 = and_r(v36, v41);
			v43 = any(&v42);
			if v43 {
				v46 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				stj_u32(v42, v46, |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
				cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v42, 8);
				v49 = orr_r(v32, v42);
				v52 = v49;
				break 'b5;
			} else {
				v52 = v32;
				break 'b5;
			}
		}
		v53 = bic_r(v36, v52);
		v54 = any(&v53);
		if v54 {
			v56 = lda_u32(v16, v53);
			v57 = cat_w(v56, R([vdupq_n_u32(0); 1]));
			v58 = add64(a0, splat64(8u64 as u64));
			v59 = lda_u64(v58, v53);
			v60 = i4d7a9cd66337cffc(cx, fp.wrapping_add(6144), v53, v59, 0u32, v39, splat(4u32 as u32), 0u64);
			v64 = add64(v57, cat_w((lo::<1, 2>(v60)), R([vdupq_n_u32(0); 1])));
			v65 = lda_u64(v58, v53);
			v66 = i4d7a9cd66337cffc(cx, fp.wrapping_add(6144), v53, v65, 0u32, v39, splat(2u32 as u32), 0u64);
			v70 = add64(v64, cat_w((lo::<1, 2>(v66)), R([vdupq_n_u32(0); 1])));
			v71 = lda_u32(v20, v53);
			v74 = lt64(cat_w(v71, R([vdupq_n_u32(0); 1])), v64);
			v75 = and_r(v53, v74);
			v76 = lda_u32(v20, v75);
			v78 = bsl_w(v75, cat_w(v76, R([vdupq_n_u32(0); 1])), v64);
			v79 = lda_u32(v20, v53);
			v82 = lt64(cat_w(v79, R([vdupq_n_u32(0); 1])), v70);
			v83 = and_r(v53, v82);
			v84 = lda_u32(v20, v83);
			v86 = bsl_w(v83, cat_w(v84, R([vdupq_n_u32(0); 1])), v70);
			stj_u32(v53, (lo::<1, 2>(v78)), |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
			stj_u32(v53, (lo::<1, 2>(v86)), |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
			cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v53, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_gclaim`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82786be58d8eeb82(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: u32, a10: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	'b5: {
		v1 = k;
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a8), splat(3u32 as u32))));
		v32 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v29), 1);
		v35 = cne_r(R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
		v36 = and_r(v1, v35);
		v37 = bic_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			'b6: {
				v40 = (((v24 as u64)) as *const u32).read_unaligned();
				v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v40 as u32), a8), splat(0u32 as u32))));
				v47 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v37, v44), 1);
				v48 = i8e6c54258fbdf2b2(cx, fp.wrapping_add(10752), v37, a1, v47, a9);
				v49 = i549e902dd2ce1ede(cx, fp.wrapping_add(10752), v37, a1, v48);
				v50 = ceq_r(v49, R([vdupq_n_u32(0); 1]));
				v51 = v50;
				v52 = bic_r(v37, v51);
				v53 = any(&v52);
				if v53 {
					v58 = i3982732bd38ace44(cx, fp.wrapping_add(10752), v52, a1, a4, a6, a8, a9, a10);
					v59 = cne_r(v58, splat(4294967295u32 as u32));
					v61 = and_r(v59, cne_r(v58, splat(4294967294u32 as u32)));
					v63 = and_r(v61, cne_r(v58, splat(4294967293u32 as u32)));
					v67 = bsl_r(v52, ceq_r(and_r(v63, cne_r(v58, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1])), v50);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v50;
					break 'b6;
				}
			}
			v71 = v70;
			v72 = and_r(v37, v71);
			v73 = orr_r(v36, v72);
			v74 = bic_r(v37, v73);
			v75 = any(&v74);
			if v75 {
				v77 = i564e5f8161b50048(cx, fp.wrapping_add(10752), v74, a1, a4, a6, a8, a9, a10);
				v78 = ideb69b2c3d61b088(cx, fp.wrapping_add(10752), v74, a0, a1, a2, a3, a4, a5, a6, a7, a8, v48, v77, a9, a10);
				v79 = cne_r(v78, splat(4294967295u32 as u32));
				v80 = v79;
				v81 = and_r(v74, v80);
				v85 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v78), splat(0u32 as u32))));
				v88 = ldg_u32_o(base_on(&v81, 0u64.wrapping_add((a7 as u64))), ix_on(v81, v85), 1);
				v92 = and_r(v79, ceq_r(v88, add_r(a8, splat(1u32 as u32))));
				v93 = bic_r(v74, v92);
				v95 = bsl_r(v74, bsl_r(v93, splat(4294967295u32 as u32), v78), splat(4294967295u32 as u32));
				v56 = v95;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v56 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `hp_up_far`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i828472c1d785de17(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v80: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	(v12, v13, v14) = (v0, a2, v4);
	'l1: loop {
		v15 = any(&v12);
		if v15 {
			v19 = cgt_r(R([{ let r = 0usize; vshlq_u32(v13.0[r], vdupq_n_s32(-1)) }]), splat(0u32 as u32));
			v20 = and_r(v12, v19);
			v21 = any(&v20);
			if v21 {
				v28 = add_r(mul_r(splat(2u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(R([{ let r = 0usize; vshlq_u32(v13.0[r], vdupq_n_s32(-1)) }]), splat(1u32 as u32)).0[r], vdupq_n_s32(-1)) }])), splat(1u32 as u32));
				v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v20);
				v31 = lda_u32(a1, v20);
				v32 = mul_r(splat(8u32 as u32), v28);
				v36 = lda_u64(add64(a0, cat_w(add_r(v31, v32), R([vdupq_n_u32(0); 1]))), v20);
				v37 = lda_u32(a1, v20);
				v38 = mul_r(splat(8u32 as u32), v13);
				v42 = lda_u64(add64(a0, cat_w(add_r(v37, v38), R([vdupq_n_u32(0); 1]))), v20);
				v44 = ceq_r(v30, splat(3u32 as u32));
				v45 = bic_r(v20, v44);
				v47 = and_r(lt64s(v36, v42), splat(1));
				v53 = ceq_r(cne_r(bsl_r(v45, and_r(lt64s(v42, v36), splat(1)), v47), R([vdupq_n_u32(0); 1])), R([vdupq_n_u32(0); 1]));
				v54 = and_r(v20, v53);
				v55 = orr_r(v14, v54);
				v56 = bic_r(v20, v55);
				v57 = any(&v56);
				if v57 {
					v60 = lda_u32(a1, v56);
					v64 = lda_u64(add64(a0, cat_w(add_r(v60, v38), R([vdupq_n_u32(0); 1]))), v56);
					v65 = lda_u32(a1, v56);
					v68 = add64(a0, cat_w(add_r(v65, v38), R([vdupq_n_u32(0); 1])));
					v69 = lda_u32(a1, v56);
					v73 = lda_u64(add64(a0, cat_w(add_r(v69, v32), R([vdupq_n_u32(0); 1]))), v56);
					sta_u64(v68, v56, v73);
					v75 = lda_u32(a1, v56);
					sta_u64(add64(a0, cat_w(add_r(v75, v32), R([vdupq_n_u32(0); 1]))), v56, v64);
					v80 = bsl_r(v56, v28, v13);
					(v12, v13, v14) = (v56, v80, v55);
					continue 'l1;
				} else {
					(v12, v13, v14) = (v56, v13, v55);
					continue 'l1;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i829498b97a4cb524(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<2>;
	v1 = k;
	v4 = lo::<1, 2>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 2 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 4 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_k.0[0]) } else { vshuf_up4_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_v.0[0]) } else { vshuf_up4_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 8 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up8_first_u32(_k.0[0]) } else { vshuf_up8_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up8_first_u32(_v.0[0]) } else { vshuf_up8_u32(_v.0[r - 1], _v.0[r]) } }]), _v), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<1, 2>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 2 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 4 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_k.0[0]) } else { vshuf_up4_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_v.0[0]) } else { vshuf_up4_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 8 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up8_first_u32(_k.0[0]) } else { vshuf_up8_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up8_first_u32(_v.0[0]) } else { vshuf_up8_u32(_v.0[r - 1], _v.0[r]) } }]), _v), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 1])));
}

/// `consolidate_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82eadcd02682709d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `ch_aggregates_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i830543d91cb39b0d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v18: bool;
	let mut v19: u64;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v127: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v117: R<1>;
	let mut v119: u32;
	v2 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v19 = (((a0 as u64)) as *const u64).read_unaligned();
	v21 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v26 = (((v19.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v31 = (((v19.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v26)) as u64))) as u64)) as *const u32).read_unaligned();
	v35 = (((v19.wrapping_add(((v31.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v37, v38, v39, v40) = (v2, 1u32, splat(if v18 { u32::MAX } else { 0 }), v6);
	'l1: loop {
		'b4: {
			v41 = iab47533d776f3ab4(cx, fp.wrapping_add(3584), v37, v19, v21, a1, v38);
			if ((v41 == 4294967295u32)) {
				v44 = bsl_r(v37, splat(if false { u32::MAX } else { 0 }), v39);
				v45 = orr_r(v40, v37);
				(v49, v50) = (v45, v44);
				break 'b4;
			} else {
				v47 = any(&v37);
				if v47 {
					v54 = v41.wrapping_add(48u32);
					v58 = (((v19.wrapping_add(((v41.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v47 {
						if ((0u32 < v58)) {
							(v61, v62, v63, v64, v65) = (v37, splat(v54 as u32), v39, v40, 0u32);
							'l15: loop {
								'b20: {
									v66 = add_r(v62, splat(4u32 as u32));
									v69 = ld_u32(base_on(&v61, 0u64.wrapping_add((v19 as u64))), ix_on(v61, v66), 1);
									v70 = add_r(v62, splat(12u32 as u32));
									v73 = ld_u32(base_on(&v61, 0u64.wrapping_add((v19 as u64))), ix_on(v61, v70), 1);
									v75 = ceq_r(and_r(v73, splat(255u32 as u32)), splat(255u32 as u32));
									v78 = and_r(v75, ceq_r(and_r(v69, splat(2147483648u32 as u32)), splat(0u32 as u32)));
									v79 = v78;
									v80 = and_r(v61, v79);
									v81 = any(&v80);
									if v81 {
										'b21: {
											v88 = ceq_r(v69, splat(v35 as u32));
											v89 = v88;
											v90 = bic_r(v80, v89);
											v91 = any(&v90);
											if v91 {
												v111 = (words1(v69)[first(&v90) & 15] as u32);
												v112 = iee4f1b04313f30f0(cx, fp.wrapping_add(3584), v90, a0, v111, v35, true);
												v113 = bsl_r(v90, v112, v88);
												v116 = v113;
												break 'b21;
											} else {
												v116 = v88;
												break 'b21;
											}
										}
										v117 = bsl_r(v80, v116, v78);
										v94 = v117;
										break 'b20;
									} else {
										v94 = v78;
										break 'b20;
									}
								}
								v95 = v94;
								v96 = and_r(v61, v95);
								v97 = bsl_r(v96, splat(if true { u32::MAX } else { 0 }), v63);
								v98 = orr_r(v64, v96);
								v99 = bic_r(v61, v98);
								v100 = add_r(v62, splat(8u32 as u32));
								v103 = ld_u32(base_on(&v99, 0u64.wrapping_add((v19 as u64))), ix_on(v99, v100), 1);
								v108 = bsl_r(v99, add_r(v62, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v103)))), v62);
								v109 = any(&v99);
								if v109 {
									v119 = v65.wrapping_add(1u32);
									if v109 {
										if ((v119 < v58)) {
											(v61, v62, v63, v64, v65) = (v99, v108, v97, v98, v119);
											continue 'l15;
										} else {
											(v49, v50) = (v98, v97);
											break 'b4;
										}
									} else {
										(v49, v50) = (v98, v97);
										break 'b4;
									}
								} else {
									(v49, v50) = (v98, v97);
									break 'b4;
								}
							}
						} else {
							(v49, v50) = (v40, v39);
							break 'b4;
						}
					} else {
						(v49, v50) = (v40, v39);
						break 'b4;
					}
				} else {
					(v49, v50) = (v40, v39);
					break 'b4;
				}
			}
		}
		v51 = bic_r(v37, v49);
		v52 = any(&v51);
		if v52 {
			v127 = v38.wrapping_add(1u32);
			if v52 {
				(v37, v38, v39, v40) = (v51, v127, v50, v49);
				continue 'l1;
			} else {
				return v50;
			}
		} else {
			return v50;
		}
	}
}

/// `merge_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8340324d53a216ea(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i87a69682e8416ce0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i834136b6696a67e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v17: bool;
	let mut v15: bool;
	let mut v29: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	'b3: {
		v3 = k;
		v9 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v11 = i070be9d3a2d9b7f1(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		v12 = (v9 == 0u32);
		if v12 {
			v17 = v12;
			break 'b3;
		} else {
			v15 = (v9 >= 64u32);
			v17 = v15;
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v29 = v11;
			break 'b6;
		} else {
			v20 = v11;
			v21 = (v9 as u64);
			v22 = shl64(v20, (v21 as u32) % 64);
			v24 = i070be9d3a2d9b7f1(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v27 = orr_r(v22, v24);
			v29 = v27;
			break 'b6;
		}
	}
	return v29;
}

/// `wv_within`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i835011a9901a8c30(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: i64;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v131: u64;
	let mut v78: R<2>;
	let mut v132: u64;
	let mut v79: R<2>;
	let mut v133: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v134: u64;
	let mut v119: R<2>;
	let mut v135: u64;
	let mut v121: R<2>;
	let mut v122: R<2>;
	'b3: {
		v0 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v24 = cne_r(a5, splat(4294967295u32 as u32));
		v25 = v24;
		v26 = and_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add64(a0, splat64(200u64 as u64));
			v30 = fla((fp as u64).wrapping_add(12800), 56);
			cpy(at((fp as u64).wrapping_add(12800), iota(0), 56), l64(v29), &v26, 56);
			v32 = fla((fp as u64).wrapping_add(12852), 56);
			v33 = ld_u32(((fp as u64).wrapping_add(12852)) as *const u8, iota(0), 56);
			v34 = ceq_r(v33, splat(4u32 as u32));
			v35 = v34;
			v36 = and_r(v26, v35);
			v37 = fla((fp as u64).wrapping_add(12844), 56);
			v38 = ld_u32(((fp as u64).wrapping_add(12844)) as *const u8, iota(0), 56);
			v41 = bsl_r(v26, and_r(v34, ceq_r(v38, splat(1u32 as u32))), v24);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v24;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = and_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			v50 = lda_u64(add64(a0, splat64(184u64 as u64)), v46);
			v57 = lda_u32_o(add64(v50, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a4), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v46);
			v58 = sub_r(v57, splat(1u32 as u32));
			v59 = (9223372036854775808u64 as i64);
			v61 = lda_u32(add64(a0, splat64(248u64 as u64)), v46);
			v62 = cat_w(v61, R([vdupq_n_u32(0); 1]));
			sta_u32(add64(a2, splat64(360u64 as u64)), v46, v58);
			sta_u64(add64(a2, splat64(368u64 as u64)), v46, splat64(v59 as u64));
			sta_u64(add64(a2, splat64(376u64 as u64)), v46, v62);
			v71 = v46;
			break 'b6;
		} else {
			v71 = v8;
			break 'b6;
		}
	}
	v72 = bic_r(v0, v71);
	v73 = any(&v72);
	if v73 {
		v75 = add64(a0, splat64(176u64 as u64));
		v76 = lda_u64(v75, v72);
		v77 = fla((fp as u64).wrapping_add(10752), 4);
		v131 = (fp as u64).wrapping_add(10752);
		v78 = fla((fp as u64).wrapping_add(11008), 4);
		v132 = (fp as u64).wrapping_add(11008);
		v79 = fla((fp as u64).wrapping_add(11264), 4);
		v133 = (fp as u64).wrapping_add(11264);
		v80 = iceaf0f1dad5e3dec(cx, fp.wrapping_add(12800), v72, v76, a3, v131, v132, v133);
		v82 = ceq_r(v80, R([vdupq_n_u32(0); 1]));
		v83 = and_r(v72, v82);
		v84 = orr_r(v71, v83);
		v85 = bic_r(v72, v84);
		v86 = any(&v85);
		if v86 {
			v90 = lda_u64(add64(a0, splat64(184u64 as u64)), v85);
			v91 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v92 = i3130ba343f345636(cx, fp.wrapping_add(12800), v85, v90, a4, v91);
			v94 = ceq_r(v92, splat(4294967295u32 as u32));
			v95 = and_r(v85, v94);
			v96 = orr_r(v84, v95);
			v97 = bic_r(v85, v96);
			v98 = any(&v97);
			if v98 {
				v101 = lda_u64(v75, v97);
				v102 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v106 = lda_u32_o(add64(v101, cat_w(add_r(v102, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v97);
				v107 = and_r(v106, splat(255u32 as u32));
				v108 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v109 = ceq_r(v108, splat(0u32 as u32));
				v110 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v111 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v117 = i58319dbf3d08b281(cx, fp.wrapping_add(12800), v97, a0, a1, add_r(v110, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), sub_r(splat(1u32 as u32), v111))))));
				v118 = fla((fp as u64).wrapping_add(11776), 4);
				v134 = (fp as u64).wrapping_add(11776);
				v119 = fla((fp as u64).wrapping_add(12032), 4);
				v135 = (fp as u64).wrapping_add(12032);
				i253e6d1a41b213be(cx, fp.wrapping_add(12800), v97, v107, v109, v117, v134, v135);
				v121 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
				v122 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
				sta_u32(add64(a2, splat64(360u64 as u64)), v97, v92);
				sta_u64(add64(a2, splat64(368u64 as u64)), v97, v121);
				sta_u64(add64(a2, splat64(376u64 as u64)), v97, v122);
				return ;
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

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i836c76f5f770c44d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i69bb0c54529c180e(cx, fp.wrapping_add(9216), v4, a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

/// `wv_held_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i838599ebd2eb5ce8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v13 = ceq_r(a4, splat(4294967295u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla((fp as u64).wrapping_add(6656), 384);
			v20 = (((a1.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v22 = 384u32.wrapping_add(16u32.wrapping_mul(v20));
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v24) as u32), a2));
			v28 = fla((fp as u64).wrapping_add(18944), 384);
			v29 = (fp as u64).wrapping_add(18944);
			v30 = (fp as u64).wrapping_add(63488);
			i210168de39efe484(cx, fp.wrapping_add(31744), v15, a0, a4, a1, v27, a3, v29.wrapping_sub(v30));
			cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18944), &v15, 384);
			v34 = id8de6f534f9a2dfd(cx, fp.wrapping_add(31744), v15, v18);
			v35 = bsl_r(v15, v34, splat(4294967295u32 as u32));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v38;
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8394d602ce7bd8b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64) {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	'b3: {
		v2 = k;
		v10 = 0u32;
		v30 = add64(a0, splat64(68u64 as u64));
		v31 = lda_u32(v30, v2);
		v33 = clt_r(a1, v31);
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = lda_u32(v30, v34);
			v39 = lda_u32(add64(a0, splat64(80u64 as u64)), v34);
			v42 = clt_r(a1, add_r(v37, v39));
			v43 = bic_r(v34, v42);
			v45 = bsl_r(v34, bsl_r(v43, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v48 = v45;
			break 'b3;
		} else {
			v48 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v49 = lda_u32(v30, v2);
		v51 = clt_r(a1, v49);
		v52 = bic_r(v2, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u32(v30, v52);
			v56 = add64(a0, splat64(80u64 as u64));
			v57 = lda_u32(v56, v52);
			v60 = clt_r(a1, add_r(v55, v57));
			v61 = and_r(v52, v60);
			v62 = bic_r(v52, v60);
			v63 = lda_u32(v30, v61);
			v64 = sub_r(a1, v63);
			v65 = lda_u32(v30, v62);
			v66 = sub_r(a1, v65);
			v67 = lda_u32(v56, v62);
			v70 = bsl_r(v52, bsl_r(v62, sub_r(v66, v67), v64), splat(0u32 as u32));
			v73 = v70;
			break 'b6;
		} else {
			v73 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v74 = add64(a0, splat64(72u64 as u64));
		v75 = lda_u32(v74, v2);
		v77 = ceq_r(v75, splat(2u32 as u32));
		v78 = bic_r(v2, v77);
		v80 = bsl_r(v78, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]));
		v81 = lda_u32(v74, v2);
		v83 = ceq_r(v81, splat(2u32 as u32));
		v84 = and_r(v2, v83);
		v85 = bic_r(v2, v83);
		v86 = any(&v84);
		if v86 {
			v89 = lda_u32(add64(a0, splat64(64u64 as u64)), v84);
			v90 = sub_r(v89, v80);
			v92 = clt_r(splat(4096u32 as u32), v90);
			v93 = bic_r(v84, v92);
			v94 = bsl_r(v93, v90, splat(4096u32 as u32));
			v97 = v94;
			break 'b9;
		} else {
			v97 = splat(v10 as u32);
			break 'b9;
		}
	}
	v99 = lda_u32(add64(a0, splat64(64u64 as u64)), v85);
	v100 = bsl_r(v85, v99, v97);
	v101 = R([{ let r = 0usize; vshlq_u32(v80.0[r], vdupq_n_s32(-7)) }]);
	v103 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v105 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	v111 = add_r(v103, mul_r(add_r(mul_r(add_r(mul_r(a1, v105), v101), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v112 = fla((fp as u64).wrapping_add(5120), 32);
	v113 = add64(splat64(a4 as u64), v112);
	stj_u32(v2, v48, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v73, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v80, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v100, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v111, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83a292beaaff28fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v21: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v55: u32;
	let mut v59: u64;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v73: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v69: bool;
	let mut v87: u32;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v167: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v172: u32;
	let mut v176: u32;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v246: R<1>;
	let mut v249: u64;
	let mut v256: u64;
	let mut v254: u64;
	let mut v258: R<2>;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = 0u64;
		v31 = 4u32.wrapping_mul(a3);
		v37 = (((a1.wrapping_add((((44u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add((((60u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v44 = R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]);
		v45 = mul_r(v44, splat(4u32 as u32));
		v46 = iba6df9ddec41cb6e(cx, fp.wrapping_add(10240), v6, a0, v43, v45, 4u32);
		v47 = lo::<1, 2>(v46);
		v49 = iba6df9ddec41cb6e(cx, fp.wrapping_add(10240), v6, a0, v43, add_r(v45, splat(4u32 as u32)), 4u32);
		v50 = lo::<1, 2>(v49);
		v55 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v55 != 0u32)) {
			v59 = ((v37 as u64)).wrapping_add(8u64);
			if ((v59 > ((v55 as u64)))) {
				(v64, v65, v66, v67, v68) = (v13, 0u64, v6, v47, v50);
				break 'b5;
			} else {
				v73 = v55.wrapping_sub(v37).wrapping_sub(8u32);
				v75 = clt_r(v50, splat(v73 as u32));
				v76 = bic_r(v6, v75);
				v77 = bsl_r(v76, splat(v73 as u32), v50);
				v79 = clt_r(v47, v77);
				v80 = bic_r(v6, v79);
				v81 = bsl_r(v80, v77, v47);
				(v64, v65, v66, v67, v68) = (v6, v23, v13, v81, v77);
				break 'b5;
			}
		} else {
			(v64, v65, v66, v67, v68) = (v6, v23, v13, v47, v50);
			break 'b5;
		}
	}
	'b10: {
		v69 = any(&v64);
		if v69 {
			'b11: {
				v87 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v90 = (((v87 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v92 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v94 = lt64(v92, splat64(v90 as u64));
				v95 = and_r(v64, v94);
				v96 = bic_r(v64, v94);
				v97 = any(&v95);
				if v97 {
					v102 = sub64(splat64(v90 as u64), v92);
					v104 = lt64(splat64(4u64 as u64), v102);
					v105 = bic_r(v95, v104);
					v107 = lo::<1, 2>(bsl_w(v105, v102, splat64(4u64 as u64)));
					v110 = v107;
					break 'b11;
				} else {
					v110 = splat(v21 as u32);
					break 'b11;
				}
			}
			v111 = bsl_r(v96, splat(0u32 as u32), v110);
			v113 = ceq_r(v111, splat(0u32 as u32));
			v114 = and_r(v64, v113);
			v115 = bsl_w(v114, splat64(0u64 as u64), splat64(v65 as u64));
			v116 = orr_r(v66, v114);
			v117 = bic_r(v64, v116);
			v118 = any(&v117);
			if v118 {
				'b16: {
					v120 = cat_w(v67, R([vdupq_n_u32(0); 1]));
					v121 = cat_w(v68, R([vdupq_n_u32(0); 1]));
					v123 = and_r(R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
					v125 = ceq_r(v123, splat(0u32 as u32));
					v126 = bic_r(v117, v125);
					v127 = any(&v126);
					if v127 {
						v133 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v123, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))));
						v135 = lt64(v133, v121);
						v136 = bic_r(v126, v135);
						v139 = iba6df9ddec41cb6e(cx, fp.wrapping_add(10240), v126, a0, v37, (lo::<1, 2>(bsl_w(v136, v121, v133))), 2u32);
						v141 = bsl_r(v126, (lo::<1, 2>(v139)), splat(0u32 as u32));
						v144 = v141;
						break 'b16;
					} else {
						v144 = splat(0u32 as u32);
						break 'b16;
					}
				}
				v147 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v123, R([vdupq_n_u32(0); 1]))));
				v149 = lt64(v147, v121);
				v150 = bic_r(v117, v149);
				v153 = iba6df9ddec41cb6e(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<1, 2>(bsl_w(v150, v121, v147))), 2u32);
				v154 = lo::<1, 2>(v153);
				v157 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v111, R([vdupq_n_u32(0); 1]))));
				v160 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
				(v162, v163, v164) = (v117, v144, v144);
				'l17: loop {
					'b22: {
						v165 = any(&v162);
						if v165 {
							v203 = clt_r(v163, v154);
							v204 = and_r(v162, v203);
							v205 = any(&v204);
							if v205 {
								v209 = add64(v157, cat_w(v163, R([vdupq_n_u32(0); 1])));
								v211 = lt64(v209, v121);
								v212 = bic_r(v204, v211);
								v215 = iba6df9ddec41cb6e(cx, fp.wrapping_add(10240), v204, a0, v37, (lo::<1, 2>(bsl_w(v212, v121, v209))), 8u32);
								v216 = orr_r(v215, splat64(9259542123273814144u64 as u64));
								v219 = sub64(v216, and_r(v160, splat64(((!9259542123273814144u64)) as u64)));
								v221 = and_r(mvn_r(v215), v160);
								v223 = mvn_r(eor_r(v215, v160));
								v227 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v221, and_r(v223, mvn_r(v219))));
								v228 = sub_r(v154, v163);
								v230 = cge_r(v228, splat(8u32 as u32));
								v231 = bic_r(v204, v230);
								v237 = bsl_w(v231, and_r(v227, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v228), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v227);
								v238 = { let w0 = l64(v237); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
								v241 = bsl_r(v204, add_r(v164, (lo::<1, 2>(v238))), v164);
								v242 = bic_r(v204, v116);
								v243 = any(&v242);
								if v243 {
									v246 = add_r(v163, splat(8u32 as u32));
									(v162, v163, v164) = (v242, v246, v241);
									continue 'l17;
								} else {
									v167 = v241;
									break 'b22;
								}
							} else {
								v167 = v164;
								break 'b22;
							}
						} else {
							v167 = v164;
							break 'b22;
						}
					}
					'b27: {
						v172 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v176 = (v172.wrapping_shr(((v31.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
						v180 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v111, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))));
						v182 = lt64(v180, v121);
						v183 = bic_r(v117, v182);
						v186 = iba6df9ddec41cb6e(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<1, 2>(bsl_w(v183, v121, v180))), 2u32);
						v189 = add64(v157, cat_w((lo::<1, 2>(v186)), R([vdupq_n_u32(0); 1])));
						v190 = cat_w(v167, R([vdupq_n_u32(0); 1]));
						v193 = add64(v189, mul64(v190, splat64(((v176 as u64)) as u64)));
						v195 = lt64(v193, v121);
						v196 = bic_r(v117, v195);
						v199 = iba6df9ddec41cb6e(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<1, 2>(bsl_w(v196, v121, v193))), 8u32);
						if ((v176 >= 8u32)) {
							v249 = (!0u64);
							v256 = v249;
							break 'b27;
						} else {
							v254 = 1u64.wrapping_shl(((v176.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
							v256 = v254;
							break 'b27;
						}
					}
					v258 = bsl_w(v117, and_r(v199, splat64(v256 as u64)), v115);
					v100 = v258;
					break 'b10;
				}
			} else {
				v100 = v115;
				break 'b10;
			}
		} else {
			v100 = splat64(v65 as u64);
			break 'b10;
		}
	}
	return v100;
}


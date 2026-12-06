//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7d5b04c1316b6d45(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v138: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v156: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v170: u32;
	let mut v196: u32;
	let mut v191: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v209: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u64;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: u32;
	let mut v241: u32;
	let mut v223: u32;
	let mut v249: u32;
	let mut v244: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v271: u64;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v290: u32;
	let mut v294: u32;
	let mut v276: u32;
	let mut v302: u32;
	let mut v297: u32;
	let mut v304: u32;
	let mut v305: u64;
	let mut v306: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v315: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v324: u64;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v341: u32;
	let mut v343: u32;
	let mut v347: u32;
	let mut v329: u32;
	let mut v355: u32;
	let mut v350: u32;
	let mut v357: u32;
	let mut v358: u64;
	let mut v359: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v368: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v377: u64;
	let mut v390: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v394: u32;
	let mut v396: u32;
	let mut v400: u32;
	let mut v382: u32;
	let mut v408: u32;
	let mut v403: u32;
	let mut v410: u32;
	let mut v411: u64;
	let mut v412: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v417: u64;
	let mut v421: u32;
	let mut v424: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v430: u64;
	let mut v443: u64;
	let mut v444: u32;
	let mut v445: u64;
	let mut v447: u32;
	let mut v449: u32;
	let mut v453: u32;
	let mut v435: u32;
	let mut v461: u32;
	let mut v456: u32;
	let mut v463: u32;
	let mut v464: u64;
	let mut v465: u32;
	let mut v468: u64;
	let mut v469: u32;
	let mut v470: u64;
	let mut v474: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v483: u64;
	let mut v496: u64;
	let mut v497: u32;
	let mut v498: u64;
	let mut v500: u32;
	let mut v502: u32;
	let mut v506: u32;
	let mut v488: u32;
	let mut v509: u32;
	let mut v511: u32;
	let mut v512: u64;
	let mut v513: u32;
	let mut v516: u64;
	let mut v517: u32;
	let mut v518: u64;
	let mut v522: u32;
	let mut v525: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v531: u64;
	let mut v536: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20992), v10);
	v67 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = (((v65.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v72 = ia215259217eebe44(cx, fp.wrapping_add(20992), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i6506bd37c82c5674(cx, fp.wrapping_add(20992), v10, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v62) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				'b14: {
					v118 = v83.wrapping_add(16u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v119.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v125 = v80.wrapping_add(0u64);
							v126 = (((v125 as u64)) as *const u32).read_unaligned();
							v127 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v126);
							v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v131 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v135 = v129.wrapping_add(128u32.wrapping_mul(v131.wrapping_mul(8u32).wrapping_add(0u32)));
							if v116 {
								v143 = 0u32;
								'l15: loop {
									v145 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v146 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v145);
									v147 = 4u32.wrapping_mul(v143);
									v150 = v146.wrapping_add(((344u32.wrapping_add(v147) as u64)));
									v151 = (((v125 as u64)) as *const u32).read_unaligned();
									v152 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v151);
									v156 = (((v152.wrapping_add(((v135.wrapping_add(v147) as u64))) as u64)) as *const u32).read_unaligned();
									(((v150 as u64)) as *mut u32).write_unaligned(v156);
									if v116 {
										v170 = v143.wrapping_add(1u32);
										if v116 {
											if ((v170 < 32u32)) {
												v143 = v170;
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
						v159 = v80.wrapping_add(8u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v160);
						v162 = (((v159 as u64)) as *const u32).read_unaligned();
						v163 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v115, v71, v162);
						v165 = (((v163.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v115, v161, v165);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v138 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v138.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v178 = v80.wrapping_add(0u64);
							v179 = (((v178 as u64)) as *const u32).read_unaligned();
							v180 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v179);
							v182 = (((v180.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v184 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v188 = v182.wrapping_add(128u32.wrapping_mul(v184.wrapping_mul(8u32).wrapping_add(1u32)));
							if v116 {
								v196 = 0u32;
								'l26: loop {
									v198 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v199 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v198);
									v200 = 4u32.wrapping_mul(v196);
									v203 = v199.wrapping_add(((344u32.wrapping_add(v200) as u64)));
									v204 = (((v178 as u64)) as *const u32).read_unaligned();
									v205 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v204);
									v209 = (((v205.wrapping_add(((v188.wrapping_add(v200) as u64))) as u64)) as *const u32).read_unaligned();
									(((v203 as u64)) as *mut u32).write_unaligned(v209);
									if v116 {
										v223 = v196.wrapping_add(1u32);
										if v116 {
											if ((v223 < 32u32)) {
												v196 = v223;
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
						v212 = v80.wrapping_add(12u64);
						v213 = (((v212 as u64)) as *const u32).read_unaligned();
						v214 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v213);
						v215 = (((v212 as u64)) as *const u32).read_unaligned();
						v216 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v115, v71, v215);
						v218 = (((v216.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v115, v214, v218);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v191 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v191.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v231 = v80.wrapping_add(0u64);
							v232 = (((v231 as u64)) as *const u32).read_unaligned();
							v233 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v232);
							v235 = (((v233.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v237 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v241 = v235.wrapping_add(128u32.wrapping_mul(v237.wrapping_mul(8u32).wrapping_add(2u32)));
							if v116 {
								v249 = 0u32;
								'l39: loop {
									v251 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v252 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v251);
									v253 = 4u32.wrapping_mul(v249);
									v256 = v252.wrapping_add(((344u32.wrapping_add(v253) as u64)));
									v257 = (((v231 as u64)) as *const u32).read_unaligned();
									v258 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v257);
									v262 = (((v258.wrapping_add(((v241.wrapping_add(v253) as u64))) as u64)) as *const u32).read_unaligned();
									(((v256 as u64)) as *mut u32).write_unaligned(v262);
									if v116 {
										v276 = v249.wrapping_add(1u32);
										if v116 {
											if ((v276 < 32u32)) {
												v249 = v276;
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
						v265 = v80.wrapping_add(16u64);
						v266 = (((v265 as u64)) as *const u32).read_unaligned();
						v267 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v266);
						v268 = (((v265 as u64)) as *const u32).read_unaligned();
						v269 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v115, v71, v268);
						v271 = (((v269.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v115, v267, v271);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v244 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v244.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v284 = v80.wrapping_add(0u64);
							v285 = (((v284 as u64)) as *const u32).read_unaligned();
							v286 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v285);
							v288 = (((v286.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v290 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v294 = v288.wrapping_add(128u32.wrapping_mul(v290.wrapping_mul(8u32).wrapping_add(3u32)));
							if v116 {
								v302 = 0u32;
								'l52: loop {
									v304 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v305 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v304);
									v306 = 4u32.wrapping_mul(v302);
									v309 = v305.wrapping_add(((344u32.wrapping_add(v306) as u64)));
									v310 = (((v284 as u64)) as *const u32).read_unaligned();
									v311 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v310);
									v315 = (((v311.wrapping_add(((v294.wrapping_add(v306) as u64))) as u64)) as *const u32).read_unaligned();
									(((v309 as u64)) as *mut u32).write_unaligned(v315);
									if v116 {
										v329 = v302.wrapping_add(1u32);
										if v116 {
											if ((v329 < 32u32)) {
												v302 = v329;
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
						v318 = v80.wrapping_add(20u64);
						v319 = (((v318 as u64)) as *const u32).read_unaligned();
						v320 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v319);
						v321 = (((v318 as u64)) as *const u32).read_unaligned();
						v322 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v115, v71, v321);
						v324 = (((v322.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v115, v320, v324);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v297 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v297.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v337 = v80.wrapping_add(0u64);
							v338 = (((v337 as u64)) as *const u32).read_unaligned();
							v339 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v338);
							v341 = (((v339.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v343 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v347 = v341.wrapping_add(128u32.wrapping_mul(v343.wrapping_mul(8u32).wrapping_add(4u32)));
							if v116 {
								v355 = 0u32;
								'l65: loop {
									v357 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v358 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v357);
									v359 = 4u32.wrapping_mul(v355);
									v362 = v358.wrapping_add(((344u32.wrapping_add(v359) as u64)));
									v363 = (((v337 as u64)) as *const u32).read_unaligned();
									v364 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v363);
									v368 = (((v364.wrapping_add(((v347.wrapping_add(v359) as u64))) as u64)) as *const u32).read_unaligned();
									(((v362 as u64)) as *mut u32).write_unaligned(v368);
									if v116 {
										v382 = v355.wrapping_add(1u32);
										if v116 {
											if ((v382 < 32u32)) {
												v355 = v382;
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
						v371 = v80.wrapping_add(24u64);
						v372 = (((v371 as u64)) as *const u32).read_unaligned();
						v373 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v372);
						v374 = (((v371 as u64)) as *const u32).read_unaligned();
						v375 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v115, v71, v374);
						v377 = (((v375.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v115, v373, v377);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v350 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v350.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v390 = v80.wrapping_add(0u64);
							v391 = (((v390 as u64)) as *const u32).read_unaligned();
							v392 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v391);
							v394 = (((v392.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v396 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v400 = v394.wrapping_add(128u32.wrapping_mul(v396.wrapping_mul(8u32).wrapping_add(5u32)));
							if v116 {
								v408 = 0u32;
								'l78: loop {
									v410 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v411 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v410);
									v412 = 4u32.wrapping_mul(v408);
									v415 = v411.wrapping_add(((344u32.wrapping_add(v412) as u64)));
									v416 = (((v390 as u64)) as *const u32).read_unaligned();
									v417 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v416);
									v421 = (((v417.wrapping_add(((v400.wrapping_add(v412) as u64))) as u64)) as *const u32).read_unaligned();
									(((v415 as u64)) as *mut u32).write_unaligned(v421);
									if v116 {
										v435 = v408.wrapping_add(1u32);
										if v116 {
											if ((v435 < 32u32)) {
												v408 = v435;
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
						v424 = v80.wrapping_add(28u64);
						v425 = (((v424 as u64)) as *const u32).read_unaligned();
						v426 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v425);
						v427 = (((v424 as u64)) as *const u32).read_unaligned();
						v428 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v115, v71, v427);
						v430 = (((v428.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v115, v426, v430);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v403 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v403.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v443 = v80.wrapping_add(0u64);
							v444 = (((v443 as u64)) as *const u32).read_unaligned();
							v445 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v444);
							v447 = (((v445.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v449 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v453 = v447.wrapping_add(128u32.wrapping_mul(v449.wrapping_mul(8u32).wrapping_add(6u32)));
							if v116 {
								v461 = 0u32;
								'l91: loop {
									v463 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v464 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v463);
									v465 = 4u32.wrapping_mul(v461);
									v468 = v464.wrapping_add(((344u32.wrapping_add(v465) as u64)));
									v469 = (((v443 as u64)) as *const u32).read_unaligned();
									v470 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v469);
									v474 = (((v470.wrapping_add(((v453.wrapping_add(v465) as u64))) as u64)) as *const u32).read_unaligned();
									(((v468 as u64)) as *mut u32).write_unaligned(v474);
									if v116 {
										v488 = v461.wrapping_add(1u32);
										if v116 {
											if ((v488 < 32u32)) {
												v461 = v488;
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
						v477 = v80.wrapping_add(32u64);
						v478 = (((v477 as u64)) as *const u32).read_unaligned();
						v479 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v478);
						v480 = (((v477 as u64)) as *const u32).read_unaligned();
						v481 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v115, v71, v480);
						v483 = (((v481.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v115, v479, v483);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v456 = (((v118 as u64)) as *const u32).read_unaligned();
				if ((((v456.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v496 = v80.wrapping_add(0u64);
						v497 = (((v496 as u64)) as *const u32).read_unaligned();
						v498 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v497);
						v500 = (((v498.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v502 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v506 = v500.wrapping_add(128u32.wrapping_mul(v502.wrapping_mul(8u32).wrapping_add(7u32)));
						if v116 {
							v509 = 0u32;
							'l103: loop {
								v511 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v512 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v511);
								v513 = 4u32.wrapping_mul(v509);
								v516 = v512.wrapping_add(((344u32.wrapping_add(v513) as u64)));
								v517 = (((v496 as u64)) as *const u32).read_unaligned();
								v518 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v517);
								v522 = (((v518.wrapping_add(((v506.wrapping_add(v513) as u64))) as u64)) as *const u32).read_unaligned();
								(((v516 as u64)) as *mut u32).write_unaligned(v522);
								if v116 {
									v536 = v509.wrapping_add(1u32);
									if v116 {
										if ((v536 < 32u32)) {
											v509 = v536;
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
					v525 = v80.wrapping_add(36u64);
					v526 = (((v525 as u64)) as *const u32).read_unaligned();
					v527 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v115, v64, v526);
					v528 = (((v525 as u64)) as *const u32).read_unaligned();
					v529 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v115, v71, v528);
					v531 = (((v529.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v115, v527, v531);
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

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7d5f1a6f85c5410c(cx: Cx) {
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i04ef2b744529ba83(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7d7671cb2d138a36(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v26: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v53: u32;
	v1 = k;
	v19 = eor_r(splat(2654435769u32 as u32), a9);
	(v21, v22, v23) = (v1, 0u32, v19);
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v30 = add_r(a8, splat(8u32 as u32));
				v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v30), 1);
				v35 = clt_r(splat(v22 as u32), v33);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v40 = i919f90b4b161d25f(cx, fp.wrapping_add(10752), v36, a0, a1, a2, a3, a4, a5, a6, a7, a8, v22);
					v41 = v40;
					v45 = bsl_r(v36, mul_r(eor_r(v23, (lo::<2, 4>(v41))), splat(2246822519u32 as u32)), v23);
					v50 = bsl_r(v36, mul_r(eor_r(v45, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v23);
					if v37 {
						v53 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v36, v53, v50);
						continue 'l1;
					} else {
						v26 = v50;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		return eor_r(v26, R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7d9a33404e20d983(cx: Cx) {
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i5064ea9a26f7067c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7e09e5631e3227f8(cx: Cx) {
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i6e626942abec339d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `po_price`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7e1a5bbcec1e50de(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v4: R<2>;
	let mut v15: R<2>;
	let mut v20: u64;
	let mut v27: R<4>;
	let mut v339: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v333: u64;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v334: u64;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<4>;
	let mut v335: u64;
	let mut v120: R<4>;
	let mut v336: u64;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v337: u64;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v212: R<2>;
	let mut v215: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v343: u64;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v250: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v344: u64;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v273: R<4>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<4>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v318: R<4>;
	let mut v319: R<4>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	'b3: {
		v4 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v20 = 0u64;
		v27 = fla((fp as u64).wrapping_add(11520), 4);
		v339 = (fp as u64).wrapping_add(11520);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v29 = fla((fp as u64).wrapping_add(11776), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v31 = fla((fp as u64).wrapping_add(12032), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v33 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v35 = fla((fp as u64).wrapping_add(12544), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v37 = fla((fp as u64).wrapping_add(12800), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v39 = fla((fp as u64).wrapping_add(12928), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v41 = i0d75f11e768889b3(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v42 = fla((fp as u64).wrapping_add(13312), 4);
		v333 = (fp as u64).wrapping_add(13312);
		v43 = i5b0bf1da3e668983(cx, fp.wrapping_add(19456), v4, a0, a1, a2, a3, v333);
		v44 = fla((fp as u64).wrapping_add(14080), 4);
		v334 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v46 = if2abe1f685da6a7b(cx, fp.wrapping_add(19456), v4, a0, a1, a2, a3, v334);
		v47 = add64(a1, splat64(16u64 as u64));
		v48 = lda_u64(v47, v4);
		v49 = add64(a1, splat64(56u64 as u64));
		v50 = lda_u32(v49, v4);
		v51 = add_r(v50, splat(1448u32 as u32));
		v52 = mul_r(splat(4u32 as u32), a2);
		v56 = lda_u32_o(add64(v48, cat_w(add_r(v51, v52), R([vdupq_n_u32(0); 2]))), v4);
		v57 = ceq_r(v56, v43);
		v58 = lda_u64(v47, v4);
		v59 = lda_u32(v49, v4);
		v64 = lda_u32_o(add64(v58, cat_w(add_r(add_r(v59, splat(1448u32 as u32)), v52), R([vdupq_n_u32(0); 2]))), v4);
		v66 = cne_r(v46, splat(4294967295u32 as u32));
		v67 = bic_r(v4, v66);
		v70 = ceq_r(v64, orr_r(v43, bsl_r(v67, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v71 = lda_u64(v47, v4);
		v72 = lda_u32(v49, v4);
		v73 = add_r(v72, splat(936u32 as u32));
		v78 = lda_u64_o(add64(v71, cat_w(add_r(v73, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v4);
		v79 = i99271fd5d604d451(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v80 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
		v81 = v80;
		v82 = and_r(v4, v81);
		v83 = any(&v82);
		if v83 {
			v85 = lda_u64(a1, v82);
			v86 = i6b406b661e3d6b5c(cx, fp.wrapping_add(19456), v82, a0, a1, a2);
			v87 = i2aec31032e4a43b1(cx, fp.wrapping_add(19456), v82, v85, v86);
			v88 = bsl_r(v82, v87, v80);
			v91 = v88;
			break 'b3;
		} else {
			v91 = v80;
			break 'b3;
		}
	}
	'b6: {
		v92 = v91;
		v93 = and_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v97 = v57;
			v98 = and_r(v93, v97);
			v99 = bic_r(v93, v97);
			v101 = lt64(v78, splat64(65536u64 as u64));
			v102 = bic_r(v98, v101);
			{ let v: R<4> = bsl_w(v99, splat64(65536u64 as u64), bsl_w(v102, splat64(65536u64 as u64), v78)); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v99, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v109 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			{ let v: R<4> = v109; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v93, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v111 = fla((fp as u64).wrapping_add(17920), 4);
			cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v93, 48);
			v115 = v93;
			break 'b6;
		} else {
			v115 = v15;
			break 'b6;
		}
	}
	v116 = bic_r(v4, v115);
	v117 = any(&v116);
	if v117 {
		'b11: {
			v119 = fla((fp as u64).wrapping_add(15360), 4);
			v335 = (fp as u64).wrapping_add(15360);
			v120 = fla((fp as u64).wrapping_add(15616), 4);
			v336 = (fp as u64).wrapping_add(15616);
			v121 = ie84e52c8c192ae62(cx, fp.wrapping_add(19456), v116, a0, a1, a2, v335, v336);
			v122 = ceq_r(v121, splat(4294967295u32 as u32));
			v123 = v122;
			v124 = and_r(v116, v123);
			v125 = any(&v124);
			if v125 {
				v128 = lda_u64(a1, v124);
				v129 = i4f3521e43f353b94(cx, fp.wrapping_add(19456), v124, a0, a1, a2);
				v130 = i0d75f11e768889b3(cx, fp.wrapping_add(19456), v124, a0, a1, a2);
				v131 = i6608ffbe68efb8e6(cx, fp.wrapping_add(19456), v124, v128, v129, v130);
				v133 = bsl_r(v124, cne_r(v131, splat(4294967295u32 as u32)), v122);
				v136 = v133;
				break 'b11;
			} else {
				v136 = v122;
				break 'b11;
			}
		}
		v137 = v136;
		v138 = and_r(v116, v137);
		v139 = fla((fp as u64).wrapping_add(17920), 4);
		cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v138, 48);
		v141 = orr_r(v115, v138);
		v142 = bic_r(v116, v141);
		v143 = any(&v142);
		if v143 {
			'b16: {
				v145 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r))));
				v147 = cne_r(v145, splat(4294967295u32 as u32));
				v148 = and_r(v142, v147);
				v149 = bic_r(v142, v147);
				v150 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r))));
				v151 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
				v152 = bsl_r(v149, v151, v150);
				v153 = fla((fp as u64).wrapping_add(13568), 4);
				v337 = (fp as u64).wrapping_add(13568);
				v154 = i4c90cef3ae5853dc(cx, fp.wrapping_add(19456), v142, v41, v43, v337);
				{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v142, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v156 = i24c7728a0fa21108(cx, fp.wrapping_add(19456), v142, a0, v152, splat64(0u64 as u64), splat(0u32 as u32));
				{ let v: R<4> = v156; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v142, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v142, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v158 = and_r(v142, v66);
				v159 = bic_r(v142, v66);
				v160 = any(&v158);
				if v160 {
					v163 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
					v164 = cat_w(v163, R([vdupq_n_u32(0); 2]));
					v165 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r))));
					v169 = orr_r(v154, shlv64(v164, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v165), R([vdupq_n_u32(0); 2]))), splat(63))));
					v170 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r))));
					v171 = add_r(v170, splat(1u32 as u32));
					v172 = add64(v27, splat64(1024u64 as u64));
					v173 = iafea241e3ab28296(cx, fp.wrapping_add(19456), v158, a0, v152, v169, v171, v339.wrapping_add(1024u64));
					v176 = v173;
					break 'b16;
				} else {
					v176 = splat64(v20 as u64);
					break 'b16;
				}
			}
			'b19: {
				v177 = any(&v159);
				if v177 {
					v179 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r))));
					v180 = add64(v27, splat64(1024u64 as u64));
					v181 = iafea241e3ab28296(cx, fp.wrapping_add(19456), v159, a0, v152, v154, v179, v339.wrapping_add(1024u64));
					v182 = bsl_w(v159, v181, v176);
					v185 = v182;
					break 'b19;
				} else {
					v185 = v176;
					break 'b19;
				}
			}
			'b24: {
				{ let v: R<4> = v185; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v142, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v142, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v187 = i99271fd5d604d451(cx, fp.wrapping_add(19456), v142, a0, a1, a2);
				v189 = ceq_r(v187, R([vdupq_n_u32(0); 2]));
				v190 = and_r(v142, v189);
				v191 = any(&v190);
				if v191 {
					'b25: {
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v190, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v190, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v190, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v195 = v57;
						v196 = and_r(v190, v195);
						v197 = any(&v196);
						if v197 {
							v205 = lt64(v78, splat64(65536u64 as u64));
							v206 = bic_r(v196, v205);
							{ let v: R<4> = bsl_w(v206, splat64(65536u64 as u64), v78); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v196, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v196, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v196, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v212 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = orr_r(v212, splat(128u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v190, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v215 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					{ let v: R<4> = v215; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v190, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v190, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v190, 48);
					v218 = orr_r(v141, v190);
					v200 = v218;
					break 'b24;
				} else {
					v200 = v141;
					break 'b24;
				}
			}
			v201 = bic_r(v142, v200);
			v202 = any(&v201);
			if v202 {
				'b32: {
					v220 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v221 = fla((fp as u64).wrapping_add(16384), 4);
					v343 = (fp as u64).wrapping_add(16384);
					v222 = i916fb2ed8c21f54e(cx, fp.wrapping_add(19456), v201, a0, a1, a2, v152, v43, v220, v343);
					v223 = v70;
					v224 = bic_r(v201, v223);
					{ let v: R<4> = bsl_w(v224, v222, v78); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v201, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v201, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v227 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = bsl_r(v224, v227, splat(7u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v201, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v230 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r))));
					v232 = cne_r(v230, splat(0u32 as u32));
					v233 = and_r(v201, v232);
					v234 = any(&v233);
					if v234 {
						'b33: {
							v237 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v239 = lt64(splat64(65536u64 as u64), v237);
							v240 = and_r(v233, v239);
							v241 = any(&v240);
							if v241 {
								{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v240, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v240, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v250 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
						{ let v = orr_r(v250, splat(128u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v233, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b38: {
					v244 = and_r(v201, v66);
					v245 = any(&v244);
					if v245 {
						v256 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
						v257 = fla((fp as u64).wrapping_add(17152), 4);
						v344 = (fp as u64).wrapping_add(17152);
						v258 = i5b0bf1da3e668983(cx, fp.wrapping_add(19456), v244, a0, a1, v46, v256, v344);
						v259 = lda_u64(v47, v244);
						v260 = lda_u32(v49, v244);
						v261 = add_r(v260, splat(1448u32 as u32));
						v266 = lda_u32_o(add64(v259, cat_w(add_r(v261, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 2]))), v244);
						v268 = ceq_r(v266, v258);
						v269 = and_r(v244, v268);
						v270 = any(&v269);
						if v270 {
							v285 = lda_u64(v47, v269);
							v286 = lda_u32(v49, v269);
							v287 = add_r(v286, splat(936u32 as u32));
							v292 = lda_u64_o(add64(v285, cat_w(add_r(v287, mul_r(splat(8u32 as u32), v46)), R([vdupq_n_u32(0); 2]))), v269);
							v294 = lt64(v292, splat64(65536u64 as u64));
							v295 = bic_r(v269, v294);
							v297 = bsl_w(v269, bsl_w(v295, splat64(65536u64 as u64), v292), splat64(65536u64 as u64));
							v273 = v297;
							break 'b38;
						} else {
							v273 = splat64(65536u64 as u64);
							break 'b38;
						}
					} else {
						v273 = splat64(65536u64 as u64);
						break 'b38;
					}
				}
				'b41: {
					v274 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v275 = ge64(splat64(4294967295u64 as u64), v274);
					v278 = and_r(v275, ge64(splat64(4294967295u64 as u64), v273));
					v279 = and_r(v201, v278);
					v281 = shr64(mul64(v274, v273), (16u64 as u32) % 64);
					v282 = bic_r(v201, v279);
					v283 = any(&v282);
					if v283 {
						v301 = ge64(v274, v273);
						v302 = bic_r(v282, v301);
						v303 = bsl_w(v302, v273, v274);
						v304 = bsl_w(v302, v274, v273);
						v306 = ida1944dd57e9d62b(cx, fp.wrapping_add(20992), v282, shr64(v303, (16u64 as u32) % 64), v304);
						v307 = bsl_w(v282, v306, v281);
						v310 = v307;
						break 'b41;
					} else {
						v310 = v281;
						break 'b41;
					}
				}
				'b44: {
					{ let v: R<4> = v310; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v201, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v201, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v312 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r))));
					v314 = cne_r(v312, splat(0u32 as u32));
					v315 = bic_r(v201, v314);
					v316 = any(&v315);
					if v316 {
						v318 = if31590e51f872419(cx, fp.wrapping_add(19456), v315, a0, a1, a2, a3, v222);
						v319 = bsl_w(v315, v318, splat64(18446744073709551615u64 as u64));
						v322 = v319;
						break 'b44;
					} else {
						v322 = splat64(18446744073709551615u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v324 = ne64(v322, splat64(18446744073709551615u64 as u64));
					v325 = and_r(v201, v324);
					v326 = any(&v325);
					if v326 {
						{ let v: R<4> = v322; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v325, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v325, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b47;
					} else {
						break 'b47;
					}
				}
				cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v201, 48);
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

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7e1f1fcf01705de2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v60: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b3: {
		v2 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(14336);
		ie53d3025947d15ff(cx, fp.wrapping_add(35328), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(55296);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 216);
		v16 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = (fp as u64).wrapping_add(21248);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = if4d177b29973b08b(cx, fp.wrapping_add(35328), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(35328), v2, v20, v16);
		v23 = (fp as u64).wrapping_add(38400);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v26 = (((v18 as u64)) as *const u32).read_unaligned();
		v27 = if4d177b29973b08b(cx, fp.wrapping_add(35328), v2, a0, v26);
		v28 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v17 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v36 = (fp as u64).wrapping_add(25600);
			i62822cdc0fa67e64(cx, fp.wrapping_add(35328), v2, v9, v27);
			v38 = (fp as u64).wrapping_add(60416);
			core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 288);
			v40 = (fp as u64).wrapping_add(35328);
			core::ptr::copy((v36 as u64) as *const u8, (v40 as u64) as *mut u8, 288);
			v42 = (fp as u64).wrapping_add(35340);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (fp as u64).wrapping_add(35352);
			v45 = (((v44 as u64)) as *const u32).read_unaligned();
			v46 = v43.wrapping_mul(v45);
			v47 = (fp as u64).wrapping_add(35344);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			v49 = (fp as u64).wrapping_add(35356);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v52 = v46.wrapping_add(v48.wrapping_mul(v50));
			v53 = (fp as u64).wrapping_add(35348);
			v54 = (((v53 as u64)) as *const u32).read_unaligned();
			v55 = (fp as u64).wrapping_add(35360);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v58 = v52.wrapping_add(v54.wrapping_mul(v56));
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7e282d258a0cd579(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14336);
		ie53d3025947d15ff(cx, fp.wrapping_add(39936), v2, a0, a1, a2, true);
		v14 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v2, a0, v21);
		v23 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(39936), v2, v22, v18);
		v25 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v2, a0, v30);
		v32 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (fp as u64).wrapping_add(25600);
			ibe55576298da7a80(cx, fp.wrapping_add(39936), v2, v11);
			v55 = (fp as u64).wrapping_add(55808);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (fp as u64).wrapping_add(32512);
			ibe55576298da7a80(cx, fp.wrapping_add(39936), v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `own_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7e3936e7d005eaaf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = i0bd7173e606e7b1a(cx, fp.wrapping_add(9216), v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i7effba9ace8a84b9(cx, fp.wrapping_add(10752), v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `rr_counted`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7e5add6a816d5474(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v7 = ie1893b1eb6ea903c(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = ie1893b1eb6ea903c(cx, fp.wrapping_add(2048), v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7e70901a2b8d1063(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: bool, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v193: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v129: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	'b5: {
		v3 = k;
		v23 = add64(a0, splat64(208u64 as u64));
		v24 = fla((fp as u64).wrapping_add(13824), 56);
		cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v3, 56);
		v26 = fla((fp as u64).wrapping_add(13876), 56);
		v27 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v28 = ceq_r(v27, splat(2u32 as u32));
		v29 = v28;
		v30 = and_r(v3, v29);
		v31 = fla((fp as u64).wrapping_add(13868), 56);
		v32 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v34 = and_r(v28, ceq_r(v32, splat(1u32 as u32)));
		v35 = v34;
		v36 = and_r(v3, v35);
		v37 = fla((fp as u64).wrapping_add(13864), 56);
		v38 = ld_u32(((fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v41 = and_r(v34, cne_r(v38, splat(0u32 as u32)));
		v42 = and_r(v3, v41);
		v43 = bic_r(v3, v42);
		v44 = any(&v43);
		if v44 {
			v46 = fla((fp as u64).wrapping_add(10752), 4);
			v193 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v43, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v48 = ide90342ad366db9d(cx, fp.wrapping_add(13824), v43, a0, a1, a2, v193);
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = and_r(v43, v50);
			v52 = orr_r(v42, v51);
			v53 = bic_r(v43, v52);
			v54 = any(&v53);
			if v54 {
				v60 = lda_u64(add64(a0, splat64(224u64 as u64)), v53);
				v61 = fla((fp as u64).wrapping_add(19456), 56);
				cpy(at((fp as u64).wrapping_add(19456), iota(0), 56), l64(v23), &v53, 56);
				v63 = ld_u64(((fp as u64).wrapping_add(19456)) as *const u8, iota(0), 56);
				v64 = fla((fp as u64).wrapping_add(19488), 56);
				v65 = ld_u32(((fp as u64).wrapping_add(19488)) as *const u8, iota(0), 56);
				v70 = lda_u32_o(add64(v63, mul64(cat_w(add_r(v65, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v53);
				v71 = i9ff0b010d8d0b0a8(cx, fp.wrapping_add(22016), v53, a0, v70);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v53);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = i8f34ca7bb06c4b77(cx, fp.wrapping_add(13824), v53, a0);
				v78 = lda_u32_o(add64(v60, cat_w(v48, R([vdupq_n_u32(0); 2]))), v53);
				(v81, v82, v83, v84, v85) = (v53, v78, v52, a6, a6);
				'l6: loop {
					'b11: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b16: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = i0ad46daf3690703c(cx, fp.wrapping_add(13824), v96, a0, a1, v71, v100);
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										v108 = ne64(v75, splat64(0u64 as u64));
										v109 = and_r(v103, v108);
										v110 = any(&v109);
										if v110 {
											{ let a = l64(add64(v75, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v109); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v114 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v115 = mul_r(splat(4u32 as u32), v100);
									v120 = lda_u32(add64(v71, add64(v114, cat_w(v115, R([vdupq_n_u32(0); 2])))), v96);
									v122 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v120.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v123 = and_r(v96, v122);
									v124 = bic_r(v96, v123);
									v125 = bic_r(v124, v83);
									v126 = any(&v125);
									if v126 {
										'b22: {
											cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v125, 56);
											v133 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v134 = ceq_r(v133, splat(4u32 as u32));
											v135 = v134;
											v136 = and_r(v125, v135);
											v137 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v139 = and_r(v134, ceq_r(v137, splat(1u32 as u32)));
											v140 = v139;
											v141 = and_r(v125, v140);
											v142 = any(&v141);
											if v142 {
												v151 = i76a67fe81132699f(cx, fp.wrapping_add(13824), v141, v71, v100, v74);
												v153 = lda_u32(add64(a0, splat64(256u64 as u64)), v141);
												v156 = bsl_r(v141, lt64s(cat_w(v153, R([vdupq_n_u32(0); 2])), v151), v139);
												v159 = v156;
												break 'b22;
											} else {
												v159 = v139;
												break 'b22;
											}
										}
										v160 = v159;
										v161 = and_r(v125, v160);
										v162 = orr_r(v123, v161);
										v163 = bic_r(v125, v162);
										v164 = bic_r(v163, v83);
										v165 = any(&v164);
										if v165 {
											v167 = i4bc809a4cf8f7cb9(cx, fp.wrapping_add(13824), v164, a0, a1, v71, v100);
											v169 = ceq_r(v167, R([vdupq_n_u32(0); 2]));
											v170 = and_r(v164, v169);
											v171 = orr_r(v162, v170);
											v172 = bic_r(v164, v171);
											v173 = bic_r(v172, v83);
											v174 = any(&v173);
											if v174 {
												v178 = ie259242a20ae1836(cx, fp.wrapping_add(13824), v173, a0, a1, orr_r(v100, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v84);
												v179 = bsl_r(v173, v178, v84);
												if a3 {
													v182 = bsl_r(v173, v178, v85);
													v183 = orr_r(v83, v173);
													(v145, v146, v147) = (v183, v179, v182);
													break 'b21;
												} else {
													(v145, v146, v147) = (v83, v179, v85);
													break 'b21;
												}
											} else {
												(v145, v146, v147) = (v83, v84, v85);
												break 'b21;
											}
										} else {
											(v145, v146, v147) = (v83, v84, v85);
											break 'b21;
										}
									} else {
										(v145, v146, v147) = (v83, v84, v85);
										break 'b21;
									}
								}
								v148 = bic_r(v96, v145);
								v149 = any(&v148);
								if v149 {
									v186 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
									v190 = lda_u32(add64(v60, cat_w(add_r(v186, v115), R([vdupq_n_u32(0); 2]))), v148);
									(v81, v82, v83, v84, v85) = (v148, v190, v145, v146, v147);
									continue 'l6;
								} else {
									(v88, v89, v90) = (v145, v146, v147);
									break 'b11;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b11;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b11;
						}
					}
					v91 = bic_r(v53, v88);
					v92 = bsl_r(v91, v89, v90);
					v57 = v92;
					break 'b5;
				}
			} else {
				v57 = a6;
				break 'b5;
			}
		} else {
			v57 = a6;
			break 'b5;
		}
	}
	return v57;
}

/// `tr_spec`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7e778346a79e589a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v33: bool;
	let mut v37: u32;
	let mut v50: bool;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v62: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v75: u64;
	let mut v79: u32;
	let mut v113: u32;
	let mut v92: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v130: bool;
	let mut v146: u32;
	let mut v436: u32;
	let mut v446: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v140: u32;
	let mut v143: u32;
	let mut v217: R<2>;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: bool;
	let mut v457: u32;
	let mut v153: u32;
	let mut v225: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v160: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v467: u32;
	let mut v475: u32;
	let mut v206: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v173: u32;
	let mut v236: u32;
	let mut v171: u32;
	let mut v237: u32;
	let mut v179: u32;
	let mut v189: u32;
	let mut v246: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v247: bool;
	let mut v244: u32;
	let mut v275: bool;
	let mut v273: bool;
	let mut v255: u32;
	let mut v278: bool;
	let mut v281: bool;
	let mut v309: bool;
	let mut v307: bool;
	let mut v264: u32;
	let mut v313: bool;
	let mut v316: bool;
	let mut v268: u8;
	let mut v269: u32;
	let mut v270: u32;
	let mut v271: bool;
	let mut v285: u32;
	let mut v298: u32;
	let mut v288: bool;
	let mut v300: u32;
	let mut v303: u32;
	let mut v305: bool;
	let mut v291: bool;
	let mut v294: bool;
	let mut v323: u32;
	let mut v325: bool;
	let mut v328: bool;
	let mut v384: bool;
	let mut v392: u32;
	let mut v400: u32;
	let mut v342: bool;
	let mut v340: bool;
	let mut v345: bool;
	let mut v348: bool;
	let mut v410: u32;
	let mut v419: u32;
	let mut v365: u32;
	let mut v413: u64;
	let mut v414: u32;
	let mut v330: u32;
	let mut v368: bool;
	let mut v426: u32;
	let mut v335: u8;
	let mut v336: u32;
	let mut v337: u32;
	let mut v338: bool;
	let mut v372: bool;
	let mut v375: bool;
	let mut v352: u32;
	let mut v355: bool;
	let mut v358: bool;
	let mut v361: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v24 = false;
	v27 = 0u32;
	'l1: loop {
		'b6: {
			v28 = (v27 as u64);
			v29 = a3.wrapping_add(v28);
			v31 = (((a0.wrapping_add(v28) as u64)) as *const u32).read_unaligned();
			(((v29 as u64)) as *mut u32).write_unaligned(v31);
			v33 = any(&v6);
			if v33 {
				v37 = v27.wrapping_add(4u32);
				if v33 {
					if ((v37 < 128u32)) {
						v27 = v37;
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
		'b11: {
			if ((a2 == 0u32)) {
				v50 = true;
				break 'b11;
			} else {
				'b15: {
					v47 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v47)) {
						(v52, v53) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v55 = 64u32.wrapping_add(v52.wrapping_mul(16u32));
								v58 = (((a0.wrapping_add(((v55 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v58 & 1u32)) != 0u32)) {
									v66 = v53;
									break 'b20;
								} else {
									v70 = 0u32;
									'l21: loop {
										'b33: {
											v75 = a3.wrapping_add(((64u32.wrapping_add(v53.wrapping_mul(16u32)).wrapping_add(v70) as u64)));
											v79 = (((a0.wrapping_add(((v55.wrapping_add(v70) as u64))) as u64)) as *const u32).read_unaligned();
											(((v75 as u64)) as *mut u32).write_unaligned(v79);
											if v33 {
												v84 = v70.wrapping_add(4u32);
												if v33 {
													if ((v84 < 16u32)) {
														v70 = v84;
														continue 'l21;
													} else {
														break 'b33;
													}
												} else {
													break 'b33;
												}
											} else {
												break 'b33;
											}
										}
										v82 = v53.wrapping_add(1u32);
										v66 = v82;
										break 'b20;
									}
								}
							}
							if v33 {
								v92 = v52.wrapping_add(1u32);
								if v33 {
									if ((v92 < v47)) {
										(v52, v53) = (v92, v66);
										continue 'l14;
									} else {
										v62 = v66;
										break 'b15;
									}
								} else {
									v62 = v66;
									break 'b15;
								}
							} else {
								v62 = v66;
								break 'b15;
							}
						}
					} else {
						v62 = 0u32;
						break 'b15;
					}
				}
				if v33 {
					'b28: {
						v101 = (((a1.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v103 = (((a1.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
						v105 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v107 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v107 != 0u32)) {
							v113 = 1u32;
							break 'b28;
						} else {
							v113 = 0u32;
							break 'b28;
						}
					}
					'b41: {
						if v33 {
							(v115, v116, v117) = (16u32, v62, true);
							'l40: loop {
								'b47: {
									if v33 {
										(v124, v125, v126, v127, v128, v129) = (v6, v12, 0u32, 0u32, v116, v117);
										'l46: loop {
											'b59: {
												v130 = any(&v124);
												if v130 {
													if ((0u32 < v103)) {
														(v137, v138) = (0u32, 4294967295u32);
														'l63: loop {
															'b77: {
																v140 = v101.wrapping_add(8u32.wrapping_mul(v137));
																v143 = (((a1.wrapping_add(((v140 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v143 != a2)) {
																	v153 = v138;
																	break 'b77;
																} else {
																	if v130 {
																		'b101: {
																			v160 = (((a1.wrapping_add(((v140.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v161 = v160.wrapping_shr(8u32 as u32);
																			v162 = v161.wrapping_shr(8u32 as u32);
																			if v130 {
																				(v167, v168) = (0u32, 0u32);
																				'l100: loop {
																					v171 = v168.wrapping_add(((v162.wrapping_shr(v167 as u32) & 1u32)));
																					if v130 {
																						v179 = v167.wrapping_add(1u32);
																						if v130 {
																							if ((v179 < 32u32)) {
																								(v167, v168) = (v179, v171);
																								continue 'l100;
																							} else {
																								v173 = v171;
																								break 'b101;
																							}
																						} else {
																							v173 = v171;
																							break 'b101;
																						}
																					} else {
																						v173 = v171;
																						break 'b101;
																					}
																				}
																			} else {
																				v173 = 0u32;
																				break 'b101;
																			}
																		}
																		'b117: {
																			if ((((v161 & 255u32)) != 0u32)) {
																				v189 = 1u32;
																				break 'b117;
																			} else {
																				v189 = 0u32;
																				break 'b117;
																			}
																		}
																		if ((v173.wrapping_add(v189) == v115)) {
																			'b135: {
																				if ((v126 == 0u32)) {
																					break 'b135;
																				} else {
																					if ((v161 > v127)) {
																						break 'b135;
																					} else {
																						v153 = v138;
																						break 'b77;
																					}
																				}
																			}
																			if ((v138 == 4294967295u32)) {
																				v153 = v161;
																				break 'b77;
																			} else {
																				if ((v161 < v138)) {
																					v153 = v161;
																					break 'b77;
																				} else {
																					v153 = v138;
																					break 'b77;
																				}
																			}
																		} else {
																			v153 = v138;
																			break 'b77;
																		}
																	} else {
																		v153 = v138;
																		break 'b77;
																	}
																}
															}
															if v130 {
																v206 = v137.wrapping_add(1u32);
																if v130 {
																	if ((v206 < v103)) {
																		(v137, v138) = (v206, v153);
																		continue 'l63;
																	} else {
																		v146 = v153;
																		break 'b59;
																	}
																} else {
																	v146 = v153;
																	break 'b59;
																}
															} else {
																v146 = v153;
																break 'b59;
															}
														}
													} else {
														v146 = 4294967295u32;
														break 'b59;
													}
												} else {
													v146 = 4294967295u32;
													break 'b59;
												}
											}
											'b74: {
												if v130 {
													if ((v146 == 4294967295u32)) {
														v225 = orr_r(v125, v124);
														(v217, v218, v219, v220, v221) = (v225, v126, v127, v128, v129);
														break 'b74;
													} else {
														if v130 {
															'b102: {
																v228 = if any(&v124) { 1u32 } else { v126 };
																v229 = if any(&v124) { v146 } else { v127 };
																if ((((v146 & 255u32)) != 0u32)) {
																	v236 = 1u32;
																	break 'b102;
																} else {
																	v236 = 0u32;
																	break 'b102;
																}
															}
															'b120: {
																v237 = v113.wrapping_add(v236);
																if v130 {
																	if ((0u32.wrapping_add(v113) < v105)) {
																		(v239, v240) = (0u32, v237);
																		'l125: loop {
																			v244 = v240.wrapping_add(((v146.wrapping_shr(8u32.wrapping_add(v239) as u32) & 1u32)));
																			if v130 {
																				v255 = v239.wrapping_add(1u32);
																				if v130 {
																					if ((v255.wrapping_add(v113) < v105)) {
																						(v239, v240) = (v255, v244);
																						continue 'l125;
																					} else {
																						v246 = v244;
																						break 'b120;
																					}
																				} else {
																					v246 = v244;
																					break 'b120;
																				}
																			} else {
																				v246 = v244;
																				break 'b120;
																			}
																		}
																	} else {
																		v246 = v237;
																		break 'b120;
																	}
																} else {
																	v246 = v237;
																	break 'b120;
																}
															}
															'b134: {
																v247 = (v246 <= v105);
																if v130 {
																	'b140: {
																		v275 = (0u32 < v246);
																		if v275 {
																			v278 = if any(&v124) { v247 } else { v275 };
																			v281 = v278;
																			break 'b140;
																		} else {
																			v281 = v275;
																			break 'b140;
																		}
																	}
																	if v281 {
																		v264 = 0u32;
																		'l154: loop {
																			v268 = (((a3.wrapping_add(((48u32.wrapping_add(v264) as u64))) as u64)) as *const u8).read_unaligned();
																			v269 = (v268 as u32);
																			v270 = i3b2e5bac990ffe24(cx, fp.wrapping_add(6144), v124, v146, v264, v113, v105);
																			v271 = (v269 == v270);
																			if v130 {
																				v285 = v264.wrapping_add(1u32);
																				if v130 {
																					'b176: {
																						v288 = (v285 < v246);
																						if v288 {
																							v291 = if any(&v124) { v271 } else { v288 };
																							v294 = v291;
																							break 'b176;
																						} else {
																							v294 = v288;
																							break 'b176;
																						}
																					}
																					if v294 {
																						v264 = v285;
																						continue 'l154;
																					} else {
																						v273 = v271;
																						break 'b134;
																					}
																				} else {
																					v273 = v271;
																					break 'b134;
																				}
																			} else {
																				v273 = v271;
																				break 'b134;
																			}
																		}
																	} else {
																		v273 = v247;
																		break 'b134;
																	}
																} else {
																	v273 = v247;
																	break 'b134;
																}
															}
															'b151: {
																if v130 {
																	'b155: {
																		v309 = (0u32 < v128);
																		if v309 {
																			v313 = if any(&v124) { ((!v273)) } else { v309 };
																			v316 = v313;
																			break 'b155;
																		} else {
																			v316 = v309;
																			break 'b155;
																		}
																	}
																	if v316 {
																		v298 = 0u32;
																		'l166: loop {
																			'b177: {
																				v300 = 64u32.wrapping_add(v298.wrapping_mul(16u32));
																				v303 = (((a3.wrapping_add(((v300 as u64))) as u64)) as *const u32).read_unaligned();
																				v305 = (((v303 & 1u32)) != 0u32);
																				if v305 {
																					v323 = (((a3.wrapping_add(((v300.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v325 = if any(&v124) { ((v323 >= v246)) } else { v305 };
																					v328 = v325;
																					break 'b177;
																				} else {
																					v328 = v305;
																					break 'b177;
																				}
																			}
																			'b188: {
																				if v130 {
																					'b192: {
																						v342 = (0u32 < v246);
																						if v342 {
																							v345 = if any(&v124) { v328 } else { v342 };
																							v348 = v345;
																							break 'b192;
																						} else {
																							v348 = v342;
																							break 'b192;
																						}
																					}
																					if v348 {
																						v330 = 0u32;
																						'l202: loop {
																							v335 = (((a3.wrapping_add(((v300.wrapping_add(8u32).wrapping_add(v330) as u64))) as u64)) as *const u8).read_unaligned();
																							v336 = (v335 as u32);
																							v337 = i3b2e5bac990ffe24(cx, fp.wrapping_add(6144), v124, v146, v330, v113, v105);
																							v338 = (v336 == v337);
																							if v130 {
																								v352 = v330.wrapping_add(1u32);
																								if v130 {
																									'b218: {
																										v355 = (v352 < v246);
																										if v355 {
																											v358 = if any(&v124) { v338 } else { v355 };
																											v361 = v358;
																											break 'b218;
																										} else {
																											v361 = v355;
																											break 'b218;
																										}
																									}
																									if v361 {
																										v330 = v352;
																										continue 'l202;
																									} else {
																										v340 = v338;
																										break 'b188;
																									}
																								} else {
																									v340 = v338;
																									break 'b188;
																								}
																							} else {
																								v340 = v338;
																								break 'b188;
																							}
																						}
																					} else {
																						v340 = v328;
																						break 'b188;
																					}
																				} else {
																					v340 = v328;
																					break 'b188;
																				}
																			}
																			if v130 {
																				v365 = v298.wrapping_add(1u32);
																				if v130 {
																					'b209: {
																						v368 = (v365 < v128);
																						if v368 {
																							v372 = if any(&v124) { ((!v340)) } else { v368 };
																							v375 = v372;
																							break 'b209;
																						} else {
																							v375 = v368;
																							break 'b209;
																						}
																					}
																					if v375 {
																						v298 = v365;
																						continue 'l166;
																					} else {
																						v307 = v340;
																						break 'b151;
																					}
																				} else {
																					v307 = v340;
																					break 'b151;
																				}
																			} else {
																				v307 = v340;
																				break 'b151;
																			}
																		}
																	} else {
																		v307 = v273;
																		break 'b151;
																	}
																} else {
																	v307 = v273;
																	break 'b151;
																}
															}
															if v307 {
																(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																break 'b74;
															} else {
																if v130 {
																	'b173: {
																		if ((v128 == 4u32)) {
																			break 'b173;
																		} else {
																			if ((v246 > 8u32)) {
																				break 'b173;
																			} else {
																				if v130 {
																					'b191: {
																						v392 = 64u32.wrapping_add(v128.wrapping_mul(16u32));
																						(((a3.wrapping_add(((v392 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																						(((a3.wrapping_add(((v392.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v246);
																						v400 = v392.wrapping_add(8u32);
																						(((a3.wrapping_add(((v400 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						(((a3.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						if v130 {
																							if ((0u32 < v246)) {
																								v410 = 0u32;
																								'l195: loop {
																									v413 = a3.wrapping_add(((v400.wrapping_add(v410) as u64)));
																									v414 = i3b2e5bac990ffe24(cx, fp.wrapping_add(6144), v124, v146, v410, v113, v105);
																									(((v413 as u64)) as *mut u8).write_unaligned(((v414 as u8)));
																									if v130 {
																										v426 = v410.wrapping_add(1u32);
																										if v130 {
																											if ((v426 < v246)) {
																												v410 = v426;
																												continue 'l195;
																											} else {
																												break 'b191;
																											}
																										} else {
																											break 'b191;
																										}
																									} else {
																										break 'b191;
																									}
																								}
																							} else {
																								break 'b191;
																							}
																						} else {
																							break 'b191;
																						}
																					}
																					v419 = if any(&v124) { v128.wrapping_add(1u32) } else { v128 };
																					(v217, v218, v219, v220, v221) = (v125, v228, v229, v419, v129);
																					break 'b74;
																				} else {
																					(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																					break 'b74;
																				}
																			}
																		}
																	}
																	v384 = if any(&v124) { false } else { v129 };
																	(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v384);
																	break 'b74;
																} else {
																	(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																	break 'b74;
																}
															}
														} else {
															(v217, v218, v219, v220, v221) = (v125, v126, v127, v128, v129);
															break 'b74;
														}
													}
												} else {
													(v217, v218, v219, v220, v221) = (v125, v126, v127, v128, v129);
													break 'b74;
												}
											}
											v222 = bic_r(v124, v217);
											v223 = any(&v222);
											if v223 {
												(v124, v125, v126, v127, v128, v129) = (v222, v217, v218, v219, v220, v221);
												continue 'l46;
											} else {
												(v132, v133) = (v220, v221);
												break 'b47;
											}
										}
									} else {
										(v132, v133) = (v116, v117);
										break 'b47;
									}
								}
								if v33 {
									v436 = v115.wrapping_sub(1u32);
									if v33 {
										if ((v436 >= 1u32)) {
											(v115, v116, v117) = (v436, v132, v133);
											continue 'l40;
										} else {
											(v119, v120) = (v132, v133);
											break 'b41;
										}
									} else {
										(v119, v120) = (v132, v133);
										break 'b41;
									}
								} else {
									(v119, v120) = (v132, v133);
									break 'b41;
								}
							}
						} else {
							(v119, v120) = (v62, true);
							break 'b41;
						}
					}
					if v33 {
						'b56: {
							if v33 {
								if ((v119 < 4u32)) {
									v446 = v119;
									'l62: loop {
										'b76: {
											if v33 {
												v457 = 0u32;
												'l75: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v446.wrapping_mul(16u32)).wrapping_add(v457) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v33 {
														v467 = v457.wrapping_add(4u32);
														if v33 {
															if ((v467 < 16u32)) {
																v457 = v467;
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
										if v33 {
											v475 = v446.wrapping_add(1u32);
											if v33 {
												if ((v475 < 4u32)) {
													v446 = v475;
													continue 'l62;
												} else {
													break 'b56;
												}
											} else {
												break 'b56;
											}
										} else {
											break 'b56;
										}
									}
								} else {
									break 'b56;
								}
							} else {
								break 'b56;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v119);
						v50 = v120;
						break 'b11;
					} else {
						v50 = v24;
						break 'b11;
					}
				} else {
					v50 = v24;
					break 'b11;
				}
			}
		}
		return v50;
	}
}

/// `ch_pv_empty`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7e8ba81dc8ba1982(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	'b5: {
		v0 = k;
		v9 = ie88e4af6db9b90c3(cx, fp.wrapping_add(10240), v0, a0, a1, a2, a3);
		v10 = cne_r(v9, splat(4294967295u32 as u32));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v17 = add64(a1, cat_w(add_r(v9, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
				v18 = lda_u32(v17, v12);
				v19 = ceq_r(v18, splat(1u32 as u32));
				v20 = v19;
				v21 = bic_r(v12, v20);
				v22 = any(&v21);
				if v22 {
					v27 = lda_u32(v17, v21);
					v29 = bsl_r(v21, ceq_r(v27, splat(2u32 as u32)), v19);
					v32 = v29;
					break 'b6;
				} else {
					v32 = v19;
					break 'b6;
				}
			}
			v33 = bsl_r(v12, v32, v10);
			v25 = v33;
			break 'b5;
		} else {
			v25 = v10;
			break 'b5;
		}
	}
	return v25;
}

/// `claim`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7eaa39d96fa4ad1e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = i17263e395bec945a(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}


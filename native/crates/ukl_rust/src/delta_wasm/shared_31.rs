//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i548c766a3a93e0ad(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20992), v10);
	v67 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = (((v65.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v72 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20992), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20992), v10, v72);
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
							v127 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v126);
							v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v131 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v135 = v129.wrapping_add(128u32.wrapping_mul(v131.wrapping_mul(8u32).wrapping_add(0u32)));
							if v116 {
								v143 = 0u32;
								'l15: loop {
									v145 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v146 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v145);
									v147 = 4u32.wrapping_mul(v143);
									v150 = v146.wrapping_add(((344u32.wrapping_add(v147) as u64)));
									v151 = (((v125 as u64)) as *const u32).read_unaligned();
									v152 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v151);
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
						v161 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v160);
						v162 = (((v159 as u64)) as *const u32).read_unaligned();
						v163 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v162);
						v165 = (((v163.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v161, v165);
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
							v180 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v179);
							v182 = (((v180.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v184 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v188 = v182.wrapping_add(128u32.wrapping_mul(v184.wrapping_mul(8u32).wrapping_add(1u32)));
							if v116 {
								v196 = 0u32;
								'l26: loop {
									v198 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v199 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v198);
									v200 = 4u32.wrapping_mul(v196);
									v203 = v199.wrapping_add(((344u32.wrapping_add(v200) as u64)));
									v204 = (((v178 as u64)) as *const u32).read_unaligned();
									v205 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v204);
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
						v214 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v213);
						v215 = (((v212 as u64)) as *const u32).read_unaligned();
						v216 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v215);
						v218 = (((v216.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v214, v218);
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
							v233 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v232);
							v235 = (((v233.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v237 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v241 = v235.wrapping_add(128u32.wrapping_mul(v237.wrapping_mul(8u32).wrapping_add(2u32)));
							if v116 {
								v249 = 0u32;
								'l39: loop {
									v251 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v252 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v251);
									v253 = 4u32.wrapping_mul(v249);
									v256 = v252.wrapping_add(((344u32.wrapping_add(v253) as u64)));
									v257 = (((v231 as u64)) as *const u32).read_unaligned();
									v258 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v257);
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
						v267 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v266);
						v268 = (((v265 as u64)) as *const u32).read_unaligned();
						v269 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v268);
						v271 = (((v269.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v267, v271);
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
							v286 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v285);
							v288 = (((v286.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v290 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v294 = v288.wrapping_add(128u32.wrapping_mul(v290.wrapping_mul(8u32).wrapping_add(3u32)));
							if v116 {
								v302 = 0u32;
								'l52: loop {
									v304 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v305 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v304);
									v306 = 4u32.wrapping_mul(v302);
									v309 = v305.wrapping_add(((344u32.wrapping_add(v306) as u64)));
									v310 = (((v284 as u64)) as *const u32).read_unaligned();
									v311 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v310);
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
						v320 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v319);
						v321 = (((v318 as u64)) as *const u32).read_unaligned();
						v322 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v321);
						v324 = (((v322.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v320, v324);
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
							v339 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v338);
							v341 = (((v339.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v343 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v347 = v341.wrapping_add(128u32.wrapping_mul(v343.wrapping_mul(8u32).wrapping_add(4u32)));
							if v116 {
								v355 = 0u32;
								'l65: loop {
									v357 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v358 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v357);
									v359 = 4u32.wrapping_mul(v355);
									v362 = v358.wrapping_add(((344u32.wrapping_add(v359) as u64)));
									v363 = (((v337 as u64)) as *const u32).read_unaligned();
									v364 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v363);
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
						v373 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v372);
						v374 = (((v371 as u64)) as *const u32).read_unaligned();
						v375 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v374);
						v377 = (((v375.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v373, v377);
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
							v392 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v391);
							v394 = (((v392.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v396 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v400 = v394.wrapping_add(128u32.wrapping_mul(v396.wrapping_mul(8u32).wrapping_add(5u32)));
							if v116 {
								v408 = 0u32;
								'l78: loop {
									v410 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v411 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v410);
									v412 = 4u32.wrapping_mul(v408);
									v415 = v411.wrapping_add(((344u32.wrapping_add(v412) as u64)));
									v416 = (((v390 as u64)) as *const u32).read_unaligned();
									v417 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v416);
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
						v426 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v425);
						v427 = (((v424 as u64)) as *const u32).read_unaligned();
						v428 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v427);
						v430 = (((v428.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v426, v430);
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
							v445 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v444);
							v447 = (((v445.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v449 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v453 = v447.wrapping_add(128u32.wrapping_mul(v449.wrapping_mul(8u32).wrapping_add(6u32)));
							if v116 {
								v461 = 0u32;
								'l91: loop {
									v463 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v464 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v463);
									v465 = 4u32.wrapping_mul(v461);
									v468 = v464.wrapping_add(((344u32.wrapping_add(v465) as u64)));
									v469 = (((v443 as u64)) as *const u32).read_unaligned();
									v470 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v469);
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
						v479 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v478);
						v480 = (((v477 as u64)) as *const u32).read_unaligned();
						v481 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v480);
						v483 = (((v481.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v479, v483);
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
						v498 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v497);
						v500 = (((v498.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v502 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v506 = v500.wrapping_add(128u32.wrapping_mul(v502.wrapping_mul(8u32).wrapping_add(7u32)));
						if v116 {
							v509 = 0u32;
							'l103: loop {
								v511 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v512 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v511);
								v513 = 4u32.wrapping_mul(v509);
								v516 = v512.wrapping_add(((344u32.wrapping_add(v513) as u64)));
								v517 = (((v496 as u64)) as *const u32).read_unaligned();
								v518 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v517);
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
					v527 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v526);
					v528 = (((v525 as u64)) as *const u32).read_unaligned();
					v529 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v528);
					v531 = (((v529.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v527, v531);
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

/// `intern_hash_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54a5b4f07f6a4bec(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v127: u64;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<4>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(37376), v7);
	v59 = (fp as u64).wrapping_add(54272);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ic2c17aa8155b9af3(cx, fp.wrapping_add(37376), v7, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = ib9bd12cf59c960a7(cx, fp.wrapping_add(37376), v7, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v7, v103);
			v105 = bic_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 176);
					v109 = fla((fp as u64).wrapping_add(25600), 176);
					ia56638d02d105589(cx, fp.wrapping_add(37376), v105, v56, v70, v73);
					v111 = fla((fp as u64).wrapping_add(50176), 176);
					cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(50176), &v105, 176);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(25600), &v105, 176);
					v114 = (fp as u64).wrapping_add(31232);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v117 = if4efe24dd03617c6(cx, fp.wrapping_add(37376), v105, v56, v116);
					v118 = (fp as u64).wrapping_add(37632);
					core::ptr::write_bytes((v118 as u64) as *mut u8, 0, 16);
					(((v118 as u64)) as *mut u64).write_unaligned(v117);
					v121 = (fp as u64).wrapping_add(37640);
					v123 = (((v117.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v121 as u64)) as *mut u32).write_unaligned(v123);
					v125 = (fp as u64).wrapping_add(38400);
					core::ptr::copy((v118 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
					v127 = (fp as u64).wrapping_add(31744);
					core::ptr::copy((v125 as u64) as *const u8, (v127 as u64) as *mut u8, 16);
					core::ptr::copy((v127 as u64) as *const u8, (v114 as u64) as *mut u8, 16);
					v130 = fla((fp as u64).wrapping_add(32256), 56);
					v131 = fla((fp as u64).wrapping_add(34048), 56);
					i4654b19e047a3faf(cx, fp.wrapping_add(37376), v105, v108, v96);
					v133 = fla((fp as u64).wrapping_add(40960), 56);
					cpyb((fp as u64).wrapping_add(34048), (fp as u64).wrapping_add(40960), &v105, 56);
					v135 = add64(v130, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(32256).wrapping_add(0u64), iota(0), 56), at((fp as u64).wrapping_add(34048).wrapping_add(0u64), iota(0), 56), &v105, 24);
					v138 = add64(v130, splat64(24u64 as u64));
					cpy(at((fp as u64).wrapping_add(32256).wrapping_add(24u64), iota(0), 56), at((fp as u64).wrapping_add(34048).wrapping_add(24u64), iota(0), 56), &v105, 24);
					v142 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(48u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v144 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(49u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v146 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(50u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v147 = v142;
					v148 = and_r(v105, v147);
					v149 = any(&v148);
					if v149 {
						v152 = i2417384fd9dde15e(cx, fp.wrapping_add(37376), v148, v130);
						v153 = i3369de87139eb0b8(cx, fp.wrapping_add(37376), v148, splat64(v114 as u64), v130, v152);
						v154 = bsl_r(v148, v153, splat(0u32 as u32));
						v156 = ceq_r(v154, splat(4294967295u32 as u32));
						v157 = and_r(v148, v156);
						v158 = v144;
						v159 = bic_r(v157, v158);
						v161 = bsl_r(v157, bsl_r(v159, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v154);
						v164 = v161;
						break 'b12;
					} else {
						v164 = splat(0u32 as u32);
						break 'b12;
					}
				}
				'b15: {
					v165 = v146;
					v166 = and_r(v105, v165);
					v167 = any(&v166);
					if v167 {
						v169 = i2417384fd9dde15e(cx, fp.wrapping_add(37376), v166, v138);
						v170 = i3369de87139eb0b8(cx, fp.wrapping_add(37376), v166, splat64(v114 as u64), v138, v169);
						v171 = bsl_r(v166, v170, splat(0u32 as u32));
						v173 = ceq_r(v171, splat(4294967295u32 as u32));
						v174 = and_r(v166, v173);
						v175 = bsl_r(v174, splat(4294967295u32 as u32), v171);
						v178 = v175;
						break 'b15;
					} else {
						v178 = splat(0u32 as u32);
						break 'b15;
					}
				}
				v180 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v181 = if4efe24dd03617c6(cx, fp.wrapping_add(37376), v105, v56, v180);
				v183 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v96));
				v184 = cat_w(v183, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v183); stj_u32(v105, v164, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				{ let i = words2(v183); stj_u32(v105, v178, |j| ((0u64.wrapping_add(4u64).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54b83b1546fc88d9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<4> {
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54bfcbd470e126ed(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i3d9c21afb570ba1c(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = i271f6e9b7a33b98d(cx, fp.wrapping_add(0), v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `wv_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5527a98cc14bed51(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `po_key_order`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5543c8e8bbb9d0c3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v20: u32;
	let mut v24: R<4>;
	let mut v32: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	v1 = k;
	v11 = (l64(a0)[first(&v1) & 7] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v1, v13);
	v15 = any(&v14);
	if v15 {
		v20 = 0u32;
		'l3: loop {
			v24 = add64(a0, cat_w(add_r(add_r(a1, splat(24u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 2])));
			sta_u8(v24, v1, splat(((v20 as u8)) as u32));
			sta_u8(add64(a0, cat_w(add_r(add_r(a1, splat(88u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 2]))), v1, splat(0u8 as u32));
			v32 = add_r(a1, splat(152u32 as u32));
			sta_u32(add64(a0, cat_w(add_r(v32, splat(4u32.wrapping_mul(v20) as u32)), R([vdupq_n_u32(0); 2]))), v1, splat(0u32 as u32));
			v38 = any(&v1);
			if v38 {
				v40 = v20.wrapping_add(1u32);
				if v38 {
					if ((v40 < 64u32)) {
						v20 = v40;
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
		i0d9cc116513b31d0(cx, fp.wrapping_add(0), v1, v11, a1);
		return ;
	}
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55513b8eec60a886(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wv_px_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i557f54cffa084135(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v53: bool;
	let mut v56: bool;
	let mut v59: bool;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v91: u32;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v74: bool;
	let mut v77: bool;
	let mut v80: bool;
	let mut v86: bool;
	let mut v84: bool;
	let mut v87: bool;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		if ((0u32 <= a3)) {
			(v18, v19, v20) = (0u32, v11, v15);
			'l3: loop {
				'b9: {
					v21 = i4ec0a0fce2272cf7(cx, fp.wrapping_add(3072), v3, a0, v18);
					v23 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v33 = (1u32 < v32);
					if v33 {
						v53 = (v18 < a3);
						if v53 {
							v56 = v53;
							break 'b9;
						} else {
							v59 = (1u32 < a4);
							v56 = v59;
							break 'b9;
						}
					} else {
						v56 = v33;
						break 'b9;
					}
				}
				'b13: {
					if v56 {
						(v42, v43, v44) = (1u32, v19, v20);
						'l12: loop {
							'b18: {
								v45 = i77189cf97636fab0(cx, fp.wrapping_add(3072), v3, a0, a1, a2, v18, v42);
								if ((v45 == a5)) {
									v63 = orr_r(v43, v3);
									(v66, v67) = (v63, false);
									break 'b18;
								} else {
									(v66, v67) = (v43, v44);
									break 'b18;
								}
							}
							v68 = bic_r(v3, v66);
							v69 = any(&v68);
							if v69 {
								v71 = v42.wrapping_add(1u32);
								if v69 {
									'b31: {
										v74 = (v71 < v32);
										if v74 {
											'b32: {
												v77 = (v18 < a3);
												if v77 {
													v86 = v77;
													break 'b32;
												} else {
													v84 = if any(&v68) { ((v71 < a4)) } else { v77 };
													v86 = v84;
													break 'b32;
												}
											}
											v87 = if any(&v68) { v86 } else { v74 };
											v80 = v87;
											break 'b31;
										} else {
											v80 = v74;
											break 'b31;
										}
									}
									if v80 {
										(v42, v43, v44) = (v71, v66, v67);
										continue 'l12;
									} else {
										(v48, v49) = (v66, v67);
										break 'b13;
									}
								} else {
									(v48, v49) = (v66, v67);
									break 'b13;
								}
							} else {
								(v48, v49) = (v66, v67);
								break 'b13;
							}
						}
					} else {
						(v48, v49) = (v19, v20);
						break 'b13;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = any(&v50);
				if v51 {
					v91 = v18.wrapping_add(1u32);
					if v51 {
						if ((v91 <= a3)) {
							(v18, v19, v20) = (v91, v48, v49);
							continue 'l3;
						} else {
							(v35, v36) = (v48, v49);
							break 'b4;
						}
					} else {
						(v35, v36) = (v48, v49);
						break 'b4;
					}
				} else {
					(v35, v36) = (v48, v49);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v11, v15);
			break 'b4;
		}
	}
	v37 = bic_r(v3, v35);
	return (if any(&v37) { true } else { v36 });
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i558c1e28e4807d3c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v21: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v36: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		if ((a3 == 0u32)) {
			v14 = (4294967295u32 as u64);
			v21 = v14;
			break 'b3;
		} else {
			v16 = a3.wrapping_sub(1u32);
			v17 = i4ea9f200b04bb09c(cx, fp.wrapping_add(4096), v4, a0, a1, a2, 0u32, v16);
			if ((((v17 & 1u64)) == 0u64)) {
				v23 = (v16 as u64);
				v21 = v23;
				break 'b3;
			} else {
				v26 = (v17.wrapping_shr(2u64 as u32) as u32);
				if ((v26.wrapping_sub(1u32) >= a3)) {
					v30 = (4294967295u32 as u64);
					v21 = v30;
					break 'b3;
				} else {
					v32 = a3.wrapping_sub(v26);
					if ((((v17 & 2u64)) != 0u64)) {
						v36 = (v32 as u64);
						v21 = v36;
						break 'b3;
					} else {
						if ((v32 == 0u32)) {
							v40 = (4294967295u32 as u64);
							v21 = v40;
							break 'b3;
						} else {
							v42 = 1u64.wrapping_shl(32u64 as u32);
							v44 = (v42 | ((v32 as u64)));
							v21 = v44;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v21;
}

/// `cand_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5593245df04c3daf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: R<4>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b3: {
		v2 = k;
		v52 = fla((fp as u64).wrapping_add(0), 4);
		v53 = (fp as u64).wrapping_add(0);
		v55 = add64(v52, splat64(a5.wrapping_sub(v53) as u64));
		v10 = 0u32;
		v16 = lda_u32_o(add64(a1, splat64(16u64 as u64)), v2);
		v18 = clt_r(a4, v16);
		v19 = and_r(v2, v18);
		v20 = bic_r(v2, v18);
		v21 = any(&v19);
		if v21 {
			v23 = i16033e776faf6dc7(cx, fp.wrapping_add(8192), v19, a0, a1, a4);
			v26 = v23;
			break 'b3;
		} else {
			v26 = splat(v10 as u32);
			break 'b3;
		}
	}
	'b8: {
		v27 = bsl_r(v20, splat(4294967295u32 as u32), v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = i66aeac0f3e644b80(cx, fp.wrapping_add(15360), v30, a0, a2, a3, true, v27, a5);
				v34 = v33;
				v35 = and_r(v30, v34);
				v36 = bic_r(v30, v35);
				v37 = any(&v36);
				if v37 {
					v42 = i66aeac0f3e644b80(cx, fp.wrapping_add(15360), v36, a0, a2, a3, false, v27, a5);
					v43 = v42;
					v44 = bic_r(v36, v43);
					v46 = bsl_r(v36, bsl_r(v44, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
					v49 = v46;
					break 'b9;
				} else {
					v49 = splat((1i64 as i32) as u32);
					break 'b9;
				}
			}
			v50 = bsl_r(v30, v49, splat((0i64 as i32) as u32));
			v40 = v50;
			break 'b8;
		} else {
			v40 = splat((0i64 as i32) as u32);
			break 'b8;
		}
	}
	return v40;
}

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55952c169da44681(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	iec95e3cb22de6139(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55bbfd14dd3e7252(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v46: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			'b8: {
				v13 = add64(a0, splat64(176u64 as u64));
				v14 = lda_u32(v13, v0);
				v15 = ceq_r(v14, splat(4294967295u32 as u32));
				v16 = v15;
				v17 = bic_r(v0, v16);
				v18 = any(&v17);
				if v18 {
					'b11: {
						v24 = lda_u32(v13, v17);
						v26 = ceq_r(v24, splat(4294967295u32 as u32));
						v27 = bic_r(v17, v26);
						v28 = any(&v27);
						if v28 {
							'b14: {
								v36 = fla((fp as u64).wrapping_add(13568), 80);
								v37 = (l64(a0)[first(&v27) & 7] as u64);
								v39 = eq64(a0, splat64(v37 as u64));
								v40 = bic_r(v27, v39);
								v41 = any(&v40);
								if v41 {
									i57589ced2cde0dff(cx, fp.wrapping_add(16896), v27, a0, v24);
									v49 = fla((fp as u64).wrapping_add(25600), 80);
									cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25600), &v27, 80);
									break 'b14;
								} else {
									ie57d6f7279e52dbe(cx, fp.wrapping_add(16896), v27, v37, v24);
									v53 = fla((fp as u64).wrapping_add(25600), 80);
									cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25600), &v27, 80);
									break 'b14;
								}
							}
							v57 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v58 = bsl_r(v27, v57, splat(0u32 as u32));
							v44 = v58;
							break 'b11;
						} else {
							v44 = splat(0u32 as u32);
							break 'b11;
						}
					}
					v46 = bsl_r(v17, cge_r(a1, v44), v15);
					v31 = v46;
					break 'b8;
				} else {
					v31 = v15;
					break 'b8;
				}
			}
			'b15: {
				v32 = v31;
				v33 = bic_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v60 = lda_u32(v13, v33);
					v61 = ib7c27fbe25ed5021(cx, fp.wrapping_add(7680), v33, a0, v60, a1);
					v63 = bsl_r(v33, ceq_r(v61, R([vdupq_n_u32(0); 2])), v31);
					v66 = v63;
					break 'b15;
				} else {
					v66 = v31;
					break 'b15;
				}
			}
			v67 = v66;
			v68 = and_r(v0, v67);
			v69 = bic_r(v0, v68);
			v70 = bsl_r(v69, a1, splat(4294967295u32 as u32));
			v22 = v70;
			break 'b5;
		} else {
			v20 = i327bdff778cfdac0(cx, fp.wrapping_add(0), v0, v7, a1);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `delta_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55eb5aa80f3b8899(cx: &Cx, fp: *mut u8, k: R<2>, a1: u64, a2: u32) -> u32 {
	let a0: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `wv_head_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55f8bf4389266162(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v13: R<2>;
	let mut v20: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v123: R<4>;
	let mut v127: R<4>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v175: R<4>;
	let mut v179: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	'b5: {
		v2 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v2) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a4)[first(&v2) & 7] as u64);
		v45 = eq64(a4, splat64(v43 as u64));
		v46 = bic_r(v2, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a5)[first(&v2) & 7] as u64);
		v50 = eq64(a5, splat64(v48 as u64));
		v51 = bic_r(v2, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a6)[first(&v2) & 7] as u64);
		v55 = eq64(a6, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			'b8: {
				v60 = add64(a6, splat64(324u64 as u64));
				v61 = lda_u32(v60, v2);
				v68 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
				v70 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v2);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 2]))), v2);
				v79 = lda_u32_o(add64(a1, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v81 = cne_r(v79, splat(0u32 as u32));
				v82 = and_r(v2, v81);
				v83 = any(&v82);
				if v83 {
					'b9: {
						v89 = fla((fp as u64).wrapping_add(39168), 288);
						v90 = (l64(a0)[first(&v82) & 7] as u64);
						v92 = eq64(a0, splat64(v90 as u64));
						v93 = bic_r(v82, v92);
						v94 = (l64(a1)[first(&v82) & 7] as u64);
						v96 = eq64(a1, splat64(v94 as u64));
						v97 = bic_r(v82, v96);
						v98 = orr_r(v93, v97);
						v99 = (l64(a4)[first(&v82) & 7] as u64);
						v101 = eq64(a4, splat64(v99 as u64));
						v102 = bic_r(v82, v101);
						v103 = orr_r(v98, v102);
						v104 = (l64(a6)[first(&v82) & 7] as u64);
						v106 = eq64(a6, splat64(v104 as u64));
						v107 = bic_r(v82, v106);
						v108 = orr_r(v103, v107);
						v109 = (l64(a5)[first(&v82) & 7] as u64);
						v111 = eq64(a5, splat64(v109 as u64));
						v112 = bic_r(v82, v111);
						v113 = orr_r(v108, v112);
						v114 = any(&v113);
						if v114 {
							i83db1e52153053ba(cx, fp.wrapping_add(57856), v82, a0, a1, a4, a6, a7, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v123 = fla((fp as u64).wrapping_add(77312), 288);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(77312), &v82, 288);
							break 'b9;
						} else {
							i708422408aae6328(cx, fp.wrapping_add(57856), v82, v90, v94, v99, v104, a7, v109, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
							v127 = fla((fp as u64).wrapping_add(77312), 288);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(77312), &v82, 288);
							break 'b9;
						}
					}
					v130 = fla((fp as u64).wrapping_add(48640), 288);
					cpyb((fp as u64).wrapping_add(48640), (fp as u64).wrapping_add(39168), &v82, 288);
					v132 = fla((fp as u64).wrapping_add(9472), 288);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(48640), &v82, 288);
					v138 = i281410a8f67c9f50(cx, fp.wrapping_add(30720), v82, v132, add_r(a8, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a9)))));
					(v117, v118) = (v82, v138);
					break 'b8;
				} else {
					(v117, v118) = (v13, splat64(v20 as u64));
					break 'b8;
				}
			}
			v119 = bic_r(v2, v117);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v140 = lda_u32(v60, v119);
					v147 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v140, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
					v148 = fla((fp as u64).wrapping_add(18944), 176);
					v150 = lda_u64_o(add64(a5, splat64(24u64 as u64)), v119);
					v151 = fla((fp as u64).wrapping_add(24576), 176);
					v152 = (l64(a0)[first(&v119) & 7] as u64);
					v154 = eq64(a0, splat64(v152 as u64));
					v155 = bic_r(v119, v154);
					v156 = (l64(a2)[first(&v119) & 7] as u64);
					v158 = eq64(a2, splat64(v156 as u64));
					v159 = bic_r(v119, v158);
					v160 = orr_r(v155, v159);
					v161 = (l64(a3)[first(&v119) & 7] as u64);
					v163 = eq64(a3, splat64(v161 as u64));
					v164 = bic_r(v119, v163);
					v165 = orr_r(v160, v164);
					v166 = (l64(v150)[first(&v119) & 7] as u64);
					v168 = eq64(v150, splat64(v166 as u64));
					v169 = bic_r(v119, v168);
					v170 = orr_r(v165, v169);
					v171 = any(&v170);
					if v171 {
						ifd6b929aa8517aa9(cx, fp.wrapping_add(30720), v119, a0, a2, v147, a3, v150);
						v175 = fla((fp as u64).wrapping_add(48640), 176);
						cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(48640), &v119, 176);
						break 'b14;
					} else {
						i66a6a7bc5298871a(cx, fp.wrapping_add(30720), v119, v152, v156, v147, v161, v166);
						v179 = fla((fp as u64).wrapping_add(48640), 176);
						cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(48640), &v119, 176);
						break 'b14;
					}
				}
				cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(24576), &v119, 176);
				v189 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v147), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
				v190 = v189;
				v195 = idc8501740c2eae63(cx, fp.wrapping_add(30720), v119, a1, v148, v190, a6, a7, add_r(a8, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a9)))));
				v196 = bsl_w(v119, v195, v118);
				v87 = v196;
				break 'b5;
			} else {
				v87 = v118;
				break 'b5;
			}
		} else {
			v85 = i5c5993f3a039679b(cx, fp.wrapping_add(0), v2, v24, v28, v33, v38, v43, v48, v53, a7, a8, a9);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `ch_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55f97227e989f508(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v53: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v1, splat(12u32 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v36 = clt_r(v27, a2);
						v37 = and_r(v26, v36);
						v38 = any(&v37);
						if v38 {
							v46 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v27, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
							(v49, v50, v51, v52) = (v37, 0u32, v28, v29);
							'l10: loop {
								'b15: {
									v53 = any(&v49);
									if v53 {
										v64 = clt_r(splat(v50 as u32), v46);
										v65 = and_r(v49, v64);
										v66 = any(&v65);
										if v66 {
											'b20: {
												v69 = add_r(v27, splat(8u32 as u32));
												v71 = add_r(v69, splat(4u32.wrapping_mul(v50) as u32));
												v73 = cge_r(v71, a2);
												v74 = and_r(v65, v73);
												v75 = bsl_r(v74, splat(4294967295u32 as u32), v51);
												v76 = orr_r(v52, v74);
												v77 = bic_r(v65, v76);
												v78 = any(&v77);
												if v78 {
													'b21: {
														v85 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v71)), R([vdupq_n_u32(0); 2]))), v77);
														v86 = ceq_r(v85, splat(1u32 as u32));
														v87 = v86;
														v88 = and_r(v77, v87);
														v89 = any(&v88);
														if v89 {
															v99 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v71, splat(2u32 as u32))));
															v102 = lda_u32(add64(a0, cat_w(v99, R([vdupq_n_u32(0); 2]))), v88);
															v103 = cat_w(v102, R([vdupq_n_u32(0); 2]));
															v107 = lda_u32(add64(a0, cat_w(add_r(v99, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v88);
															v113 = bsl_r(v88, eq64(orr_r(v103, shl64(cat_w(v107, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v86);
															v116 = v113;
															break 'b21;
														} else {
															v116 = v86;
															break 'b21;
														}
													}
													v117 = v116;
													v118 = and_r(v77, v117);
													v119 = bsl_r(v118, v71, v75);
													v120 = orr_r(v76, v118);
													(v92, v93) = (v120, v119);
													break 'b20;
												} else {
													(v92, v93) = (v76, v75);
													break 'b20;
												}
											}
											v94 = bic_r(v65, v92);
											v95 = any(&v94);
											if v95 {
												v122 = v50.wrapping_add(1u32);
												(v49, v50, v51, v52) = (v94, v122, v93, v92);
												continue 'l10;
											} else {
												(v55, v56) = (v92, v93);
												break 'b15;
											}
										} else {
											(v55, v56) = (v52, v51);
											break 'b15;
										}
									} else {
										(v55, v56) = (v52, v51);
										break 'b15;
									}
								}
								v57 = bic_r(v37, v55);
								v61 = bsl_r(v57, add_r(v27, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46))), v27);
								(v26, v27, v28, v29) = (v57, v61, v56, v55);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v32 = bic_r(v1, v29);
				v33 = bsl_r(v32, splat(4294967295u32 as u32), v28);
				v24 = v33;
				break 'b4;
			}
		} else {
			v22 = ibf9ea962ff9eab33(cx, fp.wrapping_add(0), v1, v15, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56268d694466832b(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<4>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	v5 = k;
	v43 = (fp as u64).wrapping_add(7936);
	v44 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(56832), v5);
	v46 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v49 = i293a92c25bd9ddf3(cx, fp.wrapping_add(56832), v5, a3, a27);
	v51 = ceq_r(v49, splat(4294967295u32 as u32));
	v52 = and_r(v5, v51);
	v53 = bic_r(v5, v52);
	v54 = any(&v53);
	if v54 {
		v56 = (words2(v49)[first(&v53) & 7] as u32);
		v57 = i2a99190bff3d97c7(cx, fp.wrapping_add(56832), v53, a3, v56);
		v59 = lda_u32(add64(a3, splat64(12u64 as u64)), v53);
		v60 = mul_r(v49, v59);
		v63 = add64(splat64(a1 as u64), mul64(cat_w(v60, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v65 = lda_u32(add64(a3, splat64(16u64 as u64)), v53);
		v68 = add64(splat64(a2 as u64), cat_w(mul_r(v49, v65), R([vdupq_n_u32(0); 2])));
		v72 = mul_r(v49, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v74 = mul64(cat_w(v72, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v75 = add64(splat64(a4 as u64), v74);
		v76 = add64(splat64(a5 as u64), v74);
		v78 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v53, v72), 4);
		v79 = cne_r(v78, splat(0u32 as u32));
		v80 = v79;
		v81 = bic_r(v53, v80);
		v83 = ld_u32(base_on(&v81, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v81, v72), 4);
		v86 = orr_r(v79, cne_r(v83, splat(0u32 as u32)));
		v87 = and_r(v53, v86);
		v88 = orr_r(v52, v87);
		v89 = bic_r(v53, v88);
		v90 = any(&v89);
		if v90 {
			v95 = add_r(mul_r(sub_r(splat(a27 as u32), v57), splat(8u32 as u32)), a28);
			v96 = lda_u32(a3, v89);
			v101 = lda_u32_o(add64(v75, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v89);
			v103 = cge_r(v95, v101);
			v104 = and_r(v89, v103);
			v105 = orr_r(v88, v104);
			v106 = bic_r(v89, v105);
			v107 = any(&v106);
			if v107 {
				'b9: {
					v110 = fla((fp as u64).wrapping_add(19968), 216);
					v111 = fla((fp as u64).wrapping_add(26880), 216);
					v112 = (l64(v63)[first(&v106) & 7] as u64);
					v113 = (l64(v68)[first(&v106) & 7] as u64);
					iabaaffc7616886a4(cx, fp.wrapping_add(56832), v106, v43, v112, v113, true);
					v115 = fla((fp as u64).wrapping_add(76800), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v106, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v106, 216);
					v119 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v120 = fla((fp as u64).wrapping_add(33792), 64);
					v121 = add64(v63, splat64(4u64 as u64));
					v122 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v106, v60), 4);
					v123 = i84933b8803f657d7(cx, fp.wrapping_add(56832), v106, v43, v122);
					v124 = fla((fp as u64).wrapping_add(35840), 64);
					v125 = (l64(v123)[first(&v106) & 7] as u64);
					v127 = eq64(v123, splat64(v125 as u64));
					v128 = bic_r(v106, v127);
					v129 = any(&v128);
					if v129 {
						i96752fe27619b985(cx, fp.wrapping_add(56832), v106, v123, v119);
						v133 = fla((fp as u64).wrapping_add(59904), 64);
						cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v106, 64);
						break 'b9;
					} else {
						i6607c243d359cf84(cx, fp.wrapping_add(56832), v106, v125, v119);
						v137 = fla((fp as u64).wrapping_add(59904), 64);
						cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v106, 64);
						break 'b9;
					}
				}
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v106, 64);
				v141 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v106, v60), 4);
				v142 = i84933b8803f657d7(cx, fp.wrapping_add(56832), v106, v43, v141);
				v143 = fla((fp as u64).wrapping_add(38144), 104);
				v145 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v106, v60), 4);
				v146 = i84933b8803f657d7(cx, fp.wrapping_add(56832), v106, v43, v145);
				v147 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v106, 64);
				v149 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v151 = lda_u32_o(add64(v149, splat64(4u64 as u64)), v106);
				v152 = fla((fp as u64).wrapping_add(41472), 104);
				ia5f6d3bbe92e429b(cx, fp.wrapping_add(56832), v106, v146, v110, v151);
				v154 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v106, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v106, 104);
				v157 = fla((fp as u64).wrapping_add(44800), 360);
				i460d3da25270d032(cx, fp.wrapping_add(56832), v106, v110, v120, v142, v143);
				v159 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v106, 360);
				i99742cdf972116c7(cx, fp.wrapping_add(56832), v106, v157, v142, v95);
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

/// `ch_negates_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56c06231f8774461(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: bool;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v64: R<2>;
	let mut v86: u32;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v79: bool;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v69: R<2>;
	let mut v98: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v22 = a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49) = (v39, v8, 0u32, v18);
			'l3: loop {
				'b12: {
					'b9: {
						v53 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v57 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v57.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v57 & 255u32)) == 255u32)) {
								'b13: {
									if ((v53 == v32)) {
										break 'b13;
									} else {
										v79 = i0aedd1bc37e30457(cx, fp.wrapping_add(3584), v3, a0, a1, a2, v53, v32);
										if v79 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v69 = orr_r(v47, v3);
								(v92, v93, v94) = (v69, v46, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v86 = (((a0.wrapping_add(((v46.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v90 = v46.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v86))));
					(v92, v93, v94) = (v47, v90, v49);
					break 'b12;
				}
				v95 = bic_r(v3, v92);
				v96 = any(&v95);
				if v96 {
					v98 = v48.wrapping_add(1u32);
					if v96 {
						if ((v98 < v43)) {
							(v46, v47, v48, v49) = (v93, v92, v98, v94);
							continue 'l3;
						} else {
							(v62, v63) = (v92, v94);
							break 'b4;
						}
					} else {
						(v62, v63) = (v92, v94);
						break 'b4;
					}
				} else {
					(v62, v63) = (v92, v94);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v8, v18);
			break 'b4;
		}
	}
	v64 = bic_r(v3, v62);
	return (if any(&v64) { false } else { v63 });
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56dd7ceeaab07f7a(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i78a5ba7b3e3c2772(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `bloom_x`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56dee4decd6a28aa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = a0.wrapping_add(24u64);
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18, v19) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v24 = (((base_on(&v15, (a0.wrapping_add(((64u32.wrapping_add(v16.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v25 = (v24 == 16u32);
					if v25 {
						v35 = bsl_r(v15, sub_r(v17, splat(1u32 as u32)), v17);
						v37 = bsl_r(v15, ceq_r(v17, splat(0u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						(v40, v41) = (v37, v35);
						break 'b7;
					} else {
						(v40, v41) = (splat(if v25 { u32::MAX } else { 0 }), v17);
						break 'b7;
					}
				}
				v42 = v40;
				v43 = and_r(v15, v42);
				v44 = bsl_r(v43, splat(v16 as u32), v18);
				v45 = orr_r(v19, v43);
				v46 = bic_r(v15, v45);
				v47 = any(&v46);
				if v47 {
					v49 = v16.wrapping_add(1u32);
					if v47 {
						v52 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v49 < v52)) {
							(v15, v16, v17, v18, v19) = (v46, v49, v41, v44, v45);
							continue 'l3;
						} else {
							(v27, v28) = (v45, v44);
							break 'b4;
						}
					} else {
						(v27, v28) = (v45, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v45, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v5, splat(v8 as u32));
			break 'b4;
		}
	}
	v29 = bic_r(v1, v27);
	return bsl_r(v29, splat(4294967295u32 as u32), v28);
}

/// `po_line_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i572a9c0d494b9e5e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) {
	let mut v1: R<2>;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v95: R<4>;
	'b3: {
		v1 = k;
		v18 = 0i64;
		v19 = fla((fp as u64).wrapping_add(8192), 128);
		stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(8192)).wrapping_add(j as u64 * 128)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(8200), 128);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(8200)).wrapping_add(j as u64 * 128)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(8208), 128);
		stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(8208)).wrapping_add(j as u64 * 128)) as *mut u8);
		v25 = fla((fp as u64).wrapping_add(8216), 128);
		v28 = lda_u32_o(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 2]))), v1);
		stj_u64(v1, sx64(v28), |j| (((fp as u64).wrapping_add(8216)).wrapping_add(j as u64 * 128)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(8224), 128);
		v36 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		stj_u64(v1, sx64(v36), |j| (((fp as u64).wrapping_add(8224)).wrapping_add(j as u64 * 128)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(8240), 128);
		v44 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v46 = ceq_r(v44, splat(2u32 as u32));
		v47 = bic_r(v1, v46);
		stj_u32(v1, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8240)).wrapping_add(j as u64 * 128)) as *mut u8);
		v50 = fla((fp as u64).wrapping_add(8248), 128);
		stj_u32(v1, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((fp as u64).wrapping_add(8248)).wrapping_add(j as u64 * 128)) as *mut u8);
		v54 = fla((fp as u64).wrapping_add(8252), 128);
		stj_u32(v1, a5, |j| (((fp as u64).wrapping_add(8252)).wrapping_add(j as u64 * 128)) as *mut u8);
		v56 = fla((fp as u64).wrapping_add(8256), 128);
		v60 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v64 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v65 = add64(v19, splat64(72u64 as u64));
		v66 = iece746e618a4afdd(cx, fp.wrapping_add(16384), v1, a0, a1, v60, v64, v65);
		v67 = v66;
		v68 = bic_r(v1, v67);
		stj_u32(v1, bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8256)).wrapping_add(j as u64 * 128)) as *mut u8);
		v71 = fla((fp as u64).wrapping_add(8244), 128);
		v72 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v74 = cne_r(v72, splat(0u32 as u32));
		v75 = and_r(v1, v74);
		v76 = bic_r(v1, v74);
		v77 = fla((fp as u64).wrapping_add(8312), 128);
		v78 = ld_u32(((fp as u64).wrapping_add(8312)) as *const u8, iota(0), 128);
		stj_u32(v1, bsl_r(v76, splat(0u32 as u32), v78), |j| (((fp as u64).wrapping_add(8244)).wrapping_add(j as u64 * 128)) as *mut u8);
		v81 = fla((fp as u64).wrapping_add(8232), 128);
		v82 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v84 = cne_r(v82, splat(0u32 as u32));
		v85 = and_r(v1, v84);
		v86 = bic_r(v1, v84);
		v87 = any(&v85);
		if v87 {
			v89 = i82204b0f66e3bac0(cx, fp.wrapping_add(16384), v85, a1, v65);
			v92 = v89;
			break 'b3;
		} else {
			v92 = splat64(v18 as u64);
			break 'b3;
		}
	}
	stj_u64(v1, bsl_w(v86, splat64((0i64 as i64) as u64), v92), |j| (((fp as u64).wrapping_add(8232)).wrapping_add(j as u64 * 128)) as *mut u8);
	v95 = fla((fp as u64).wrapping_add(12288), 128);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(8192), &v1, 128);
	return ;
}

/// `layer_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i57589ced2cde0dff(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v38 = i3156f28262064e8b(cx, fp.wrapping_add(11264), v16, a0, a1);
		v39 = i28bff93f3d188b52(cx, fp.wrapping_add(11264), v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = i911c0a533c775ad6(cx, fp.wrapping_add(11264), v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((fp as u64).wrapping_add(8704), 80);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v71, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v61, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v73, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v75, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i879118aea908581e(cx, fp.wrapping_add(11264), v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((fp as u64).wrapping_add(8704), 80);
		stj_u64(v107, v113, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v117, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v121, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v155, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v139, |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v140, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v150, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i57d60b8f6ad035ca(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v60: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		i6be6210647bbee44(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(32768), v2, v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		if3594141d02f52bd(cx, fp.wrapping_add(32768), v2, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v46 > 1u32)) {
					v60 = v46;
					break 'b6;
				} else {
					v60 = 1u32;
					break 'b6;
				}
			}
			v61 = v44.wrapping_mul(v60);
			v56 = v61;
			break 'b3;
		}
	}
	return v56;
}

/// `made_text`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5804aa845bdac4ee(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v43: bool;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	'b3: {
		v3 = k;
		v14 = 384u32.wrapping_add(16u32.wrapping_mul(a2));
		v18 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v14.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v43 = false;
			break 'b3;
		} else {
			v26 = 328u32.wrapping_add(v18);
			v27 = v26.wrapping_add(v22);
			v28 = (fp as u64).wrapping_add(3840);
			core::ptr::write_bytes((v28 as u64) as *mut u8, 0, 24);
			(((v28 as u64)) as *mut u64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(3848);
			(((v31 as u64)) as *mut u32).write_unaligned(v26);
			v33 = (fp as u64).wrapping_add(3852);
			(((v33 as u64)) as *mut u32).write_unaligned(v27);
			v35 = (fp as u64).wrapping_add(3856);
			(((v35 as u64)) as *mut u8).write_unaligned((false as u8));
			v37 = (fp as u64).wrapping_add(4608);
			core::ptr::copy((v28 as u64) as *const u8, (v37 as u64) as *mut u8, 24);
			v39 = (fp as u64).wrapping_add(1792);
			core::ptr::copy((v37 as u64) as *const u8, (v39 as u64) as *mut u8, 24);
			core::ptr::copy((v39 as u64) as *const u8, (a3 as u64) as *mut u8, 24);
			v43 = true;
			break 'b3;
		}
	}
	return v43;
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i580b9bd53f73b84b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i580c67f7e755642d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		i6be6210647bbee44(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false);
		v19 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(39936), v2, v29, v25);
		v32 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v2, a0, v35);
		v37 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (fp as u64).wrapping_add(25600);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v2, v16);
				v51 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (fp as u64).wrapping_add(32512);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = iec0140816193778f(cx, fp.wrapping_add(39936), v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}


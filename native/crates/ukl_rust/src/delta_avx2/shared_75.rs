//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd950ddf34382993(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v38: bool;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: bool;
	let mut v44: bool;
	let mut v72: bool;
	let mut v106: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v56: u32;
	let mut v68: bool;
	let mut v57: u32;
	let mut v60: u64;
	let mut v64: u32;
	let mut v65: bool;
	let mut v66: bool;
	let mut v126: u32;
	let mut v137: u64;
	let mut v138: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v165: u32;
	let mut v76: u32;
	let mut v90: bool;
	let mut v127: u64;
	let mut v128: u32;
	let mut v131: u64;
	let mut v170: u32;
	let mut v213: u64;
	let mut v79: bool;
	let mut v91: u64;
	let mut v92: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v157: u32;
	let mut v84: bool;
	let mut v182: u64;
	let mut v183: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u32;
	let mut v198: u32;
	let mut v200: u32;
	let mut v217: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v225: u32;
	let mut v205: u32;
	let mut v219: u32;
	let mut v220: bool;
	let mut v259: u32;
	let mut v236: u32;
	let mut v237: bool;
	let mut v240: bool;
	let mut v262: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v249: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(6912);
		(((v21 as u64)) as *mut u32).write_unaligned(0u32);
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, false);
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						'b16: {
							v47 = v21.wrapping_add(56u64);
							v48 = (((v21 as u64)) as *const u32).read_unaligned();
							v52 = iea442454eaee5492(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v29, v47.wrapping_add((((v48 as u64)).wrapping_mul(32u64))));
							v53 = (v52 == v24);
							v54 = (0u32 < v52);
							if v54 {
								v72 = v53;
								break 'b16;
							} else {
								v72 = v54;
								break 'b16;
							}
						}
						'b31: {
							if v72 {
								v56 = 0u32;
								'l30: loop {
									v57 = (((v21 as u64)) as *const u32).read_unaligned();
									v60 = v47.wrapping_add((((v57 as u64)).wrapping_mul(32u64)));
									v64 = (((v60.wrapping_add((((v56 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v65 = (v64 == v56);
									v66 = any(&v4);
									if v66 {
										v76 = v56.wrapping_add(1u32);
										if v66 {
											'b65: {
												v79 = (v76 < v52);
												if v79 {
													v84 = v65;
													break 'b65;
												} else {
													v84 = v79;
													break 'b65;
												}
											}
											if v84 {
												v56 = v76;
												continue 'l30;
											} else {
												v68 = v65;
												break 'b31;
											}
										} else {
											v68 = v65;
											break 'b31;
										}
									} else {
										v68 = v65;
										break 'b31;
									}
								}
							} else {
								v68 = v53;
								break 'b31;
							}
						}
						'b48: {
							if v30 {
								v90 = v30;
								break 'b48;
							} else {
								v90 = v68;
								break 'b48;
							}
						}
						v91 = v21.wrapping_add(36u64);
						v92 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v91.wrapping_add((((v92 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v97 = v21.wrapping_add(16u64);
						v98 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v21 as u64)) as *mut u32).write_unaligned(v98.wrapping_add(1u32));
						(((v97.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v52);
						v43 = v90;
						break 'b9;
					}
				}
				v44 = any(&v4);
				if v44 {
					v106 = v29.wrapping_add(1u32);
					if v44 {
						if ((v106 < v26)) {
							(v29, v30) = (v106, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = false;
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b19: {
			if ((v24 <= 8u32)) {
				if ((!v38)) {
					'b34: {
						if v39 {
							if ((0u32 < v24)) {
								v126 = 0u32;
								'l42: loop {
									v127 = v21.wrapping_add(56u64);
									v128 = (((v21 as u64)) as *const u32).read_unaligned();
									v131 = v127.wrapping_add((((v128 as u64)).wrapping_mul(32u64)));
									(((v131.wrapping_add((((v126 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v126);
									if v39 {
										v157 = v126.wrapping_add(1u32);
										if v39 {
											if ((v157 < v24)) {
												v126 = v157;
												continue 'l42;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					}
					v137 = v21.wrapping_add(36u64);
					v138 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v137.wrapping_add((((v138 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v143 = v21.wrapping_add(16u64);
					v144 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v21 as u64)) as *mut u32).write_unaligned(v144.wrapping_add(1u32));
					(((v143.wrapping_add((((v144 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v24);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v122 = (cx.fp as u64).wrapping_add(6916);
			v123 = (((v21 as u64)) as *const u32).read_unaligned();
			(((v122 as u64)) as *mut u32).write_unaligned(v123);
			if v39 {
				if v27 {
					v165 = 0u32;
					'l43: loop {
						'b59: {
							v170 = (((v20.wrapping_add(((64u32.wrapping_add(v165.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v170 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v39 {
									v182 = v21.wrapping_add(36u64);
									v183 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v182.wrapping_add((((v183 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v170);
									v188 = v21.wrapping_add(16u64);
									v189 = (((v21 as u64)) as *const u32).read_unaligned();
									v192 = v188.wrapping_add((((v189 as u64)).wrapping_mul(4u64)));
									v193 = v21.wrapping_add(56u64);
									v194 = (((v21 as u64)) as *const u32).read_unaligned();
									v198 = iea442454eaee5492(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v165, v193.wrapping_add((((v194 as u64)).wrapping_mul(32u64))));
									(((v192 as u64)) as *mut u32).write_unaligned(v198);
									v200 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v21 as u64)) as *mut u32).write_unaligned(v200.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v39 {
							v205 = v165.wrapping_add(1u32);
							if v39 {
								if ((v205 < v26)) {
									v165 = v205;
									continue 'l43;
								} else {
									break 'b37;
								}
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
				} else {
					break 'b37;
				}
			} else {
				break 'b37;
			}
		}
		if v39 {
			'b64: {
				v213 = (cx.fp as u64).wrapping_add(6924);
				(((v213 as u64)) as *mut u32).write_unaligned(0u32);
				if v39 {
					if v27 {
						v217 = 0u32;
						'l70: loop {
							'b82: {
								v219 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v220 = (v219 != 0u32);
								if v220 {
									v236 = (((v20.wrapping_add(((64u32.wrapping_add(v217.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v237 = (v236 == 32u32);
									v240 = v237;
									break 'b82;
								} else {
									v240 = v220;
									break 'b82;
								}
							}
							'b85: {
								if v240 {
									v244 = 1u32;
									break 'b85;
								} else {
									v244 = 0u32;
									break 'b85;
								}
							}
							v245 = (((v213 as u64)) as *const u32).read_unaligned();
							(((v213 as u64)) as *mut u32).write_unaligned(v245.wrapping_add(v244));
							if v39 {
								v249 = v217.wrapping_add(1u32);
								if v39 {
									if ((v249 < v26)) {
										v217 = v249;
										continue 'l70;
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
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v222 = (cx.fp as u64).wrapping_add(6920);
				v223 = (((v213 as u64)) as *const u32).read_unaligned();
				v225 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v225 == 3u32)) {
					v259 = v24;
					break 'b79;
				} else {
					v259 = 0u32;
					break 'b79;
				}
			}
			(((v222 as u64)) as *mut u32).write_unaligned(v223.wrapping_add(v259));
			v262 = (cx.fp as u64).wrapping_add(15872);
			core::ptr::copy((v21 as u64) as *const u8, (v262 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `ch_fn_pattern`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifda86b7d126a5c29(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: u32;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v122: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v154: u32;
	'b5: {
		v0 = k;
		sta_u32(a5, v0, splat(4294967295u32 as u32));
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = i70260f5eed751f70(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v20, a0, a1, v23);
			sta_u32(a5, v20, v24);
			v26 = lda_u32(a5, v20);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = lda_u32(a5, v31);
				v38 = i14a7a20937bf9c8b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v31, a0, v37);
				v40 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
				(v43, v44, v45) = (v31, 0u32, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(splat(v44 as u32), v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, splat(if ((v44 < 2u32)) { u32::MAX } else { 0 }));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, splat(v44 as u32), splat(1u32.wrapping_sub(v44) as u32)).0[r], vdupq_n_u32(31))))))), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v86 = v44.wrapping_add(1u32);
									(v43, v44, v45) = (v83, v86, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v89 = and_r(v48, v40);
						v91 = ceq_r(v89, v40);
						v92 = and_r(v54, v91);
						v93 = bsl_r(v92, splat(0u32 as u32), splat(4294967295u32 as u32));
						v94 = orr_r(v53, v92);
						v95 = bic_r(v54, v94);
						v96 = any(&v95);
						if v96 {
							v100 = and_r(v40, mvn_r(v48));
							v103 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v108 = orr_r(v103, cne_r(and_r(v100, sub_r(v100, splat(1u32 as u32))), splat(0u32 as u32)));
							v109 = and_r(v95, v108);
							v110 = bsl_r(v109, splat(4294967295u32 as u32), v93);
							v111 = orr_r(v94, v109);
							v112 = bic_r(v95, v111);
							v113 = any(&v112);
							if v113 {
								'b26: {
									if v113 {
										(v118, v119, v120, v121) = (v112, 1u32, v110, v111);
										'l25: loop {
											v122 = lda_u32(a5, v118);
											v123 = 1u32.wrapping_add(v119);
											v125 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v122));
											v130 = lda_u32(add64(a0, cat_w(add_r(v125, splat(4u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 1]))), v118);
											v131 = cne_r(v130, splat(0u32 as u32));
											v134 = and_r(v131, ceq_r(and_r(v130, splat(15u32 as u32)), v89));
											v140 = and_r(v134, ceq_r(v100, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)).0[r], vdupq_n_u32(31))))))));
											v141 = and_r(v118, v140);
											v142 = bsl_r(v141, splat(v119 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v154 = v119.wrapping_add(1u32);
												if v145 {
													if ((v154 < 3u32)) {
														(v118, v119, v120, v121) = (v144, v154, v142, v143);
														continue 'l25;
													} else {
														(v147, v148) = (v143, v142);
														break 'b26;
													}
												} else {
													(v147, v148) = (v143, v142);
													break 'b26;
												}
											} else {
												(v147, v148) = (v143, v142);
												break 'b26;
											}
										}
									} else {
										(v147, v148) = (v111, v110);
										break 'b26;
									}
								}
								v149 = bic_r(v112, v147);
								v150 = bsl_r(v149, splat(4294967295u32 as u32), v148);
								v35 = v150;
								break 'b5;
							} else {
								v35 = v110;
								break 'b5;
							}
						} else {
							v35 = v93;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd2a753724f966c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: R<1>;
	let mut v139: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v7, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v7, v98);
		v100 = bic_r(v7, v99);
		v101 = any(&v100);
		if v101 {
			v112 = (cx.fp as u64).wrapping_add(19968);
			v114 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v100, v53, v114);
			v117 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v118 = (((v70 as u64)) as *const u32).read_unaligned();
			v119 = (cx.fp as u64).wrapping_add(21760);
			i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v100, v67, v115, 0u64, 2u32, v117, v118, 0u64);
			v121 = (cx.fp as u64).wrapping_add(28160);
			core::ptr::copy((v121 as u64) as *const u8, (v119 as u64) as *mut u8, 56);
			core::ptr::copy((v119 as u64) as *const u8, (v112 as u64) as *mut u8, 56);
			v124 = icfdf663646d02b98(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v100, splat64(v112 as u64), v81);
			v126 = ceq_r(v124, R([vdupq_n_u32(0); 1]));
			v127 = and_r(v100, v126);
			v128 = orr_r(v99, v127);
			v129 = bic_r(v100, v128);
			v130 = any(&v129);
			if v130 {
				v134 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v135 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v53, v134);
				v137 = { let b = bits(&v129); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v135.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v137));
				{ let i = words1(v139); stj_u32(v129, v81, |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdf0b07222d4e31a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v16 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v18 = ceq_r(v16, splat(17u32 as u32));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v22 = icb5d758249245ab3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3);
			v27 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v19);
			v29 = clt_r(v22, v27);
			v30 = bic_r(v19, v29);
			v31 = bsl_r(v30, v27, v22);
			(v34, v35) = (v19, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat(v11 as u32));
			break 'b3;
		}
	}
	'b6: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			v39 = if19ddd9942086e39(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, a1, a2, a3);
			v44 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v36);
			v46 = clt_r(v39, v44);
			v47 = bic_r(v36, v46);
			v49 = bsl_r(v36, bsl_r(v47, v44, v39), v35);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v35;
			break 'b6;
		}
	}
	return v52;
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdfb56476b1e3cc4(cx: Cx) {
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
	ie557c1afa95beaa5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife1f43cf1784de7f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife332af4612aac73(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(0u64 as u64)), v3);
			v16 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<1, 2>(cat_w(v14, R([vdupq_n_u32(0); 1]))), splat(63)));
				v30 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = ia51f675b8403b51f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `po_line_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife37001d810caf67(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v93: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v111: R<1>;
	let mut v133: bool;
	let mut v120: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v161: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v135: R<2>;
	let mut v183: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v195: R<2>;
	let mut v201: R<2>;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v210: R<1>;
	let mut v206: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v253: u32;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v237: R<2>;
	let mut v240: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v250: u32;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v42 = lda_u32(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 1]))), v3);
		v44 = sx64(v42);
		v48 = lda_u32(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v50 = sx64(v48);
		v51 = add64(a0, splat64(176u64 as u64));
		v52 = lda_u32(v51, v3);
		v54 = ceq_r(v52, splat(4294967295u32 as u32));
		v55 = bic_r(v3, v54);
		v56 = any(&v55);
		if v56 {
			v58 = lda_u32(v51, v55);
			v59 = (words1(v58)[first(&v55) & 7] as u32);
			v60 = i6077b679c1f03e94(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v55, a0, v59, v44, v50);
			v61 = bsl_r(v55, v60, splat(4294967295u32 as u32));
			v64 = v61;
			break 'b3;
		} else {
			v64 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = bic_r(v3, v66);
		v68 = any(&v67);
		if v68 {
			v70 = lda_u32(v51, v67);
			v71 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v67, a0, v70, v64, splat(2u32 as u32));
			v72 = bsl_w(v67, v71, splat64((0i64 as i64) as u64));
			v75 = v72;
			break 'b6;
		} else {
			v75 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	v79 = lda_u32(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v81 = ceq_r(v79, splat(2u32 as u32));
	v82 = bic_r(v3, v81);
	v83 = bsl_r(v82, splat(0u32 as u32), splat(1u32 as u32));
	v85 = add_r(splat(336u32 as u32), mul_r(splat(3240u32 as u32), a4));
	v86 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v44, v50, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
	(v88, v89, v90) = (v3, v86, splat(0u32 as u32));
	'l7: loop {
		'b12: {
			v91 = any(&v88);
			if v91 {
				v100 = cne_r(v89, splat(4294967295u32 as u32));
				v101 = and_r(v88, v100);
				v102 = any(&v101);
				if v102 {
					'b16: {
						v106 = clt_r(v90, splat(64u32 as u32));
						v107 = and_r(v101, v106);
						v108 = any(&v107);
						if v108 {
							v111 = add_r(v85, splat(1704u32 as u32));
							sta_u32(add64(a3, cat_w(add_r(v111, mul_r(splat(4u32 as u32), v90)), R([vdupq_n_u32(0); 1]))), v107, v89);
							break 'b16;
						} else {
							break 'b16;
						}
					}
					v120 = bsl_r(v101, add_r(v90, splat(1u32 as u32)), v90);
					if v102 {
						v122 = add64(a0, splat64(180u64 as u64));
						v123 = lda_u32(v122, v101);
						v124 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v101, a0, v123, v89, splat(2u32 as u32));
						v125 = lda_u32(v122, v101);
						v126 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v101, a0, v125, v89, splat(3u32 as u32));
						v127 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v101, a0, v44, v50, splat(if false { u32::MAX } else { 0 }), v124, v126);
						(v88, v89, v90) = (v101, v127, v120);
						continue 'l7;
					} else {
						v93 = v120;
						break 'b12;
					}
				} else {
					v93 = v90;
					break 'b12;
				}
			} else {
				v93 = v90;
				break 'b12;
			}
		}
		v95 = clt_r(v93, splat(64u32 as u32));
		v96 = bic_r(v3, v95);
		v97 = bsl_r(v96, splat(64u32 as u32), v93);
		(v130, v131, v132) = (v3, 0u32, splat(0u32 as u32));
		'l15: loop {
			'b23: {
				v133 = any(&v130);
				if v133 {
					v156 = clt_r(splat(v131 as u32), v97);
					v157 = and_r(v130, v156);
					v158 = any(&v157);
					if v158 {
						'b26: {
							v161 = add_r(v85, splat(1704u32 as u32));
							v166 = lda_u32(add64(a3, cat_w(add_r(v161, splat(4u32.wrapping_mul(v131) as u32)), R([vdupq_n_u32(0); 1]))), v157);
							v167 = add64(a0, splat64(180u64 as u64));
							v168 = lda_u32(v167, v157);
							v169 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v157, a0, v168, v166, splat(2u32 as u32));
							v170 = lda_u32(v167, v157);
							v171 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v157, a0, v170, v166, splat(3u32 as u32));
							v172 = iab7a5e3bae83f580(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v157, a0, v44, v50, v169, v171);
							v175 = cgt_r(add_r(v132, v172), splat(128u32 as u32));
							v176 = and_r(v157, v175);
							v177 = any(&v176);
							if v177 {
								v183 = add64(a3, cat_w(add_r(add_r(v85, splat(1960u32 as u32)), splat(v131 as u32)), R([vdupq_n_u32(0); 1])));
								sta_u8(v183, v176, splat(((255u32 as u8)) as u32));
								v188 = v176;
								break 'b26;
							} else {
								v188 = v13;
								break 'b26;
							}
						}
						'b30: {
							v189 = bic_r(v157, v188);
							v190 = any(&v189);
							if v190 {
								v195 = add64(a3, cat_w(add_r(add_r(v85, splat(1960u32 as u32)), splat(v131 as u32)), R([vdupq_n_u32(0); 1])));
								sta_u8(v195, v189, and_r(v172, splat(0xff)));
								v201 = add64(a3, cat_w(add_r(add_r(v85, splat(2024u32 as u32)), splat(v131 as u32)), R([vdupq_n_u32(0); 1])));
								sta_u8(v201, v189, and_r(v132, splat(0xff)));
								(v208, v209, v210) = (v189, 0u32, v132);
								'l29: loop {
									v211 = any(&v208);
									if v211 {
										v214 = clt_r(splat(v209 as u32), v172);
										v215 = and_r(v208, v214);
										v216 = any(&v215);
										if v216 {
											'b39: {
												v219 = ie97e2f195c13afcf(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v215, a0, a1, v44, v50, v166, splat(v209 as u32));
												v220 = fla((cx.fp as u64).wrapping_add(12288), 8);
												{ let i = words1(iota(0)); stj_u64(v215, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v223 = ceq_r(v219, splat(4294967295u32 as u32));
												v224 = bic_r(v215, v223);
												v225 = any(&v224);
												if v225 {
													v229 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v224, a0, v44, cat_w(v219, R([vdupq_n_u32(0); 1])), v220);
													v230 = bsl_r(v224, v229, splat(0u32 as u32));
													v233 = v230;
													break 'b39;
												} else {
													v233 = splat(0u32 as u32);
													break 'b39;
												}
											}
											v237 = add64(a3, cat_w(add_r(add_r(v85, splat(2088u32 as u32)), v210), R([vdupq_n_u32(0); 1])));
											sta_u8(v237, v215, and_r(v233, splat(0xff)));
											v240 = add_r(v85, splat(2216u32 as u32));
											v244 = add64(a3, cat_w(add_r(v240, mul_r(splat(8u32 as u32), v210)), R([vdupq_n_u32(0); 1])));
											v245 = ld64n((cx.fp as u64).wrapping_add(12288) as u64);
											sta_u64(v244, v215, v245);
											v248 = bsl_r(v215, add_r(v210, splat(1u32 as u32)), v210);
											if v216 {
												v250 = v209.wrapping_add(1u32);
												(v208, v209, v210) = (v215, v250, v248);
												continue 'l29;
											} else {
												v206 = v248;
												break 'b30;
											}
										} else {
											v206 = v210;
											break 'b30;
										}
									} else {
										v206 = v210;
										break 'b30;
									}
								}
							} else {
								v206 = v132;
								break 'b30;
							}
						}
						if v158 {
							v253 = v131.wrapping_add(1u32);
							(v130, v131, v132) = (v157, v253, v206);
							continue 'l15;
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				} else {
					break 'b23;
				}
			}
			v135 = fla((cx.fp as u64).wrapping_add(12800), 64);
			{ let i = words1(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v3, a2, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v3, a3, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v3, v44, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v3, v50, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v3, v75, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v3, v83, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v3, v93, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v3, v85, |j| (((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			return ;
		}
	}
}

/// `row_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife44158da8f82bf5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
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
	let mut v46: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(splat(v19 as u32), v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a1, a2, splat(v19 as u32));
					v36 = i4880e1ad8ab4d5f4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, a3, splat(v19 as u32));
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v19.wrapping_add(1u32);
						(v18, v19, v20, v21) = (v42, v46, v40, v41);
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

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife5882b3dfa49e06(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v20: i64;
	let mut v27: u64;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v153: R<2>;
	let mut v164: R<1>;
	let mut v165: u32;
	let mut v162: R<2>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: i64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v229: bool;
	let mut v218: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v231: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v401: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v277: bool;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v420: R<1>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v426: u64;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: u64;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v296: u64;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v393: u32;
	let mut v396: R<1>;
	let mut v493: u32;
	v6 = k;
	v20 = 0i64;
	v27 = 0u64;
	v35 = add64(a0, splat64(336u64 as u64));
	v36 = lda_u32(v35, v6);
	v37 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v36); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v38 = lda_u32(v35, v6);
	v39 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v38); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v40 = add64(a0, splat64(248u64 as u64));
	v42 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v43 = ibf59442ce718de9c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v40, v42, v37);
	v45 = ceq_r(v43, splat(0u32 as u32));
	v46 = and_r(v6, v45);
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla((cx.fp as u64).wrapping_add(12544), 32);
			v52 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
			v54 = ceq_r(v52, splat(2u32 as u32));
			v55 = bic_r(v47, v54);
			v56 = mul_r(v39, splat(128u32 as u32));
			v58 = bsl_r(v55, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v56.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v59 = fla((cx.fp as u64).wrapping_add(13568), 32);
			v60 = (l64(v40)[first(&v47) & 7] as u64);
			v62 = eq64(v40, splat64(v60 as u64));
			v63 = bic_r(v47, v62);
			v64 = any(&v63);
			if v64 {
				ib710c4f73934147c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, v40, v37, splat(0u32 as u32), v58);
				v68 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			} else {
				i64ecbc8aa47b2531(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, v60, v37, splat(0u32 as u32), v58);
				v72 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v47, 32);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v80 = sub_r(v56, v77);
			v81 = add_r(v80, splat(128u32 as u32));
			v83 = clt_r(v79, v81);
			v84 = bic_r(v47, v83);
			v85 = bsl_r(v84, v81, v79);
			v86 = ceq_r(v43, splat(6u32 as u32));
			v87 = ie26ea8b51b98e9db(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, a0, v50, splat(0u32 as u32));
			v88 = fla((cx.fp as u64).wrapping_add(48896), 32);
			cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v47, 32);
			v90 = v86;
			v91 = and_r(v47, v90);
			v92 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
			v95 = and_r(v86, ceq_r(v92, splat(0u32 as u32)));
			v96 = and_r(v47, v95);
			v97 = bic_r(v47, v95);
			v98 = any(&v96);
			if v98 {
				v100 = fla((cx.fp as u64).wrapping_add(48912), 32);
				v101 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
				v103 = i16c2ceb55e00fd64(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v96, a0, add_r(v101, splat(0u32 as u32)), splat(0u32 as u32));
				v106 = v103;
				break 'b8;
			} else {
				v106 = splat64(v20 as u64);
				break 'b8;
			}
		}
		'b11: {
			v107 = bsl_w(v97, splat64((0i64 as i64) as u64), v106);
			v108 = sub_r(v79, splat(1u32 as u32));
			v109 = ie26ea8b51b98e9db(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, a0, v50, v108);
			cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v47, 32);
			v111 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
			v114 = and_r(v86, ceq_r(v111, splat(0u32 as u32)));
			v115 = and_r(v47, v114);
			v116 = bic_r(v47, v114);
			v117 = any(&v115);
			if v117 {
				v119 = fla((cx.fp as u64).wrapping_add(48912), 32);
				v120 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
				v122 = i16c2ceb55e00fd64(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v115, a0, add_r(v120, v108), splat(0u32 as u32));
				v125 = v122;
				break 'b11;
			} else {
				v125 = splat64(v20 as u64);
				break 'b11;
			}
		}
		'b14: {
			v126 = bsl_w(v116, splat64((0i64 as i64) as u64), v125);
			v127 = cgt_r(v80, splat(0u32 as u32));
			v128 = v127;
			v129 = and_r(v47, v128);
			v130 = bic_r(v47, v128);
			v131 = any(&v129);
			if v131 {
				v134 = ie26ea8b51b98e9db(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, a0, v50, sub_r(v80, splat(1u32 as u32)));
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat64(v20 as u64);
				break 'b14;
			}
		}
		'b19: {
			v138 = bsl_w(v130, splat64((0i64 as i64) as u64), v137);
			if v131 {
				'b20: {
					v140 = sub_r(v80, splat(1u32 as u32));
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v129, 32);
					v142 = and_r(v129, v90);
					v143 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
					v146 = and_r(v86, ceq_r(v143, splat(0u32 as u32)));
					v147 = and_r(v129, v146);
					v148 = bic_r(v129, v146);
					v149 = any(&v147);
					if v149 {
						v155 = fla((cx.fp as u64).wrapping_add(48912), 32);
						v156 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
						v158 = i16c2ceb55e00fd64(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v147, a0, add_r(v156, v140), splat(0u32 as u32));
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat64(v20 as u64);
						break 'b20;
					}
				}
				v162 = bsl_w(v148, splat64((0i64 as i64) as u64), v161);
				v152 = v162;
				break 'b19;
			} else {
				v152 = splat64(v20 as u64);
				break 'b19;
			}
		}
		v153 = bsl_w(v130, splat64((0i64 as i64) as u64), v152);
		(v164, v165) = (v47, 0u32);
		'l21: loop {
			'b26: {
				v166 = any(&v164);
				if v166 {
					v169 = clt_r(splat(v165 as u32), v43);
					v170 = and_r(v164, v169);
					v171 = any(&v170);
					if v171 {
						v174 = fla((cx.fp as u64).wrapping_add(15360), 48);
						v175 = (v165 as u64);
						v176 = v175.wrapping_mul(8u64);
						v177 = add64(v174, splat64(v176 as u64));
						v178 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v165, v87, v107);
						{ let i = words1(iota(0)); stj_u64(v170, v178, |j| (((cx.fp as u64).wrapping_add(15360).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v180 = fla((cx.fp as u64).wrapping_add(16896), 48);
						v181 = add64(v180, splat64(v176 as u64));
						v182 = ld_u64(((cx.fp as u64).wrapping_add(15360).wrapping_add((v176 as u64))) as *const u8, iota(0), 48);
						v183 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v165, v109, v126);
						v184 = i9711bf3ab9c04d1a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v182, v183, v79);
						{ let i = words1(iota(0)); stj_u64(v170, v184, |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v186 = fla((cx.fp as u64).wrapping_add(18432), 48);
						{ let i = words1(iota(0)); stj_u64(v170, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18432).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v189 = fla((cx.fp as u64).wrapping_add(19968), 48);
						v190 = add64(v189, splat64(v176 as u64));
						v191 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words1(iota(0)); stj_u64(v170, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(19968).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v193 = fla((cx.fp as u64).wrapping_add(21504), 48);
						v194 = add64(v193, splat64(v176 as u64));
						v195 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v165, v138, v153);
						{ let i = words1(iota(0)); stj_u64(v170, v195, |j| (((cx.fp as u64).wrapping_add(21504).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v197 = fla((cx.fp as u64).wrapping_add(23040), 48);
						v198 = add64(v197, splat64(v176 as u64));
						{ let i = words1(iota(0)); stj_u64(v170, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(23040).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v201 = fla((cx.fp as u64).wrapping_add(26112), 48);
						{ let i = words1(iota(0)); stj_u64(v170, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v204 = fla((cx.fp as u64).wrapping_add(24576), 48);
						{ let i = words1(iota(0)); stj_u64(v170, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24576).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v207 = fla((cx.fp as u64).wrapping_add(27648), 48);
						{ let i = words1(iota(0)); stj_u64(v170, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v210 = fla((cx.fp as u64).wrapping_add(29184), 24);
						v211 = v175.wrapping_mul(4u64);
						{ let i = words1(iota(0)); stj_u32(v170, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(29184).wrapping_add((v211 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v214 = bic_r(v170, v46);
						v215 = any(&v214);
						if v215 {
							v218 = v165.wrapping_add(1u32);
							(v164, v165) = (v214, v218);
							continue 'l21;
						} else {
							(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
							break 'b26;
						}
					} else {
						(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
						break 'b26;
					}
				} else {
					(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
					break 'b26;
				}
			}
			'l26: loop {
				'b33: {
					v229 = any(&v221);
					if v229 {
						v234 = clt_r(v222, v85);
						v235 = and_r(v221, v234);
						v236 = any(&v235);
						if v236 {
							'b37: {
								v239 = ie26ea8b51b98e9db(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v235, a0, v50, v222);
								cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v235, 32);
								v241 = and_r(v235, v90);
								v242 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
								v245 = and_r(v86, ceq_r(v242, splat(0u32 as u32)));
								v246 = and_r(v235, v245);
								v247 = bic_r(v235, v245);
								v248 = any(&v246);
								if v248 {
									v251 = fla((cx.fp as u64).wrapping_add(48912), 32);
									v252 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
									v254 = i16c2ceb55e00fd64(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v246, a0, add_r(v252, v222), splat(0u32 as u32));
									v257 = v254;
									break 'b37;
								} else {
									v257 = splat64(v20 as u64);
									break 'b37;
								}
							}
							v258 = bsl_w(v247, splat64((0i64 as i64) as u64), v257);
							v259 = v239;
							v262 = sub64(v259, v258);
							v263 = eor_r(v239, v258);
							v269 = bsl_r(v235, orr_r(v223, and_r(v86, lt64s(and_r(v263, eor_r(v239, v262)), splat64((0i64 as i64) as u64)))), v223);
							(v271, v272, v273, v274, v275, v276) = (v235, 0u32, v225, v226, v227, v228);
							'l40: loop {
								'b49: {
									v277 = any(&v271);
									if v277 {
										v288 = clt_r(splat(v272 as u32), v43);
										v289 = and_r(v271, v288);
										v290 = any(&v289);
										if v290 {
											v293 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v272, v239, v258);
											v294 = fla((cx.fp as u64).wrapping_add(18432), 48);
											v295 = (v272 as u64);
											v296 = v295.wrapping_mul(8u64);
											v297 = add64(v294, splat64(v296 as u64));
											v298 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v300 = lt64s(v293, v298);
											v301 = bic_r(v289, v300);
											v302 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, bsl_w(v301, v302, v293), |j| (((cx.fp as u64).wrapping_add(18432).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v305 = fla((cx.fp as u64).wrapping_add(19968), 48);
											v306 = add64(v305, splat64(v296 as u64));
											v307 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v309 = lt64s(v307, v293);
											v310 = bic_r(v289, v309);
											v311 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, bsl_w(v310, v311, v293), |j| (((cx.fp as u64).wrapping_add(19968).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v314 = fla((cx.fp as u64).wrapping_add(29184), 24);
											v315 = v295.wrapping_mul(4u64);
											v316 = add64(v314, splat64(v315 as u64));
											v317 = ceq_r(v224, R([vdupq_n_u32(0); 1]));
											v318 = v317;
											v319 = bic_r(v289, v318);
											v320 = fla((cx.fp as u64).wrapping_add(21504), 48);
											v321 = add64(v320, splat64(v296 as u64));
											v322 = ld_u64(((cx.fp as u64).wrapping_add(21504).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v325 = orr_r(v317, ne64(v293, v322));
											v326 = bic_r(v289, v325);
											v327 = bsl_r(v326, splat(0u32 as u32), splat(1u32 as u32));
											v328 = ld_u32(((cx.fp as u64).wrapping_add(29184).wrapping_add((v315 as u64))) as *const u8, iota(0), 24);
											{ let i = words1(iota(0)); stj_u32(v289, add_r(v328, v327), |j| (((cx.fp as u64).wrapping_add(29184).wrapping_add((v315 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v289, v293, |j| (((cx.fp as u64).wrapping_add(21504).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v332 = fla((cx.fp as u64).wrapping_add(33536), 16);
											v333 = fla((cx.fp as u64).wrapping_add(15360), 48);
											v335 = ld_u64(((cx.fp as u64).wrapping_add(15360).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v336 = fla((cx.fp as u64).wrapping_add(16896), 48);
											v338 = ld_u64(((cx.fp as u64).wrapping_add(16896).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v339 = fla((cx.fp as u64).wrapping_add(34048), 16);
											i56a74e98ed02d5bd(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v293, v335, v222, v338);
											v341 = fla((cx.fp as u64).wrapping_add(41984), 16);
											cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(41984), &v289, 16);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(34048), &v289, 16);
											v344 = fla((cx.fp as u64).wrapping_add(34560), 16);
											v345 = fla((cx.fp as u64).wrapping_add(23040), 48);
											v346 = add64(v345, splat64(v296 as u64));
											v347 = ld_u64(((cx.fp as u64).wrapping_add(23040).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, v347, |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v349 = fla((cx.fp as u64).wrapping_add(34568), 16);
											v350 = fla((cx.fp as u64).wrapping_add(26112), 48);
											v351 = add64(v350, splat64(v296 as u64));
											v352 = ld_u64(((cx.fp as u64).wrapping_add(26112).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, v352, |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v354 = fla((cx.fp as u64).wrapping_add(35072), 16);
											v355 = fla((cx.fp as u64).wrapping_add(24576), 48);
											v356 = add64(v355, splat64(v296 as u64));
											v357 = ld_u64(((cx.fp as u64).wrapping_add(24576).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, v357, |j| (((cx.fp as u64).wrapping_add(35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v359 = fla((cx.fp as u64).wrapping_add(35080), 16);
											v360 = fla((cx.fp as u64).wrapping_add(27648), 48);
											v361 = add64(v360, splat64(v296 as u64));
											v362 = ld_u64(((cx.fp as u64).wrapping_add(27648).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v289, v362, |j| (((cx.fp as u64).wrapping_add(35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v364 = fla((cx.fp as u64).wrapping_add(35584), 16);
											iba3d60b0924ffdbe(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v344, v332);
											v366 = fla((cx.fp as u64).wrapping_add(38912), 16);
											cpyb((cx.fp as u64).wrapping_add(35584), (cx.fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(35584), &v289, 16);
											v370 = ld_u64(((cx.fp as u64).wrapping_add(35584).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v372 = ld_u64(((cx.fp as u64).wrapping_add(35584).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v373 = bsl_w(v289, v370, v273);
											v374 = bsl_w(v289, v372, v274);
											v375 = fla((cx.fp as u64).wrapping_add(36096), 16);
											i667ee7253273075a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v354, v332);
											cpyb((cx.fp as u64).wrapping_add(36096), (cx.fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(36096), &v289, 16);
											v380 = ld_u64(((cx.fp as u64).wrapping_add(36096).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v382 = ld_u64(((cx.fp as u64).wrapping_add(36096).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v383 = bsl_w(v289, v380, v275);
											v384 = bsl_w(v289, v382, v276);
											{ let i = words1(iota(0)); stj_u64(v289, v373, |j| (((cx.fp as u64).wrapping_add(23040).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v289, v374, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v289, v383, |j| (((cx.fp as u64).wrapping_add(24576).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v289, v384, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v389 = bic_r(v289, v46);
											v390 = any(&v389);
											if v390 {
												v393 = v272.wrapping_add(1u32);
												(v271, v272, v273, v274, v275, v276) = (v389, v393, v373, v374, v383, v384);
												continue 'l40;
											} else {
												(v279, v280, v281, v282) = (v373, v374, v383, v384);
												break 'b49;
											}
										} else {
											(v279, v280, v281, v282) = (v273, v274, v275, v276);
											break 'b49;
										}
									} else {
										(v279, v280, v281, v282) = (v273, v274, v275, v276);
										break 'b49;
									}
								}
								v283 = bic_r(v235, v46);
								v284 = bsl_r(v283, splat(if true { u32::MAX } else { 0 }), v224);
								v285 = any(&v283);
								if v285 {
									v396 = add_r(v222, splat(1u32 as u32));
									(v221, v222, v223, v224, v225, v226, v227, v228) = (v283, v396, v269, v284, v279, v280, v281, v282);
									continue 'l26;
								} else {
									v231 = v269;
									break 'b33;
								}
							}
						} else {
							v231 = v223;
							break 'b33;
						}
					} else {
						v231 = v223;
						break 'b33;
					}
				}
				(v399, v400) = (v47, 0u32);
				'l36: loop {
					v401 = any(&v399);
					if v401 {
						v404 = clt_r(splat(v400 as u32), v43);
						v405 = and_r(v399, v404);
						v406 = any(&v405);
						if v406 {
							'b50: {
								v409 = fla((cx.fp as u64).wrapping_add(37376), 104);
								cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 104), l64(v40), &v405, 104);
								v411 = fla((cx.fp as u64).wrapping_add(37412), 104);
								v412 = ld_u32(((cx.fp as u64).wrapping_add(37412)) as *const u8, iota(0), 104);
								v413 = fla((cx.fp as u64).wrapping_add(37464), 104);
								v414 = ld_u32(((cx.fp as u64).wrapping_add(37464)) as *const u8, iota(0), 104);
								v420 = add_r(v412, mul_r(add_r(mul_r(add_r(mul_r(v37, v414), v39), splat(6u32 as u32)), splat(v400 as u32)), splat(64u32 as u32)));
								v421 = lda_u64(v40, v405);
								v423 = add64(v421, cat_w(v420, R([vdupq_n_u32(0); 1])));
								v424 = fla((cx.fp as u64).wrapping_add(18432), 48);
								v425 = (v400 as u64);
								v426 = v425.wrapping_mul(8u64);
								v428 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v423, v405, v428);
								v430 = lda_u64(v40, v405);
								v433 = add64(v430, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v434 = fla((cx.fp as u64).wrapping_add(19968), 48);
								v436 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v433, v405, v436);
								v438 = lda_u64(v40, v405);
								v441 = add64(v438, cat_w(add_r(v420, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v442 = fla((cx.fp as u64).wrapping_add(23040), 48);
								v444 = ld_u64(((cx.fp as u64).wrapping_add(23040).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v441, v405, v444);
								v446 = lda_u64(v40, v405);
								v449 = add64(v446, cat_w(add_r(v420, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v450 = fla((cx.fp as u64).wrapping_add(26112), 48);
								v452 = ld_u64(((cx.fp as u64).wrapping_add(26112).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v449, v405, v452);
								v454 = lda_u64(v40, v405);
								v457 = add64(v454, cat_w(add_r(v420, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v458 = fla((cx.fp as u64).wrapping_add(24576), 48);
								v460 = ld_u64(((cx.fp as u64).wrapping_add(24576).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v457, v405, v460);
								v462 = lda_u64(v40, v405);
								v465 = add64(v462, cat_w(add_r(v420, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v466 = fla((cx.fp as u64).wrapping_add(27648), 48);
								v468 = ld_u64(((cx.fp as u64).wrapping_add(27648).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v465, v405, v468);
								v470 = lda_u64(v40, v405);
								v473 = add64(v470, cat_w(add_r(v420, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v474 = fla((cx.fp as u64).wrapping_add(29184), 24);
								v475 = v425.wrapping_mul(4u64);
								v477 = ld_u32(((cx.fp as u64).wrapping_add(29184).wrapping_add((v475 as u64))) as *const u8, iota(0), 24);
								v478 = (v400 == 0u32);
								if v478 {
									v481 = bsl_r(v405, v231, splat(if v478 { u32::MAX } else { 0 }));
									v484 = v481;
									break 'b50;
								} else {
									v484 = splat(if v478 { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v485 = v484;
							v486 = bic_r(v405, v485);
							sta_u32(v473, v405, orr_r(v477, bsl_r(v486, splat(0u32 as u32), splat(65536u32 as u32))));
							v490 = bic_r(v405, v46);
							v491 = any(&v490);
							if v491 {
								v493 = v400.wrapping_add(1u32);
								(v399, v400) = (v490, v493);
								continue 'l36;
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

/// `consolidate_encplan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife74d77043486854(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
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
	let mut v46: u64;
	let mut v48: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		iee03e93c085ee3bb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v46 = (((v34 as u64)) as *const u64).read_unaligned();
		v48 = (((v46.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v48 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			if ((v44 != 0u32)) {
				v54 = 1u32;
				break 'b3;
			} else {
				v54 = 0u32;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifefe647a505c0176(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v10 = id15618642c4c58b0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<1, 2>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<1, 2>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff045e865c06f23c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `po_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff1c566dab7dd3f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: i64;
	let mut v18: i64;
	let mut v21: u32;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v28: R<1>;
	'b3: {
		v0 = k;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v18 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		if ((a2 < 64u32)) {
			v21 = v14.wrapping_add(1704u32);
			v26 = (((v12.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = splat(v26 as u32);
			break 'b3;
		} else {
			v28 = ieef938b4aeb395ff(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat64(v16 as u64), splat64(v18 as u64), a2);
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff31b99427bd0821(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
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
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_instance`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb9b014e026743a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v56: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffdabbeceaf0a844(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i8aeac0358deca44e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v61);
	return;
}


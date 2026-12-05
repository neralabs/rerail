//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcd791811c813085(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v41: bool;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: bool;
	let mut v46: bool;
	let mut v50: bool;
	let mut v116: bool;
	let mut v47: bool;
	let mut v52: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: bool;
	let mut v119: bool;
	let mut v122: bool;
	let mut v108: u32;
	let mut v64: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v66: bool;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v91: u32;
	let mut v94: u64;
	let mut v98: u32;
	let mut v100: bool;
	let mut v68: bool;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v135: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v104: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u32;
	let mut v162: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v170: u32;
	let mut v179: u32;
	let mut v180: u32;
	let mut v224: u64;
	let mut v192: u64;
	let mut v193: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v208: u32;
	let mut v210: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v230: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v216: u32;
	let mut v232: u32;
	let mut v233: bool;
	let mut v278: u32;
	let mut v249: u32;
	let mut v250: u32;
	let mut v252: bool;
	let mut v255: bool;
	let mut v256: u32;
	let mut v281: u64;
	let mut v258: u32;
	let mut v262: u32;
	let mut v260: u32;
	let mut v263: u32;
	let mut v268: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(6656);
		(((v22 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31, v32) = (0u32, v8, false);
			'l3: loop {
				'b9: {
					v37 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					v38 = if any(&v4) { v37 } else { v31 };
					if ((v38 != 8u32)) {
						v46 = v32;
						break 'b9;
					} else {
						v50 = any(&v4);
						if v50 {
							v52 = v22.wrapping_add(56u64);
							v53 = (((v22 as u64)) as *const u32).read_unaligned();
							v57 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v30, v52.wrapping_add((((v53 as u64)).wrapping_mul(32u64))));
							v58 = (v57 == v25);
							(v61, v62, v63) = (v4, 0u32, v58);
							'l16: loop {
								'b28: {
									v64 = any(&v61);
									if v64 {
										v86 = splat(if ((((v62 < v57)) & v63)) { u32::MAX } else { 0 });
										v87 = and_r(v61, v86);
										v88 = any(&v87);
										if v88 {
											v91 = (((v22 as u64)) as *const u32).read_unaligned();
											v94 = v52.wrapping_add((((v91 as u64)).wrapping_mul(32u64)));
											v98 = (((v94.wrapping_add((((v62 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v100 = if any(&v87) { ((v98 == v62)) } else { v63 };
											if v88 {
												v104 = if any(&v87) { v62.wrapping_add(1u32) } else { v62 };
												(v61, v62, v63) = (v87, v104, v100);
												continue 'l16;
											} else {
												v66 = v100;
												break 'b28;
											}
										} else {
											v66 = v63;
											break 'b28;
										}
									} else {
										v66 = v63;
										break 'b28;
									}
								}
								v68 = if any(&v4) { ((v32 | v66)) } else { v32 };
								v69 = v22.wrapping_add(36u64);
								v70 = (((v22 as u64)) as *const u32).read_unaligned();
								(((v69.wrapping_add((((v70 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
								v75 = v22.wrapping_add(16u64);
								v76 = (((v22 as u64)) as *const u32).read_unaligned();
								(((v22 as u64)) as *mut u32).write_unaligned(v76.wrapping_add(1u32));
								(((v75.wrapping_add((((v76 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v57);
								v46 = v68;
								break 'b9;
							}
						} else {
							v46 = v32;
							break 'b9;
						}
					}
				}
				v47 = any(&v4);
				if v47 {
					v108 = if any(&v4) { v30.wrapping_add(1u32) } else { v30 };
					if v47 {
						if ((v108 < v27)) {
							(v30, v31, v32) = (v108, v38, v46);
							continue 'l3;
						} else {
							v41 = v46;
							break 'b4;
						}
					} else {
						v41 = v46;
						break 'b4;
					}
				} else {
					v41 = v46;
					break 'b4;
				}
			}
		} else {
			v41 = false;
			break 'b4;
		}
	}
	v42 = any(&v4);
	if v42 {
		'b17: {
			v116 = (v25 <= 8u32);
			if v116 {
				v119 = (!v41);
				v122 = v119;
				break 'b17;
			} else {
				v122 = v116;
				break 'b17;
			}
		}
		'b30: {
			v123 = splat(if v122 { u32::MAX } else { 0 });
			v124 = and_r(v4, v123);
			v125 = any(&v124);
			if v125 {
				(v133, v134) = (v124, 0u32);
				'l29: loop {
					'b39: {
						v135 = any(&v133);
						if v135 {
							v153 = splat(if ((v134 < v25)) { u32::MAX } else { 0 });
							v154 = and_r(v133, v153);
							v155 = any(&v154);
							if v155 {
								v158 = v22.wrapping_add(56u64);
								v159 = (((v22 as u64)) as *const u32).read_unaligned();
								v162 = v158.wrapping_add((((v159 as u64)).wrapping_mul(32u64)));
								(((v162.wrapping_add((((v134 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v134);
								if v155 {
									v170 = if any(&v154) { v134.wrapping_add(1u32) } else { v134 };
									(v133, v134) = (v154, v170);
									continue 'l29;
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						} else {
							break 'b39;
						}
					}
					v137 = v22.wrapping_add(36u64);
					v138 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v137.wrapping_add((((v138 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v143 = v22.wrapping_add(16u64);
					v144 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v22 as u64)) as *mut u32).write_unaligned(v144.wrapping_add(1u32));
					(((v143.wrapping_add((((v144 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v25);
					break 'b30;
				}
			} else {
				break 'b30;
			}
		}
		'b42: {
			v129 = (cx.fp as u64).wrapping_add(6660);
			v130 = (((v22 as u64)) as *const u32).read_unaligned();
			(((v129 as u64)) as *mut u32).write_unaligned(v130);
			if v42 {
				if v28 {
					(v173, v174) = (0u32, v8);
					'l45: loop {
						'b52: {
							v179 = (((v21.wrapping_add(((64u32.wrapping_add(v173.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v180 = if any(&v4) { v179 } else { v174 };
							if ((((v180 & 1u32)) == 0u32)) {
								break 'b52;
							} else {
								if v42 {
									v192 = v22.wrapping_add(36u64);
									v193 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v192.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v180);
									v198 = v22.wrapping_add(16u64);
									v199 = (((v22 as u64)) as *const u32).read_unaligned();
									v202 = v198.wrapping_add((((v199 as u64)).wrapping_mul(4u64)));
									v203 = v22.wrapping_add(56u64);
									v204 = (((v22 as u64)) as *const u32).read_unaligned();
									v208 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v173, v203.wrapping_add((((v204 as u64)).wrapping_mul(32u64))));
									(((v202 as u64)) as *mut u32).write_unaligned(v208);
									v210 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v22 as u64)) as *mut u32).write_unaligned(v210.wrapping_add(1u32));
									break 'b52;
								} else {
									break 'b52;
								}
							}
						}
						if v42 {
							v216 = if any(&v4) { v173.wrapping_add(1u32) } else { v173 };
							if v42 {
								if ((v216 < v27)) {
									(v173, v174) = (v216, v180);
									continue 'l45;
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
				} else {
					break 'b42;
				}
			} else {
				break 'b42;
			}
		}
		if v42 {
			'b57: {
				v224 = (cx.fp as u64).wrapping_add(6668);
				(((v224 as u64)) as *mut u32).write_unaligned(0u32);
				if v42 {
					if v28 {
						(v228, v229, v230) = (0u32, v8, v8);
						'l60: loop {
							'b70: {
								v232 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v233 = (v232 != 0u32);
								if v233 {
									v249 = (((v21.wrapping_add(((64u32.wrapping_add(v228.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v250 = if any(&v4) { v249 } else { v229 };
									v252 = if any(&v4) { ((v250 == 32u32)) } else { v233 };
									(v255, v256) = (v252, v250);
									break 'b70;
								} else {
									(v255, v256) = (v233, v229);
									break 'b70;
								}
							}
							'b73: {
								if v255 {
									v258 = if any(&v4) { 1u32 } else { v230 };
									v262 = v258;
									break 'b73;
								} else {
									v260 = if any(&v4) { 0u32 } else { v230 };
									v262 = v260;
									break 'b73;
								}
							}
							v263 = (((v224 as u64)) as *const u32).read_unaligned();
							(((v224 as u64)) as *mut u32).write_unaligned(v263.wrapping_add(v262));
							if v42 {
								v268 = if any(&v4) { v228.wrapping_add(1u32) } else { v228 };
								if v42 {
									if ((v268 < v27)) {
										(v228, v229, v230) = (v268, v256, v262);
										continue 'l60;
									} else {
										break 'b57;
									}
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						}
					} else {
						break 'b57;
					}
				} else {
					break 'b57;
				}
			}
			'b67: {
				v235 = (cx.fp as u64).wrapping_add(6664);
				v236 = (((v224 as u64)) as *const u32).read_unaligned();
				v238 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v238 == 3u32)) {
					v278 = v25;
					break 'b67;
				} else {
					v278 = 0u32;
					break 'b67;
				}
			}
			(((v235 as u64)) as *mut u32).write_unaligned(v236.wrapping_add(v278));
			v281 = (cx.fp as u64).wrapping_add(15360);
			core::ptr::copy((v22 as u64) as *const u8, (v281 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcf7b21edc6277cb(cx: Cx) {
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
	iaadfea0a3ab794d7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0228e56226f6a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd053d03638f465b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v30 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words1(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words1(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v68 = i10bf2097af403e40(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words1(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words1(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(6200), 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words1(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(6204), 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words1(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6168), 80);
			{ let i = words1(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(6176), 80);
			{ let i = words1(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(6184), 80);
			{ let i = words1(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(8704), 80);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words1(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v126 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v135 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words1(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v152 = i2321f89629675331(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words1(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v155 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words1(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words1(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0647903b3d84b6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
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
			v27 = i30f90b42f22f109a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i4d2623e309af7b5f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd4e4dd85d1baad3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd704b7ca741dd32(cx: Cx) {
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
	i1d25c8cf4c3dcfb3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda98ac68ce6d201(cx: Cx, k: R<1>, a0: R<1>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v19: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, splat(0u32 as u32), v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(v15, a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v25, v15), 8);
					v33 = v32;
					v37 = bsl_r(v25, mul_r(eor_r(v16, (lo::<1, 2>(v33))), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, (lo::<1, 2>(shr64(v33, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v16);
					if v26 {
						v46 = bsl_r(v25, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16) = (v25, v46, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddc98b73479234b9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v95: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v163: bool;
	let mut v150: R<1>;
	let mut v199: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v165: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v178: R<1>;
	let mut v184: R<1>;
	let mut v190: R<1>;
	let mut v197: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v253: bool;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v243: R<1>;
	let mut v267: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	'b5: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v37 = (l64(a0)[first(&v4) & 15] as u64);
		v39 = eq64(a0, splat64(v37 as u64));
		v40 = bic_r(v4, v39);
		v41 = (l64(a4)[first(&v4) & 15] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v4, v43);
		v45 = orr_r(v40, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u64(add64(a0, splat64(216u64 as u64)), v4);
			v51 = lda_u32(add64(v49, splat64(360u64 as u64)), v4);
			v53 = ceq_r(v51, splat(0u32 as u32));
			v54 = and_r(v4, v53);
			v55 = bic_r(v4, v54);
			v56 = any(&v55);
			if v56 {
				v63 = lda_u64(add64(a0, splat64(224u64 as u64)), v55);
				v64 = add64(a0, splat64(208u64 as u64));
				v65 = fla((cx.fp as u64).wrapping_add(18944), 48);
				cpy(at((cx.fp as u64).wrapping_add(18944), iota(0), 48), l64(v64), &v55, 48);
				v67 = ld_u64(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 48);
				v68 = fla((cx.fp as u64).wrapping_add(18968), 48);
				v69 = ld_u32(((cx.fp as u64).wrapping_add(18968)) as *const u8, iota(0), 48);
				v74 = lda_u32(add64(v67, mul64(cat_w(add_r(v69, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v55);
				v75 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v55, a0, v74);
				v76 = add64(a0, splat64(176u64 as u64));
				v77 = lda_u64(v76, v55);
				v78 = ie0a1a992b75b2828(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v55, v77, a1);
				v80 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v51));
				v83 = lda_u32(add64(v63, cat_w(v80, R([vdupq_n_u32(0); 1]))), v55);
				(v86, v87, v88, v89, v90, v91, v92) = (v55, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
				'l6: loop {
					'b11: {
						v93 = any(&v86);
						if v93 {
							v103 = clt_r(v87, v83);
							v106 = and_r(v103, ceq_r(v88, splat(4294967295u32 as u32)));
							v107 = and_r(v86, v106);
							v108 = any(&v107);
							if v108 {
								'b16: {
									v111 = bsl_r(v107, v80, v89);
									v112 = add_r(v111, splat(4u32 as u32));
									v113 = mul_r(splat(5u32 as u32), v87);
									v119 = lda_u32(add64(v63, cat_w(add_r(v112, mul_r(splat(4u32 as u32), add_r(v113, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v107);
									v120 = bsl_r(v107, v119, v90);
									v121 = ceq_r(v120, a2);
									v122 = v121;
									v123 = and_r(v107, v122);
									v124 = any(&v123);
									if v124 {
										v127 = bsl_r(v123, v80, v91);
										v128 = add_r(v127, splat(4u32 as u32));
										v134 = lda_u32(add64(v63, cat_w(add_r(v128, mul_r(splat(4u32 as u32), add_r(v113, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v123);
										v135 = bsl_r(v123, v134, v92);
										v137 = bsl_r(v123, ceq_r(v135, v78), v121);
										(v140, v141, v142) = (v137, v127, v135);
										break 'b16;
									} else {
										(v140, v141, v142) = (v121, v91, v92);
										break 'b16;
									}
								}
								v143 = v140;
								v144 = and_r(v107, v143);
								v145 = bsl_r(v144, v87, v88);
								v146 = bic_r(v107, v54);
								v147 = any(&v146);
								if v147 {
									v150 = bsl_r(v146, add_r(v87, splat(1u32 as u32)), v87);
									(v86, v87, v88, v89, v90, v91, v92) = (v146, v150, v145, v111, v120, v141, v142);
									continue 'l6;
								} else {
									v95 = v145;
									break 'b11;
								}
							} else {
								v95 = v88;
								break 'b11;
							}
						} else {
							v95 = v88;
							break 'b11;
						}
					}
					v97 = ceq_r(v95, splat(4294967295u32 as u32));
					v98 = and_r(v55, v97);
					v99 = orr_r(v54, v98);
					v100 = bic_r(v55, v99);
					v101 = any(&v100);
					if v101 {
						v155 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						(v158, v159, v160, v161, v162) = (v100, splat(0u32 as u32), splat(v13 as u32), v155, splat(v13 as u32));
						'l17: loop {
							'b24: {
								v163 = any(&v158);
								if v163 {
									v199 = lda_u64(v76, v158);
									v203 = lda_u32(add64(v199, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v158);
									v204 = bsl_r(v158, v203, v160);
									v206 = clt_r(v159, v204);
									v207 = and_r(v158, v206);
									v208 = any(&v207);
									if v208 {
										'b28: {
											v214 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v159.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v215 = and_r(v207, v214);
											v216 = any(&v215);
											if v216 {
												v223 = bsl_r(v215, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v159)))), v162);
												v224 = ie8df15704a526a37(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v215, a0, v223);
												v225 = v224;
												v229 = bsl_r(v215, mul_r(eor_r(v161, (lo::<1, 2>(v225))), splat(2246822519u32 as u32)), v161);
												v234 = bsl_r(v215, mul_r(eor_r(v229, (lo::<1, 2>(shr64(v225, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v161);
												(v237, v238) = (v234, v223);
												break 'b28;
											} else {
												(v237, v238) = (v161, v162);
												break 'b28;
											}
										}
										v239 = bic_r(v207, v99);
										v240 = any(&v239);
										if v240 {
											v243 = bsl_r(v239, add_r(v159, splat(1u32 as u32)), v159);
											(v158, v159, v160, v161, v162) = (v239, v243, v204, v237, v238);
											continue 'l17;
										} else {
											v165 = v237;
											break 'b24;
										}
									} else {
										v165 = v161;
										break 'b24;
									}
								} else {
									v165 = v161;
									break 'b24;
								}
							}
							v167 = eor_r(v165, R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
							v169 = lda_u32(add64(v75, splat64(344u64 as u64)), v100);
							v170 = sub_r(v169, splat(1u32 as u32));
							v171 = add_r(v80, splat(4u32 as u32));
							v172 = mul_r(splat(5u32 as u32), v95);
							v178 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
							v184 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
							v190 = lda_u32(add64(v63, cat_w(add_r(v171, mul_r(splat(4u32 as u32), add_r(v172, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
							v197 = lda_u32(add64(v63, cat_w(add_r(v184, mul_r(splat(4u32 as u32), and_r(v167, sub_r(v190, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v100);
							(v246, v247, v248, v249, v250, v251, v252) = (v100, v197, splat(v35 as u32), v99, splat(if v36 { u32::MAX } else { 0 }), a6, a6);
							'l27: loop {
								'b35: {
									v253 = any(&v246);
									if v253 {
										v262 = cne_r(v247, splat(0u32 as u32));
										v263 = and_r(v246, v262);
										v264 = any(&v263);
										if v264 {
											'b40: {
												v267 = sub_r(v247, splat(1u32 as u32));
												v269 = lda_u64(add64(v75, splat64(600u64 as u64)), v263);
												v270 = mul_r(splat(4u32 as u32), v267);
												v275 = lda_u32(add64(v75, add64(v269, cat_w(v270, R([vdupq_n_u32(0); 1])))), v263);
												v276 = bsl_r(v263, v275, v248);
												v278 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v276.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v279 = and_r(v263, v278);
												v280 = bic_r(v263, v279);
												v281 = bic_r(v280, v249);
												v282 = any(&v281);
												if v282 {
													'b41: {
														v285 = fla((cx.fp as u64).wrapping_add(13312), 48);
														cpy(at((cx.fp as u64).wrapping_add(13312), iota(0), 48), l64(v64), &v281, 48);
														v287 = fla((cx.fp as u64).wrapping_add(13356), 48);
														v288 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
														v289 = ceq_r(v288, splat(4u32 as u32));
														v290 = v289;
														v291 = and_r(v281, v290);
														v292 = fla((cx.fp as u64).wrapping_add(13348), 48);
														v293 = ld_u32(((cx.fp as u64).wrapping_add(13348)) as *const u8, iota(0), 48);
														v296 = bsl_r(v281, and_r(v289, ceq_r(v293, splat(1u32 as u32))), v250);
														v297 = v296;
														v298 = and_r(v281, v297);
														v299 = any(&v298);
														if v299 {
															v309 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v298, v75, v267, v170);
															v311 = lda_u32(add64(a0, splat64(248u64 as u64)), v298);
															v314 = bsl_r(v298, ge64s(v309, cat_w(v311, R([vdupq_n_u32(0); 1]))), v296);
															v317 = v314;
															break 'b41;
														} else {
															v317 = v296;
															break 'b41;
														}
													}
													v318 = v317;
													v319 = and_r(v281, v318);
													v320 = orr_r(v279, v319);
													v321 = bic_r(v281, v320);
													v322 = bic_r(v321, v249);
													v323 = any(&v322);
													if v323 {
														v325 = ib781dff015d4995b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v322, a0, a1, v75, v267);
														v327 = ceq_r(v325, R([vdupq_n_u32(0); 1]));
														v328 = and_r(v322, v327);
														v329 = orr_r(v320, v328);
														v330 = bic_r(v322, v329);
														v331 = bic_r(v330, v249);
														v332 = any(&v331);
														if v332 {
															v336 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v331, a0, a1, orr_r(v267, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v251);
															v337 = bsl_r(v331, v336, v251);
															if a3 {
																v340 = bsl_r(v331, v336, v252);
																v341 = orr_r(v249, v331);
																(v302, v303, v304, v305) = (v341, v296, v337, v340);
																break 'b40;
															} else {
																(v302, v303, v304, v305) = (v249, v296, v337, v252);
																break 'b40;
															}
														} else {
															(v302, v303, v304, v305) = (v249, v296, v251, v252);
															break 'b40;
														}
													} else {
														(v302, v303, v304, v305) = (v249, v296, v251, v252);
														break 'b40;
													}
												} else {
													(v302, v303, v304, v305) = (v249, v250, v251, v252);
													break 'b40;
												}
											}
											v306 = bic_r(v263, v302);
											v307 = any(&v306);
											if v307 {
												v347 = lda_u32(add64(v63, cat_w(add_r(v178, v270), R([vdupq_n_u32(0); 1]))), v306);
												v348 = bsl_r(v306, v347, v247);
												(v246, v247, v248, v249, v250, v251, v252) = (v306, v348, v276, v302, v303, v304, v305);
												continue 'l27;
											} else {
												(v255, v256, v257) = (v302, v304, v305);
												break 'b35;
											}
										} else {
											(v255, v256, v257) = (v249, v251, v252);
											break 'b35;
										}
									} else {
										(v255, v256, v257) = (v249, v251, v252);
										break 'b35;
									}
								}
								v258 = bic_r(v100, v255);
								v259 = bsl_r(v258, v256, v257);
								v60 = v259;
								break 'b5;
							}
						}
					} else {
						v60 = a6;
						break 'b5;
					}
				}
			} else {
				v60 = a6;
				break 'b5;
			}
		} else {
			v58 = ieed2f0b1fc975dd2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v37, a1, a2, a3, v41, a5, a6);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `order_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddd7a18d3bf40260(cx: Cx) {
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
	ie64bcdeca6f8d8fe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide1d71508fc1972f(cx: Cx) {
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
	i27e0eca668ec8ccc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide32142bb6bfe12b(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `part_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide4e30d68286616e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(2304), 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(2308), 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(2312), 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(2316), 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(2320), 24);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64).wrapping_add(2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla((cx.fp as u64).wrapping_add(2324), 24);
	v58 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64).wrapping_add(2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(3072), 24);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2304), &v0, 24);
	return ;
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide4eb75b4b0ad317(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = id7fb8f96af5ebd32(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, splat(v142 as u32), v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide58dbe53ae2eba3(cx: Cx) {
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
	ica79710cce8fc549(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide7814cc567c1c9f(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	ic45bf36c22bbc081(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideb6db68989383e7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a3), splat(0u32 as u32))));
		v19 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a0, v19, a4);
			v27 = add_r(v26, splat(4u32 as u32));
			v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v27), 1);
			v31 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a1, v30);
			v32 = bsl_r(v23, v31, splat(4294967295u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `sw_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf24261849d5900e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) {
	let mut v9: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v43: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	'b3: {
		v9 = k;
		v28 = fla((cx.fp as u64).wrapping_add(7168), 104);
		{ let i = words1(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(10496), 216);
		v31 = fla((cx.fp as u64).wrapping_add(17408), 216);
		v32 = (l64(a1)[first(&v9) & 15] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
			v39 = fla((cx.fp as u64).wrapping_add(44544), 216);
			cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(44544), &v9, 216);
			break 'b3;
		} else {
			idcd791811c813085(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, v32);
			v43 = (cx.fp as u64).wrapping_add(44544);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 216), [(v43 as u64); 16], &v9, 216);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(17408), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(204u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 216);
	v50 = fla((cx.fp as u64).wrapping_add(10504), 216);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(10504)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla((cx.fp as u64).wrapping_add(7176), 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla((cx.fp as u64).wrapping_add(7180), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla((cx.fp as u64).wrapping_add(7184), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla((cx.fp as u64).wrapping_add(7188), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla((cx.fp as u64).wrapping_add(7192), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla((cx.fp as u64).wrapping_add(7196), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64).wrapping_add(7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla((cx.fp as u64).wrapping_add(7232), 104);
	{ let i = words1(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64).wrapping_add(7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla((cx.fp as u64).wrapping_add(7236), 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64).wrapping_add(7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla((cx.fp as u64).wrapping_add(7240), 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64).wrapping_add(7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla((cx.fp as u64).wrapping_add(7244), 104);
	v113 = fla((cx.fp as u64).wrapping_add(10508), 216);
	v114 = ld_u32(((cx.fp as u64).wrapping_add(10508)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64).wrapping_add(7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla((cx.fp as u64).wrapping_add(7248), 104);
	v117 = ld_u32(((cx.fp as u64).wrapping_add(10504)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64).wrapping_add(7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla((cx.fp as u64).wrapping_add(7252), 104);
	v120 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64).wrapping_add(7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla((cx.fp as u64).wrapping_add(7256), 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla((cx.fp as u64).wrapping_add(7260), 104);
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla((cx.fp as u64).wrapping_add(7264), 104);
	v131 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla((cx.fp as u64).wrapping_add(7268), 104);
	v141 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64).wrapping_add(7264)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla((cx.fp as u64).wrapping_add(7204), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64).wrapping_add(7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64).wrapping_add(7268)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64).wrapping_add(7256)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla((cx.fp as u64).wrapping_add(7208), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64).wrapping_add(7268)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64).wrapping_add(7264)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla((cx.fp as u64).wrapping_add(7212), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64).wrapping_add(7260)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla((cx.fp as u64).wrapping_add(7216), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla((cx.fp as u64).wrapping_add(7220), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64).wrapping_add(7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla((cx.fp as u64).wrapping_add(7224), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64).wrapping_add(7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla((cx.fp as u64).wrapping_add(7228), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64).wrapping_add(7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla((cx.fp as u64).wrapping_add(7200), 104);
	{ let i = words1(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla((cx.fp as u64).wrapping_add(25600), 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(7168), &v9, 104);
	return ;
}

/// `ch_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf91583f8af6f884(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: bool;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v61: bool;
	let mut v52: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v80: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: bool;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: bool;
	let mut v92: u32;
	let mut v97: u32;
	let mut v101: u32;
	let mut v102: u32;
	let mut v105: u32;
	let mut v110: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v119: bool;
	let mut v144: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v130: bool;
	let mut v131: R<1>;
	let mut v134: u32;
	let mut v135: u32;
	let mut v140: bool;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v14 = 0u32;
		v19 = 1200u32.wrapping_add(16u32.wrapping_mul(a3));
		v23 = (((a0.wrapping_add(((v19.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 0u32);
		if v24 {
			v29 = (((a0.wrapping_add(((v19.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 > 0u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v24;
			break 'b3;
		}
	}
	'b6: {
		if ((!v33)) {
			v39 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v41, v42, v43, v44, v45, v46, v47, v48, v49, v50) = (v2, 0u32, v13, v14, v14, v14, v13, v7, v14, false);
					'l9: loop {
						'b13: {
							v52 = 1200u32.wrapping_add(16u32.wrapping_mul(v42));
							v56 = (((base_on(&v41, (a0.wrapping_add(((v52.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v57 = (v56 == 0u32);
							if v57 {
								v80 = (((base_on(&v41, (a0.wrapping_add(((v52.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v82 = if any(&v41) { ((v80 > 0u32)) } else { v57 };
								v85 = v82;
								break 'b13;
							} else {
								v85 = v57;
								break 'b13;
							}
						}
						'b16: {
							v86 = if any(&v41) { v85 } else { v43 };
							if ((!v86)) {
								(v67, v68, v69, v70, v71, v72, v73) = (v48, v44, v45, v46, v47, v49, v50);
								break 'b16;
							} else {
								v92 = (((base_on(&v41, (a0.wrapping_add(((v52 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v97 = (((base_on(&v41, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v92)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v101 = (((base_on(&v41, (a0.wrapping_add(((v97.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v102 = if any(&v41) { v101 } else { v44 };
								v105 = (((base_on(&v41, (a0.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v110 = (((base_on(&v41, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v105)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v114 = (((base_on(&v41, (a0.wrapping_add(((v110.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v115 = if any(&v41) { v114 } else { v45 };
								if ((v102 != v115)) {
									(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v46, v47, v49, v50);
									break 'b16;
								} else {
									v119 = any(&v41);
									if v119 {
										v123 = a0.wrapping_add(((v52.wrapping_add(8u32) as u64)));
										v124 = (((v123 as u64)) as *const u32).read_unaligned();
										v125 = if any(&v41) { v124 } else { v46 };
										if ((((v125 & 2u32)) != 0u32)) {
											v130 = if any(&v41) { false } else { v47 };
											v131 = orr_r(v48, v41);
											(v67, v68, v69, v70, v71, v72, v73) = (v131, v102, v115, v125, v130, v49, v50);
											break 'b16;
										} else {
											if v119 {
												v134 = (((v123 as u64)) as *const u32).read_unaligned();
												v135 = if any(&v41) { v134 } else { v49 };
												if ((((v135 & 1u32)) != 0u32)) {
													v140 = if any(&v41) { true } else { v50 };
													(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v135, v140);
													break 'b16;
												} else {
													(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v135, v50);
													break 'b16;
												}
											} else {
												(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v49, v50);
												break 'b16;
											}
										}
									} else {
										(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v46, v47, v49, v50);
										break 'b16;
									}
								}
							}
						}
						v74 = bic_r(v41, v67);
						v75 = any(&v74);
						if v75 {
							v144 = if any(&v74) { v42.wrapping_add(1u32) } else { v42 };
							if v75 {
								if ((v144 < a1)) {
									(v41, v42, v43, v44, v45, v46, v47, v48, v49, v50) = (v74, v144, v86, v68, v69, v70, v71, v67, v72, v73);
									continue 'l9;
								} else {
									(v59, v60, v61) = (v67, v73, v71);
									break 'b10;
								}
							} else {
								(v59, v60, v61) = (v67, v73, v71);
								break 'b10;
							}
						} else {
							(v59, v60, v61) = (v67, v73, v71);
							break 'b10;
						}
					}
				} else {
					(v59, v60, v61) = (v7, false, v13);
					break 'b10;
				}
			}
			v62 = bic_r(v2, v59);
			v63 = if any(&v62) { v60 } else { v61 };
			v39 = v63;
			break 'b6;
		}
	}
	return v39;
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idff750ba1007bf2e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: i64, a7: i64) {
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
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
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
				i1a04234afa650bcb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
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

/// `wave_head_claim`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0667a7bce8b50ae(cx: Cx) {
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
	i73d8c4463a66208f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0a1a992b75b2828(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v10 = false;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v28 = any(&v22);
				if v28 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v22);
					v34 = bsl_r(v22, v33, v24);
					v36 = clt_r(v23, v34);
					v37 = and_r(v22, v36);
					v38 = any(&v37);
					if v38 {
						v45 = bsl_r(v37, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v23)))), v25);
						v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v37);
						v49 = ceq_r(v48, splat(2u32 as u32));
						v51 = orr_r(v49, ceq_r(v48, splat(4u32 as u32)));
						v54 = bsl_r(v37, orr_r(v51, ceq_r(v48, splat(5u32 as u32))), v26);
						v55 = v54;
						v56 = and_r(v37, v55);
						v59 = bsl_r(v56, orr_r(v27, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), v27);
						if v38 {
							v63 = bsl_r(v37, add_r(v23, splat(1u32 as u32)), v23);
							(v22, v23, v24, v25, v26, v27) = (v37, v63, v34, v45, v54, v59);
							continue 'l3;
						} else {
							v20 = v59;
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
			v18 = i974d3c2388322481(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0b11309cbe922fc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = ia144e3e39423ef28(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = ia144e3e39423ef28(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}


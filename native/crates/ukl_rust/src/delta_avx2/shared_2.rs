//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `replace_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i030874962b7adea8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<1>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v40: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v41: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v52: bool;
	let mut v57: u32;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v83: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v97: R<1>;
	let mut v87: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v89: R<1>;
	let mut v115: R<1>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v125: u32;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v137: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v179: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v227: u32;
	'b3: {
		v3 = k;
		v19 = 0u32;
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v30 = (v21 as u32);
		v31 = (v23 != 0u32);
		if v31 {
			v40 = 0u32;
			break 'b3;
		} else {
			v35 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v37 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v35 < v37)) {
				v40 = v35;
				break 'b3;
			} else {
				v40 = v37;
				break 'b3;
			}
		}
	}
	'b8: {
		v41 = (v25 != 0u32);
		if v41 {
			v47 = v41;
			break 'b8;
		} else {
			v47 = v31;
			break 'b8;
		}
	}
	'b11: {
		if v47 {
			v49 = (v30 != 4294967295u32);
			v52 = v49;
			break 'b11;
		} else {
			v52 = v47;
			break 'b11;
		}
	}
	'b16: {
		if v52 {
			if ((v30 == 4294967295u32)) {
				v57 = 0u32;
				break 'b16;
			} else {
				v60 = (fp as u64).wrapping_add(17664);
				i831479d19d2d8296(cx, fp.wrapping_add(20992), v3, a0, v30);
				v62 = (fp as u64).wrapping_add(29696);
				core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 80);
				v65 = (((v60.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v57 = v65;
				break 'b16;
			}
		} else {
			v57 = 0u32;
			break 'b16;
		}
	}
	(v67, v68, v69) = (v3, a4, splat(0u32 as u32));
	'l17: loop {
		'b22: {
			v70 = any(&v67);
			if v70 {
				v73 = clt_r(v68, splat(v57 as u32));
				v74 = and_r(v67, v73);
				v75 = any(&v74);
				if v75 {
					'b27: {
						if v31 {
							v81 = i9d34d170b089cff3(cx, fp.wrapping_add(19968), v74, a0, v30, v68, a2, v27, v23.wrapping_sub(1u32), 0u64, splat(0u32 as u32));
							v85 = v81;
							break 'b27;
						} else {
							v83 = i950e8098dcb77268(cx, fp.wrapping_add(19968), v74, a0, v30, v68, a2, v27, 0u64, splat(0u32 as u32));
							v85 = v83;
							break 'b27;
						}
					}
					v87 = bsl_r(v74, add_r(v69, v85), v69);
					if v75 {
						v89 = add_r(v68, splat(a5 as u32));
						(v67, v68, v69) = (v74, v89, v87);
						continue 'l17;
					} else {
						(v92, v93, v94) = (v3, a4, v87);
						break 'b22;
					}
				} else {
					(v92, v93, v94) = (v3, a4, v69);
					break 'b22;
				}
			} else {
				(v92, v93, v94) = (v3, a4, v69);
				break 'b22;
			}
		}
		'l22: loop {
			'b30: {
				v95 = any(&v92);
				if v95 {
					v105 = clt_r(v93, splat(v40 as u32));
					v106 = and_r(v92, v105);
					v107 = any(&v106);
					if v107 {
						v110 = i2ad7ebae1bce631a(cx, fp.wrapping_add(11776), v106, a0, v30, a2, v93, v27, v29, 0u64, splat(0u32 as u32));
						v112 = bsl_r(v106, add_r(v94, v110), v94);
						if v107 {
							v115 = add_r(v93, splat(a5 as u32));
							(v92, v93, v94) = (v106, v115, v112);
							continue 'l22;
						} else {
							v97 = v112;
							break 'b30;
						}
					} else {
						v97 = v94;
						break 'b30;
					}
				} else {
					v97 = v94;
					break 'b30;
				}
			}
			'b37: {
				v98 = i8e40625a592b06d0(cx, fp.wrapping_add(11776), v3, v97, a4, a5, a6);
				v100 = ceq_r(a4, splat(0u32 as u32));
				v101 = and_r(v3, v100);
				v102 = any(&v101);
				if v102 {
					v118 = a7.wrapping_add(0u64);
					v119 = i09417a667a5ff2c7(cx, fp.wrapping_add(11776), v101, a3, v98);
					(((v118 as u64)) as *mut u32).write_unaligned(v119);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b41: {
				v125 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v57)) {
					(v128, v129) = (0u32, splat(0u32 as u32));
					'l40: loop {
						'b48: {
							v130 = add_r(splat(v128 as u32), a4);
							v132 = clt_r(v130, splat(v57 as u32));
							v133 = and_r(v3, v132);
							v134 = bic_r(v3, v132);
							v135 = any(&v133);
							if v135 {
								if v31 {
									v160 = iaf08cad4569818dd(cx, fp.wrapping_add(19968), v133, a0, v30, v130, a2, v27, v23.wrapping_sub(1u32), 0u64, 0u32);
									v144 = v160;
									break 'b48;
								} else {
									v162 = i606703828bb489eb(cx, fp.wrapping_add(19968), v133, a0, v30, v130, a2, v27, 0u64, 0u32);
									v144 = v162;
									break 'b48;
								}
							} else {
								v144 = splat(v19 as u32);
								break 'b48;
							}
						}
						'b56: {
							v145 = bsl_r(v134, splat(0u32 as u32), v144);
							v146 = fla((fp as u64).wrapping_add(10496), 8);
							v147 = fla((fp as u64).wrapping_add(10752), 8);
							i75b5a0e5c2315c4b(cx, fp.wrapping_add(11776), v3, v145, a4, a5, a6);
							v149 = fla((fp as u64).wrapping_add(14848), 8);
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(14848), &v3, 8);
							cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(10752), &v3, 8);
							v152 = cne_r(v145, splat(0u32 as u32));
							v155 = and_r(v152, splat(if ((v125 != 4294967295u32)) { u32::MAX } else { 0 }));
							v156 = and_r(v3, v155);
							v157 = any(&v156);
							if v157 {
								v164 = add_r(splat(v125 as u32), v129);
								v165 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v166 = add_r(v164, v165);
								if v31 {
									v175 = i9d34d170b089cff3(cx, fp.wrapping_add(19968), v156, a0, v30, v130, a2, v27, v23.wrapping_sub(1u32), a3, v166);
									break 'b56;
								} else {
									v177 = i950e8098dcb77268(cx, fp.wrapping_add(19968), v156, a0, v30, v130, a2, v27, a3, v166);
									break 'b56;
								}
							} else {
								break 'b56;
							}
						}
						v169 = fla((fp as u64).wrapping_add(10500), 8);
						v170 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v171 = add_r(v129, v170);
						v172 = any(&v3);
						if v172 {
							v179 = v128.wrapping_add(a5);
							if v172 {
								if ((v179 < v57)) {
									(v128, v129) = (v179, v171);
									continue 'l40;
								} else {
									v137 = v171;
									break 'b41;
								}
							} else {
								v137 = v171;
								break 'b41;
							}
						} else {
							v137 = v171;
							break 'b41;
						}
					}
				} else {
					v137 = splat(0u32 as u32);
					break 'b41;
				}
			}
			if ((0u32 < v40)) {
				(v187, v188) = (0u32, v137);
				'l49: loop {
					'b57: {
						v189 = add_r(splat(v187 as u32), a4);
						v191 = clt_r(v189, splat(v40 as u32));
						v192 = and_r(v3, v191);
						v193 = bic_r(v3, v191);
						v194 = any(&v192);
						if v194 {
							v198 = i435a6996796a626c(cx, fp.wrapping_add(11776), v192, a0, v30, a2, v189, v27, v29, 0u64, 0u32);
							v201 = v198;
							break 'b57;
						} else {
							v201 = splat(v19 as u32);
							break 'b57;
						}
					}
					'b64: {
						v202 = bsl_r(v193, splat(0u32 as u32), v201);
						v203 = fla((fp as u64).wrapping_add(10496), 8);
						v204 = fla((fp as u64).wrapping_add(10752), 8);
						i75b5a0e5c2315c4b(cx, fp.wrapping_add(11776), v3, v202, a4, a5, a6);
						v206 = fla((fp as u64).wrapping_add(14848), 8);
						cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(14848), &v3, 8);
						cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(10752), &v3, 8);
						v209 = cne_r(v202, splat(0u32 as u32));
						v212 = and_r(v209, splat(if ((v125 != 4294967295u32)) { u32::MAX } else { 0 }));
						v213 = and_r(v3, v212);
						v214 = any(&v213);
						if v214 {
							v216 = add_r(splat(v125 as u32), v188);
							v217 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
							v219 = i2ad7ebae1bce631a(cx, fp.wrapping_add(11776), v213, a0, v30, a2, v189, v27, v29, a3, add_r(v216, v217));
							break 'b64;
						} else {
							break 'b64;
						}
					}
					v222 = fla((fp as u64).wrapping_add(10500), 8);
					v223 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
					v224 = add_r(v188, v223);
					v225 = any(&v3);
					if v225 {
						v227 = v187.wrapping_add(a5);
						if v225 {
							if ((v227 < v40)) {
								(v187, v188) = (v227, v224);
								continue 'l49;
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
	}
}

/// `merge_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0318187fced018dd(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(39936), v6);
	v54 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(39936), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(39936), v6, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((fp as u64).wrapping_add(20992), 216);
			v121 = fla((fp as u64).wrapping_add(27904), 216);
			id2a2c330a1b58875(cx, fp.wrapping_add(39936), v6, v51, v65, v68, false);
			v123 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = i3da52405010071fc(cx, fp.wrapping_add(39936), v6, v51, v130);
			v132 = fla((fp as u64).wrapping_add(36864), 64);
			id73a473afb4cb312(cx, fp.wrapping_add(39936), v6, v131, v127);
			v134 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = i3da52405010071fc(cx, fp.wrapping_add(39936), v6, v51, v137);
			ifc68f51608605e48(cx, fp.wrapping_add(39936), v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i032983fa23b6649f(cx: Cx) {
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
	i66b354f23a2eb4da(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_resid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03330184aa8408e0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	v1 = k;
	v10 = a1;
	v11 = sar64(a1, ((63i64 as i64) as u32) % 64);
	v12 = fla((fp as u64).wrapping_add(6144), 4);
	v13 = add64(v12, splat64(0u64 as u64));
	{ let v: R<2> = v10; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v15 = add64(v12, splat64(256u64 as u64));
	{ let v: R<2> = v11; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v17 = fla((fp as u64).wrapping_add(1536), 4);
	cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(6144), &v1, 16);
	v20 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v22 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v23 = fla((fp as u64).wrapping_add(2560), 4);
	id5c7dc544c84341c(cx, fp.wrapping_add(5120), v1, a2, a3);
	v25 = fla((fp as u64).wrapping_add(6656), 4);
	cpyw((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(6656), &v1, 16);
	v28 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v30 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v31 = fla((fp as u64).wrapping_add(3072), 4);
	v32 = add64(v20, v28);
	{ let v: R<2> = v32; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v34 = fla((fp as u64).wrapping_add(3328), 4);
	v35 = v22;
	v37 = add64(v35, v30);
	v39 = lt64(v32, v20);
	v40 = bic_r(v1, v39);
	{ let v: R<2> = add64(v37, cat_w(bsl_r(v40, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v46 = a0;
	v47 = sar64(a0, ((63i64 as i64) as u32) % 64);
	{ let v: R<2> = v46; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v: R<2> = v47; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6144).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v50 = fla((fp as u64).wrapping_add(4096), 4);
	cpyw((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(6144), &v1, 16);
	v52 = fla((fp as u64).wrapping_add(5120), 4);
	cpyw((fp as u64).wrapping_add(5120), (fp as u64).wrapping_add(4096), &v1, 16);
	v54 = fla((fp as u64).wrapping_add(5632), 4);
	cpyw((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(3072), &v1, 16);
	v56 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v57 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5632)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5632)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v58 = sub64(v56, v57);
	v59 = fla((fp as u64).wrapping_add(5376), 4);
	v60 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5376)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5376)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v61 = v60;
	v62 = fla((fp as u64).wrapping_add(5888), 4);
	v63 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5888)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5888)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v65 = sub64(v61, v63);
	v66 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v67 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5632)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5632)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
	v69 = lt64(v66, v67);
	v70 = bic_r(v1, v69);
	v74 = sub64(v65, cat_w(bsl_r(v70, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])));
	v75 = fla((fp as u64).wrapping_add(6656), 4);
	{ let v: R<2> = v58; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v: R<2> = v74; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6656).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v80 = fla((fp as u64).wrapping_add(3584), 4);
	cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(6656), &v1, 16);
	v82 = fla((fp as u64).wrapping_add(4608), 4);
	cpyw((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(3584), &v1, 16);
	return ;
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0337788d51147b2f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = iba12da30d9275adc(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = id3d0d5482e6bbcc4(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = ia7fc9ad82a6a7a4e(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03484cbc91f42646(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v46: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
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
									i67f34db48a07113d(cx, fp.wrapping_add(16896), v27, a0, v24);
									v49 = fla((fp as u64).wrapping_add(25600), 80);
									cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25600), &v27, 80);
									break 'b14;
								} else {
									i2323ea177c2f3b7b(cx, fp.wrapping_add(16896), v27, v37, v24);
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
					v61 = i4181c2dd1e519455(cx, fp.wrapping_add(7680), v33, a0, v60, a1);
					v63 = bsl_r(v33, ceq_r(v61, R([vdupq_n_u32(0); 1])), v31);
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
			v20 = ibccc00f16551618c(cx, fp.wrapping_add(0), v0, v7, a1);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `plan_order_order_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0350b4b3968e196a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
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
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(28672), v10);
	v60 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(28672), v10, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(28672), v10, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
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
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v110 = (((v71.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v111 = i3da52405010071fc(cx, fp.wrapping_add(28672), v106, v57, v110);
					v113 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v114 = i3da52405010071fc(cx, fp.wrapping_add(28672), v106, v57, v113);
					v116 = (((v111.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v118 = (((v74.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
					if ((v118 != 0u64)) {
						v123 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
						v125 = add_r(splat(v123 as u32), mul_r(splat(4u32 as u32), v97));
						v128 = ldg_u32_o((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v106, v125), 1);
						v131 = v128;
						break 'b12;
					} else {
						v131 = v97;
						break 'b12;
					}
				}
				v132 = fla((fp as u64).wrapping_add(20992), 216);
				i92c54d034560a448(cx, fp.wrapping_add(28672), v106, splat64(v57 as u64), splat64(v74 as u64));
				v134 = fla((fp as u64).wrapping_add(44032), 216);
				cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(44032), &v106, 216);
				v137 = (((v71.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v138 = i3da52405010071fc(cx, fp.wrapping_add(28672), v106, v57, v137);
				v140 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v106, v57, v140);
				v143 = (((v74.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				ibb821d9ac71e6ab9(cx, fp.wrapping_add(28672), v106, v132, splat64(v111 as u64), splat64(v114 as u64), splat64(v138 as u64), splat64(v141 as u64), v131, v143);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i038c23bb1c1d1333(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v20: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v68: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v93: u32;
	let mut v94: bool;
	let mut v114: R<1>;
	let mut v96: bool;
	let mut v98: u32;
	let mut v119: u32;
	let mut v117: u32;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v178: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v247: u64;
	let mut v248: i64;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: i64;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: u64;
	let mut v258: i64;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: i64;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v284: u64;
	let mut v285: u64;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v244: R<1>;
	let mut v292: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v294: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v309: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v242: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v335: i64;
	let mut v336: i64;
	let mut v337: R<2>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v343: R<1>;
	let mut v345: R<1>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v36 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v36 > 0u32)) {
			v39 = v36;
			'l3: loop {
				v40 = a0.wrapping_add(272u64);
				v41 = (((v40 as u64)) as *const u64).read_unaligned();
				v42 = a0.wrapping_add(280u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v46 = 428u32.wrapping_add(4u32.wrapping_mul(v43.wrapping_add(1u32)));
				v47 = (((v40 as u64)) as *const u64).read_unaligned();
				v48 = (((v42 as u64)) as *const u32).read_unaligned();
				v53 = (((v47.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v48)) as u64))) as u64)) as *const u32).read_unaligned();
				v55 = v46.wrapping_add(36u32.wrapping_mul(v53));
				v56 = v39.wrapping_sub(1u32);
				v57 = 2u32.wrapping_mul(v56);
				v63 = (((v41.wrapping_add(((v55.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v65 = (((a0.wrapping_add(288u64) as u64)) as *const u32).read_unaligned();
				if ((v63 != v65)) {
					v68 = 4294967295u32;
					break 'b4;
				} else {
					v74 = (((v40 as u64)) as *const u64).read_unaligned();
					v75 = (((v42 as u64)) as *const u32).read_unaligned();
					v78 = 428u32.wrapping_add(4u32.wrapping_mul(v75.wrapping_add(1u32)));
					v79 = (((v40 as u64)) as *const u64).read_unaligned();
					v80 = (((v42 as u64)) as *const u32).read_unaligned();
					v85 = (((v79.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v80)) as u64))) as u64)) as *const u32).read_unaligned();
					v87 = v78.wrapping_add(36u32.wrapping_mul(v85));
					v93 = (((v74.wrapping_add(((v87.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v94 = id5a1d757f0163a7e(cx, fp.wrapping_add(4096), v3, a0, v93);
					if v94 {
						v96 = any(&v3);
						if v96 {
							if v96 {
								if ((v56 > 0u32)) {
									v39 = v56;
									continue 'l3;
								} else {
									v68 = 4294967295u32;
									break 'b4;
								}
							} else {
								v68 = 4294967295u32;
								break 'b4;
							}
						} else {
							v68 = 4294967295u32;
							break 'b4;
						}
					} else {
						v98 = i42d1de24a180e8d0(cx, fp.wrapping_add(5120), v3, a0, v93);
						if ((((v98 & 65535u32)) == 21u32)) {
							v68 = v93;
							break 'b4;
						} else {
							v68 = 4294967295u32;
							break 'b4;
						}
					}
				}
			}
		} else {
			v68 = 4294967295u32;
			break 'b4;
		}
	}
	'b13: {
		v69 = any(&v3);
		if v69 {
			'b18: {
				if ((v68 == 4294967295u32)) {
					v119 = 4294967295u32;
					break 'b18;
				} else {
					v117 = i0602e7bf54b8d200(cx, fp.wrapping_add(4096), v3, a0, v68, 26u32);
					v119 = v117;
					break 'b18;
				}
			}
			'b25: {
				if ((v119 == 4294967295u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v125, v126, v127) = (v10, 14u32, v3);
					break 'b25;
				} else {
					(v125, v126, v127) = (v3, v20, v10);
					break 'b25;
				}
			}
			v128 = any(&v125);
			if v128 {
				v130 = (fp as u64).wrapping_add(1536);
				v131 = ie5996157952c45c6(cx, fp.wrapping_add(4096), v125, a0, v119, v130, a3);
				v133 = cne_r(v131, splat(4294967295u32 as u32));
				v134 = and_r(v125, v133);
				v135 = bsl_r(v134, v131, splat(v126 as u32));
				v136 = orr_r(v127, v134);
				v137 = bic_r(v125, v136);
				v138 = any(&v137);
				if v138 {
					v141 = a0.wrapping_add(8u64);
					v142 = (((v141 as u64)) as *const u64).read_unaligned();
					v143 = a0.wrapping_add(40u64);
					v144 = (((v141 as u64)) as *const u64).read_unaligned();
					v145 = i1da2628fcde726a4(cx, fp.wrapping_add(5120), v137, v142, v143, v144, a2);
					(v148, v149, v150, v151, v152, v153, v154) = (v137, v145, v136, v135, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l30: loop {
						'b35: {
							v155 = any(&v148);
							if v155 {
								v166 = cne_r(v149, splat(4294967295u32 as u32));
								v167 = and_r(v148, v166);
								v168 = any(&v167);
								if v168 {
									'b40: {
										v171 = i612a28acdb7d7cab(cx, fp.wrapping_add(4096), v167, splat64(a0 as u64), v149);
										v172 = ceq_r(v171, R([vdupq_n_u32(0); 1]));
										v173 = v172;
										v174 = bic_r(v167, v173);
										v175 = any(&v174);
										if v175 {
											v178 = i67b927e6df86a410(cx, fp.wrapping_add(5120), v174, splat64(a0 as u64), v149);
											v183 = bsl_r(v174, cne_r(R([{ let r = 0usize; vshlq_u32(and_r(v178, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(12u32 as u32)), v172);
											v186 = v183;
											break 'b40;
										} else {
											v186 = v172;
											break 'b40;
										}
									}
									'b48: {
										v187 = v186;
										v188 = and_r(v167, v187);
										v189 = bic_r(v167, v188);
										v190 = bic_r(v189, v150);
										v191 = any(&v190);
										if v191 {
											'b51: {
												v193 = i67b927e6df86a410(cx, fp.wrapping_add(5120), v190, splat64(a0 as u64), v149);
												v196 = cne_r(and_r(v193, splat(65535u32 as u32)), splat(41u32 as u32));
												v197 = and_r(v190, v196);
												v198 = any(&v197);
												if v198 {
													(((a3 as u64)) as *mut u32).write_unaligned(a2);
													v210 = bsl_r(v197, splat(15u32 as u32), v151);
													v211 = orr_r(v150, v197);
													(v214, v215) = (v211, v210);
													break 'b51;
												} else {
													(v214, v215) = (v150, v151);
													break 'b51;
												}
											}
											v216 = bic_r(v190, v188);
											v217 = bic_r(v216, v214);
											v218 = any(&v217);
											if v218 {
												'b64: {
													v221 = ceq_r(v152, splat(0u32 as u32));
													v222 = and_r(v217, v221);
													v223 = any(&v222);
													if v223 {
														v226 = id780bc585b24e8b0(cx, fp.wrapping_add(4096), v222, splat64(a0 as u64), v149);
														v227 = bsl_w(v222, v226, v153);
														v230 = v227;
														break 'b64;
													} else {
														v230 = v153;
														break 'b64;
													}
												}
												'b70: {
													v232 = ceq_r(v152, splat(1u32 as u32));
													v233 = and_r(v217, v232);
													v234 = any(&v233);
													if v234 {
														v236 = id780bc585b24e8b0(cx, fp.wrapping_add(4096), v233, splat64(a0 as u64), v149);
														v237 = bsl_w(v233, v236, v154);
														v240 = v237;
														break 'b70;
													} else {
														v240 = v154;
														break 'b70;
													}
												}
												v242 = bsl_r(v217, add_r(v152, splat(1u32 as u32)), v152);
												(v201, v202, v203, v204, v205) = (v214, v215, v242, v230, v240);
												break 'b48;
											} else {
												(v201, v202, v203, v204, v205) = (v214, v215, v152, v153, v154);
												break 'b48;
											}
										} else {
											(v201, v202, v203, v204, v205) = (v150, v151, v152, v153, v154);
											break 'b48;
										}
									}
									v206 = bic_r(v167, v201);
									v207 = any(&v206);
									if v207 {
										v244 = ia8e22944567260cb(cx, fp.wrapping_add(4096), v206, splat64(a0 as u64), splat(a2 as u32), v149);
										(v148, v149, v150, v151, v152, v153, v154) = (v206, v244, v201, v202, v203, v204, v205);
										continue 'l30;
									} else {
										(v157, v158, v159, v160, v161) = (v201, v205, v203, v202, v204);
										break 'b35;
									}
								} else {
									(v157, v158, v159, v160, v161) = (v150, v154, v152, v151, v153);
									break 'b35;
								}
							} else {
								(v157, v158, v159, v160, v161) = (v150, v154, v152, v151, v153);
								break 'b35;
							}
						}
						v162 = bic_r(v137, v157);
						v163 = any(&v162);
						if v163 {
							'b45: {
								v247 = a0.wrapping_add(240u64);
								v248 = (((v247 as u64)) as *const i64).read_unaligned();
								v249 = eq64(v158, splat64(v248 as u64));
								v250 = v249;
								v251 = and_r(v162, v250);
								v252 = (((base_on(&v251, (v247 as u64)) as u64)) as *const i64).read_unaligned();
								v254 = and_r(v249, splat(if ((v252 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v256 = and_r(v254, ceq_r(v159, splat(3u32 as u32)));
								v257 = a0.wrapping_add(248u64);
								v258 = (((v257 as u64)) as *const i64).read_unaligned();
								v259 = eq64(v158, splat64(v258 as u64));
								v260 = v259;
								v261 = and_r(v162, v260);
								v262 = (((base_on(&v261, (v257 as u64)) as u64)) as *const i64).read_unaligned();
								v264 = and_r(v259, splat(if ((v262 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v265 = clt_r(v159, splat(3u32 as u32));
								v269 = orr_r(v265, ceq_r(orr_r(v256, v264), R([vdupq_n_u32(0); 1])));
								v270 = and_r(v162, v269);
								v271 = any(&v270);
								if v271 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v275 = bsl_r(v270, splat(15u32 as u32), v160);
									v276 = orr_r(v157, v270);
									(v279, v280) = (v276, v275);
									break 'b45;
								} else {
									(v279, v280) = (v157, v160);
									break 'b45;
								}
							}
							v281 = bic_r(v162, v279);
							v282 = any(&v281);
							if v282 {
								v284 = (((v141 as u64)) as *const u64).read_unaligned();
								v285 = (((v141 as u64)) as *const u64).read_unaligned();
								v286 = i1da2628fcde726a4(cx, fp.wrapping_add(5120), v281, v284, v143, v285, a2);
								(v289, v290, v291) = (v281, v286, splat(0u32 as u32));
								'l54: loop {
									'b63: {
										v292 = any(&v289);
										if v292 {
											v297 = cne_r(v290, splat(4294967295u32 as u32));
											v298 = and_r(v289, v297);
											v299 = any(&v298);
											if v299 {
												'b69: {
													v302 = i612a28acdb7d7cab(cx, fp.wrapping_add(4096), v298, splat64(a0 as u64), v290);
													v303 = ceq_r(v302, R([vdupq_n_u32(0); 1]));
													v304 = v303;
													v305 = bic_r(v298, v304);
													v306 = any(&v305);
													if v306 {
														v309 = i67b927e6df86a410(cx, fp.wrapping_add(5120), v305, splat64(a0 as u64), v290);
														v314 = bsl_r(v305, cne_r(R([{ let r = 0usize; vshlq_u32(and_r(v309, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(12u32 as u32)), v303);
														v317 = v314;
														break 'b69;
													} else {
														v317 = v303;
														break 'b69;
													}
												}
												'b75: {
													v318 = v317;
													v319 = and_r(v298, v318);
													v320 = bic_r(v298, v319);
													v321 = bic_r(v320, v279);
													v322 = any(&v321);
													if v322 {
														'b76: {
															v325 = cge_r(v291, splat(2u32 as u32));
															v326 = and_r(v321, v325);
															v327 = any(&v326);
															if v327 {
																v335 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																v336 = (((v130 as u64)) as *const i64).read_unaligned();
																v337 = id780bc585b24e8b0(cx, fp.wrapping_add(4096), v326, splat64(a0 as u64), v290);
																i3fbcf534a378aaee(cx, fp.wrapping_add(4096), v326, splat64(a1 as u64), 8u32, splat64(v335 as u64), splat64(v336 as u64), v161, v158, v337, splat64(((a2 as i64)) as u64));
																break 'b76;
															} else {
																break 'b76;
															}
														}
														v343 = bsl_r(v321, add_r(v291, splat(1u32 as u32)), v291);
														v330 = v343;
														break 'b75;
													} else {
														v330 = v291;
														break 'b75;
													}
												}
												v331 = bic_r(v298, v279);
												v332 = any(&v331);
												if v332 {
													v345 = ia8e22944567260cb(cx, fp.wrapping_add(4096), v331, splat64(a0 as u64), splat(a2 as u32), v290);
													(v289, v290, v291) = (v331, v345, v330);
													continue 'l54;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v294 = bsl_r(v281, splat(4294967295u32 as u32), v280);
									v114 = v294;
									break 'b13;
								}
							} else {
								v114 = v280;
								break 'b13;
							}
						} else {
							v114 = v160;
							break 'b13;
						}
					}
				} else {
					v114 = v135;
					break 'b13;
				}
			} else {
				v114 = splat(v126 as u32);
				break 'b13;
			}
		} else {
			v114 = splat(v20 as u32);
			break 'b13;
		}
	}
	return v114;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03b0c6e547881bbf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03b4d0e47128b254(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ia14f347549187552(cx, fp.wrapping_add(1536), v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = i4f793ce254a67e0e(cx, fp.wrapping_add(1536), v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03c06f046f6a900e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v54: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u64;
	let mut v183: bool;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	v11 = k;
	v54 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (fp as u64).wrapping_add(7936);
	v62 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(27136), v11);
	v64 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v11, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v71 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v11, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v88 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v89 = (v88 != 0u32);
			if v89 {
				v96 = v89;
				break 'b5;
			} else {
				v93 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v94 = (v93 != 0u32);
				v96 = v94;
				break 'b5;
			}
		}
		if v96 {
			return ;
		} else {
			v101 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v106 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v101, splat(v106 as u32));
			v109 = and_r(v11, v108);
			v110 = bic_r(v11, v109);
			v111 = any(&v110);
			if v111 {
				v114 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v115 = i3da52405010071fc(cx, fp.wrapping_add(27136), v110, v61, v114);
				v117 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v118 = i3da52405010071fc(cx, fp.wrapping_add(27136), v110, v61, v117);
				v120 = (((v118.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v124 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v120 as u32), v101), splat(3u32 as u32))));
				v127 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v110, v124), 1);
				v128 = (((v78 as u64)) as *const u32).read_unaligned();
				v131 = cne_r(R([{ let r = 0usize; vshlq_u32(v127.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
				v132 = and_r(v110, v131);
				v133 = orr_r(v109, v132);
				v134 = bic_r(v110, v133);
				v135 = any(&v134);
				if v135 {
					v138 = v75.wrapping_add(20u64);
					v139 = (((v138 as u64)) as *const u32).read_unaligned();
					v140 = i3da52405010071fc(cx, fp.wrapping_add(27136), v134, v61, v139);
					v141 = v78.wrapping_add(8u64);
					v142 = (((v141 as u64)) as *const u32).read_unaligned();
					v143 = ib27bc6758d45b284(cx, fp.wrapping_add(27136), v134, v115, v140, v118, v101, v128, 3u32, v142);
					v145 = ceq_r(v143, splat(4294967295u32 as u32));
					v146 = and_r(v134, v145);
					v147 = orr_r(v133, v146);
					v148 = bic_r(v134, v147);
					v149 = any(&v148);
					if v149 {
						'b16: {
							v152 = (fp as u64).wrapping_add(21248);
							v153 = v75.wrapping_add(24u64);
							v154 = (((v153 as u64)) as *const u32).read_unaligned();
							v155 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v154);
							v157 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v158 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v157);
							v160 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v161 = (((v141 as u64)) as *const u32).read_unaligned();
							v163 = (((v75.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v164 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v163);
							v165 = (fp as u64).wrapping_add(23040);
							i6ae44a80434143d0(cx, fp.wrapping_add(27136), v148, v75, v155, v158, 8u32, v160, v161, v164);
							v167 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v167 as u64) as *const u8, (v165 as u64) as *mut u8, 56);
							core::ptr::copy((v165 as u64) as *const u8, (v152 as u64) as *mut u8, 56);
							v170 = i1a19615b75f67318(cx, fp.wrapping_add(27136), v148, v115, v118, v101, v128);
							v171 = v170;
							v172 = and_r(v148, v171);
							v173 = bic_r(v148, v171);
							v174 = any(&v172);
							if v174 {
								v178 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v179 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v61, v178);
								v182 = v179;
								break 'b16;
							} else {
								v182 = v54;
								break 'b16;
							}
						}
						'b19: {
							v183 = any(&v173);
							if v183 {
								v186 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v187 = i3da52405010071fc(cx, fp.wrapping_add(27136), v173, v61, v186);
								v188 = bsl_w(v173, splat64(v187 as u64), splat64(v182 as u64));
								v191 = v188;
								break 'b19;
							} else {
								v191 = splat64(v182 as u64);
								break 'b19;
							}
						}
						v192 = and_r(v127, splat(268435455u32 as u32));
						v193 = v75.wrapping_add(8u64);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						v195 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v194);
						v196 = v75.wrapping_add(12u64);
						v197 = (((v196 as u64)) as *const u32).read_unaligned();
						v198 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v197);
						v199 = (((v138 as u64)) as *const u32).read_unaligned();
						v200 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v199);
						v201 = (((v153 as u64)) as *const u32).read_unaligned();
						v202 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v201);
						v203 = i95e1958fc0baa576(cx, fp.wrapping_add(27136), v148, v61, v115, v195, v198, v200, v202, v152, v118, v101, v143, 3u32);
						v204 = (((v193 as u64)) as *const u32).read_unaligned();
						v205 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v204);
						v206 = (((v196 as u64)) as *const u32).read_unaligned();
						v207 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v206);
						v208 = (((v138 as u64)) as *const u32).read_unaligned();
						v209 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v208);
						v210 = (((v153 as u64)) as *const u32).read_unaligned();
						v211 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v210);
						v212 = i12a9f8f35a05e6ec(cx, fp.wrapping_add(27136), v148, splat64(v61 as u64), splat64(v115 as u64), splat64(v205 as u64), splat64(v207 as u64), splat64(v209 as u64), splat64(v211 as u64), splat64(v152 as u64), splat64(v118 as u64), v101, v143, 3u32, v191, v192);
						v213 = add_r(v192, v212);
						(v215, v216) = (v148, v213);
						'l20: loop {
							v217 = any(&v215);
							if v217 {
								v221 = clt_r(v216, add_r(v192, v203));
								v222 = and_r(v215, v221);
								v223 = any(&v222);
								if v223 {
									i761f321b1fe3059d(cx, fp.wrapping_add(27136), v222, v191, v216);
									v227 = bic_r(v222, v147);
									v228 = any(&v227);
									if v228 {
										v231 = add_r(v216, splat(1u32 as u32));
										(v215, v216) = (v227, v231);
										continue 'l20;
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
				return ;
			}
		}
	}
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03d050f25f351ef7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v13: R<1>;
	v1 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v13 = lda_u32_o(add64(splat64(v7 as u64), add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1]))))), v1);
	return cat_w(v13, R([vdupq_n_u32(0); 1]));
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03d55cb37b4b29b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v21: u64;
	let mut v23: u32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v54: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v195: R<1>;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v200: R<1>;
	let mut v202: u32;
	let mut v204: R<1>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: u64;
	let mut v238: R<2>;
	let mut v284: R<1>;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v21 = 0u64;
		v23 = 0u32;
		v32 = (l64(a0)[first(&v6) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v6, v34);
		v36 = (l64(a1)[first(&v6) & 7] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v6, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a2)[first(&v6) & 7] as u64);
		v43 = eq64(a2, splat64(v41 as u64));
		v44 = bic_r(v6, v43);
		v45 = orr_r(v40, v44);
		v46 = any(&v45);
		if v46 {
			'b8: {
				v48 = 4u32.wrapping_mul(a3);
				v54 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v48).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v60 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v48).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v61 = R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]);
				v62 = mul_r(v61, splat(4u32 as u32));
				v63 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v6, a0, v60, v62, 4u32);
				v64 = lo::<1, 2>(v63);
				v66 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v6, a0, v60, add_r(v62, splat(4u32 as u32)), 4u32);
				v67 = lo::<1, 2>(v66);
				v72 = lda_u32(add64(a1, splat64((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v74 = cne_r(v72, splat(0u32 as u32));
				v75 = and_r(v6, v74);
				v76 = any(&v75);
				if v76 {
					v83 = add64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
					v86 = lt64(cat_w(v72, R([vdupq_n_u32(0); 1])), v83);
					v87 = and_r(v75, v86);
					v88 = bic_r(v75, v87);
					v89 = any(&v88);
					if v89 {
						v100 = sub_r(sub_r(v72, v54), splat(8u32 as u32));
						v102 = clt_r(v67, v100);
						v103 = bic_r(v88, v102);
						v105 = bsl_r(v88, bsl_r(v103, v100, v67), v67);
						v107 = clt_r(v64, v105);
						v108 = bic_r(v88, v107);
						v110 = bsl_r(v88, bsl_r(v108, v105, v64), v64);
						(v92, v93, v94, v95) = (v87, 0u64, v110, v105);
						break 'b8;
					} else {
						(v92, v93, v94, v95) = (v87, 0u64, v64, v67);
						break 'b8;
					}
				} else {
					(v92, v93, v94, v95) = (v12, v21, v64, v67);
					break 'b8;
				}
			}
			v96 = bic_r(v6, v92);
			v97 = any(&v96);
			if v97 {
				'b13: {
					v117 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v96);
					v120 = shr64(add64(cat_w(v117, R([vdupq_n_u32(0); 1])), splat64(255u64 as u64)), (8u64 as u32) % 64);
					v122 = mul64(cat_w(v61, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v124 = lt64(v122, v120);
					v125 = and_r(v96, v124);
					v126 = bic_r(v96, v124);
					v127 = any(&v125);
					if v127 {
						v130 = sub64(v120, v122);
						v132 = lt64(splat64(4u64 as u64), v130);
						v133 = bic_r(v125, v132);
						v135 = lo::<1, 2>(bsl_w(v133, v130, splat64(4u64 as u64)));
						v138 = v135;
						break 'b13;
					} else {
						v138 = splat(v23 as u32);
						break 'b13;
					}
				}
				v139 = bsl_r(v126, splat(0u32 as u32), v138);
				v141 = ceq_r(v139, splat(0u32 as u32));
				v142 = and_r(v96, v141);
				v143 = bsl_w(v142, splat64(0u64 as u64), splat64(v93 as u64));
				v144 = orr_r(v92, v142);
				v145 = bic_r(v96, v144);
				v146 = any(&v145);
				if v146 {
					'b18: {
						v148 = cat_w(v94, R([vdupq_n_u32(0); 1]));
						v149 = cat_w(v95, R([vdupq_n_u32(0); 1]));
						v151 = and_r(R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
						v153 = ceq_r(v151, splat(0u32 as u32));
						v154 = bic_r(v145, v153);
						v155 = any(&v154);
						if v155 {
							v161 = add64(v148, mul64(splat64(2u64 as u64), cat_w(sub_r(v151, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))));
							v163 = lt64(v161, v149);
							v164 = bic_r(v154, v163);
							v167 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v154, a0, v54, (lo::<1, 2>(bsl_w(v164, v149, v161))), 2u32);
							v169 = bsl_r(v154, (lo::<1, 2>(v167)), splat(0u32 as u32));
							v172 = v169;
							break 'b18;
						} else {
							v172 = splat(0u32 as u32);
							break 'b18;
						}
					}
					v175 = add64(v148, mul64(splat64(2u64 as u64), cat_w(v151, R([vdupq_n_u32(0); 1]))));
					v177 = lt64(v175, v149);
					v178 = bic_r(v145, v177);
					v181 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<1, 2>(bsl_w(v178, v149, v175))), 2u32);
					v182 = lo::<1, 2>(v181);
					v185 = add64(v148, mul64(splat64(2u64 as u64), cat_w(v139, R([vdupq_n_u32(0); 1]))));
					v188 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
					(v190, v191, v192) = (v145, v172, v172);
					'l19: loop {
						'b24: {
							v193 = any(&v190);
							if v193 {
								v241 = clt_r(v191, v182);
								v242 = and_r(v190, v241);
								v243 = any(&v242);
								if v243 {
									v247 = add64(v185, cat_w(v191, R([vdupq_n_u32(0); 1])));
									v249 = lt64(v247, v149);
									v250 = bic_r(v242, v249);
									v253 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v242, a0, v54, (lo::<1, 2>(bsl_w(v250, v149, v247))), 8u32);
									v254 = orr_r(v253, splat64(9259542123273814144u64 as u64));
									v257 = sub64(v254, and_r(v188, splat64(((!9259542123273814144u64)) as u64)));
									v259 = and_r(mvn_r(v253), v188);
									v261 = mvn_r(eor_r(v253, v188));
									v265 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v259, and_r(v261, mvn_r(v257))));
									v266 = sub_r(v182, v191);
									v268 = cge_r(v266, splat(8u32 as u32));
									v269 = bic_r(v242, v268);
									v275 = bsl_w(v269, and_r(v265, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v266), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v265);
									v276 = { let w0 = l64(v275); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v279 = bsl_r(v242, add_r(v192, (lo::<1, 2>(v276))), v192);
									v280 = bic_r(v242, v144);
									v281 = any(&v280);
									if v281 {
										v284 = add_r(v191, splat(8u32 as u32));
										(v190, v191, v192) = (v280, v284, v279);
										continue 'l19;
									} else {
										v195 = v279;
										break 'b24;
									}
								} else {
									v195 = v192;
									break 'b24;
								}
							} else {
								v195 = v192;
								break 'b24;
							}
						}
						v200 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v145);
						v202 = (v48.wrapping_add(16u32) & 31u32);
						v204 = and_r(R([{ let r = 0usize; vshlq_u32(v200.0[r], vdupq_n_s32(-(((v202 as u32) % 32) as i32))) }]), splat(15u32 as u32));
						v208 = add64(v148, mul64(splat64(2u64 as u64), cat_w(sub_r(v139, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))));
						v210 = lt64(v208, v149);
						v211 = bic_r(v145, v210);
						v214 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<1, 2>(bsl_w(v211, v149, v208))), 2u32);
						v217 = add64(v185, cat_w((lo::<1, 2>(v214)), R([vdupq_n_u32(0); 1])));
						v218 = cat_w(v195, R([vdupq_n_u32(0); 1]));
						v221 = add64(v217, mul64(v218, cat_w(v204, R([vdupq_n_u32(0); 1]))));
						v223 = lt64(v221, v149);
						v224 = bic_r(v145, v223);
						v227 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<1, 2>(bsl_w(v224, v149, v221))), 8u32);
						v229 = cge_r(v204, splat(8u32 as u32));
						v230 = bic_r(v145, v229);
						v231 = (!0u64);
						v238 = bsl_w(v145, and_r(v227, bsl_w(v230, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v204, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v231 as u64))), v143);
						v80 = v238;
						break 'b5;
					}
				} else {
					v80 = v143;
					break 'b5;
				}
			} else {
				v80 = splat64(v93 as u64);
				break 'b5;
			}
		} else {
			v78 = i515135b3f3714e7c(cx, fp.wrapping_add(0), v6, v32, v36, v41, a3, a4);
			v80 = v78;
			break 'b5;
		}
	}
	return v80;
}

/// `ic_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0447c146b5ae6d6f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: i64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v91: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v152: bool;
	let mut v95: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v162: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v123: u64;
	let mut v164: i64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v173: u64;
	let mut v177: i64;
	let mut v179: i64;
	let mut v180: i64;
	let mut v182: i64;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v112: bool;
	let mut v125: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v145: i64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v248: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u64;
	let mut v260: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v356: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u64;
	let mut v368: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v374: u64;
	let mut v377: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: u32;
	let mut v278: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v294: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u64;
	let mut v306: u64;
	let mut v309: u64;
	let mut v384: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v390: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v397: u64;
	let mut v404: i64;
	let mut v406: u64;
	let mut v409: u64;
	let mut v314: u64;
	let mut v316: u32;
	let mut v318: u32;
	let mut v319: u32;
	let mut v322: u64;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v334: u64;
	let mut v336: i64;
	let mut v338: i64;
	let mut v340: u64;
	let mut v343: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = v36;
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					'b18: {
						v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						if ((v85.wrapping_sub(0u32) > 1u32)) {
							(v91, v92) = (0u32, v85);
							'l17: loop {
								'b34: {
									v95 = v91.wrapping_add(v92.wrapping_sub(v91).wrapping_shr(1u32 as u32));
									v96 = i4a00d078609a875b(cx, fp.wrapping_add(4096), v17, a0, v95);
									if ((v96 <= a1)) {
										(v110, v111) = (v92, v95);
										break 'b34;
									} else {
										(v110, v111) = (v95, v91);
										break 'b34;
									}
								}
								v112 = any(&v17);
								if v112 {
									if ((v110.wrapping_sub(v111) > 1u32)) {
										(v91, v92) = (v111, v110);
										continue 'l17;
									} else {
										v99 = v111;
										break 'b18;
									}
								} else {
									v99 = v111;
									break 'b18;
								}
							}
						} else {
							v99 = 0u32;
							break 'b18;
						}
					}
					'b35: {
						v100 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
						v101 = (v99 as u64);
						v102 = (v32 as u64);
						v103 = v101.wrapping_mul(v102);
						if ((v32 == 0u32)) {
							v123 = 0u64;
							break 'b35;
						} else {
							if ((v32 >= 64u32)) {
								v147 = (!0u64);
								v123 = v147;
								break 'b35;
							} else {
								v150 = 1u64.wrapping_shl(v102 as u32).wrapping_sub(1u64);
								v123 = v150;
								break 'b35;
							}
						}
					}
					v125 = (v103.wrapping_shr(6u64 as u32) as u32);
					v127 = (((v103 & 63u64)) as u32);
					v128 = 8u32.wrapping_mul(v125);
					v131 = (((v100.wrapping_add(((v128 as u64))) as u64)) as *const u64).read_unaligned();
					v135 = (((v100.wrapping_add(((v128.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v137 = v131.wrapping_shr(((v127 as u64)) as u32);
					v138 = v135.wrapping_shl(1u64 as u32);
					v145 = v36.wrapping_add(((((((v137 | v138.wrapping_shl(((63u32.wrapping_sub(v127) as u64)) as u32))) & v123)) as i64)));
					v42 = v145;
					break 'b3;
				} else {
					if ((v30 == 3u32)) {
						'b27: {
							v152 = (v32 == 0u32);
							if v152 {
								v162 = 0u64;
								break 'b27;
							} else {
								'b38: {
									v157 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
									v158 = (a1 as u64);
									v159 = (v32 as u64);
									v160 = v158.wrapping_mul(v159);
									if v152 {
										v187 = 0u64;
										break 'b38;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b38;
										} else {
											v212 = 1u64.wrapping_shl(v159 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b38;
										}
									}
								}
								v189 = (v160.wrapping_shr(6u64 as u32) as u32);
								v191 = (((v160 & 63u64)) as u32);
								v192 = 8u32.wrapping_mul(v189);
								v195 = (((v157.wrapping_add(((v192 as u64))) as u64)) as *const u64).read_unaligned();
								v199 = (((v157.wrapping_add(((v192.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v201 = v195.wrapping_shr(((v191 as u64)) as u32);
								v202 = v199.wrapping_shl(1u64 as u32);
								v207 = (((v201 | v202.wrapping_shl(((63u32.wrapping_sub(v191) as u64)) as u32))) & v187);
								v162 = v207;
								break 'b27;
							}
						}
						v164 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v165 = (a1 as u64);
						v168 = v165.wrapping_mul(((((v164 as u32)) as u64)));
						v169 = (a1 as i64);
						v173 = ((v169.wrapping_mul(v164.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v177 = v36.wrapping_add(((v173.wrapping_add(v168.wrapping_shr(16u64 as u32)) as i64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = v177.wrapping_add(v179);
						v182 = v180.wrapping_add(((v162 as i64)));
						v42 = v182;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b41: {
								v214 = i366e7bb7bec26e91(cx, fp.wrapping_add(4096), v17, a0);
								v215 = (v214 as u64);
								v216 = a1.wrapping_shr(7u32 as u32);
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = (v216 as u64);
								v228 = v227.wrapping_mul(v220);
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b41;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b41;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b41;
									}
								}
							}
							'b55: {
								v242 = (v228.wrapping_shr(6u64 as u32) as u32);
								v244 = (((v228 & 63u64)) as u32);
								v245 = 8u32.wrapping_mul(v242);
								v248 = (((v226.wrapping_add(((v245 as u64))) as u64)) as *const u64).read_unaligned();
								v252 = (((v226.wrapping_add(((v245.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v254 = v248.wrapping_shr(((v244 as u64)) as u32);
								v255 = v252.wrapping_shl(1u64 as u32);
								v260 = (((v254 | v255.wrapping_shl(((63u32.wrapping_sub(v244) as u64)) as u32))) & v240);
								v261 = (v34 as u64);
								v263 = v225.wrapping_add(v227.wrapping_mul(v261));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b55;
								} else {
									if ((v34 >= 64u32)) {
										v306 = (!0u64);
										v274 = v306;
										break 'b55;
									} else {
										v309 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v309;
										break 'b55;
									}
								}
							}
							'b63: {
								v276 = (v263.wrapping_shr(6u64 as u32) as u32);
								v278 = (((v263 & 63u64)) as u32);
								v279 = 8u32.wrapping_mul(v276);
								v282 = (((v226.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
								v286 = (((v226.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v288 = v282.wrapping_shr(((v278 as u64)) as u32);
								v289 = v286.wrapping_shl(1u64 as u32);
								v294 = (((v288 | v289.wrapping_shl(((63u32.wrapping_sub(v278) as u64)) as u32))) & v274);
								v296 = (((v294 & 127u64)) as u32);
								v297 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
								v298 = v294.wrapping_shr(7u64 as u32);
								v300 = (((a1 & 127u32)) as u64);
								v301 = (v296 as u64);
								v303 = v298.wrapping_add(v300.wrapping_mul(v301));
								if ((v296 == 0u32)) {
									v314 = 0u64;
									break 'b63;
								} else {
									if ((v296 >= 64u32)) {
										v340 = (!0u64);
										v314 = v340;
										break 'b63;
									} else {
										v343 = 1u64.wrapping_shl(v301 as u32).wrapping_sub(1u64);
										v314 = v343;
										break 'b63;
									}
								}
							}
							v316 = (v303.wrapping_shr(6u64 as u32) as u32);
							v318 = (((v303 & 63u64)) as u32);
							v319 = 8u32.wrapping_mul(v316);
							v322 = (((v297.wrapping_add(((v319 as u64))) as u64)) as *const u64).read_unaligned();
							v326 = (((v297.wrapping_add(((v319.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v328 = v322.wrapping_shr(((v318 as u64)) as u32);
							v329 = v326.wrapping_shl(1u64 as u32);
							v334 = (((v328 | v329.wrapping_shl(((63u32.wrapping_sub(v318) as u64)) as u32))) & v314);
							v336 = v36.wrapping_add(((v260 as i64)));
							v338 = v336.wrapping_add(((v334 as i64)));
							v42 = v338;
							break 'b3;
						} else {
							'b44: {
								v231 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
								v232 = (a1 as u64);
								v233 = (v34 as u64);
								v234 = v232.wrapping_mul(v233);
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b44;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b44;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b44;
									}
								}
							}
							'b58: {
								v350 = (v234.wrapping_shr(6u64 as u32) as u32);
								v352 = (((v234 & 63u64)) as u32);
								v353 = 8u32.wrapping_mul(v350);
								v356 = (((v231.wrapping_add(((v353 as u64))) as u64)) as *const u64).read_unaligned();
								v360 = (((v231.wrapping_add(((v353.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v362 = v356.wrapping_shr(((v352 as u64)) as u32);
								v363 = v360.wrapping_shl(1u64 as u32);
								v368 = (((v362 | v363.wrapping_shl(((63u32.wrapping_sub(v352) as u64)) as u32))) & v348);
								v369 = i366e7bb7bec26e91(cx, fp.wrapping_add(4096), v17, a0);
								v370 = (v32 as u64);
								v371 = v368.wrapping_mul(v370);
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b58;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b58;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b58;
									}
								}
							}
							v384 = (v371.wrapping_shr(6u64 as u32) as u32);
							v386 = (((v371 & 63u64)) as u32);
							v387 = 8u32.wrapping_mul(v384);
							v390 = (((v369.wrapping_add(((v387 as u64))) as u64)) as *const u64).read_unaligned();
							v394 = (((v369.wrapping_add(((v387.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v396 = v390.wrapping_shr(((v386 as u64)) as u32);
							v397 = v394.wrapping_shl(1u64 as u32);
							v404 = v36.wrapping_add(((((((v396 | v397.wrapping_shl(((63u32.wrapping_sub(v386) as u64)) as u32))) & v382)) as i64)));
							v42 = v404;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i045b63297d8feba2(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i6310b7900e7069e2(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i045cceef8ddd0a0b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v44: u32;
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
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v142: u64;
	let mut v143: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u32;
	let mut v162: u32;
	let mut v164: u32;
	let mut v167: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v7);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = a2.wrapping_add(((v82.wrapping_mul(v51) as u64)));
								v143 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v143 as u64) as *mut u8, 176);
								v146 = (((v139.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v147 = i3da52405010071fc(cx, fp.wrapping_add(28672), v112, v143, v146);
								v149 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v150 = i3da52405010071fc(cx, fp.wrapping_add(28672), v112, v143, v149);
								v152 = (((v139.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v153 = i3da52405010071fc(cx, fp.wrapping_add(28672), v112, v143, v152);
								v155 = (((v139.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v156 = i3da52405010071fc(cx, fp.wrapping_add(28672), v112, v143, v155);
								v158 = (((v142.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v159 = i79dcae3ef5fa8099(cx, fp.wrapping_add(28672), v112, v147, v150, v153, v156, v158);
								v162 = v159;
								break 'b25;
							} else {
								v162 = v44;
								break 'b25;
							}
						}
						v164 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v162 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v164);
						if v62 {
							v167 = v82.wrapping_add(1u32);
							if v62 {
								if ((v167 < v47)) {
									v82 = v167;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i048a8be713fe5011(cx: Cx) {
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
	ifa9d1193c4f3d6bd(cx, fp.wrapping_add(8192), v1, v64);
	return;
}


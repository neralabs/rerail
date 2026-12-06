//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `consolidate_pscan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifca070907d9e5f2d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v122 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i336bbff64355aa4c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v66, v69, true);
			v124 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v131);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v132, v128);
			v135 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i788ef6c257ab5062(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v6, 104);
			ibc478e67b34caad4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v129, v139, a30, a31, a27, v77);
			i89c8d3edd1beceb5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v129, v140, a30, a31, a28);
			return ;
		}
	}
}

/// `intern_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifd09d1531f969757(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i5d59e392a4f05092(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `state_layers`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifde779de922710c4(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: bool;
	let mut v30: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v26: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	'b3: {
		v2 = k;
		v11 = (a1 != 4294967295u32);
		if v11 {
			v30 = true;
			break 'b3;
		} else {
			v30 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v30 {
			(v13, v14) = (0u32, a1);
			'l6: loop {
				v15 = v13.wrapping_add(1u32);
				v18 = a2.wrapping_add((((v13 as u64)).wrapping_mul(80u64)));
				v19 = fla((cx.fp as u64).wrapping_add(6656), 80);
				i5804f94a95a01dde(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v2, a0, v14);
				v21 = fla((cx.fp as u64).wrapping_add(18432), 80);
				cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v2, 80);
				{ let f = at((cx.fp as u64).wrapping_add(6656), iota(0), 80); core::ptr::copy(f[first(&v2) & 7] as *const u8, (v18 as u64) as *mut u8, 80); }
				v24 = any(&v2);
				if v24 {
					v39 = (((a2.wrapping_add((((v15.wrapping_sub(1u32) as u64)).wrapping_mul(80u64))).wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v42 = (v39 != 4294967295u32);
							if v42 {
								v45 = (v15 < 65u32);
								v48 = v45;
								break 'b14;
							} else {
								v48 = v42;
								break 'b14;
							}
						}
						if v48 {
							(v13, v14) = (v15, v39);
							continue 'l6;
						} else {
							v26 = v15;
							break 'b7;
						}
					} else {
						v26 = v15;
						break 'b7;
					}
				} else {
					v26 = v15;
					break 'b7;
				}
			}
		} else {
			v26 = 0u32;
			break 'b7;
		}
	}
	return v26;
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife1de18eda082e49(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	ifca070907d9e5f2d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife1f2b5beb8db447(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v7: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v138: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v182: R<4>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v162: R<2>;
	v7 = k;
	v28 = fla((cx.fp as u64).wrapping_add(3584), 480);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v7, 480);
	v30 = fla((cx.fp as u64).wrapping_add(3804), 480);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v32 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v31); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v33 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v34 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v35 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
	v37 = cge_r(v32, v35);
	v38 = and_r(v7, v37);
	v39 = bic_r(v7, v38);
	v40 = any(&v39);
	if v40 {
		'b7: {
			v42 = ic90d7c2d4ab3f2cf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v39, a0, v28, v32);
			v43 = lda_u64(a1, v39);
			v48 = lda_u32(add64(v43, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v39);
			v49 = fla((cx.fp as u64).wrapping_add(3588), 480);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 480);
			v52 = cge_r(v32, v50);
			v53 = and_r(v39, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v57 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
					v58 = bsl_r(v53, { let w0 = words2(v48); let w1 = words2(v57); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v59 = add_r(v42, splat(40u32 as u32));
					v62 = cat_w(and_r(v59, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v65 = lda_u32(add64(a0, cat_w(v59, R([vdupq_n_u32(0); 2]))), v53);
					v69 = lo::<2, 4>(add64(v62, mul64(sx64(v65), splat64((4i64 as i64) as u64))));
					v73 = add64(a0, cat_w(add_r(v69, mul_r(splat(4u32 as u32), v34)), R([vdupq_n_u32(0); 2])));
					v74 = fla((cx.fp as u64).wrapping_add(3808), 480);
					v75 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 480);
					sta_u32(v73, v53, add_r(v75, v58));
					v78 = add_r(v42, splat(72u32 as u32));
					v82 = lda_u32(add64(a0, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					v84 = cne_r(v82, splat(0u32 as u32));
					v85 = and_r(v53, v84);
					v86 = any(&v85);
					if v86 {
						v95 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v98 = lda_u32(add64(a0, cat_w(v78, R([vdupq_n_u32(0); 2]))), v85);
						v104 = add64(a0, cat_w((lo::<2, 4>(add64(v95, mul64(sx64(v98), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v106 = add64(v104, cat_w(v34, R([vdupq_n_u32(0); 2])));
						v107 = add64(v28, splat64(232u64 as u64));
						v108 = add64(v28, splat64(56u64 as u64));
						v109 = cat_w(v32, R([vdupq_n_u32(0); 2]));
						v111 = add64(v108, mul64(v109, splat64(32u64 as u64)));
						v112 = add64(v28, splat64(16u64 as u64));
						v115 = lda_u32(add64(v112, mul64(v109, splat64(4u64 as u64))), v85);
						v116 = i325a571b7fc964ca(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v85, v107, v58, v111, v115);
						sta_u8(v106, v85, and_r(v116, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v121 = add_r(v42, splat(56u32 as u32));
					v125 = lda_u32(add64(a0, cat_w(add_r(v121, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = and_r(v53, v127);
					v132 = and_r(v126, ceq_r(and_r(v34, splat(63)), splat(0u32 as u32)));
					v133 = and_r(v53, v132);
					v134 = any(&v133);
					if v134 {
						v138 = cat_w(and_r(v121, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v141 = lda_u32(add64(a0, cat_w(v121, R([vdupq_n_u32(0); 2]))), v133);
						v145 = lo::<2, 4>(add64(v138, mul64(sx64(v141), splat64((8i64 as i64) as u64))));
						v150 = add64(a0, cat_w(add_r(v145, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2])));
						v151 = add64(v28, splat64(232u64 as u64));
						v152 = add64(v28, splat64(56u64 as u64));
						v157 = lda_u32(add64(add64(v152, mul64(cat_w(v32, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), splat64(0u64 as u64)), v133);
						v158 = if8c6073b407378ee(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v133, v151, v58, v157);
						sta_u64(v150, v133, v158);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v162 = orr_r(v38, v53);
				v89 = v162;
				break 'b7;
			} else {
				v89 = v38;
				break 'b7;
			}
		}
		v90 = bic_r(v39, v89);
		v91 = any(&v90);
		if v91 {
			v164 = fla((cx.fp as u64).wrapping_add(21760), 480);
			cpyb((cx.fp as u64).wrapping_add(21760), (cx.fp as u64).wrapping_add(3584), &v90, 480);
			v166 = ic90d7c2d4ab3f2cf(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v90, a0, v164, v32);
			v170 = lda_u32(add64(a0, cat_w(add_r(v166, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
			v172 = cne_r(v170, splat(0u32 as u32));
			v173 = and_r(v90, v172);
			v174 = orr_r(v89, v173);
			v175 = bic_r(v90, v174);
			v176 = any(&v175);
			if v176 {
				v179 = add_r(v42, splat(40u32 as u32));
				v180 = (!3u32);
				v182 = cat_w(and_r(v179, splat(v180 as u32)), R([vdupq_n_u32(0); 2]));
				v185 = lda_u32(add64(a0, cat_w(v179, R([vdupq_n_u32(0); 2]))), v175);
				v189 = lo::<2, 4>(add64(v182, mul64(sx64(v185), splat64((4i64 as i64) as u64))));
				v190 = mul_r(splat(4u32 as u32), v34);
				v193 = add64(a0, cat_w(add_r(v189, v190), R([vdupq_n_u32(0); 2])));
				v194 = fla((cx.fp as u64).wrapping_add(3808), 480);
				v195 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 480);
				v196 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
				sta_u32(v193, v175, add_r(v195, bsl_r(v175, { let w0 = words2(v48); let w1 = words2(v196); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
				v200 = add_r(v42, splat(48u32 as u32));
				v202 = cat_w(and_r(v200, splat(v180 as u32)), R([vdupq_n_u32(0); 2]));
				v205 = lda_u32(add64(a0, cat_w(v200, R([vdupq_n_u32(0); 2]))), v175);
				v212 = add64(a0, cat_w(add_r((lo::<2, 4>(add64(v202, mul64(sx64(v205), splat64((4i64 as i64) as u64))))), v190), R([vdupq_n_u32(0); 2])));
				v213 = lda_u64(a1, v175);
				v215 = lda_u32(add64(a1, splat64(20u64 as u64)), v175);
				v220 = lda_u64(add64(v213, cat_w(add_r(v215, mul_r(splat(8u32 as u32), v48)), R([vdupq_n_u32(0); 2]))), v175);
				v222 = lo::<2, 4>(shr64(v220, (32u64 as u32) % 64));
				sta_u32(v212, v175, and_r(v222, splat(((!1u32)) as u32)));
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

/// `own_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife36921c2326c2e2(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: i64;
	let mut v33: i64;
	let mut v30: u64;
	let mut v31: i64;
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
			v27 = i91fc96941f926727(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i73d11080821921f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = (v30 as i64);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `sk_counter_add`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife3e6d00017607d7(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	v4 = k;
	v14 = lo::<2, 4>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
	v19 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v14.0[r], v4.0[r])));
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let (v, ix, km): (R<2>, R<2>, R<2>) = (add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), v14, v4); for r in 0..2 { scatter_u32((0u64.wrapping_add((v15 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
	return ;
}

/// `own_live`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife5c02d1ef820247(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v15 = i8268b473eebbd412(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 2]));
		v18 = and_r(v3, v17);
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a3, splat64(60u64 as u64));
				v23 = lda_u32(v22, v19);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v19, v25);
				v27 = any(&v26);
				if v27 {
					v32 = lda_u32(v22, v26);
					v33 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a3, a4, v32);
					v34 = bsl_w(v26, v33, splat64((0i64 as i64) as u64));
					v37 = v34;
					break 'b6;
				} else {
					v37 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v39, v40, v41, v42, v43) = (v19, a1, splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v18);
			'l7: loop {
				'b12: {
					v44 = any(&v39);
					if v44 {
						v50 = cne_r(v40, a2);
						v51 = and_r(v39, v50);
						v52 = any(&v51);
						if v52 {
							'b15: {
								v55 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v56 = fla((cx.fp as u64).wrapping_add(12032), 80);
								v57 = (l64(a0)[first(&v51) & 7] as u64);
								v59 = eq64(a0, splat64(v57 as u64));
								v60 = bic_r(v51, v59);
								v61 = any(&v60);
								if v61 {
									i49d095a5ba5c9448(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v51, a0, v40);
									v65 = fla((cx.fp as u64).wrapping_add(24064), 80);
									cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								} else {
									i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v51, v57, v40);
									v69 = fla((cx.fp as u64).wrapping_add(24064), 80);
									cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v51, 80);
								v74 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v75 = bsl_r(v51, v74, v41);
								v76 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v51, 80);
								v78 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v79 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v80 = v79;
								v81 = and_r(v51, v80);
								v82 = bic_r(v51, v80);
								v83 = any(&v81);
								if v83 {
									v85 = ia3acb0455715c879(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v81, v76, a3, a4);
									v87 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v85.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v90 = v87;
									break 'b18;
								} else {
									v90 = splat(v13 as u32);
									break 'b18;
								}
							}
							'b21: {
								v91 = any(&v82);
								if v91 {
									v93 = ib0f2d24874ff54d8(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v82, v76, v37, a4);
									v95 = bsl_r(v82, and_r(v93, splat(1)), v90);
									v98 = v95;
									break 'b21;
								} else {
									v98 = v90;
									break 'b21;
								}
							}
							v100 = cne_r(v98, R([vdupq_n_u32(0); 2]));
							v101 = and_r(v51, v100);
							v102 = bsl_r(v101, splat(if false { u32::MAX } else { 0 }), v42);
							v103 = orr_r(v43, v101);
							v104 = bic_r(v51, v103);
							v105 = bsl_r(v104, v75, v40);
							(v39, v40, v41, v42, v43) = (v104, v105, v75, v102, v103);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v46 = bic_r(v19, v43);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v42);
				v30 = v47;
				break 'b5;
			}
		} else {
			v30 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife885773e567569c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> u32 {
	let mut v0: R<2>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u32;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = if7680f46ea03a742(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v18)).wrapping_add(a4), 1u32);
		v23 = (v22 as u32);
		if ((v23 != 255u32)) {
			v29 = v23;
			break 'b3;
		} else {
			v27 = i699999dbcc3d0f63(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a6, a7);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `perm_span`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife8ebc3bf85b79ea(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i9116adde0aa97e8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ibd2b679d5fc64356(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = ibd2b679d5fc64356(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = ibd2b679d5fc64356(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifea56028b371131e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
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
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i2508edd146be87ae(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i59fafcefee8646fd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (cx.fp as u64).wrapping_add(25600);
				i414158fc463613ce(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v12);
				v56 = (cx.fp as u64).wrapping_add(55808);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (cx.fp as u64).wrapping_add(32512);
				i414158fc463613ce(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `drop_parts_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifeb7a3790d891b17(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i50c5874d95f53674(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_known_mask`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifefd3f875a799182(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `enc_form`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff1ba82a4b90ce50(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `text_ok`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff1ef49bb1c5e372(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(768), 4);
	v12 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let v: R<2> = v12; for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(768)) as *mut u32).add(4 * r), v.0[r], v2.0[r]); } }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((cx.fp as u64).wrapping_add(1024), 4);
				v25 = i554cd6ba63b1ec52(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff320efb17053d36(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v109 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i336bbff64355aa4c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v63, v66, false);
			v111 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v96, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v96, 216);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v116 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v117 = v63.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v119, v115);
			v122 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v96, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v96, 64);
			v125 = (((v117 as u64)) as *const u32).read_unaligned();
			v126 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v125);
			v127 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v129 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v130 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v129);
			v131 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v96, 64);
			v133 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v96);
			v136 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i788ef6c257ab5062(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, splat64(v130 as u64), v108, v135);
			v138 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v96, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v96, 104);
			v141 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i58c09679b489bb41(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v108, v116, splat64(v126 as u64), v127);
			v143 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v96, 360);
			i721d3c42d221e531(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v141, v77);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff34a1f8a20576ed(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v109 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v110 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i336bbff64355aa4c(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v64, v67, true);
			v112 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v97, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v97, 216);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v117 = v64.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v119, v116);
			v122 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v97, 64);
			v125 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v127 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
			v128 = (((v117 as u64)) as *const u32).read_unaligned();
			v129 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v128);
			v130 = id9d151a432a7634c(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v109, v116, v78);
			sta_u32(add64(v125, cat_w(add_r(v127, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 2]))), v97, v78);
			return ;
		} else {
			return ;
		}
	}
}

/// `delta_work`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iffbaf2d70bffb8ba(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v24: R<2>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
																																											}
																																										}
																																									}
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `wv_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iffbfb4055d97c515(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v31: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v63: R<2>;
	let mut v54: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = 384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32)));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v31 = a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v27)) as u64)));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				(((v31 as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v2)] as u32));
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v36 = a2.wrapping_add(((v24.wrapping_add(8u32) as u64)));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	(((v36 as u64)) as *mut u32).write_unaligned((words2(mul_r(v44, a4))[last(&v2)] as u32));
	if ((a5 != 4294967295u32)) {
		(((a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(a5))) as u64))) as u64)) as *mut u32).write_unaligned((words2(a6)[last(&v2)] as u32));
		return ;
	} else {
		return ;
	}
}

/// `ch_insert_patterns`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iffc1d227a961bb11(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v4: R<2>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v51: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v55: u32;
	let mut v59: bool;
	let mut v56: bool;
	let mut v62: u32;
	let mut v63: u32;
	let mut v321: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v84: u32;
	let mut v91: u32;
	let mut v98: u32;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v78: u32;
	let mut v113: u32;
	let mut v117: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v125: u32;
	let mut v129: u32;
	let mut v79: bool;
	let mut v149: u32;
	let mut v313: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v146: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v150: bool;
	let mut v155: u32;
	let mut v213: u32;
	let mut v214: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v237: u32;
	let mut v178: u32;
	let mut v182: u32;
	let mut v185: bool;
	let mut v305: u32;
	let mut v188: u32;
	let mut v195: u32;
	let mut v199: u32;
	let mut v200: bool;
	let mut v250: u32;
	let mut v202: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v231: bool;
	let mut v247: u32;
	let mut v299: u32;
	let mut v234: u32;
	let mut v303: u32;
	let mut v259: u32;
	let mut v269: u32;
	let mut v293: bool;
	let mut v271: u32;
	let mut v296: u32;
	'b4: {
		v4 = k;
		v27 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v34, v35) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v37 = 2784u32.wrapping_add(16u32.wrapping_mul(v34));
					v40 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v48 = (((a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 != 0u32)) {
						v55 = v35;
						break 'b7;
					} else {
						v59 = i2e8a0c26485ecd71(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, a1, v31, v34);
						if ((0u32 < v44)) {
							(v62, v63) = (0u32, v35);
							'l12: loop {
								'b32: {
									'b21: {
										v69 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v40.wrapping_add(v62))) as u64))) as u64)) as *const u32).read_unaligned();
										v73 = (((a0.wrapping_add(((v69.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
										v74 = v69.wrapping_add(48u32);
										if v59 {
											'b22: {
												v84 = (((a0.wrapping_add(((v69.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v84 == 0u32)) {
													v91 = 0u32;
													break 'b22;
												} else {
													if ((v84 == 2u32)) {
														v91 = 3u32;
														break 'b22;
													} else {
														v98 = (((a0.wrapping_add(((v69.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v98 == 4294967295u32)) {
															v91 = 1u32;
															break 'b22;
														} else {
															v91 = 2u32;
															break 'b22;
														}
													}
												}
											}
											if ((v91 == 3u32)) {
												v78 = v63;
												break 'b32;
											} else {
												break 'b21;
											}
										} else {
											break 'b21;
										}
									}
									i9acc45c6bb6655c1(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v69);
									if ((0u32 < v73)) {
										(v108, v109, v110) = (v74, v63, 0u32);
										'l31: loop {
											'b39: {
												v113 = (((a0.wrapping_add(((v108 as u64))) as u64)) as *const u32).read_unaligned();
												v117 = (((a0.wrapping_add(((v108.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v120 = a0.wrapping_add(((v108.wrapping_add(8u32) as u64)));
												v121 = (((v120 as u64)) as *const u32).read_unaligned();
												v125 = (((a0.wrapping_add(((v108.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v129 = (((a0.wrapping_add(((v108.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v113 == 2u32)) {
													if ((((v125 & 33423360u32)) != 0u32)) {
														v141 = (((a0.wrapping_add(((v108.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
														v142 = (((v120 as u64)) as *const u32).read_unaligned();
														v146 = v108.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v142))));
														(v152, v153, v154) = (0u32, v146, v109);
														'l42: loop {
															'b54: {
																v155 = 17u32.wrapping_add(v152);
																if ((((v125.wrapping_shr(v155 as u32) & 1u32)) != 0u32)) {
																	v163 = (((a0.wrapping_add(((v153.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v164 = ia3d6f8f4a6a2c373(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v153, v141, 1u32);
																	v166 = (v163 & ((!v164)));
																	if ((v166 != 0u32)) {
																		v178 = (((a0.wrapping_add(((v153.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v182 = (((a0.wrapping_add(((v153.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v185 = i2e882aa9b10cd7bb(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v27, v29, v178, ((v182 | v166.wrapping_shl(16u32 as u32))));
																		if v185 {
																			v188 = v154.wrapping_add(1u32);
																			v170 = v188;
																			break 'b54;
																		} else {
																			v170 = v154;
																			break 'b54;
																		}
																	} else {
																		v170 = v154;
																		break 'b54;
																	}
																} else {
																	v170 = v154;
																	break 'b54;
																}
															}
															if ((v125.wrapping_shr(v155.wrapping_add(1u32) as u32) == 0u32)) {
																v149 = v170;
																break 'b39;
															} else {
																v195 = (((a0.wrapping_add(((v153.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v199 = v153.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v195))));
																v200 = any(&v4);
																if v200 {
																	v202 = v152.wrapping_add(1u32);
																	if v200 {
																		if ((v202 < 8u32)) {
																			(v152, v153, v154) = (v202, v199, v170);
																			continue 'l42;
																		} else {
																			v149 = v170;
																			break 'b39;
																		}
																	} else {
																		v149 = v170;
																		break 'b39;
																	}
																} else {
																	v149 = v170;
																	break 'b39;
																}
															}
														}
													} else {
														v149 = v109;
														break 'b39;
													}
												} else {
													v149 = v109;
													break 'b39;
												}
											}
											'b51: {
												v150 = any(&v4);
												if v150 {
													'b57: {
														if ((v113 != 5u32)) {
															if ((v113 != 7u32)) {
																if ((v113 != 9u32)) {
																	if ((((v125 & 255u32)) == 255u32)) {
																		if ((v129 != 0u32)) {
																			v231 = i2e882aa9b10cd7bb(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v27, v29, v117, ((v121 | v129.wrapping_shl(16u32 as u32))));
																			if v231 {
																				v234 = v149.wrapping_add(1u32);
																				v237 = v234;
																				break 'b57;
																			} else {
																				v237 = v149;
																				break 'b57;
																			}
																		} else {
																			v237 = v149;
																			break 'b57;
																		}
																	} else {
																		v237 = v149;
																		break 'b57;
																	}
																} else {
																	v237 = v149;
																	break 'b57;
																}
															} else {
																v237 = v149;
																break 'b57;
															}
														} else {
															v237 = v149;
															break 'b57;
														}
													}
													'b76: {
														if v150 {
															if ((0u32 < v121)) {
																(v239, v240) = (0u32, 0u32);
																'l83: loop {
																	'b100: {
																		'b95: {
																			v247 = (((a0.wrapping_add(((v108.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v239)))) as u64))) as u64)) as *const u32).read_unaligned();
																			if ((v247 == 1u32)) {
																				break 'b95;
																			} else {
																				if ((v247 == 4u32)) {
																					break 'b95;
																				} else {
																					if ((v247 == 5u32)) {
																						break 'b95;
																					} else {
																						v269 = v240;
																						break 'b100;
																					}
																				}
																			}
																		}
																		v259 = (v240 | 1u32.wrapping_shl(v239 as u32));
																		v269 = v259;
																		break 'b100;
																	}
																	if v150 {
																		v271 = v239.wrapping_add(1u32);
																		if v150 {
																			if ((v271 < v121)) {
																				(v239, v240) = (v271, v269);
																				continue 'l83;
																			} else {
																				v250 = v269;
																				break 'b76;
																			}
																		} else {
																			v250 = v269;
																			break 'b76;
																		}
																	} else {
																		v250 = v269;
																		break 'b76;
																	}
																}
															} else {
																v250 = 0u32;
																break 'b76;
															}
														} else {
															v250 = 0u32;
															break 'b76;
														}
													}
													'b94: {
														if ((v113 == 1u32)) {
															if ((((v125.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																if ((((v125 & 255u32)) == 255u32)) {
																	if ((v250 != 0u32)) {
																		v293 = i2e882aa9b10cd7bb(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v27, v29, v117, ((v121 | v250.wrapping_shl(16u32 as u32))));
																		if v293 {
																			v296 = v237.wrapping_add(1u32);
																			v299 = v296;
																			break 'b94;
																		} else {
																			v299 = v237;
																			break 'b94;
																		}
																	} else {
																		v299 = v237;
																		break 'b94;
																	}
																} else {
																	v299 = v237;
																	break 'b94;
																}
															} else {
																v299 = v237;
																break 'b94;
															}
														} else {
															v299 = v237;
															break 'b94;
														}
													}
													v303 = v108.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v121))));
													(v213, v214) = (v303, v299);
													break 'b51;
												} else {
													(v213, v214) = (v108, v149);
													break 'b51;
												}
											}
											if v150 {
												v305 = v110.wrapping_add(1u32);
												if v150 {
													if ((v305 < v73)) {
														(v108, v109, v110) = (v213, v214, v305);
														continue 'l31;
													} else {
														v78 = v214;
														break 'b32;
													}
												} else {
													v78 = v214;
													break 'b32;
												}
											} else {
												v78 = v214;
												break 'b32;
											}
										}
									} else {
										v78 = v63;
										break 'b32;
									}
								}
								v79 = any(&v4);
								if v79 {
									v313 = v62.wrapping_add(1u32);
									if v79 {
										if ((v313 < v44)) {
											(v62, v63) = (v313, v78);
											continue 'l12;
										} else {
											v55 = v78;
											break 'b7;
										}
									} else {
										v55 = v78;
										break 'b7;
									}
								} else {
									v55 = v78;
									break 'b7;
								}
							}
						} else {
							v55 = v35;
							break 'b7;
						}
					}
				}
				v56 = any(&v4);
				if v56 {
					v321 = v34.wrapping_add(1u32);
					if v56 {
						if ((v321 < a1)) {
							(v34, v35) = (v321, v55);
							continue 'l3;
						} else {
							v51 = v55;
							break 'b4;
						}
					} else {
						v51 = v55;
						break 'b4;
					}
				} else {
					v51 = v55;
					break 'b4;
				}
			}
		} else {
			v51 = 0u32;
			break 'b4;
		}
	}
	return v51;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iffeaf1489eb43ac1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ied54e3feb6198c7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifff75fba552c8b17(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (cx.fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = i791b3e3b4688141d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}


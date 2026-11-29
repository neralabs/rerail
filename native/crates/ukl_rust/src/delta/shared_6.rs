//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_places_items_inner`.
pub(super) unsafe fn i4db861f729cabb54(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i646dce5ba055d9fc(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `atom_is`.
pub(super) unsafe fn i4dcd13b3ae931a8e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2b: *const u8, x2i: u32) -> R<8> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z8; 3];
	let [mut x3, mut x4, mut x5] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = ie2300e61e20da63e(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z16;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<16>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t12 = splat64((t8[32 + j] as u64) << 32 | t8[j] as u64);
				let t13 = splat(u32::MAX);
				let t14 = n32(t13, 0);
				let t15 = if any_n(&t14) { i90e54cbbdef1a689(l, lid0, t14, t11, n64(t12, 0)) } else { Z4 };
				let t16 = n32(t13, 1);
				let t17 = if any_n(&t16) { i90e54cbbdef1a689(l, lid0.wrapping_add(8u32), t16, t11, n64(t12, 1)) } else { Z4 };
				let t18 = n32(t13, 2);
				let t19 = if any_n(&t18) { i90e54cbbdef1a689(l, lid0.wrapping_add(16u32), t18, t11, n64(t12, 2)) } else { Z4 };
				let t20 = n32(t13, 3);
				let t21 = if any_n(&t20) { i90e54cbbdef1a689(l, lid0.wrapping_add(24u32), t20, t11, n64(t12, 3)) } else { Z4 };
				let t22 = j64([t15, t17, t19, t21]);
				t9[j] = vgetq_lane_u32::<0>(t22[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t22[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = ib52cbb4a81ccb343(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = ib52cbb4a81ccb343(l, lid0, live, x0b, x0i, x1);
	let t23 = iota(x2i);
	let t24 = ix_on(live, t23);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t24, 32);
	let mut t25 = live;
	loop {
		let t26 = i20da87fa50dd27d7(l, lid0, t25, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t25, t26, x8);
		let t27 = Z8;
		let t28 = cne_r(t26, t27);
		let t29 = splat(4294967295u32);
		let t30 = cne_r(x8, t29);
		let t31 = t28 & t30;
		t25 = t25 & t31;
		if !any(&t25) { break; }
		x9 = 0u32;
		let mut t32 = t25;
		loop {
			let t33 = splat(x9);
			let t34 = clt_r(t33, x8);
			t32 = t32 & t34;
			if !any(&t32) { break; }
			let t35 = ge64(x4, x5);
			let t36 = iota(x0i);
			let t37 = ix_on(t32, t36);
			let t38 = ld_u64(x0b as *const u8, t37, 16);
			let t39 = x3 + x4;
			let t40 = t38 + t39;
			let t41 = lda_u8(t40, t32);
			let t42: R<8> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t43 = splat(255u32);
			let t44 = t42 & t43;
			let t45 = cne_r(t41, t44);
			let t46 = t35 | t45;
			let t47 = t32 & t46;
			{
				let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t47, t48, res);
				live = live & !t47;
			}
			let t49 = t32 & live;
			let t50 = x9;
			x9 = x9.wrapping_add(1u32);
			let t51 = x4 + splat64(1u64);
			let t52 = x4;
			x4 = bsl_w(t49, t51, x4);
			t32 = t32 & live;
		}
		t25 = t25 & live;
	}
	if any(&live) {
		let t53 = Z8;
		let t54 = ceq_r(x8, t53);
		let t55 = eq64(x4, x5);
		let t56 = t54 & t55;
		res = bsl_r(live, t56, res);
		live = live & !live;
	}
	res
}

/// `sk_decode_cleared`.
pub(super) unsafe fn i4e04494994549947(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<8> {
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	x4 = ibbc72a818cf49dcc(l, lid0, live, x0, x1, x2, x3, 1i32 != 0);
	let t0 = !x4;
	let t1 = t0 & live;
	if any(&t1) {
		ie4ca7f581dc0d771(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

/// `ukl_sg_sum`.
#[inline]
pub(super) unsafe fn i4e60fd31b221e142(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i3c8129a70acec6d3(l, lid0, live, x0);
	return res;
}

/// `sk_remove`.
pub(super) unsafe fn i4e9b8e7145a242db(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<16> = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x4, mut x9, mut x11] = [Z8; 3];
	let [mut x3, mut x8] = [Z16; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t1 = addrs_w(x0, live);
	let t2 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t3 = lt64(x2_w, t2);
	let mut t4 = Z16;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x2_w, t4);
	}
	{
		let t7 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
		t4 = bsl_w(t6, t7, t4);
	}
	x2_w = t4;
	let t8 = eq64(x2_w, splat64(0u64));
	let t9 = t8 & live;
	if any(&t9) {
		return;
	}
	x3 = ie470f66fecb60874(l, lid0, live, x1);
	x4 = i26b8899bbd894cbb(l, lid0, live, x3);
	x5 = icdecb7ce71921e31(l, lid0, live, x3);
	let t10 = splat64(0u64) - x2_w;
	i363ca48f3b8439de(l, lid0, live, x0, x3, t10);
	let t11 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t12 = t11 - x2_w;
	sta_u64(x0, live, t12);
	let t13 = x0 + splat64(8u64);
	let t14: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	let t16 = eq64(t15, splat64(2u64));
	let t17 = t16 & live;
	if any(&t17) {
		idad60df83581d517(l, lid0, live, x0, x1, x2_w);
	} else {
		let t18 = x0 + splat64(8u64);
		let t19: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(1u64));
		let t22 = t21 & live;
		if any(&t22) {
			i5ada5d3e6a189e3d(l, lid0, live, x0, x1, x2_w);
		} else {
			let t23 = x0 + splat64(8u64);
			let t24: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
			let t25 = ldj_u64(|j| (t24[j] as *const u8) as *const u8);
			let t26 = eq64(t25, splat64(0u64));
			let t27 = t26 & live;
			if any(&t27) {
				let t28 = i264bff052c7e5ed0(l, lid0, live, x0, x1, x2_w);
				let t29 = ne64(t28, splat64(0i64 as u64));
				let t30 = t29 & live;
				if any(&t30) {
					return;
				}
				x6 = 0u32;
				loop {
					if !(x6 < 256u32) { break; }
					let t31 = x0 + splat64(80u64);
					let t32: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t33 = t31 + splat64(x6 as u64);
					let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((x6 as u64) as u64 as usize));
					let t35 = splat(0u8 as u32);
					sta_u8(t33, live, t35);
					let t36 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t37 = live;
				loop {
					let t38 = x0 + splat64(16u64);
					let t39: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(16u64 as u64 as usize));
					let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
					let t41 = lt64(splat64(x7 as u64), t40);
					t37 = t37 & t41;
					if !any(&t37) { break; }
					let mut t42 = Z8;
					let t43 = x0 + splat64(1360u64);
					let t44: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
					let t45 = t43 + splat64((x7 as u64).wrapping_mul(16u64));
					let t46: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
					let t47 = t45 + splat64(1u64.wrapping_mul(8u64));
					let t48: [usize; 32] = core::array::from_fn(|j| t46[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
					let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
					let t50 = ge64s(splat64(0i64 as u64), t49);
					let t51 = t50 & t37;
					if any(&t51) {
						t42 = t42 | t37;
					}
					let t52: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t42[r])));
					if any(&t52) {
						let t53 = x0 + splat64(1360u64);
						let t54: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
						let t55 = t53 + splat64((x7 as u64).wrapping_mul(16u64));
						let t56: [usize; 32] = core::array::from_fn(|j| t54[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
						let t57 = t55 + splat64(0u64.wrapping_mul(8u64));
						let t58: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
						let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
						x8 = ie470f66fecb60874(l, lid0, t37, t59);
						x9 = i26b8899bbd894cbb(l, lid0, t37, x8);
						x10 = icdecb7ce71921e31(l, lid0, t37, x8);
						let t60 = x0 + splat64(80u64);
						let t61: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
						let t62: R<8> = lo(x9);
						let t63 = t60 + cat_w(t62, Z8);
						let t64 = lda_u8(t63, t37);
						let t65 = splat(x10);
						let t66 = cgt_r(t65, t64);
						let t67 = t66 & t37;
						if any(&t67) {
							let t68 = x0 + splat64(80u64);
							let t69: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
							let t70: R<8> = lo(x9);
							let t71 = t68 + cat_w(t70, Z8);
							let t72 = splat((x10 as u8) as u32);
							sta_u8(t71, t37, t72);
						}
					}
					let t73 = t37 & live;
					let t74 = x7;
					x7 = x7.wrapping_add(1u32);
				}
			} else {
				x11 = iddba0acdbad5ec7f(l, lid0, live, x4, x5);
				let t75 = x0 + splat64(51536u64);
				let t76: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t77: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t78: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t79 = cat_w(t77, t78);
				let t80 = t75 + t79;
				let t81 = lda_u32(t80, live);
				let t82: R<8> = lo(x2_w);
				let t83 = cgt_r(t81, t82);
				let mut t84 = Z8;
				let t85 = live & t83;
				let t86 = live & !t83;
				{
					let t87 = x0 + splat64(51536u64);
					let t88: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
					let t89: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t90: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t91 = cat_w(t89, t90);
					let t92 = t87 + t91;
					let t93 = lda_u32(t92, t85);
					let t94: R<8> = lo(x2_w);
					let t95 = t93 - t94;
					t84 = bsl_r(t85, t95, t84);
				}
				{
					let t96 = Z8;
					t84 = bsl_r(t86, t96, t84);
				}
				let t97 = x0 + splat64(51536u64);
				let t98: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t99: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t100: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t101 = cat_w(t99, t100);
				let t102 = t97 + t101;
				sta_u32(t102, live, t84);
				let t103: u32;
				if ((x5) < (32u32)) {
					t103 = x5;
				} else {
					t103 = 32u32;
				}
				x12 = t103;
				let t104 = x0 + splat64(51536u64);
				let t105: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t106: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t107: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t108 = cat_w(t106, t107);
				let t109 = t104 + t108;
				let t110 = lda_u32(t109, live);
				let t111 = Z8;
				let t112 = ceq_r(t110, t111);
				let t113 = x0 + splat64(80u64);
				let t114: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
				let t115: R<8> = lo(x4);
				let t116 = t113 + cat_w(t115, Z8);
				let t117 = lda_u8(t116, live);
				let t118 = splat(x12);
				let t119 = cge_r(t118, t117);
				let t120 = t112 & t119;
				let t121 = t120 & live;
				if any(&t121) {
					let t122 = i49542cd2063b140d(l, lid0, live, x0, x4);
					let t123 = x0 + splat64(80u64);
					let t124: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t125: R<8> = lo(x4);
					let t126 = t123 + cat_w(t125, Z8);
					let t127 = splat(t122 as u32);
					sta_u8(t126, live, t127);
				}
			}
		}
	}
}

/// `clif_rows_get`.
pub(super) unsafe fn i4ef8f6e07e49c1a9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let [mut x4, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x4 = splat64_n(0u64);
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x4 + splat64_n(8u64);
	let t2 = x0 + t1;
	let t3 = addrs_w_n(t2, live);
	x7 = ldj_u32_n(|j| (t3[j] as *const u8) as *const u8);
	x8 = i7dcf4d531fbced04(l, lid0, live, x0, x4, x6);
	x9 = i8bf2da3552bfbe91(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i4f1180b8dbf5e2c0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z8; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z16; 6];
	let mut live = k;
	let mut res = Z8;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = i6bdc79a8fd69021b(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z8;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<8> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i22b455d85a3bd4a2(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<8> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i113c7bc341762bfa(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = i4d44ce1c9aa06ea5(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<8> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = t8 & t23;
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w(t24, t28, x7);
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = lo(x7) & t33;
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z8) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<8> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = i85332921cb7fad76(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<8> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_pscan_items_n`.
pub(super) unsafe fn i4f7c4e0b70535807(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i3a9ca5f6474f16e3(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z8;
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `ukl_mask64`.
#[inline]
pub(super) unsafe fn i4fd259b310b6c096(l: &Launch, lid0: u32, k: R<8>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn i5096e9f8c9a4892e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = x0 + splat64_n(600u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t3 = splat_n(4u32);
	let t4 = t3 * x1;
	let t5: R<2> = lo_n(t4);
	let t6 = t2 + cat_w_n(t5, Z2);
	let t7 = x0 + t6;
	sta_u32_n(t7, live, x2);
}

/// `digest_before`.
pub(super) unsafe fn i5128a0d0ee38d1e5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x3 = i664ac232a0ea22b6(l, lid0, live, x0b, x0i);
	let t0 = ceq_r(x2, x3);
	let t1 = live & t0;
	if any_n(&t1) {
		let t2 = iota_n(x1i);
		let t3 = ix_on_n(t1, t2);
		let t4 = ld_u64_n(x1b as *const u8, t3, 40);
		let t5 = ix_on_n(t1, t2);
		let t6 = ld_u32_n(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 40);
		let t7 = splat_n(64u32);
		let t8 = x3 + t7;
		let t9 = splat_n(1u32);
		let t10 = t8 - t9;
		let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-6))));
		let t12 = splat_n(8u32);
		let t13 = t12 * t11;
		let t14 = t6 + t13;
		let t15: R<2> = lo_n(t14);
		let t16 = t4 + cat_w_n(t15, Z2);
		let t17 = addrs_w_n(t16, t1);
		let t18 = ldj_u64_n(|j| (t17[j] as *const u8) as *const u8);
		res = bsl_w_n(t1, t18, res);
		live = live & !t1;
	}
	if any_n(&live) {
		let t19 = iota_n(x1i);
		let t20 = ix_on_n(live, t19);
		let t21 = ld_u64_n(x1b as *const u8, t20, 40);
		let t22 = ix_on_n(live, t19);
		let t23 = ld_u32_n(x1b.wrapping_add(12u64 as usize) as *const u8, t22, 40);
		let t24: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6))));
		let t25 = splat_n(8u32);
		let t26 = t25 * t24;
		let t27 = t23 + t26;
		let t28: R<2> = lo_n(t27);
		let t29 = t21 + cat_w_n(t28, Z2);
		let t30 = addrs_w_n(t29, live);
		let t31 = ldj_u64_n(|j| (t30[j] as *const u8) as *const u8);
		let t32 = ix_on_n(live, t19);
		let t33 = ld_u64_n(x1b as *const u8, t32, 40);
		let t34 = ix_on_n(live, t19);
		let t35 = ld_u32_n(x1b.wrapping_add(8u64 as usize) as *const u8, t34, 40);
		let t36 = t25 * x2;
		let t37 = t35 + t36;
		let t38: R<2> = lo_n(t37);
		let t39 = t33 + cat_w_n(t38, Z2);
		let t40 = addrs_w_n(t39, live);
		let t41 = ldj_u64_n(|j| (t40[j] as *const u8) as *const u8);
		let t42 = t31 + t41;
		res = bsl_w_n(live, t42, res);
		live = live & !live;
	}
	res
}

/// `semi_row`.
pub(super) unsafe fn i515cd1d13949677c(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<8>, x4: &mut R<8>) -> R<8> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z8; 4];
	let mut x10 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i1342fd8d5b74d6d7(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = iaf8bcdaacbd8d65e(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	let t4 = n32(live, 0);
	let t5 = if any_n(&t4) { i657c78f6584def85(l, lid0, t4, n64(t2, 0), n32(t3, 0), n32(x3, 0)) } else { Z2 };
	let t6 = n32(live, 1);
	let t7 = if any_n(&t6) { i657c78f6584def85(l, lid0.wrapping_add(8u32), t6, n64(t2, 1), n32(t3, 1), n32(x3, 1)) } else { Z2 };
	let t8 = n32(live, 2);
	let t9 = if any_n(&t8) { i657c78f6584def85(l, lid0.wrapping_add(16u32), t8, n64(t2, 2), n32(t3, 2), n32(x3, 2)) } else { Z2 };
	let t10 = n32(live, 3);
	let t11 = if any_n(&t10) { i657c78f6584def85(l, lid0.wrapping_add(24u32), t10, n64(t2, 3), n32(t3, 3), n32(x3, 3)) } else { Z2 };
	x8 = j32([t5, t7, t9, t11]);
	let t12 = splat64(arg0 as usize as u64);
	let t13 = splat(x5_4);
	let t14 = n32(live, 0);
	let t15 = if any_n(&t14) { i657c78f6584def85(l, lid0, t14, n64(t12, 0), n32(t13, 0), n32(x3, 0)) } else { Z2 };
	let t16 = n32(live, 1);
	let t17 = if any_n(&t16) { i657c78f6584def85(l, lid0.wrapping_add(8u32), t16, n64(t12, 1), n32(t13, 1), n32(x3, 1)) } else { Z2 };
	let t18 = n32(live, 2);
	let t19 = if any_n(&t18) { i657c78f6584def85(l, lid0.wrapping_add(16u32), t18, n64(t12, 2), n32(t13, 2), n32(x3, 2)) } else { Z2 };
	let t20 = n32(live, 3);
	let t21 = if any_n(&t20) { i657c78f6584def85(l, lid0.wrapping_add(24u32), t20, n64(t12, 3), n32(t13, 3), n32(x3, 3)) } else { Z2 };
	x9 = j32([t15, t17, t19, t21]);
	let t22 = !x9;
	let t23 = x8 & t22;
	let t24 = live & t23;
	if any(&t24) {
		let t25 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0] = bsl_r(t24, t25, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0]);
		let mut t26 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t27 = splat64(arg0 as usize as u64);
			let t28 = splat(x5_0);
			let t29 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t30 = n32(t24, 0);
			let t31 = if any_n(&t30) { if0e0c479d421a846(l, lid0, t30, n64(t27, 0), n32(t28, 0), n32(x3, 0), n32(t29, 0)) } else { Z4 };
			let t32 = n32(t24, 1);
			let t33 = if any_n(&t32) { if0e0c479d421a846(l, lid0.wrapping_add(8u32), t32, n64(t27, 1), n32(t28, 1), n32(x3, 1), n32(t29, 1)) } else { Z4 };
			let t34 = n32(t24, 2);
			let t35 = if any_n(&t34) { if0e0c479d421a846(l, lid0.wrapping_add(16u32), t34, n64(t27, 2), n32(t28, 2), n32(x3, 2), n32(t29, 2)) } else { Z4 };
			let t36 = n32(t24, 3);
			let t37 = if any_n(&t36) { if0e0c479d421a846(l, lid0.wrapping_add(24u32), t36, n64(t27, 3), n32(t28, 3), n32(x3, 3), n32(t29, 3)) } else { Z4 };
			let t38 = j64([t31, t33, t35, t37]);
			let t39 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
			let t40 = n32(t24, 0);
			let t41 = if any_n(&t40) { i7f36748dfdf393d9(l, lid0, t40, arg0, x6_0, t39, n64(t38, 0)) } else { Z2 };
			let t42 = n32(t24, 1);
			let t43 = if any_n(&t42) { i7f36748dfdf393d9(l, lid0.wrapping_add(8u32), t42, arg0, x6_0, t39, n64(t38, 1)) } else { Z2 };
			let t44 = n32(t24, 2);
			let t45 = if any_n(&t44) { i7f36748dfdf393d9(l, lid0.wrapping_add(16u32), t44, arg0, x6_0, t39, n64(t38, 2)) } else { Z2 };
			let t46 = n32(t24, 3);
			let t47 = if any_n(&t46) { i7f36748dfdf393d9(l, lid0.wrapping_add(24u32), t46, arg0, x6_0, t39, n64(t38, 3)) } else { Z2 };
			let t48 = j32([t41, t43, t45, t47]);
			let t49: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t48[r])));
			let t50 = splat((x7 as i32) as u32);
			t26 = cne_r(t49, t50);
		}
		let mut t51 = Z8;
		let t52 = t24 & t26;
		let t53 = t24 & !t26;
		{
			let t54 = splat((-1i32) as u32);
			t51 = bsl_r(t52, t54, t51);
		}
		{
			let t55 = splat(0i32 as u32);
			t51 = bsl_r(t53, t55, t51);
		}
		res = bsl_r(t24, t51, res);
		live = live & !t24;
	}
	if any(&live) {
		let t56 = !x8;
		let t57 = x9 & t56;
		let t58 = live & t57;
		if any(&t58) {
			let t59 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0] = bsl_r(t58, t59, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0]);
			let mut t60 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t61 = splat64(arg0 as usize as u64);
				let t62 = splat(x5_4);
				let t63 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t64 = n32(t58, 0);
				let t65 = if any_n(&t64) { if0e0c479d421a846(l, lid0, t64, n64(t61, 0), n32(t62, 0), n32(x3, 0), n32(t63, 0)) } else { Z4 };
				let t66 = n32(t58, 1);
				let t67 = if any_n(&t66) { if0e0c479d421a846(l, lid0.wrapping_add(8u32), t66, n64(t61, 1), n32(t62, 1), n32(x3, 1), n32(t63, 1)) } else { Z4 };
				let t68 = n32(t58, 2);
				let t69 = if any_n(&t68) { if0e0c479d421a846(l, lid0.wrapping_add(16u32), t68, n64(t61, 2), n32(t62, 2), n32(x3, 2), n32(t63, 2)) } else { Z4 };
				let t70 = n32(t58, 3);
				let t71 = if any_n(&t70) { if0e0c479d421a846(l, lid0.wrapping_add(24u32), t70, n64(t61, 3), n32(t62, 3), n32(x3, 3), n32(t63, 3)) } else { Z4 };
				let t72 = j64([t65, t67, t69, t71]);
				let t73 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
				let t74 = n32(t58, 0);
				let t75 = if any_n(&t74) { i7f36748dfdf393d9(l, lid0, t74, arg0, x6_4, t73, n64(t72, 0)) } else { Z2 };
				let t76 = n32(t58, 1);
				let t77 = if any_n(&t76) { i7f36748dfdf393d9(l, lid0.wrapping_add(8u32), t76, arg0, x6_4, t73, n64(t72, 1)) } else { Z2 };
				let t78 = n32(t58, 2);
				let t79 = if any_n(&t78) { i7f36748dfdf393d9(l, lid0.wrapping_add(16u32), t78, arg0, x6_4, t73, n64(t72, 2)) } else { Z2 };
				let t80 = n32(t58, 3);
				let t81 = if any_n(&t80) { i7f36748dfdf393d9(l, lid0.wrapping_add(24u32), t80, arg0, x6_4, t73, n64(t72, 3)) } else { Z2 };
				let t82 = j32([t75, t77, t79, t81]);
				let t83: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t82[r])));
				let t84 = splat((x7 as i32) as u32);
				t60 = cne_r(t83, t84);
			}
			let mut t85 = Z8;
			let t86 = t58 & t60;
			let t87 = t58 & !t60;
			{
				let t88 = splat(1i32 as u32);
				t85 = bsl_r(t86, t88, t85);
			}
			{
				let t89 = splat(0i32 as u32);
				t85 = bsl_r(t87, t89, t85);
			}
			res = bsl_r(t58, t85, res);
			live = live & !t58;
		}
		if any(&live) {
			let t90 = !x8;
			let t91 = splat(if !x2 { u32::MAX } else { 0 });
			let t92 = t90 | t91;
			let t93 = live & t92;
			{
				let t94 = splat(0i32 as u32);
				res = bsl_r(t93, t94, res);
				live = live & !t93;
			}
			if any(&live) {
				let t95 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0] = bsl_r(live, t95, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<8>; 1]))[0]);
				let t96 = splat64(arg0 as usize as u64);
				let t97 = splat(x5_4);
				let t98 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t99 = n32(live, 0);
				let t100 = if any_n(&t99) { if0e0c479d421a846(l, lid0, t99, n64(t96, 0), n32(t97, 0), n32(x3, 0), n32(t98, 0)) } else { Z4 };
				let t101 = n32(live, 1);
				let t102 = if any_n(&t101) { if0e0c479d421a846(l, lid0.wrapping_add(8u32), t101, n64(t96, 1), n32(t97, 1), n32(x3, 1), n32(t98, 1)) } else { Z4 };
				let t103 = n32(live, 2);
				let t104 = if any_n(&t103) { if0e0c479d421a846(l, lid0.wrapping_add(16u32), t103, n64(t96, 2), n32(t97, 2), n32(x3, 2), n32(t98, 2)) } else { Z4 };
				let t105 = n32(live, 3);
				let t106 = if any_n(&t105) { if0e0c479d421a846(l, lid0.wrapping_add(24u32), t105, n64(t96, 3), n32(t97, 3), n32(x3, 3), n32(t98, 3)) } else { Z4 };
				x10 = j64([t100, t102, t104, t106]);
				let t107 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
				let t108 = n32(live, 0);
				let t109 = if any_n(&t108) { i7f36748dfdf393d9(l, lid0, t108, arg0, x6_0, t107, n64(x10, 0)) } else { Z2 };
				let t110 = n32(live, 1);
				let t111 = if any_n(&t110) { i7f36748dfdf393d9(l, lid0.wrapping_add(8u32), t110, arg0, x6_0, t107, n64(x10, 1)) } else { Z2 };
				let t112 = n32(live, 2);
				let t113 = if any_n(&t112) { i7f36748dfdf393d9(l, lid0.wrapping_add(16u32), t112, arg0, x6_0, t107, n64(x10, 2)) } else { Z2 };
				let t114 = n32(live, 3);
				let t115 = if any_n(&t114) { i7f36748dfdf393d9(l, lid0.wrapping_add(24u32), t114, arg0, x6_0, t107, n64(x10, 3)) } else { Z2 };
				x11 = j32([t109, t111, t113, t115]);
				let t116 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
				let t117 = n32(live, 0);
				let t118 = if any_n(&t117) { i7f36748dfdf393d9(l, lid0, t117, arg0, x6_4, t116, n64(x10, 0)) } else { Z2 };
				let t119 = n32(live, 1);
				let t120 = if any_n(&t119) { i7f36748dfdf393d9(l, lid0.wrapping_add(8u32), t119, arg0, x6_4, t116, n64(x10, 1)) } else { Z2 };
				let t121 = n32(live, 2);
				let t122 = if any_n(&t121) { i7f36748dfdf393d9(l, lid0.wrapping_add(16u32), t121, arg0, x6_4, t116, n64(x10, 2)) } else { Z2 };
				let t123 = n32(live, 3);
				let t124 = if any_n(&t123) { i7f36748dfdf393d9(l, lid0.wrapping_add(24u32), t123, arg0, x6_4, t116, n64(x10, 3)) } else { Z2 };
				x12 = j32([t118, t120, t122, t124]);
				let t125: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
				let t126: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r])));
				let t127 = ceq_r(t125, t126);
				let t128 = live & t127;
				{
					let t129 = splat(0i32 as u32);
					res = bsl_r(t128, t129, res);
					live = live & !t128;
				}
				if any(&live) {
					let t130: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
					let t131 = splat((x7 as i32) as u32);
					let t132 = cne_r(t130, t131);
					let mut t133 = Z8;
					let t134 = live & t132;
					let t135 = live & !t132;
					{
						let t136 = splat(1i32 as u32);
						t133 = bsl_r(t134, t136, t133);
					}
					{
						let t137 = splat((-1i32) as u32);
						t133 = bsl_r(t135, t137, t133);
					}
					res = bsl_r(live, t133, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i520104b3bed38d0f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat_n(15u32);
	res = t1 & t2;
	return res;
}

/// `ukl_max`.
pub(super) unsafe fn i520caa401f923901(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `ukl_atomic_cas`.
pub(super) unsafe fn i524540f4dd796ff5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4))]);
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn i5274e9d192eb4b2c(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>, x2: &mut R<16>, x3: &mut R<8>) -> R<8> {
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = i9e05db1d00fabc20(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
			let t4 = splat(3u32);
			res = bsl_r(t3, t4, res);
			live = live & !t3;
			t3 = t3 & live;
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = t3 & t5;
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = i2ad8ce84b6a27182(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<16>; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<16>; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = live & !live;
	}
	res
}

/// `n_out`.
pub(super) unsafe fn i52a33c8f4bf24118(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `phase_ranges`.
pub(super) unsafe fn i52b87b294cfb1a52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z4; 4];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = Z2;
	x4 = t0;
	x5 = x3;
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits_n(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = words2(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = words2(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words2(x4);
				t8[j] = x4_j as u32;
				x4 = regs2(t8);
				let mut t9 = words2(x5);
				t9[j] = x5_j as u32;
				x5 = regs2(t9);
				let mut t10 = words2(x6);
				t10[j] = x6_j as u32;
				x6 = regs2(t10);
			}
			break;
		}
		let t11 = iota_n(x2i);
		let t12: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t13: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t14 = cat_w_n(lo_n(t12), lo_n(t13));
		let t15 = splat64_n(x2b.wrapping_add(12u64 as usize) as usize as u64) + t14;
		let t16 = cat_w_n(lo_n(t15), hi_n(t15));
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t19 = cat_w_n(t17, t18);
		let t20 = t16 + t19;
		let t21 = addrs_w_n(t20, t1);
		let t22 = ldj_u32_n(|j| (t21[j] as *const u8) as *const u8);
		let t23 = cge_r(x5, t22);
		t1 = t1 & t23;
		if !any_n(&t1) { break; }
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t26 = cat_w_n(lo_n(t24), lo_n(t25));
		let t27 = splat64_n(x2b.wrapping_add(12u64 as usize) as usize as u64) + t26;
		let t28 = cat_w_n(lo_n(t27), hi_n(t27));
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t30: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t31 = cat_w_n(t29, t30);
		let t32 = t28 + t31;
		let t33 = addrs_w_n(t32, t1);
		let t34 = ldj_u32_n(|j| (t33[j] as *const u8) as *const u8);
		let t35: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t36: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t37 = cat_w_n(lo_n(t35), lo_n(t36));
		let t38 = splat64_n(x2b.wrapping_add(24u64 as usize) as usize as u64) + t37;
		let t39 = cat_w_n(lo_n(t38), hi_n(t38));
		let t40: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t41: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t42 = cat_w_n(t40, t41);
		let t43 = t39 + t42;
		let t44 = addrs_w_n(t43, t1);
		let t45 = ldj_u32_n(|j| (t44[j] as *const u8) as *const u8);
		let t46 = t34 * t45;
		let t47 = x6 + t46;
		x6 = bsl_r(t1, t47, x6);
		let t48: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t49: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t50 = cat_w_n(lo_n(t48), lo_n(t49));
		let t51 = splat64_n(x2b.wrapping_add(12u64 as usize) as usize as u64) + t50;
		let t52 = cat_w_n(lo_n(t51), hi_n(t51));
		let t53: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t55 = cat_w_n(t53, t54);
		let t56 = t52 + t55;
		let t57 = addrs_w_n(t56, t1);
		let t58 = ldj_u32_n(|j| (t57[j] as *const u8) as *const u8);
		let t59 = x5 - t58;
		x5 = bsl_r(t1, t59, x5);
		let t60 = x4;
		x4 = x4 - t1;
	}
	let t61 = iota_n(x2i);
	let t62: R<2> = R(core::array::from_fn(|r| vmulq_u32(t61[r], vdupq_n_u32(36))));
	let t63: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t61[r], vdupq_n_u32(36))));
	let t64 = cat_w_n(lo_n(t62), lo_n(t63));
	let t65 = splat64_n(x2b.wrapping_add(24u64 as usize) as usize as u64) + t64;
	let t66 = cat_w_n(lo_n(t65), hi_n(t65));
	let t67: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t68: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t69 = cat_w_n(t67, t68);
	let t70 = t66 + t69;
	let t71 = addrs_w_n(t70, live);
	let t72 = ldj_u32_n(|j| (t71[j] as *const u8) as *const u8);
	let t73 = x5 * t72;
	x6 = x6 + t73;
	x7 = splat64_n(9223372036854775807i64 as u64);
	x8 = splat64_n((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t74 = live;
	loop {
		let t75 = bits_n(&t74);
		if t75.count_ones() <= 2 {
			let mut t76 = t75;
			while t76 != 0 {
				let j = t76.trailing_zeros() as usize;
				t76 &= t76 - 1;
				let t77 = words2(x4);
				let mut x4_j: u32 = t77[j];
				let t78 = words2(x6);
				let mut x6_j: u32 = t78[j];
				let t79 = words4(x7);
				let mut x7_j: i64 = ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64;
				let t80 = words4(x8);
				let mut x8_j: i64 = ((t80[8 + j] as u64) << 32 | t80[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t81 = words4(x10);
				let mut x10_j: i64 = ((t81[8 + j] as u64) << 32 | t81[j] as u64) as i64;
				let t82 = words4(x11);
				let mut x11_j: i64 = ((t82[8 + j] as u64) << 32 | t82[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t83: i64;
					if ((x10_j) < (x7_j)) {
						t83 = x10_j;
					} else {
						t83 = x7_j;
					}
					x7_j = t83;
					let t84: i64;
					if ((x11_j) > (x8_j)) {
						t84 = x11_j;
					} else {
						t84 = x8_j;
					}
					x8_j = t84;
					let t85 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t86 = words4(x7);
				t86[j] = x7_j as u32;
				t86[8 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs4(t86);
				let mut t87 = words4(x8);
				t87[j] = x8_j as u32;
				t87[8 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs4(t87);
				let mut t88 = words4(x10);
				t88[j] = x10_j as u32;
				t88[8 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs4(t88);
				let mut t89 = words4(x11);
				t89[j] = x11_j as u32;
				t89[8 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs4(t89);
			}
			break;
		}
		let t90: R<2> = R(core::array::from_fn(|r| vmulq_u32(t61[r], vdupq_n_u32(36))));
		let t91: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t61[r], vdupq_n_u32(36))));
		let t92 = cat_w_n(lo_n(t90), lo_n(t91));
		let t93 = splat64_n(x2b.wrapping_add(24u64 as usize) as usize as u64) + t92;
		let t94 = cat_w_n(lo_n(t93), hi_n(t93));
		let t95: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t96: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t97 = cat_w_n(t95, t96);
		let t98 = t94 + t97;
		let t99 = addrs_w_n(t98, t74);
		let t100 = ldj_u32_n(|j| (t99[j] as *const u8) as *const u8);
		let t101 = splat_n(x9);
		let t102 = clt_r(t101, t100);
		t74 = t74 & t102;
		if !any_n(&t74) { break; }
		let t103 = iota_n(x1i);
		let t104 = ix_on_n(t74, t103);
		let t105 = ld_u64_n(x1b as *const u8, t104, 40);
		let t106 = ix_on_n(t74, t103);
		let t107 = ld_u32_n(x1b.wrapping_add(16u64 as usize) as *const u8, t106, 40);
		let t108 = splat_n(x9);
		let t109 = x6 + t108;
		let t110 = splat_n(16u32);
		let t111 = t110 * t109;
		let t112 = t107 + t111;
		let t113: R<2> = lo_n(t112);
		let t114 = t105 + cat_w_n(t113, Z2);
		let t115 = addrs_w_n(t114, t74);
		x10 = ldj_u64_n(|j| (t115[j] as *const u8) as *const u8);
		let t116 = ix_on_n(t74, t103);
		let t117 = ld_u64_n(x1b as *const u8, t116, 40);
		let t118 = ix_on_n(t74, t103);
		let t119 = ld_u32_n(x1b.wrapping_add(16u64 as usize) as *const u8, t118, 40);
		let t120 = splat_n(x9);
		let t121 = x6 + t120;
		let t122 = t110 * t121;
		let t123 = t119 + t122;
		let t124 = splat_n(8u32);
		let t125 = t123 + t124;
		let t126: R<2> = lo_n(t125);
		let t127 = t117 + cat_w_n(t126, Z2);
		let t128 = addrs_w_n(t127, t74);
		x11 = ldj_u64_n(|j| (t128[j] as *const u8) as *const u8);
		let t129 = lt64s_n(x10, x7);
		let mut t130 = Z4;
		let t131 = t74 & t129;
		let t132 = t74 & !t129;
		{
			t130 = bsl_w_n(t131, x10, t130);
		}
		{
			t130 = bsl_w_n(t132, x7, t130);
		}
		x7 = bsl_w_n(t74, t130, x7);
		let t133 = lt64s_n(x8, x11);
		let mut t134 = Z4;
		let t135 = t74 & t133;
		let t136 = t74 & !t133;
		{
			t134 = bsl_w_n(t135, x11, t134);
		}
		{
			t134 = bsl_w_n(t136, x8, t134);
		}
		x8 = bsl_w_n(t74, t134, x8);
		let t137 = t74 & live;
		let t138 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t139: R<2> = R(core::array::from_fn(|r| vmulq_u32(t61[r], vdupq_n_u32(36))));
	let t140: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t61[r], vdupq_n_u32(36))));
	let t141 = cat_w_n(lo_n(t139), lo_n(t140));
	let t142 = splat64_n(x2b as usize as u64) + t141;
	let t143 = cat_w_n(lo_n(t142), hi_n(t142));
	let t144: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t145: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t146 = cat_w_n(t144, t145);
	let t147 = t143 + t146;
	let t148 = addrs_w_n(t147, live);
	let t149 = ldj_u32_n(|j| (t148[j] as *const u8) as *const u8);
	let t150 = splat_n(120u32);
	let t151 = t149 + t150;
	x12 = ie7218ad1dca5d62b(l, lid0, live, x0, t151, 8u32);
	let t152 = splat_n(16u32);
	let t153 = t152 * x5;
	let t154 = x12 + t153;
	let t155: R<2> = lo_n(t154);
	let t156 = x0 + cat_w_n(t155, Z2);
	sta_u64_n(t156, live, x7);
	let t157 = t152 * x5;
	let t158 = x12 + t157;
	let t159 = splat_n(8u32);
	let t160 = t158 + t159;
	let t161: R<2> = lo_n(t160);
	let t162 = x0 + cat_w_n(t161, Z2);
	sta_u64_n(t162, live, x8);
}

/// `consolidate_count_inner`.
pub(super) unsafe fn i52cab8d87c5aed3d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [Z8; 8];
	let [mut x17, mut x16_0] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(arg0 as usize as u64);
	let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		let t26 = splat(64u32);
		let t27 = x13 * t26;
		let t28 = splat(x20);
		let t29 = t27 + t28;
		let t30 = iota(x9);
		x21 = t29 + t30;
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = t33 & t31;
		let mut t35 = Z8;
		let t36 = !t34;
		{
			let t37 = splat(4u32);
			let t38 = t37 * x21;
			let t39 = x16_24 + t38;
			let t40: R<8> = lo(t39);
			let t41 = x16_0 + cat_w(t40, Z8);
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(0i32 as u32);
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(0i32 as u32);
		let t45 = cne_r(x22, t44);
		let mut t46 = Z8;
		let t47 = !t45;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = i72356638ef934b81(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = x18.wrapping_add(t49);
		let t50: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r]))));
		let mut t51 = Z8;
		let t52 = !t50;
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = i72356638ef934b81(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = x19.wrapping_add(t54);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = live & t56;
		{
			let t58 = splat(4u32);
			let t59 = t58 * x13;
			let t60 = x16_28 + t59;
			let t61: R<8> = lo(t60);
			let t62 = x16_0 + cat_w(t61, Z8);
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = t58 * x13;
			let t65 = x16_32 + t64;
			let t66: R<8> = lo(t65);
			let t67 = x16_0 + cat_w(t66, Z8);
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
	}
}

/// `text_utf8`.
pub(super) unsafe fn i53a5147b2a5802b8(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any_n(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t3 = splat_n(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = splat_n(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any_n(&t6) {
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat_n(192u32);
			let t9 = t8 | t7;
			let t10 = splat_n(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t15 = splat_n(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any_n(&live) {
			let t16 = splat_n(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any_n(&t18) {
				let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat_n(224u32);
				let t21 = t20 | t19;
				let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat_n(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t32 = splat_n(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any_n(&live) {
				let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat_n(240u32);
				let t35 = t34 | t33;
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat_n(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<2> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<2> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t51 = splat_n(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `consolidate_segments_items_inner`.
pub(super) unsafe fn i53f8779b0d18c7eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i4b1967edc5600c43(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `text_utf8`.
pub(super) unsafe fn i55193ebbd98c819e(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: &mut R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat(192u32);
			let t9 = t8 | t7;
			let t10 = splat(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<8> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any(&t18) {
				let t19: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat(224u32);
				let t21 = t20 | t19;
				let t22: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<8> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<8> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any(&live) {
				let t33: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat(240u32);
				let t35 = t34 | t33;
				let t36: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<8> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<8> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<8> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `ukl_min`.
pub(super) unsafe fn i564707fa4b421b4f(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `docs_len`.
#[inline]
pub(super) unsafe fn i5666b9a2c516bdc8(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `rr_next`.
pub(super) unsafe fn i56a3169ecac3ff5b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(8u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t3 = x0 + splat64_n(32u64);
	x3 = idc5cb370385cb514(l, lid0, live, t2, t3, x2);
	let t4 = x0 + splat64_n(8u64);
	let t5 = addrs_w_n(t4, live);
	let t6 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64_n(32u64);
	let t8 = idc5cb370385cb514(l, lid0, live, t6, t7, x1);
	let t9 = clt_r(x3, t8);
	let mut t10 = Z2;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		t10 = bsl_r(t11, x3, t10);
	}
	{
		let t13 = splat_n(4294967295u32);
		t10 = bsl_r(t12, t13, t10);
	}
	res = t10;
	return res;
}

/// `delta_wide_grid`.
pub(super) unsafe fn i56fd6f9842446f8e(l: &Launch, lid0: u32, k: R<8>, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = i138283625c5ea9fe(l, lid0, live, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(107u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_passes_inner`.
pub(super) unsafe fn i5731b3a04b1a92da(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [Z2; 4];
	let [mut x12, mut x11_0] = [Z4; 2];
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = ix_on_n(live, t14);
		x11_0 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w_n(x11_0, live);
		let t20 = ix_on_n(live, t14);
		x11_16 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on_n(live, t14);
		x11_20 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		let t22 = splat64_n(arg0 as usize as u64);
		let t23 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t22, t23);
		let t24 = addrs_w_n(x12, live);
		let t25 = ix_on_n(live, t14);
		let t26 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 40);
		iecae651861231d96(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t26, x9);
	}
}

/// `rel_seal`.
pub(super) unsafe fn i57436a249912f44b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) {
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = splat_n(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = Z2;
		t2 = bsl_r(t3, t5, t2);
	}
	{
		t2 = bsl_r(t4, x2, t2);
	}
	let t6: R<2> = R(core::array::from_fn(|r| vandq_u32(t2[r], vdupq_n_u32(65535))));
	let t7: R<2> = lo_n(x1);
	let t8 = x0 + cat_w_n(t7, Z2);
	let t9 = t8 + splat64_n(16u64);
	sta_u16_n(t9, live, t6);
	let t10 = ceq_r(x2, t0);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat_n(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	let t16 = splat_n(32u32);
	let t17 = x1 + t16;
	let t18: R<2> = lo_n(t17);
	let t19 = x0 + cat_w_n(t18, Z2);
	sta_u32_n(t19, live, t11);
	let t20 = splat_n(36u32);
	let t21 = x1 + t20;
	let t22: R<2> = lo_n(t21);
	let t23 = x0 + cat_w_n(t22, Z2);
	sta_u32_n(t23, live, x3);
	let t24 = id636453c870f835d(l, lid0, live, x0, x1);
	let t25 = splat_n(12u32);
	let t26 = x1 + t25;
	let t27: R<2> = lo_n(t26);
	let t28 = x0 + cat_w_n(t27, Z2);
	sta_u32_n(t28, live, t24);
	let t29 = splat_n(4u32);
	let t30 = x1 + t29;
	let t31: R<2> = lo_n(t30);
	let t32 = x0 + cat_w_n(t31, Z2);
	let t33 = addrs_w_n(t32, live);
	let t34 = ldj_u32_n(|j| (t33[j] as *const u8) as *const u8);
	let t35 = splat_n(1u32);
	let t36 = t34 | t35;
	sta_u32_n(t32, live, t36);
}

/// `consolidate_ranges_items_n`.
pub(super) unsafe fn i575eddd02dc5e1bb(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = splat(8u32);
		let t18 = t16 + t17;
		let t19 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t23 = t21 * t22;
		let t24: R<8>;
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words8(t18);
			let t27 = words8(t23);
			let mut t28 = [0u32; 32];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = iec923a33b47f9a1a(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
	return res;
}

/// `sk_vlen`.
pub(super) unsafe fn i57de9b3acce46712(l: &Launch, lid0: u32, k: R<8>, mut x0: R<16>) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		let t0 = ge64(x0, splat64(128u64));
		let t1 = t0 & live;
		if !any(&t1) { break; }
		let t2 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `intern_scan_items_n`.
#[inline]
pub(super) unsafe fn i57ef14194d3e33ab(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_ranges_inner`.
pub(super) unsafe fn i5883b5ca57b72e42(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = splat64_n(arg0 as usize as u64);
		let t19 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t18, t19);
		let t20 = addrs_w_n(x12, live);
		let t21 = splat64_n(arg0 as usize as u64);
		let t22 = splat_n((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifa34a76351e5b729(l, lid0, live, t21, t22);
		let t24 = ix_on_n(live, t14);
		let t25 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on_n(live, t14);
		let t28 = ld_u32_n((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iec4d307925780fa8(l, lid0, live, t23, t25, t30);
		let t32 = if42ccfb65eb1e3be(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = splat_n(8u32);
		let t34 = t32 + t33;
		let t35 = clt_r(x9, t34);
		let t36 = live & t35;
		if any_n(&t36) {
			let t37 = if42ccfb65eb1e3be(l, lid0, t36, t10.as_ptr() as *const u8, 0u32);
			let t38 = i5f653a978684a4c4(l, lid0, t36, x12, t37);
			i52b87b294cfb1a52(l, lid0, t36, x12, t31.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t40 = ix_on_n(live, t14);
		let t41 = ld_u32_n((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t43 = t41 * t42;
		let t44 = clt_r(x9, t43);
		let t45 = live & t44;
		if any_n(&t45) {
			let t46 = ic54027f278cd81cb(l, lid0, t45, t10.as_ptr() as *const u8, 0u32, x12);
			let t47 = ix_on_n(t45, t14);
			let t48 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on_n(t45, t14);
			let t50 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t49, 40);
			let t51 = ix_on_n(t45, t14);
			let t52 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t51, 40);
			let t53 = i0902f18352205842(l, lid0, t45, t48, t1, t50, t52);
			i99281ff9dc12412f(l, lid0, t45, x12, t31.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn i58a9b749c6cb6af4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(328u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	res = lo_n(t2);
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn i591a85ba11140680(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let [mut x5, mut x6, mut x7] = [Z8; 3];
	let [mut x4, mut x8, mut x9] = [Z16; 3];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z8;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x4 + splat64(8u64);
	let t2 = x0 + t1;
	x7 = lda_u32(t2, live);
	x8 = i2611d476ee2d1e54(l, lid0, live, x0, x4, x6);
	x9 = i13b4b0d4a16ee8e3(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `ix_entry`.
pub(super) unsafe fn i5933340d865e3407(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x1i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x1b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat_n(112u32);
	let t4 = t2 + t3;
	let t5 = ie7218ad1dca5d62b(l, lid0, live, x0, t4, 8u32);
	let t6 = splat_n(120u32);
	let t7 = x2 * t6;
	res = t5 + t7;
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn i593ba73f8ced2c7b(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: R<16>, x2: R<16>, x3: R<8>) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<8> = lo(t6);
	let t8 = x1 + cat_w(t7, Z8);
	let t9 = lda_u64(t8, live);
	let t10: R<8> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = i14dcb7a8e787edf1(l, lid0, live, t11, t10);
	let t13 = t0 * x3;
	let t14 = splat(4u32);
	let t15 = t13 + t14;
	let t16 = t0 * t15;
	let t17 = t5 + t16;
	let t18: R<8> = lo(t17);
	let t19 = x1 + cat_w(t18, Z8);
	let t20 = lda_u64(t19, live);
	let t21 = t0 * x3;
	let t22 = splat(2u32);
	let t23 = t21 + t22;
	let t24 = t0 * t23;
	let t25 = t5 + t24;
	let t26: R<8> = lo(t25);
	let t27 = x1 + cat_w(t26, Z8);
	let t28 = lda_u64(t27, live);
	let t29: R<8> = lo(t28);
	let t30 = splat64(arg0 as usize as u64);
	let t31 = i14dcb7a8e787edf1(l, lid0, live, t30, t29);
	let t32 = t0 * x3;
	let t33 = splat(6u32);
	let t34 = t32 + t33;
	let t35 = t0 * t34;
	let t36 = t5 + t35;
	let t37: R<8> = lo(t36);
	let t38 = x1 + cat_w(t37, Z8);
	let t39 = lda_u64(t38, live);
	let t40 = t0 * x3;
	let t41 = splat(3u32);
	let t42 = t40 + t41;
	let t43 = t0 * t42;
	let t44 = t5 + t43;
	let t45: R<8> = lo(t44);
	let t46 = x1 + cat_w(t45, Z8);
	let t47 = lda_u64(t46, live);
	let t48: R<8> = lo(t47);
	let t49 = splat64(arg0 as usize as u64);
	let t50 = i14dcb7a8e787edf1(l, lid0, live, t49, t48);
	let t51 = id8ae0fef815d7d2c(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `merge_stats_items_n`.
pub(super) unsafe fn i595cc01f1126dbf6(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = i95f354e845394004(l, lid0, t14, x8, t16);
		let t18: R<8>;
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t23 = iea4e7107905ef956(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i315b21c8ed3259c4(l, lid0, t14, t17.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `merge_ranks_items_inner`.
pub(super) unsafe fn i597eae14a2a313b9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ic42f13d8aca9f609(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_total`.
pub(super) unsafe fn i59e26fd0a64bf471(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(400u32);
	let t3 = t2 + t1;
	let t4: R<8> = lo(t3);
	let t5 = x0 + cat_w(t4, Z8);
	res = lda_u32(t5, live);
	return res;
}

/// `sk_varint`.
pub(super) unsafe fn i5a3991a269e56272(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = splat64_n(0u64);
	x1 = t0;
	x2 = 0u32;
	't1: loop {
		if !(x2 < 64u32) { break; }
		x3 = ia4a2341b7e860219(l, lid0, live, x0b, x0i);
		let t2 = splat_n(127u32);
		let t3 = x3 & t2;
		let t4: R<2> = lo_n(t3);
		let t5 = shl64_n(cat_w_n(t4, Z2), (x2 as u64) as u32);
		x1 = x1 | t5;
		let t6 = splat_n(128u32);
		let t7 = x3 & t6;
		let t8 = Z2;
		let t9 = ceq_r(t7, t8);
		let t10 = t9 & live;
		if any_n(&t10) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	let t11 = splat_n(if 0i32 != 0 { 1 } else { 0 });
	let t12 = iota_n(x0i);
	let t13 = words2(t12);
	stj_u8_n(live, t11, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t13[j] as usize * 24));
	res = t0;
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i5a7a3d9bc4d2314c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i8d982acb6dbc7538(l, lid0, live, x0, x1, x2);
	let t0 = ib4558ec497a9ba51(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64_n((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = addrs_w_n(t2, live);
	let t4 = ldj_u32_n(|j| (t3[j] as *const u8) as *const u8);
	res = if09668606600aa7b(l, lid0, live, t1, t4);
	return res;
}

/// `order_fences_items_inner`.
pub(super) unsafe fn i5aa59478ab1acad6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ia63a7f1d68fd9e98(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `sk_page_remove`.
pub(super) unsafe fn i5ada5d3e6a189e3d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, mut x2: R<16>) {
	let mut x3 = Z8;
	let mut x4 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ia1ba9a3817b3abe4(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = t1 & live;
	if any(&t2) {
		return;
	}
	let t3 = x0 + splat64(2384u64);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t5: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), Z8);
	let t9 = lt64(x2, x4);
	let mut t10 = Z16;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = eq64(x2, splat64(0u64));
	let t14 = t13 & live;
	if any(&t14) {
		return;
	}
	let t15 = x0 + splat64(40u64);
	let t16 = lda_u64(t15, live);
	let t17 = splat64(2u64) * x4;
	let t18 = t17 * x2;
	let t19 = x2 * x2;
	let t20 = t18 - t19;
	let t21 = t16 - t20;
	sta_u64(t15, live, t21);
	let t22 = x0 + splat64(2384u64);
	let t23: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t24: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t25 = cat_w(t23, t24);
	let t26 = t22 + t25;
	let t27 = lda_u32(t26, live);
	let t28: R<8> = lo(x2);
	let t29 = t27 - t28;
	sta_u32(t26, live, t29);
	let t30 = x0 + splat64(2384u64);
	let t31: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t32: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t33 = cat_w(t31, t32);
	let t34 = t30 + t33;
	let t35 = lda_u32(t34, live);
	let t36 = Z8;
	let t37 = ceq_r(t35, t36);
	let t38 = t37 & live;
	if any(&t38) {
		let t39 = x0 + splat64(32u64);
		let t40 = lda_u64(t39, live);
		let t41 = t40;
		let t42 = t40 - splat64(1u64);
		sta_u64(t39, live, t42);
	}
}

/// `k0_walk`.
pub(super) unsafe fn i5b19ad47b6ca8bb8(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1b: *const u8, x1i: u32, x2: R<8>, x3: &mut R<8>) -> R<8> {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x4: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [Z8; 15];
	let [mut x8, mut x14] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ifec192ab083c911d(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = live & !t4;
			t4 = t4 & live;
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = t4 & t6;
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z8;
		x6 = t8;
		x7 = i45572fdcc89739d3(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = t9 & t10;
			if !any(&t9) { break; }
			let t11 = i6e1b300884578674(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = t9 & t13;
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = Z8;
				let t17 = t14 & t15;
				let t18 = t14 & !t15;
				{
					t16 = bsl_r(t17, x7, t16);
				}
				{
					t16 = bsl_r(t18, x5, t16);
				}
				x5 = bsl_r(t14, t16, x5);
				let t19 = x6;
				x6 = x6 - t14;
			}
			let t20 = t9 & live;
			x7 = i877cf677516adb12(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = live & t22;
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = live & !t24;
				t24 = t24 & live;
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = t24 & t26;
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = i9e05db1d00fabc20(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = live & t28;
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = live & !t30;
					t30 = t30 & live;
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = t30 & t32;
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = i9e05db1d00fabc20(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = live & t34;
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = live & !t36;
						t36 = t36 & live;
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = t36 & t38;
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i5274e9d192eb4b2c(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = t39 & t40;
						{
							res = bsl_r(t41, x9, res);
							live = live & !t41;
						}
						t39 = t39 & live;
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = t39 & t42;
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						loop {
							let t43 = words8(live);
							for j in 0..32 { if t43[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t44 = iota(0u32);
							let t45 = words8(t44);
							stj_u64(live, (*x0)[21], |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 24));
							let t46 = cat_w(lo(x2), Z8);
							let t47 = words8(t44);
							stj_u64(live, t46, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t47[j] as usize * 24));
							let t48 = words8(t44);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t48[j] as usize * 24));
							let t49: R<8> = R(core::array::from_fn(|r| vmulq_u32(t44[r], vdupq_n_u32(24))));
							let t50: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t44[r], vdupq_n_u32(24))));
							let t51 = cat_w(lo(t49), lo(t50));
							let t52 = splat64((x10.as_mut_ptr() as *const u8) as usize as u64) + t51;
							let t53 = cat_w(lo(t52), hi(t52));
							let t54 = n32(live, 0);
							if any_n(&t54) { iddf877c58dfc0a21(l, lid0, t54, x1b, x1i, 0u32, n64(t53, 0)); }
							let t55 = n32(live, 1);
							if any_n(&t55) { iddf877c58dfc0a21(l, lid0.wrapping_add(8u32), t55, x1b, x1i.wrapping_add(8u32), 0u32, n64(t53, 1)); }
							let t56 = n32(live, 2);
							if any_n(&t56) { iddf877c58dfc0a21(l, lid0.wrapping_add(16u32), t56, x1b, x1i.wrapping_add(16u32), 0u32, n64(t53, 2)); }
							let t57 = n32(live, 3);
							if any_n(&t57) { iddf877c58dfc0a21(l, lid0.wrapping_add(24u32), t57, x1b, x1i.wrapping_add(24u32), 0u32, n64(t53, 3)); }
							if !(0i32 != 0) { break; }
						}
						x11 = i9e05db1d00fabc20(l, lid0, live, &mut (*x0), x5, 30u32);
						let t58 = cne_r(x11, t7);
						let t59 = live & t58;
						if any(&t59) {
							let mut t60 = t59;
							loop {
								let t61 = splat64(((-1i32) as i64) as u64);
								x12 = ia26768c5565dfba8(l, lid0, t60, &mut (*x0), x1b, x1i, x2, t61, x11, &mut (*x3));
								let t62 = cne_r(x12, t7);
								let t63 = t60 & t62;
								{
									res = bsl_r(t63, x12, res);
									live = live & !t63;
								}
								t60 = t60 & live;
								if any(&t60) {
									let t64 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t60 = t60 & t64;
								}
								if !any(&t60) { break; }
							}
						}
						if any(&live) {
							x13 = i9e05db1d00fabc20(l, lid0, live, &mut (*x0), x2, 27u32);
							let t65 = ceq_r(x13, t7);
							let t66 = live & t65;
							{
								res = bsl_r(t66, t7, res);
								live = live & !t66;
							}
							if any(&live) {
								let t67 = ifec192ab083c911d(l, lid0, live, &mut (*x0), x13);
								let t68 = splat(23u32);
								let t69 = cne_r(t67, t68);
								let t70 = live & t69;
								if any(&t70) {
									let mut t71 = t70;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t71, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
										let t72 = splat(8u32);
										res = bsl_r(t71, t72, res);
										live = live & !t71;
										t71 = t71 & live;
										if any(&t71) {
											let t73 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t71 = t71 & t73;
										}
										if !any(&t71) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									x15 = i45572fdcc89739d3(l, lid0, live, &mut (*x0), x13);
									let mut t74 = live;
									loop {
										let t75 = cne_r(x15, t7);
										t74 = t74 & t75;
										if !any(&t74) { break; }
										let mut t76 = Z8;
										let t77 = i9af866a05525e531(l, lid0, t74, &mut (*x0), x15);
										let t78 = !t77;
										let t79 = t74 & t78;
										if any(&t79) {
											t76 = t76 | t79;
										}
										let t80: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t76[r])));
										if any(&t80) {
											x16 = ifec192ab083c911d(l, lid0, t80, &mut (*x0), x15);
											let t81 = splat(25u32);
											let t82 = ceq_r(x16, t81);
											let t83 = t80 & t82;
											if any(&t83) {
												let mut t84 = t83;
												loop {
													let t85 = (*x0)[22];
													x17 = id31eedd3bafe1735(l, lid0, t84, &mut (*x0), x1b, x1i, x2, x14, t85, x15, &mut (*x3));
													let t86 = cne_r(x17, t7);
													let t87 = t84 & t86;
													{
														res = bsl_r(t87, x17, res);
														live = live & !t87;
													}
													t84 = t84 & live;
													if any(&t84) {
														let t88 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t84 = t84 & t88;
													}
													if !any(&t84) { break; }
												}
											}
											let t89 = t80 & !t82;
											if any(&t89) {
												let t90 = splat(26u32);
												let t91 = ceq_r(x16, t90);
												let t92 = t89 & t91;
												if any(&t92) {
													x18 = i9e05db1d00fabc20(l, lid0, t92, &mut (*x0), x15, 33u32);
													let t93 = ceq_r(x18, t7);
													let t94 = t92 & t93;
													if any(&t94) {
														let mut t95 = t94;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t95, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
															let t96 = splat(9u32);
															res = bsl_r(t95, t96, res);
															live = live & !t95;
															t95 = t95 & live;
															if any(&t95) {
																let t97 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t95 = t95 & t97;
															}
															if !any(&t95) { break; }
														}
													}
													let t98: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t92[r], live[r]), t76[r])));
													if any(&t98) {
														let t99 = ifec192ab083c911d(l, lid0, t98, &mut (*x0), x18);
														let t100 = cne_r(t99, t81);
														let t101 = t98 & t100;
														if any(&t101) {
															let mut t102 = t101;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t102, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
																let t103 = splat(10u32);
																res = bsl_r(t102, t103, res);
																live = live & !t102;
																t102 = t102 & live;
																if any(&t102) {
																	let t104 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t102 = t102 & t104;
																}
																if !any(&t102) { break; }
															}
														}
														let t105: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t98[r], live[r]), t76[r])));
														if any(&t105) {
															let mut t106 = t105;
															loop {
																let t107 = (*x0)[23];
																x19 = id31eedd3bafe1735(l, lid0, t106, &mut (*x0), x1b, x1i, x2, x14, t107, x18, &mut (*x3));
																let t108 = cne_r(x19, t7);
																let t109 = t106 & t108;
																{
																	res = bsl_r(t109, x19, res);
																	live = live & !t109;
																}
																t106 = t106 & live;
																if any(&t106) {
																	let t110 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t106 = t106 & t110;
																}
																if !any(&t106) { break; }
															}
														}
													}
												}
												let t111 = t89 & !t91;
												if any(&t111) {
													let t112 = splat(27u32);
													let t113 = ceq_r(x16, t112);
													let t114 = t111 & t113;
													if any(&t114) {
														x20 = i9e05db1d00fabc20(l, lid0, t114, &mut (*x0), x15, 35u32);
														let t115 = ceq_r(x20, t7);
														let t116 = t114 & t115;
														if any(&t116) {
															let mut t117 = t116;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t117, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
																let t118 = splat(11u32);
																res = bsl_r(t117, t118, res);
																live = live & !t117;
																t117 = t117 & live;
																if any(&t117) {
																	let t119 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t117 = t117 & t119;
																}
																if !any(&t117) { break; }
															}
														}
														let t120: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t114[r], live[r]), t76[r])));
														if any(&t120) {
															loop {
																let t121 = words8(t120);
																for j in 0..32 { if t121[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t122 = iota(0u32);
																let t123 = words8(t122);
																stj_u64(t120, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t123[j] as usize * 48));
																let t124 = cat_w(lo(x2), Z8);
																let t125 = words8(t122);
																stj_u64(t120, t124, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t125[j] as usize * 48));
																let t126 = words8(t122);
																stj_u64(t120, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t126[j] as usize * 48));
																let t127 = splat64(((-1i32) as i64) as u64);
																let t128 = words8(t122);
																stj_u64(t120, t127, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t128[j] as usize * 48));
																let t129 = words8(t122);
																stj_u64(t120, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t129[j] as usize * 48));
																let t130 = i2ad8ce84b6a27182(l, lid0, t120, &mut (*x0), x20);
																let t131 = words8(t122);
																stj_u64(t120, t130, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t131[j] as usize * 48));
																let t132: R<8> = R(core::array::from_fn(|r| vmulq_u32(t122[r], vdupq_n_u32(48))));
																let t133: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t122[r], vdupq_n_u32(48))));
																let t134 = cat_w(lo(t132), lo(t133));
																let t135 = splat64((x21.as_mut_ptr() as *const u8) as usize as u64) + t134;
																let t136 = cat_w(lo(t135), hi(t135));
																let t137 = n32(t120, 0);
																if any_n(&t137) { iddf877c58dfc0a21(l, lid0, t137, x1b, x1i, 1u32, n64(t136, 0)); }
																let t138 = n32(t120, 1);
																if any_n(&t138) { iddf877c58dfc0a21(l, lid0.wrapping_add(8u32), t138, x1b, x1i.wrapping_add(8u32), 1u32, n64(t136, 1)); }
																let t139 = n32(t120, 2);
																if any_n(&t139) { iddf877c58dfc0a21(l, lid0.wrapping_add(16u32), t139, x1b, x1i.wrapping_add(16u32), 1u32, n64(t136, 2)); }
																let t140 = n32(t120, 3);
																if any_n(&t140) { iddf877c58dfc0a21(l, lid0.wrapping_add(24u32), t140, x1b, x1i.wrapping_add(24u32), 1u32, n64(t136, 3)); }
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t141 = t120;
															loop {
																let t142 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t141 = t141 & t142;
																if !any(&t141) { break; }
																let t143: u32;
																if ((x22) == (0u32)) {
																	t143 = 34u32;
																} else {
																	t143 = 36u32;
																}
																x23 = i9e05db1d00fabc20(l, lid0, t141, &mut (*x0), x15, t143);
																let t144 = ceq_r(x23, t7);
																let t145 = t141 & t144;
																if any(&t145) {
																	let mut t146 = t145;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t146, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
																		let t147 = splat(12u32);
																		res = bsl_r(t146, t147, res);
																		live = live & !t146;
																		t146 = t146 & live;
																		if any(&t146) {
																			let t148 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t146 = t146 & t148;
																		}
																		if !any(&t146) { break; }
																	}
																}
																let t149 = t141 & live;
																if any(&t149) {
																	loop {
																		let t150 = words8(t149);
																		for j in 0..32 { if t150[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t151 = iota(0u32);
																		let t152 = words8(t151);
																		stj_u64(t149, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t152[j] as usize * 48));
																		let t153 = cat_w(lo(x2), Z8);
																		let t154 = words8(t151);
																		stj_u64(t149, t153, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t154[j] as usize * 48));
																		let t155 = words8(t151);
																		stj_u64(t149, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t155[j] as usize * 48));
																		let t156 = splat64(((-1i32) as i64) as u64);
																		let t157 = words8(t151);
																		stj_u64(t149, t156, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t157[j] as usize * 48));
																		let t158 = splat64((x22 as i64) as u64);
																		let t159 = words8(t151);
																		stj_u64(t149, t158, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t159[j] as usize * 48));
																		let t160 = cat_w(lo(x23), Z8);
																		let t161 = words8(t151);
																		stj_u64(t149, t160, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t161[j] as usize * 48));
																		let t162: R<8> = R(core::array::from_fn(|r| vmulq_u32(t151[r], vdupq_n_u32(48))));
																		let t163: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t151[r], vdupq_n_u32(48))));
																		let t164 = cat_w(lo(t162), lo(t163));
																		let t165 = splat64((x24.as_mut_ptr() as *const u8) as usize as u64) + t164;
																		let t166 = cat_w(lo(t165), hi(t165));
																		let t167 = n32(t149, 0);
																		if any_n(&t167) { iddf877c58dfc0a21(l, lid0, t167, x1b, x1i, 2u32, n64(t166, 0)); }
																		let t168 = n32(t149, 1);
																		if any_n(&t168) { iddf877c58dfc0a21(l, lid0.wrapping_add(8u32), t168, x1b, x1i.wrapping_add(8u32), 2u32, n64(t166, 1)); }
																		let t169 = n32(t149, 2);
																		if any_n(&t169) { iddf877c58dfc0a21(l, lid0.wrapping_add(16u32), t169, x1b, x1i.wrapping_add(16u32), 2u32, n64(t166, 2)); }
																		let t170 = n32(t149, 3);
																		if any_n(&t170) { iddf877c58dfc0a21(l, lid0.wrapping_add(24u32), t170, x1b, x1i.wrapping_add(24u32), 2u32, n64(t166, 3)); }
																		if !(0i32 != 0) { break; }
																	}
																	let mut t171 = t149;
																	loop {
																		x25 = ic51719a5c245ba23(l, lid0, t171, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		let t172 = cne_r(x25, t7);
																		let t173 = t171 & t172;
																		{
																			res = bsl_r(t173, x25, res);
																			live = live & !t173;
																		}
																		t171 = t171 & live;
																		if any(&t171) {
																			let t174 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t171 = t171 & t174;
																		}
																		if !any(&t171) { break; }
																	}
																}
																let t175 = t141 & live;
																let t176 = x22;
																x22 = x22.wrapping_add(1u32);
																t141 = t141 & live;
															}
														}
													}
													let t177 = t111 & !t113;
													if any(&t177) {
														let mut t178 = t177;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t178, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
															let t179 = splat(13u32);
															res = bsl_r(t178, t179, res);
															live = live & !t178;
															t178 = t178 & live;
															if any(&t178) {
																let t180 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t178 = t178 & t180;
															}
															if !any(&t178) { break; }
														}
													}
												}
											}
											let t181: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t76[r])));
											if any(&t181) {
												let t182 = x14 + splat64(1i64 as u64);
												let t183 = x14;
												x14 = bsl_w(t181, t182, x14);
											}
										}
										let t184 = t74 & live;
										let t185 = i877cf677516adb12(l, lid0, t184, &mut (*x0), x13, x15);
										x15 = bsl_r(t184, t185, x15);
										t74 = t74 & live;
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
										live = live & !live;
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `src_written`.
pub(super) unsafe fn i5b2de6dd9ee34bbf(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut x2: u32 = 0;
	let mut x1 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x1 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x2 = 0u32;
	loop {
		let t0 = iota(x0i);
		let t1 = ix_on(live, t0);
		let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
		let t3 = t2 + splat64(24u64);
		let t4 = lda_u32(t3, live);
		let t5 = splat(x2);
		let t6 = clt_r(t5, t4);
		let t7 = t6 & live;
		if !any(&t7) { break; }
		let t8 = live & x1;
		let mut t9: R<8> = x1;
		if any(&t8) {
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 40);
			let t12 = ida25a73044482f61(l, lid0, t8, t11, x2);
			let t13 = splat(8u32);
			let t14 = ceq_r(t12, t13);
			t9 = bsl_r(t8, t14, t9);
		}
		x1 = t9;
		let t15 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t16 = iota(x0i);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 40);
	let t19 = t18 + splat64(12u64);
	let t20 = lda_u32(t19, live);
	let t21 = Z8;
	let t22 = ceq_r(t20, t21);
	let t23 = x1 & t22;
	let t24 = ix_on(live, t16);
	let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 40);
	let t26 = t25 + splat64(8u64);
	let t27 = lda_u32(t26, live);
	let t28 = ceq_r(t27, t21);
	let t29 = t23 & t28;
	let t30 = live & t29;
	let mut t31: R<8> = t29;
	if any(&t30) {
		let t32 = id3e580d9edf3d164(l, lid0, t30, x0b, x0i);
		let t33 = splat(16u32);
		let t34 = cle_r(t32, t33);
		t31 = bsl_r(t30, t34, t31);
	}
	res = t31;
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn i5b5b2c1e9c8083f3(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = splat64_n(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits_n(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words4(x2);
				let mut x2_j: *const u8 = ((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8;
				let t5 = words4(x3);
				let mut x3_j: u64 = (t5[8 + j] as u64) << 32 | t5[j] as u64;
				let mut x4_j: u32 = x4;
				loop {
					if !(x4_j < x1_j) { break; }
					x3_j = x3_j | ((x2_j.wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4_j) as u64) as u32);
					let t6 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t7 = words4(x3);
				t7[j] = x3_j as u32;
				t7[8 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs4(t7);
			}
			break;
		}
		let t8 = splat_n(x4);
		let t9 = clt_r(t8, x1);
		t0 = t0 & t9;
		if !any_n(&t0) { break; }
		let t10 = x2 + splat64_n((x4 as u64).wrapping_mul(4u64));
		let t11 = addrs_w_n(t10, t0);
		let t12 = ldj_u32_n(|j| (t11[j] as *const u8) as *const u8);
		let t13: R<2> = lo_n(t12);
		let t14 = shl64_n(cat_w_n(t13, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		let t15 = x3 | t14;
		x3 = bsl_w_n(t0, t15, x3);
		let t16 = t0 & live;
		let t17 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t18: R<2> = lo_n(x1);
	let t19 = shl64_n(cat_w_n(t18, Z2), 40u64 as u32);
	let t20: R<2> = lo_n(x0);
	let t21 = cat_w_n(t20, Z2) ^ t19;
	x5 = t21 * splat64_n(11400714819323198485u64);
	let t22 = x3 * splat64_n(14029467366897019727u64);
	x5 = x5 ^ t22;
	let t23 = shr64_n(x5, 29u64 as u32);
	x5 = x5 ^ t23;
	let t24 = shr64_n(x5, 32u64 as u32);
	res = lo_n(t24);
	return res;
}


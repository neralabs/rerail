//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_fits`.
pub(super) unsafe fn i0541d077dd72c9bb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x7 = i64766a7a4af7cd88(l, lid0, live, t0, x5);
	let t1 = splat64(x0 as usize as u64);
	x8 = icbe997ebadc373c4(l, lid0, live, t1, x5);
	let t2 = i9e0220ddaa4b81a1(l, lid0, live, x1, x7, x6);
	let t3 = !t2;
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t6 = live;
		loop {
			let t7 = splat(x9);
			let t8 = clt_r(t7, x8);
			t6 = t6 & t8;
			if !any(&t6) { break; }
			let mut t9 = Z2;
			let t10: R<2>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let t12 = words2(x5);
				let mut t13 = [0u32; 8];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i810d499c41928af9(l, lid0, splat(u32::MAX), t12[j], x9);
					t13[j] = t15;
				}
				t10 = regs2(t13);
			} else {
				let t16 = splat(x9);
				t10 = ia1359a0fdae0f49b(l, lid0, t6, x5, t16);
			}
			x10 = t10;
			let t17 = ix_on(t6, x10);
			let t18 = ld_u32(x0 as *const u8, t17, 1);
			let t19 = splat(3u32);
			let t20 = ceq_r(t18, t19);
			let t21 = t6 & t20;
			if any(&t21) {
				let t22: R<4>;
				let t23 = bits(&t21);
				if t23.count_ones() <= 2 {
					let t24 = words4(x1);
					let t25 = words4(x2);
					let t26 = words2(x7);
					let t27 = words2(x6);
					let mut t28 = [0u32; 16];
					let mut t29 = t23;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = ib4fd1cc397b0ff6f(l, lid0, splat(u32::MAX), x0, ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, ((t25[8 + j] as u64) << 32 | t25[j] as u64) as i64, t26[j], t27[j], x9);
						t28[j] = vgetq_lane_u32::<0>(t30[0]);
						t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
					}
					t22 = regs4(t28);
				} else {
					let t31 = splat(x9);
					t22 = i1ac3ad522856c133(l, lid0, t21, x0, x1, x2, x7, x6, t31);
				}
				let t32 = splat(4u32);
				let t33 = x10 + t32;
				let t34 = ix_on(t21, t33);
				let t35 = ld_u32(x0 as *const u8, t34, 1);
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(t35[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				let t37 = splat(255u32);
				let t38 = t36 & t37;
				let t39: R<4>;
				let t40 = bits(&t21);
				if t40.count_ones() <= 2 {
					let t41 = words4(x1);
					let t42 = words4(x2);
					let t43 = words2(x7);
					let t44 = words2(x6);
					let t45 = words2(t38);
					let mut t46 = [0u32; 16];
					let mut t47 = t40;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = ib4fd1cc397b0ff6f(l, lid0, splat(u32::MAX), x0, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64, t43[j], t44[j], t45[j]);
						t46[j] = vgetq_lane_u32::<0>(t48[0]);
						t46[8 + j] = vgetq_lane_u32::<0>(t48[2]);
					}
					t39 = regs4(t46);
				} else {
					t39 = i1ac3ad522856c133(l, lid0, t21, x0, x1, x2, x7, x6, t38);
				}
				let t49 = ne64(t22, t39);
				let t50 = t21 & t49;
				{
					let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t50, t51, res);
					live = live & !t50;
				}
				let t52: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t21[r], live[r]), t9[r])));
				if any(&t52) {
					t9 = t9 | t52;
				}
			}
			let t53: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
			if any(&t53) {
				let t54: R<2>;
				let t55 = bits(&t53);
				if t55.count_ones() <= 2 {
					let t56 = words2(x10);
					let mut t57 = [0u32; 8];
					let mut t58 = t55;
					while t58 != 0 {
						let j = t58.trailing_zeros() as usize;
						t58 &= t58 - 1;
						let t59 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t56[j]);
						t57[j] = if t59 { u32::MAX } else { 0 };
					}
					t54 = regs2(t57);
				} else {
					let t60 = splat64(x0 as usize as u64);
					t54 = i6fc59f1b4ef46230(l, lid0, t53, t60, x10);
				}
				let t61 = t53 & t54;
				let mut t62: R<2> = t54;
				if any(&t61) {
					let t63: R<4>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let t65 = words4(x1);
						let t66 = words4(x2);
						let t67 = words2(x7);
						let t68 = words2(x6);
						let mut t69 = [0u32; 16];
						let mut t70 = t64;
						while t70 != 0 {
							let j = t70.trailing_zeros() as usize;
							t70 &= t70 - 1;
							let t71 = ib4fd1cc397b0ff6f(l, lid0, splat(u32::MAX), x0, ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, t67[j], t68[j], x9);
							t69[j] = vgetq_lane_u32::<0>(t71[0]);
							t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
						}
						t63 = regs4(t69);
					} else {
						let t72 = splat(x9);
						t63 = i1ac3ad522856c133(l, lid0, t61, x0, x1, x2, x7, x6, t72);
					}
					let t73: R<4>;
					let t74 = bits(&t61);
					if t74.count_ones() <= 2 {
						let t75 = words4(x1);
						let t76 = words4(x2);
						let t77 = words2(x10);
						let mut t78 = [0u32; 16];
						let mut t79 = t74;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, ((t76[8 + j] as u64) << 32 | t76[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t77[j]);
							t78[j] = vgetq_lane_u32::<0>(t80[0]);
							t78[8 + j] = vgetq_lane_u32::<0>(t80[2]);
						}
						t73 = regs4(t78);
					} else {
						let t81 = iota(x4);
						t73 = i93e420f144ec6cbe(l, lid0, t61, x0, x1, x2, x3, t81, x10);
					}
					let t82 = ne64(t63, t73);
					t62 = bsl_r(t61, t82, t62);
				}
				let t83 = t53 & t62;
				{
					let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t83, t84, res);
					live = live & !t83;
				}
			}
			let t85 = t6 & live;
			let t86 = x9;
			x9 = x9.wrapping_add(1u32);
			t6 = t6 & live;
		}
		if any(&live) {
			let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t87, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_next_step`.
pub(super) unsafe fn i0549925605f7a87b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>, x4: R<4>, x5: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let [mut x6, mut x10] = [Z2; 2];
	let [mut x7, mut x8, mut x11, mut x12] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = splat(4294967295u32);
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	let t2 = ic34f39e1973b60a3(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	x10 = i54046b606003e079(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = cne_r(x10, t0);
		t3 = t3 & t4;
		if !any(&t3) { break; }
		let mut t5 = Z2;
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a0);
		let t8 = splat(2u32);
		x11 = ib22974c45b223b2c(l, lid0, t3, t6, t7, x10, t8);
		let t9 = splat(3u32);
		x12 = ib22974c45b223b2c(l, lid0, t3, t6, t7, x10, t9);
		let t10 = !x3;
		let t11 = t3 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13: R<2>;
			let t14 = bits(&t11);
			if t14.count_ones() <= 2 {
				let t15 = words4(x4);
				let t16 = words4(x5);
				let t17 = words4(x11);
				let t18 = words4(x12);
				let mut t19 = [0u32; 8];
				let mut t20 = t14;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i71fc5231e12c376c(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64);
					t19[j] = if t21 { u32::MAX } else { 0 };
				}
				t13 = regs2(t19);
			} else {
				t13 = ic715c7a72311d0df(l, lid0, t11, x4, x5, x11, x12);
			}
			let t22 = !t13;
			t12 = bsl_r(t11, t22, t12);
		}
		let t23 = t3 & t12;
		if any(&t23) {
			t5 = t5 | t23;
		}
		let t24: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t5[r])));
		if any(&t24) {
			let t25 = ceq_r(x6, t0);
			let t26 = t24 & !t25;
			let mut t27: R<2> = t25;
			if any(&t26) {
				let t28: R<2>;
				let t29 = bits(&t26);
				if t29.count_ones() <= 2 {
					let t30 = words4(x11);
					let t31 = words4(x12);
					let t32 = words4(x7);
					let t33 = words4(x8);
					let mut t34 = [0u32; 8];
					let mut t35 = t29;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i71fc5231e12c376c(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64, ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64, ((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
						t34[j] = if t36 { u32::MAX } else { 0 };
					}
					t28 = regs2(t34);
				} else {
					t28 = ic715c7a72311d0df(l, lid0, t26, x11, x12, x7, x8);
				}
				t27 = bsl_r(t26, t28, t27);
			}
			let t37 = t24 & t27;
			{
				x6 = bsl_r(t37, x10, x6);
				x7 = bsl_w(t37, x11, x7);
				x8 = bsl_w(t37, x12, x8);
			}
		}
		let t38 = t3 & live;
		let t39 = i54046b606003e079(l, lid0, t38, t2.as_ptr() as *const u8, 0u32);
		x10 = bsl_r(t38, t39, x10);
	}
	res = x6;
	return res;
}

/// `delta_key_slot`.
#[inline]
pub(super) unsafe fn i0564154e4e0dd4d3(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `unheld_one`.
pub(super) unsafe fn i0566ee45851f1e2e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<2>) -> R<2> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let [mut x8, mut x12] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = ifd16ebe0544f57d1(l, lid0, live, t0, t1, t2);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(x1);
		let t9 = splat(x5);
		x8 = ia4c7ba2e38eb0621(l, lid0, live, t7, t8, t2, t9);
		let t10 = Z2;
		x9 = t10;
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t13[j] = t15;
			}
			t11 = regs2(t13);
		} else {
			let t16 = ib982d6185cf64269(l, lid0, live, x3);
			t11 = splat(t16);
		}
		x10 = t11;
		let mut t17 = live;
		let mut t18 = Z2;
		loop {
			let t19 = clt_r(x9, x10);
			t17 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t17[r], t18[r]), t19[r])));
			if !any(&t17) { break; }
			let t20 = x9 + x10;
			x11 = R(core::array::from_fn(|r| vshlq_u32(t20[r], vdupq_n_s32(-1))));
			let t21: R<4>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = words2(x11);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x3, t23[j], 0u32);
					let t27: u64 = t26 as u64;
					t24[j] = t27 as u32;
					t24[8 + j] = (t27 >> 32) as u32;
				}
				t21 = regs4(t24);
			} else {
				let t28 = splat64(x3 as usize as u64);
				t21 = i1c5ec8f209decd30(l, lid0, t17, t28, x11, t10);
			}
			x12 = t21;
			let t29 = eq64(x12, x8);
			let t30 = t17 & t29;
			if any(&t30) {
				let t31: R<2>;
				let t32 = bits(&t30);
				if t32.count_ones() <= 2 {
					let t33 = words2(x11);
					let mut t34 = [0u32; 8];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, t33[j]);
						t34[j] = t36 as u32;
					}
					t31 = regs2(t34);
				} else {
					let t37 = splat64(x3 as usize as u64);
					t31 = i3a9a1e2bf6fa96be(l, lid0, t30, t37, x11);
				}
				let t38 = splat(0i32 as u32);
				let t39: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t38[r]))));
				let t40 = t30 & t39;
				{
					res = bsl_r(t40, t10, res);
					live = live & !t40;
				}
				let t41: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t30[r], live[r]), t18[r])));
				if any(&t41) {
					t18 = t18 | t41;
				}
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t18[r])));
			if any(&t42) {
				let t43 = lt64s(x12, x8);
				let t44 = t42 & t43;
				{
					let t45 = splat(1u32);
					let t46 = x11 + t45;
					x9 = bsl_r(t44, t46, x9);
				}
				let t47 = t42 & !t43;
				{
					x10 = bsl_r(t47, x11, x10);
				}
			}
			t17 = t17 & live;
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t48 = splat64(arg0 as usize as u64);
					let t49 = splat(x1);
					let t50 = splat(x13);
					let t51 = ia4c7ba2e38eb0621(l, lid0, live, t48, t49, t2, t50);
					let t52 = bits(&live);
					if t52.count_ones() <= 2 {
						let t53 = words2(x7);
						let t54 = words4(t51);
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x6, t53[j], x13, ((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64);
						}
					} else {
						let t56 = splat64(x6 as usize as u64);
						let t57 = splat(x13);
						i7c9459bd73b0d288(l, lid0, live, t56, x7, t57, t51);
					}
					let t58 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t59 = splat64(x6 as usize as u64);
				let t60 = splat((-1i32) as u32);
				ifdb3816370b19eb4(l, lid0, live, t59, x7, t60);
			}
			let t61 = splat(1u32);
			res = bsl_r(live, t61, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_header_items_n`.
#[inline]
pub(super) unsafe fn i0585a0490821cf16(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i05d8562f3c727123(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ie952ef4b7529861b(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `merge_place_items_n`.
pub(super) unsafe fn i05e206807addc872(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `enc_join`.
pub(super) unsafe fn i05eb755678f46d75(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 88];
	let mut x3: *const u8 = core::ptr::null();
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: i64 = 0;
	let mut x10: i64 = 0;
	let mut x13: u32 = 0;
	let mut x11_0: u64 = 0;
	let mut x12_0: u64 = 0;
	let mut x11_8: i64 = 0;
	let mut x12_8: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = a0;
	((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(9223372036854775807i64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((-9223372036854775807i64).wrapping_sub(1i64));
	((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	let t0 = i2cd832293d347ab1(l, lid0, live);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
	let t1 = i49603c8a2b0ca8f2(l, lid0, live);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(a1);
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6.wrapping_mul(128u32) < a1) { break; }
		x7 = a2.wrapping_add(x6.wrapping_mul(a3));
		x8 = i5448c2ef59dd0f74(l, lid0, live, 128u32, a1.wrapping_sub(x6.wrapping_mul(128u32)));
		x9 = (x3.wrapping_add((x7 as u64) as usize) as *const i64).read_unaligned();
		x10 = (x3.wrapping_add((x7.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		x11_0 = (x3.wrapping_add((x7.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned();
		x11_8 = (x3.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned();
		x12_0 = (x3.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
		x12_8 = (x3.wrapping_add((x7.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned();
		x13 = (x3.wrapping_add((x7.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
		(x3.wrapping_add((x7.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
		(x3.wrapping_add((x7.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		let t2: i64;
		if ((x9) < (((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned())) {
			t2 = x9;
		} else {
			t2 = ((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(t2);
		let t3: i64;
		if ((x10) > (((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned())) {
			t3 = x10;
		} else {
			t3 = ((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(t3);
		let t4: i64;
		if ((x9) > (((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned())) {
			t4 = x9;
		} else {
			t4 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(t4);
		let mut t5 = [0u8; 16];
		(t5.as_mut_ptr().add(0) as *mut u64).write_unaligned(x11_0);
		(t5.as_mut_ptr().add(8) as *mut i64).write_unaligned(x11_8);
		let t6 = icd06b74128c6fbb7(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(40usize), t5.as_ptr());
		if any(&live) { core::ptr::copy(t6.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
		let mut t7 = [0u8; 16];
		(t7.as_mut_ptr().add(0) as *mut u64).write_unaligned(x12_0);
		(t7.as_mut_ptr().add(8) as *mut i64).write_unaligned(x12_8);
		let t8 = i6ace19d42906bf5d(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(56usize), t7.as_ptr());
		if any(&live) { core::ptr::copy(t8.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
		((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned().wrapping_add(x13 & 65535u32));
		let t9 = i5dff316fc1db7073(l, lid0, live, (x10 as u64).wrapping_sub(x9 as u64));
		((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add((x8 as u64).wrapping_mul(t9 as u64)));
		let mut t10: bool = x5;
		if !t10 {
			t10 = x13.wrapping_shr(16u32 as u32) != 0u32;
		}
		x5 = t10;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12: i64;
	if ((a1) == (0u32)) {
		t12 = 0i64;
	} else {
		t12 = id529a1d8985e3545(l, lid0, live, x0, x1, 0u32);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(t12);
	let t13: i64;
	if ((a1) == (0u32)) {
		t13 = 0i64;
	} else {
		let t14 = id529a1d8985e3545(l, lid0, live, x0, x1, a1.wrapping_sub(1u32));
		t13 = ibd7d757c3beef502(l, lid0, live, ((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned(), t14, a1);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(t13);
	(x3.wrapping_add((x2 as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(56u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(64u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(72u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(80u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const i64).read_unaligned());
	let t15: u32;
	if x5 {
		t15 = 1u32;
	} else {
		t15 = 0u32;
	}
	(x3.wrapping_add((x2.wrapping_add(88u32) as u64) as usize) as *mut u32).write_unaligned(t15);
}

/// `due_to_merge`.
pub(super) unsafe fn i068e497978ae1f36(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = 1u32;
	x5 = x1;
	't0: loop {
		if !(x5 != 4294967295u32) { break; }
		x6 = if760e5411abc21d8(l, lid0, live, x0, x5);
		x7 = (x6.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_add((x6.wrapping_add(364usize) as *const u32).read_unaligned());
		if ((x3) <= ((x7).checked_div(2u32).unwrap_or(0))) {
			break 't0;
		}
		x3 = x3.wrapping_add(x7);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
		let t2 = i73e42819266dde6d(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x4;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i06ea902436709e22(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ibaef8ffa532c78a1(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn i07563fa947a53de0(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `atoms_word`.
#[inline]
pub(super) unsafe fn i0770a6795668aa05(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
pub(super) unsafe fn i07894f43a3499c32(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let mut t2: u32 = 0;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn i07964ecab8a3f0e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = ic01afdb743c16e98(l, lid0, t0, x1, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i78b4390185000550(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i95408792bd69b80d(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `consolidate_seal_inner`.
pub(super) unsafe fn i07b6887859aa7417(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i967e50dd4d3dab34(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 1i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i6e6ec539398cf4ef(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i4e17779b8e3251a5(l, lid0, live, t11.as_ptr(), x13);
		}
		let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i3932f4846cef01c9(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16);
		let t17 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t17) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t18 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if t18 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `enc_field_bits`.
pub(super) unsafe fn i07bd4dba42bff4f4(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = (x3 as u64).wrapping_mul(64u64);
	let mut t0: bool = x0 >= x4.wrapping_add(64u64);
	if !t0 {
		t0 = x0.wrapping_add(x1 as u64) <= x4;
	}
	if t0 {
		res = 0u64;
		return res;
	}
	let t1: u64;
	if ((x0) >= (x4)) {
		t1 = x2.wrapping_shl(((x0.wrapping_sub(x4) as u32) as u64) as u32);
	} else {
		t1 = x2.wrapping_shr(((x4.wrapping_sub(x0) as u32) as u64) as u32);
	}
	res = t1;
	return res;
}

/// `wave_semi_count_items_inner`.
pub(super) unsafe fn i07cd2fda1cf8eb35(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i2dbcbc73de655b8f(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ie20bbb39a8cbf658(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie20bbb39a8cbf658(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `cands_of`.
pub(super) unsafe fn i08007d7c799f00d3(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [u8; 24] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: bool = false;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 24] = [0u8; 24];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = a1;
	x4 = 0u32;
	loop {
		let mut t0: bool = x3 != 4294967295u32;
		if t0 {
			t0 = x3 != a0;
		}
		if !t0 { break; }
		let t1 = i73e42819266dde6d(l, lid0, splat(u32::MAX), arg0, x3);
		let t2 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t1.as_ptr());
		x4 = x4.wrapping_add(t2);
		x3 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	let mut t3: bool = a0 == 4294967295u32;
	if !t3 {
		t3 = x3 != a0;
	}
	x2_20 = t3;
	let t4: u32;
	if x2_20 {
		let t5: u32;
		if ((x2_8) > (x2_12)) {
			t5 = x2_8;
		} else {
			t5 = x2_12;
		}
		t4 = t5;
	} else {
		t4 = x2_12.wrapping_sub(x2_8).wrapping_add(x4);
	}
	x2_16 = t4;
	let mut t6 = [0u8; 24];
	(t6.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t6.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t6.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t6.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t6.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t6.as_mut_ptr().add(20) as *mut bool).write_unaligned(x2_20);
	(t6.as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21);
	(t6.as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22);
	res = (t6.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `wv_kernel`.
pub(super) unsafe fn i082896c51fd76e0a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(3u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(7u32);
		let t7 = ceq_r(x0, t6);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			let t11 = splat(1u32);
			t8 = bsl_r(t9, t11, t8);
		}
		{
			let t12 = splat(8u32);
			let t13 = ceq_r(x0, t12);
			let mut t14 = Z2;
			let t15 = t10 & t13;
			let t16 = t10 & !t13;
			{
				let t17 = splat(6u32);
				t14 = bsl_r(t15, t17, t14);
			}
			{
				t14 = bsl_r(t16, x0, t14);
			}
			t8 = bsl_r(t10, t14, t8);
		}
		t2 = bsl_r(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `replace_rows_header_inner`.
pub(super) unsafe fn i08297e06bc79c72f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13: *const u8 = t12.wrapping_add((((arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32) as u64) as usize);
			i45fa684c90fd0cc6(l, lid0, live, t11, t13);
			let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ch_lower`.
pub(super) unsafe fn i08458de68cd9ebbb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x47: u32 = 0;
	let mut x56: u32 = 0;
	let mut x67: u32 = 0;
	let mut x75: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x78, mut x79, mut x80, mut x81] = [Z2; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x49, mut x63, mut x69, mut x77] = [Z4; 18];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i387df36babf3e81f(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z2;
		x5 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t10);
		x8 = id57e17e8a12a9a0b(l, lid0, live, x0, x1, x5, x6);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = regs4(t13);
		} else {
			let t17 = i2d811dd0d40d6ed8(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<4>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = regs4(t20);
		} else {
			let t24 = i2d811dd0d40d6ed8(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i0549925605f7a87b(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28 = cne_r(x18, t1);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			x16 = i13051206617fb895(l, lid0, t27, x0, x18);
			x17 = i01879d3765351561(l, lid0, t27, x0, x18);
			x15 = 0i32 != 0;
			let t29 = splat(a2);
			let t30 = splat(4u32);
			let t31 = ib22974c45b223b2c(l, lid0, t27, t5, t29, x18, t30);
			let t32 = ne64(t31, x9);
			let t33 = t27 & t32;
			{
				let t34 = x14;
				x14 = x14 - t33;
				let t35 = splat(x3);
				let t36 = ceq_r(x14, t35);
				let t37: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t36[r])));
				let t38 = t33 & t37;
				{
					x11 = bsl_r(t38, x18, x11);
					x12 = bsl_r(t38, x13, x12);
				}
			}
			let t39 = x13;
			x13 = x13 - t27;
			let t40 = t27 & live;
			let t41 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i0549925605f7a87b(l, lid0, t40, x0, x5, x6, t41, x16, x17);
		}
		let t42 = !x8;
		let t43 = x14 + t9;
		let t44 = splat(x3);
		let t45 = ceq_r(t44, t43);
		x19 = t42 & t45;
		let t46 = splat64(((-1i32) as i64) as u64);
		let t47 = splat64(((-1i32) as i64) as u64);
		x20 = id7b66d95f84bac58(l, lid0, live, x0, x5, x6, t46, t47);
		let t48: R<2> = lo(x5);
		let t49 = x4 + t8;
		let t50 = words2(t49);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<2> = lo(x6);
		let t52 = splat(4u32);
		let t53 = x4 + t52;
		let t54 = words2(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55: R<2> = lo(x7);
		let t56 = splat(8u32);
		let t57 = x4 + t56;
		let t58 = words2(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = i9c55bd4f44cc2fd3(l, lid0, live, x0, x5);
		let t60 = splat(12u32);
		let t61 = x4 + t60;
		let t62 = words2(t61);
		stj_u32(live, t59, |j| (x1 as *mut u8).add(t62[j] as usize * 1));
		let t63 = splat(16u32);
		let t64 = x4 + t63;
		let t65 = words2(t64);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t65[j] as usize * 1));
		let mut t66 = Z2;
		let t67 = live & x8;
		let t68 = live & !x8;
		{
			t66 = bsl_r(t67, t8, t66);
		}
		{
			let mut t69 = Z2;
			let t70 = t68 & x19;
			let t71 = t68 & !x19;
			{
				t69 = bsl_r(t70, t10, t69);
			}
			{
				t69 = bsl_r(t71, t9, t69);
			}
			t66 = bsl_r(t68, t69, t66);
		}
		let t72 = splat(20u32);
		let t73 = x4 + t72;
		let t74 = words2(t73);
		stj_u32(live, t66, |j| (x1 as *mut u8).add(t74[j] as usize * 1));
		let mut t75 = Z2;
		let t76 = live & x19;
		let t77 = live & !x19;
		{
			t75 = bsl_r(t76, t9, t75);
		}
		{
			t75 = bsl_r(t77, t8, t75);
		}
		let t78 = x13 + t75;
		let t79 = splat(24u32);
		let t80 = x4 + t79;
		let t81 = words2(t80);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(28u32);
		let t83 = x4 + t82;
		let t84 = words2(t83);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = splat(32u32);
		let t86 = x4 + t85;
		let t87 = words2(t86);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(36u32);
		let t89 = x4 + t88;
		let t90 = words2(t89);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(40u32);
		let t92 = x4 + t91;
		let t93 = splat(x3);
		let t94 = words2(t92);
		stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(44u32);
		let t96 = x4 + t95;
		let t97 = words2(t96);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		x21 = t60;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t25;
		x26 = t25;
		let t98 = live & x19;
		if any(&t98) {
			let t99 = t52 * x21;
			let t100 = x4 + t99;
			let t101 = splat(7u32);
			let t102 = words2(t100);
			stj_u32(t98, t101, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<2> = lo(x7);
			let t104 = x21 + t9;
			let t105 = t52 * t104;
			let t106 = x4 + t105;
			let t107 = words2(t106);
			stj_u32(t98, t103, |j| (x1 as *mut u8).add(t107[j] as usize * 1));
			let t108 = x21 + t10;
			let t109 = t52 * t108;
			let t110 = x4 + t109;
			let t111 = words2(t110);
			stj_u32(t98, x20, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112 = splat(3u32);
			let t113 = x21 + t112;
			let t114 = t52 * t113;
			let t115 = x4 + t114;
			let t116 = splat(511u32);
			let t117 = words2(t115);
			stj_u32(t98, t116, |j| (x1 as *mut u8).add(t117[j] as usize * 1));
			let t118 = x21 + t52;
			let t119 = t52 * t118;
			let t120 = x4 + t119;
			let t121 = words2(t120);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(5u32);
			let t123 = x21 + t122;
			let t124 = t52 * t123;
			let t125 = x4 + t124;
			let t126 = words2(t125);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127 = splat(6u32);
			let t128 = x21 + t127;
			let t129 = t52 * t128;
			let t130 = x4 + t129;
			let t131 = words2(t130);
			stj_u32(t98, t8, |j| (x1 as *mut u8).add(t131[j] as usize * 1));
			x27 = t8;
			x28 = 0u32;
			let mut t132 = t98;
			loop {
				let t133 = splat(x28);
				let t134 = clt_r(t133, x20);
				t132 = t132 & t134;
				if !any(&t132) { break; }
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat64(((-1i32) as i64) as u64);
				let t137 = splat(x28);
				x29 = i49fdd61e589a0cc7(l, lid0, t132, x0, x5, x6, t135, t136, t137);
				let t138 = ceq_r(x29, t1);
				let t139 = t132 & t138;
				{
					res = bsl_r(t139, t56, res);
					live = live & !t139;
				}
				let t140 = t132 & live;
				if any(&t140) {
					let t141 = cat_w(lo(x29), Z2);
					x31 = if44a73ca49bbc741(l, lid0, t140, x0, x5, t141, &mut x30);
					x32 = t8;
					let t142 = x21 + t56;
					let t143 = splat(4u32.wrapping_mul(x28));
					x33 = t142 + t143;
					let t144 = t52 * x33;
					let t145 = x4 + t144;
					let t146 = words2(t145);
					stj_u32(t140, t8, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
					let t147 = ceq_r(x31, t9);
					let t148 = t140 & t147;
					if any(&t148) {
						let t149: R<2>;
						let t150 = bits(&t148);
						if t150.count_ones() <= 2 {
							let t151 = words2(x4);
							let t152 = words2(x33);
							let t153 = words4(x30);
							let mut t154 = [0u32; 8];
							let mut t155 = t150;
							while t155 != 0 {
								let j = t155.trailing_zeros() as usize;
								t155 &= t155 - 1;
								let t156 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t151[j], t152[j], ((t153[8 + j] as u64) << 32 | t153[j] as u64) as i64);
								t154[j] = t156;
							}
							t149 = regs2(t154);
						} else {
							t149 = i54bcb1da4862f156(l, lid0, t148, x1, x4, x33, x30);
						}
						x34 = t149;
						let t157 = cne_r(x34, t1);
						let t158 = t148 & t157;
						if any(&t158) {
							x31 = bsl_r(t158, t112, x31);
							let t159 = x34 + t9;
							let t160 = t52 * t159;
							let t161 = x4 + t160;
							let t162 = ix_on(t158, t161);
							let t163 = ld_u32(x1 as *const u8, t162, 1);
							x32 = bsl_r(t158, t163, x32);
						}
						let t164 = t148 & !t157;
						{
							let t165: R<2>;
							let t166 = bits(&t164);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t167[j] = t169;
								}
								t165 = regs2(t167);
							} else {
								let t170 = i1810c14a5cd977f1(l, lid0, t164, 0u32, 254u32, x28);
								t165 = splat(t170);
							}
							x32 = bsl_r(t164, t165, x32);
						}
					}
					let t171 = t140 & !t147;
					if any(&t171) {
						let t172 = ceq_r(x31, t127);
						let t173 = t171 & t172;
						{
							res = bsl_r(t173, t127, res);
							live = live & !t173;
						}
						let t174 = t171 & !t172;
						if any(&t174) {
							let t175 = ceq_r(x31, t8);
							let t176 = t174 & t175;
							{
								res = bsl_r(t176, t56, res);
								live = live & !t176;
							}
						}
					}
					let t177 = t140 & live;
					if any(&t177) {
						let t178 = ceq_r(x31, t52);
						let t179 = ceq_r(x31, t122);
						let t180 = t178 | t179;
						let t181 = t177 & t180;
						{
							let t182 = splat(1u32.wrapping_shl(x28 as u32));
							let t183 = x27 | t182;
							x27 = bsl_r(t181, t183, x27);
						}
						let t184 = t52 * x33;
						let t185 = x4 + t184;
						let t186 = words2(t185);
						stj_u32(t177, x31, |j| (x1 as *mut u8).add(t186[j] as usize * 1));
						let t187 = x33 + t9;
						let t188 = t52 * t187;
						let t189 = x4 + t188;
						let t190 = words2(t189);
						stj_u32(t177, x32, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191: R<2> = lo(x30);
						let t192 = x33 + t10;
						let t193 = t52 * t192;
						let t194 = x4 + t193;
						let t195 = words2(t194);
						stj_u32(t177, t191, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196 = shr64(x30, 32u64 as u32);
						let t197: R<2> = lo(t196);
						let t198 = x33 + t112;
						let t199 = t52 * t198;
						let t200 = x4 + t199;
						let t201 = words2(t200);
						stj_u32(t177, t197, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
					}
				}
				let t202 = t132 & live;
				let t203 = x28;
				x28 = x28.wrapping_add(1u32);
				t132 = t132 & live;
			}
			let t204 = t98 & live;
			if any(&t204) {
				let t205 = x21 + t101;
				let t206 = t52 * t205;
				let t207 = x4 + t206;
				let t208 = words2(t207);
				stj_u32(t204, x27, |j| (x1 as *mut u8).add(t208[j] as usize * 1));
				let t209 = t52 * x20;
				let t210 = t56 + t209;
				let t211 = x21 + t210;
				x21 = bsl_r(t204, t211, x21);
				x22 = bsl_r(t204, t9, x22);
				let t212 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = bsl_r(t204, t212, x24);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t213 = live;
			loop {
				let t214 = splat(x35);
				let t215 = clt_r(t214, x13);
				t213 = t213 & t215;
				if !any(&t213) { break; }
				let t216 = cne_r(x11, t1);
				let t217: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t216[r])));
				let t218 = t213 & t217;
				{
					x36 = bsl_r(t218, x11, x36);
				}
				let t219 = t213 & !t217;
				if any(&t219) {
					let t220 = i0549925605f7a87b(l, lid0, t219, x0, x5, x6, x23, x25, x26);
					x36 = bsl_r(t219, t220, x36);
					let t221 = ceq_r(x36, x11);
					let t222 = t219 & t221;
					if any(&t222) {
						let t223 = i13051206617fb895(l, lid0, t222, x0, x36);
						x25 = bsl_w(t222, t223, x25);
						let t224 = i01879d3765351561(l, lid0, t222, x0, x36);
						x26 = bsl_w(t222, t224, x26);
						let t225 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = bsl_r(t222, t225, x23);
						let t226 = i0549925605f7a87b(l, lid0, t222, x0, x5, x6, x23, x25, x26);
						x36 = bsl_r(t222, t226, x36);
					}
					let t227 = i13051206617fb895(l, lid0, t219, x0, x36);
					x25 = bsl_w(t219, t227, x25);
					let t228 = i01879d3765351561(l, lid0, t219, x0, x36);
					x26 = bsl_w(t219, t228, x26);
					let t229 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = bsl_r(t219, t229, x23);
				}
				x37 = i13051206617fb895(l, lid0, t213, x0, x36);
				x38 = i01879d3765351561(l, lid0, t213, x0, x36);
				let t230 = splat(a2);
				x39 = ib22974c45b223b2c(l, lid0, t213, t5, t230, x36, t52);
				let t231 = splat(5u32);
				x40 = ib22974c45b223b2c(l, lid0, t213, t5, t230, x36, t231);
				x41 = id7b66d95f84bac58(l, lid0, t213, x0, x5, x6, x37, x38);
				let t232 = cne_r(x11, t1);
				x42 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t232[r])));
				let t233 = ceq_r(x11, t1);
				let t234 = splat(if x35 == 0u32 { u32::MAX } else { 0 });
				let t235 = t233 | t234;
				let mut t236 = Z2;
				let t237 = t213 & t235;
				let t238 = t213 & !t235;
				{
					let t239 = splat(x35);
					t236 = bsl_r(t237, t239, t236);
				}
				{
					let t240 = splat(x35);
					let t241 = cgt_r(t240, x12);
					let mut t242 = Z2;
					let t243 = t238 & t241;
					let t244 = t238 & !t241;
					{
						t242 = bsl_r(t243, t9, t242);
					}
					{
						t242 = bsl_r(t244, t8, t242);
					}
					let t245 = splat(x35.wrapping_sub(1u32));
					let t246 = t245 + t242;
					t236 = bsl_r(t238, t246, t236);
				}
				x43 = t236;
				let t247 = ceq_r(x11, t1);
				let t248 = eq64(x39, x9);
				let t249 = t247 | t248;
				let mut t250 = Z2;
				let t251 = t213 & t249;
				let t252 = t213 & !t249;
				{
					t250 = bsl_r(t251, t8, t250);
				}
				{
					let mut t253 = Z2;
					let t254 = t252 & x42;
					let t255 = t252 & !x42;
					{
						t253 = bsl_r(t254, t10, t253);
					}
					{
						let t256 = clt_r(x43, x12);
						let mut t257 = Z2;
						let t258 = t255 & t256;
						let t259 = t255 & !t256;
						{
							t257 = bsl_r(t258, t52, t257);
						}
						{
							let t260 = splat(3u32);
							t257 = bsl_r(t259, t260, t257);
						}
						t253 = bsl_r(t255, t257, t253);
					}
					t250 = bsl_r(t252, t253, t250);
				}
				x44 = t250;
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = 0u32;
				let mut t261 = t213;
				loop {
					let t262 = splat(x47);
					let t263 = clt_r(t262, x41);
					t261 = t261 & t263;
					if !any(&t261) { break; }
					let t264 = splat(x47);
					x48 = i49fdd61e589a0cc7(l, lid0, t261, x0, x5, x6, x37, x38, t264);
					let t265 = ceq_r(x48, t1);
					let t266 = t261 & t265;
					{
						res = bsl_r(t266, t56, res);
						live = live & !t266;
					}
					let t267 = t261 & live;
					if any(&t267) {
						let t268 = cat_w(lo(x48), Z2);
						x50 = if44a73ca49bbc741(l, lid0, t267, x0, x5, t268, &mut x49);
						let t269 = ceq_r(x50, t8);
						let t270 = t267 & t269;
						{
							res = bsl_r(t270, t56, res);
							live = live & !t270;
						}
						let t271 = t267 & live;
						if any(&t271) {
							let t272 = ceq_r(x50, t9);
							let t273 = t271 & t272;
							let mut t274: R<2> = t272;
							if any(&t273) {
								let t275: R<2>;
								let t276 = bits(&t273);
								if t276.count_ones() <= 2 {
									let t277 = words2(x4);
									let t278 = words2(x21);
									let t279 = words4(x49);
									let mut t280 = [0u32; 8];
									let mut t281 = t276;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t277[j], t278[j], ((t279[8 + j] as u64) << 32 | t279[j] as u64) as i64);
										t280[j] = t282;
									}
									t275 = regs2(t280);
								} else {
									t275 = i54bcb1da4862f156(l, lid0, t273, x1, x4, x21, x49);
								}
								let t283 = ceq_r(t275, t1);
								t274 = bsl_r(t273, t283, t274);
							}
							let t284 = t271 & t274;
							{
								let t285 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = bsl_r(t284, t285, x45);
							}
							let t286 = splat(6u32);
							let t287 = ceq_r(x50, t286);
							let t288 = t271 & t287;
							{
								let t289 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = bsl_r(t288, t289, x46);
							}
						}
					}
					let t290 = t261 & live;
					let t291 = x47;
					x47 = x47.wrapping_add(1u32);
					t261 = t261 & live;
				}
				let t292 = t213 & live;
				if any(&t292) {
					let t293 = eq64(x39, x9);
					let mut t294 = Z2;
					let t295 = t292 & t293;
					let t296 = t292 & !t293;
					{
						t294 = bsl_r(t295, t1, t294);
					}
					if any(&t296) {
						let t297: R<2>;
						let t298 = bits(&t296);
						if t298.count_ones() <= 2 {
							let t299 = words4(x40);
							let t300 = words2(x41);
							let mut t301 = [0u32; 8];
							let mut t302 = t298;
							while t302 != 0 {
								let j = t302.trailing_zeros() as usize;
								t302 &= t302 - 1;
								let t303 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t299[8 + j] as u64) << 32 | t299[j] as u64) as i64, t300[j]);
								t301[j] = t303;
							}
							t297 = regs2(t301);
						} else {
							t297 = ia7d0f0f6849ad5f8(l, lid0, t296, x1, x40, x41);
						}
						t294 = bsl_r(t296, t297, t294);
					}
					x51 = t294;
					x54 = t8;
					let t304 = eq64(x39, x9);
					let t305 = t292 & t304;
					if any(&t305) {
						x55 = t1;
						x56 = 0u32;
						let mut t306 = t305;
						loop {
							let t307 = ceq_r(x55, t1);
							let t308: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x56 < 6u32 { u32::MAX } else { 0 }), t307[r])));
							t306 = t306 & t308;
							if !any(&t306) { break; }
							let t309: R<4>;
							let t310 = bits(&t306);
							if t310.count_ones() <= 2 {
								let mut t311 = [0u32; 16];
								let mut t312 = t310;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
									let t314: u64 = t313 as u64;
									t311[j] = t314 as u32;
									t311[8 + j] = (t314 >> 32) as u32;
								}
								t309 = regs4(t311);
							} else {
								let t315 = i2d811dd0d40d6ed8(l, lid0, t306, x1, 7u32.wrapping_add(x56));
								t309 = splat64(t315 as u64);
							}
							let t316 = ne64(t309, splat64(0i64 as u64));
							let t317 = t306 & t316;
							let mut t318: R<2> = t316;
							if any(&t317) {
								let t319: R<4>;
								let t320 = bits(&t317);
								if t320.count_ones() <= 2 {
									let mut t321 = [0u32; 16];
									let mut t322 = t320;
									while t322 != 0 {
										let j = t322.trailing_zeros() as usize;
										t322 &= t322 - 1;
										let t323 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
										let t324: u64 = t323 as u64;
										t321[j] = t324 as u32;
										t321[8 + j] = (t324 >> 32) as u32;
									}
									t319 = regs4(t321);
								} else {
									let t325 = i2d811dd0d40d6ed8(l, lid0, t317, x1, 7u32.wrapping_add(x56));
									t319 = splat64(t325 as u64);
								}
								let t326 = eq64(t319, x40);
								t318 = bsl_r(t317, t326, t318);
							}
							let t327 = t306 & t318;
							{
								let t328 = splat(x56);
								x55 = bsl_r(t327, t328, x55);
							}
							let t329 = t306 & live;
							let t330 = x56;
							x56 = x56.wrapping_add(1u32);
						}
						let t331 = ceq_r(x55, t1);
						let t332 = t305 & t331;
						{
							let t333 = splat(7u32);
							res = bsl_r(t332, t333, res);
							live = live & !t332;
						}
						let t334 = t305 & live;
						if any(&t334) {
							let t335 = x45 | x46;
							let t336 = t334 & t335;
							{
								res = bsl_r(t336, t231, res);
								live = live & !t336;
							}
							let t337 = t334 & live;
							if any(&t337) {
								x52 = bsl_r(t337, t231, x52);
								x53 = bsl_r(t337, x55, x53);
							}
						}
					}
					let t338 = t292 & !t304;
					if any(&t338) {
						let t339 = eq64(x39, x10);
						let t340 = t338 & t339;
						if any(&t340) {
							let t341 = !x42;
							let t342 = t341 & x45;
							let t343 = t340 & t342;
							{
								res = bsl_r(t343, t52, res);
								live = live & !t343;
							}
							let t344 = t340 & live;
							if any(&t344) {
								let mut t345 = Z2;
								let t346 = t344 & x42;
								let t347 = t344 & !x42;
								{
									t345 = bsl_r(t346, t9, t345);
								}
								{
									t345 = bsl_r(t347, t52, t345);
								}
								x52 = bsl_r(t344, t345, x52);
								let t348 = ceq_r(x51, t1);
								let mut t349 = Z2;
								let t350 = t344 & t348;
								let t351 = t344 & !t348;
								{
									let t352 = splat(255u32);
									t349 = bsl_r(t350, t352, t349);
								}
								{
									t349 = bsl_r(t351, x51, t349);
								}
								x53 = bsl_r(t344, t349, x53);
								x54 = bsl_r(t344, t9, x54);
							}
						}
						let t353 = t338 & !t339;
						if any(&t353) {
							let t354 = !x8;
							let t355 = x46 & t354;
							let t356 = !x19;
							let t357 = t355 & t356;
							let t358 = x45 | t357;
							let t359 = t353 & !t358;
							let mut t360: R<2> = t358;
							if any(&t359) {
								let t361 = !x8;
								let t362 = t359 & t361;
								let mut t363: R<2> = t361;
								if any(&t362) {
									let t364 = eq64(x40, x7);
									let t365 = t362 & !t364;
									let mut t366: R<2> = t364;
									if any(&t365) {
										let t367 = i716b424fdf467c2e(l, lid0, t365, x0, x40);
										t366 = bsl_r(t365, t367, t366);
									}
									t363 = bsl_r(t362, t366, t363);
								}
								t360 = bsl_r(t359, t363, t360);
							}
							x57 = t360;
							let t368 = x57 & x24;
							let t369 = x42 | t368;
							let mut t370 = Z2;
							let t371 = t353 & t369;
							let t372 = t353 & !t369;
							{
								t370 = bsl_r(t371, t9, t370);
							}
							{
								let mut t373 = Z2;
								let t374 = t372 & x57;
								let t375 = t372 & !x57;
								{
									t373 = bsl_r(t374, t10, t373);
								}
								{
									let t376 = splat(3u32);
									t373 = bsl_r(t375, t376, t373);
								}
								t370 = bsl_r(t372, t373, t370);
							}
							x52 = bsl_r(t353, t370, x52);
							let t377 = ceq_r(x51, t1);
							let mut t378 = Z2;
							let t379 = t353 & t377;
							let t380 = t353 & !t377;
							{
								let t381 = splat(255u32);
								t378 = bsl_r(t379, t381, t378);
							}
							{
								t378 = bsl_r(t380, x51, t378);
							}
							x53 = bsl_r(t353, t378, x53);
						}
					}
					let t382 = t292 & live;
					if any(&t382) {
						x58 = t1;
						x59 = splat(255u32);
						let t383 = ceq_r(x52, t9);
						let t384 = ceq_r(x52, t10);
						let t385 = t383 | t384;
						let t386 = t382 & t385;
						if any(&t386) {
							let t387 = ceq_r(x51, t1);
							let mut t388 = Z2;
							let t389 = t386 & t387;
							let t390 = t386 & !t387;
							{
								t388 = bsl_r(t389, t1, t388);
							}
							if any(&t390) {
								let t391: R<2>;
								let t392 = bits(&t390);
								if t392.count_ones() <= 2 {
									let t393 = words2(x51);
									let mut t394 = [0u32; 8];
									let mut t395 = t392;
									while t395 != 0 {
										let j = t395.trailing_zeros() as usize;
										t395 &= t395 - 1;
										let t396 = icf4397005e52595b(l, lid0, splat(u32::MAX), t393[j]);
										t394[j] = t396;
									}
									t391 = regs2(t394);
								} else {
									t391 = i85d1fdb37ae7eb81(l, lid0, t390, x51);
								}
								t388 = bsl_r(t390, t391, t388);
							}
							x60 = t388;
							x61 = t1;
							let t397 = cne_r(x60, t1);
							let t398 = t386 & t397;
							if any(&t398) {
								x62 = i49fdd61e589a0cc7(l, lid0, t398, x0, x5, x6, x37, x38, x60);
								let t399 = cne_r(x62, t1);
								let t400 = t398 & t399;
								let mut t401: R<2> = t399;
								if any(&t400) {
									let t402 = cat_w(lo(x62), Z2);
									let t403 = if44a73ca49bbc741(l, lid0, t400, x0, x5, t402, &mut x63);
									let t404 = ceq_r(t403, t9);
									t401 = bsl_r(t400, t404, t401);
								}
								let t405 = t398 & t401;
								if any(&t405) {
									let t406: R<2>;
									let t407 = bits(&t405);
									if t407.count_ones() <= 2 {
										let t408 = words2(x4);
										let t409 = words2(x21);
										let t410 = words4(x63);
										let mut t411 = [0u32; 8];
										let mut t412 = t407;
										while t412 != 0 {
											let j = t412.trailing_zeros() as usize;
											t412 &= t412 - 1;
											let t413 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t408[j], t409[j], ((t410[8 + j] as u64) << 32 | t410[j] as u64) as i64);
											t411[j] = t413;
										}
										t406 = regs2(t411);
									} else {
										t406 = i54bcb1da4862f156(l, lid0, t405, x1, x4, x21, x63);
									}
									x64 = t406;
									let t414 = cne_r(x64, t1);
									let t415 = t405 & t414;
									if any(&t415) {
										let t416 = x64 + t9;
										let t417 = t52 * t416;
										let t418 = x4 + t417;
										let t419 = ix_on(t415, t418);
										x65 = ld_u32(x1 as *const u8, t419, 1);
										let t420: R<2>;
										let t421 = bits(&t415);
										if t421.count_ones() <= 2 {
											let t422 = words2(x65);
											let mut t423 = [0u32; 8];
											let mut t424 = t421;
											while t424 != 0 {
												let j = t424.trailing_zeros() as usize;
												t424 &= t424 - 1;
												let t425 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t422[j]);
												t423[j] = t425;
											}
											t420 = regs2(t423);
										} else {
											t420 = i08a8dcbf66ebc119(l, lid0, t415, x65);
										}
										let t426 = splat(6u32);
										let t427 = clt_r(t420, t426);
										let t428 = t415 & t427;
										let mut t429: R<2> = t427;
										if any(&t428) {
											let t430: R<2>;
											let t431 = bits(&t428);
											if t431.count_ones() <= 2 {
												let t432 = words2(x65);
												let mut t433 = [0u32; 8];
												let mut t434 = t431;
												while t434 != 0 {
													let j = t434.trailing_zeros() as usize;
													t434 &= t434 - 1;
													let t435 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t432[j]);
													t433[j] = t435;
												}
												t430 = regs2(t433);
											} else {
												t430 = i573ef13bf854d876(l, lid0, t428, x65);
											}
											let t436: R<2>;
											let t437 = bits(&t428);
											if t437.count_ones() <= 2 {
												let t438 = words2(x65);
												let mut t439 = [0u32; 8];
												let mut t440 = t437;
												while t440 != 0 {
													let j = t440.trailing_zeros() as usize;
													t440 &= t440 - 1;
													let t441 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t438[j]);
													t439[j] = t441;
												}
												t436 = regs2(t439);
											} else {
												t436 = i08a8dcbf66ebc119(l, lid0, t428, x65);
											}
											let t442: R<2>;
											let t443 = bits(&t428);
											if t443.count_ones() <= 2 {
												let t444 = words2(t436);
												let mut t445 = [0u32; 8];
												let mut t446 = t443;
												while t446 != 0 {
													let j = t446.trailing_zeros() as usize;
													t446 &= t446 - 1;
													let t447 = icf4397005e52595b(l, lid0, splat(u32::MAX), t444[j]);
													t445[j] = t447;
												}
												t442 = regs2(t445);
											} else {
												t442 = i85d1fdb37ae7eb81(l, lid0, t428, t436);
											}
											let t448 = ceq_r(t430, t442);
											t429 = bsl_r(t428, t448, t429);
										}
										let t449 = t415 & t429;
										{
											x61 = bsl_r(t449, x65, x61);
										}
									}
								}
							}
							let t450 = cne_r(x61, t1);
							let t451 = t386 & t450;
							{
								let t452: R<2>;
								let t453 = bits(&t451);
								if t453.count_ones() <= 2 {
									let t454 = words2(x61);
									let mut t455 = [0u32; 8];
									let mut t456 = t453;
									while t456 != 0 {
										let j = t456.trailing_zeros() as usize;
										t456 &= t456 - 1;
										let t457 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t454[j]);
										t455[j] = t457;
									}
									t452 = regs2(t455);
								} else {
									t452 = ia483ae27748a776f(l, lid0, t451, x61);
								}
								x59 = bsl_r(t451, t452, x59);
							}
							let t458 = t386 & !t450;
							{
								let t459 = splat(6u32);
								let t460 = ceq_r(x51, t459);
								let t461 = x8 & t460;
								let t462 = !t461;
								let t463 = t462 | x42;
								let t464 = t458 & t463;
								{
									x58 = bsl_r(t464, x22, x58);
									x59 = bsl_r(t464, x22, x59);
									let t465 = x22;
									x22 = x22 - t464;
								}
							}
						}
						let t466 = t52 * x21;
						let t467 = x4 + t466;
						let t468 = words2(t467);
						stj_u32(t382, x52, |j| (x1 as *mut u8).add(t468[j] as usize * 1));
						let t469: R<2> = lo(x40);
						let t470 = x21 + t9;
						let t471 = t52 * t470;
						let t472 = x4 + t471;
						let t473 = words2(t472);
						stj_u32(t382, t469, |j| (x1 as *mut u8).add(t473[j] as usize * 1));
						let t474 = x21 + t10;
						let t475 = t52 * t474;
						let t476 = x4 + t475;
						let t477 = words2(t476);
						stj_u32(t382, x41, |j| (x1 as *mut u8).add(t477[j] as usize * 1));
						let t478: R<2> = R(core::array::from_fn(|r| vshlq_u32(x44[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t479 = x53 | t478;
						let t480: R<2> = R(core::array::from_fn(|r| vshlq_u32(x54[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t481 = t479 | t480;
						let t482 = splat(3u32);
						let t483 = x21 + t482;
						let t484 = t52 * t483;
						let t485 = x4 + t484;
						let t486 = words2(t485);
						stj_u32(t382, t481, |j| (x1 as *mut u8).add(t486[j] as usize * 1));
						let t487: R<2> = lo(x37);
						let t488 = x21 + t52;
						let t489 = t52 * t488;
						let t490 = x4 + t489;
						let t491 = words2(t490);
						stj_u32(t382, t487, |j| (x1 as *mut u8).add(t491[j] as usize * 1));
						let t492: R<2> = lo(x38);
						let t493 = x21 + t231;
						let t494 = t52 * t493;
						let t495 = x4 + t494;
						let t496 = words2(t495);
						stj_u32(t382, t492, |j| (x1 as *mut u8).add(t496[j] as usize * 1));
						let t497 = splat(6u32);
						let t498 = x21 + t497;
						let t499 = t52 * t498;
						let t500 = x4 + t499;
						let t501 = words2(t500);
						stj_u32(t382, x58, |j| (x1 as *mut u8).add(t501[j] as usize * 1));
						x66 = t8;
						x67 = 0u32;
						let mut t502 = t382;
						loop {
							let t503 = splat(x67);
							let t504 = clt_r(t503, x41);
							t502 = t502 & t504;
							if !any(&t502) { break; }
							let t505 = splat(x67);
							x68 = i49fdd61e589a0cc7(l, lid0, t502, x0, x5, x6, x37, x38, t505);
							let t506 = cat_w(lo(x68), Z2);
							x70 = if44a73ca49bbc741(l, lid0, t502, x0, x5, t506, &mut x69);
							x71 = t8;
							let t507 = x21 + t56;
							let t508 = splat(4u32.wrapping_mul(x67));
							x72 = t507 + t508;
							let t509 = t52 * x72;
							let t510 = x4 + t509;
							let t511 = words2(t510);
							stj_u32(t502, t8, |j| (x1 as *mut u8).add(t511[j] as usize * 1));
							let t512 = ceq_r(x70, t9);
							let t513 = t502 & t512;
							if any(&t513) {
								let t514: R<2>;
								let t515 = bits(&t513);
								if t515.count_ones() <= 2 {
									let t516 = words2(x4);
									let t517 = words2(x72);
									let t518 = words4(x69);
									let mut t519 = [0u32; 8];
									let mut t520 = t515;
									while t520 != 0 {
										let j = t520.trailing_zeros() as usize;
										t520 &= t520 - 1;
										let t521 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t516[j], t517[j], ((t518[8 + j] as u64) << 32 | t518[j] as u64) as i64);
										t519[j] = t521;
									}
									t514 = regs2(t519);
								} else {
									t514 = i54bcb1da4862f156(l, lid0, t513, x1, x4, x72, x69);
								}
								x73 = t514;
								let t522 = cne_r(x73, t1);
								let t523 = cge_r(x73, x21);
								let t524 = t522 & t523;
								let t525 = t513 & t524;
								if any(&t525) {
									x70 = bsl_r(t525, t482, x70);
									let t526 = x73 + t9;
									let t527 = t52 * t526;
									let t528 = x4 + t527;
									let t529 = ix_on(t525, t528);
									let t530 = ld_u32(x1 as *const u8, t529, 1);
									x71 = bsl_r(t525, t530, x71);
								}
								let t531 = t513 & !t524;
								if any(&t531) {
									let t532 = cne_r(x73, t1);
									let t533 = t531 & t532;
									if any(&t533) {
										x70 = bsl_r(t533, t10, x70);
										let t534 = x73 + t9;
										let t535 = t52 * t534;
										let t536 = x4 + t535;
										let t537 = ix_on(t533, t536);
										let t538 = ld_u32(x1 as *const u8, t537, 1);
										x71 = bsl_r(t533, t538, x71);
									}
									let t539 = t531 & !t532;
									{
										let t540 = cne_r(x51, t1);
										let t541 = x8 & t540;
										let t542 = splat(if x67 == 0u32 { u32::MAX } else { 0 });
										let t543 = t541 & t542;
										let t544 = t539 & t543;
										{
											let t545: R<2>;
											let t546 = bits(&t544);
											if t546.count_ones() <= 2 {
												let mut t547 = [0u32; 8];
												let mut t548 = t546;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t547[j] = t549;
												}
												t545 = regs2(t547);
											} else {
												let t550 = i1810c14a5cd977f1(l, lid0, t544, 255u32, 255u32, 0u32);
												t545 = splat(t550);
											}
											x71 = bsl_r(t544, t545, x71);
										}
										let t551 = t539 & !t543;
										{
											let t552 = ceq_r(x51, t1);
											let mut t553 = Z2;
											let t554 = t551 & t552;
											let t555 = t551 & !t552;
											{
												let t556 = splat(254u32);
												t553 = bsl_r(t554, t556, t553);
											}
											{
												t553 = bsl_r(t555, x51, t553);
											}
											let t557: R<2>;
											let t558 = bits(&t551);
											if t558.count_ones() <= 2 {
												let t559 = words2(x59);
												let t560 = words2(t553);
												let mut t561 = [0u32; 8];
												let mut t562 = t558;
												while t562 != 0 {
													let j = t562.trailing_zeros() as usize;
													t562 &= t562 - 1;
													let t563 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t559[j], t560[j], x67);
													t561[j] = t563;
												}
												t557 = regs2(t561);
											} else {
												t557 = ice59b9c68fba87dd(l, lid0, t551, x59, t553, x67);
											}
											x71 = bsl_r(t551, t557, x71);
										}
									}
								}
							}
							let t564 = ceq_r(x70, t10);
							let t565 = ceq_r(x70, t52);
							let t566 = t564 | t565;
							let t567 = ceq_r(x70, t231);
							let t568 = t566 | t567;
							let t569 = t502 & t568;
							{
								let t570 = splat(1u32.wrapping_shl(x67 as u32));
								let t571 = x66 | t570;
								x66 = bsl_r(t569, t571, x66);
							}
							let t572 = t52 * x72;
							let t573 = x4 + t572;
							let t574 = words2(t573);
							stj_u32(t502, x70, |j| (x1 as *mut u8).add(t574[j] as usize * 1));
							let t575 = x72 + t9;
							let t576 = t52 * t575;
							let t577 = x4 + t576;
							let t578 = words2(t577);
							stj_u32(t502, x71, |j| (x1 as *mut u8).add(t578[j] as usize * 1));
							let t579: R<2> = lo(x69);
							let t580 = x72 + t10;
							let t581 = t52 * t580;
							let t582 = x4 + t581;
							let t583 = words2(t582);
							stj_u32(t502, t579, |j| (x1 as *mut u8).add(t583[j] as usize * 1));
							let t584 = shr64(x69, 32u64 as u32);
							let t585: R<2> = lo(t584);
							let t586 = x72 + t482;
							let t587 = t52 * t586;
							let t588 = x4 + t587;
							let t589 = words2(t588);
							stj_u32(t502, t585, |j| (x1 as *mut u8).add(t589[j] as usize * 1));
							let t590 = t502 & live;
							let t591 = x67;
							x67 = x67.wrapping_add(1u32);
						}
						let t592 = splat(7u32);
						let t593 = x21 + t592;
						let t594 = t52 * t593;
						let t595 = x4 + t594;
						let t596 = words2(t595);
						stj_u32(t382, x66, |j| (x1 as *mut u8).add(t596[j] as usize * 1));
						let t597 = t52 * x41;
						let t598 = t56 + t597;
						let t599 = x21 + t598;
						x21 = bsl_r(t382, t599, x21);
						let t600 = ne64(x39, x9);
						let t601 = t382 & t600;
						{
							let t602 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = bsl_r(t601, t602, x24);
						}
					}
				}
				let t603 = t213 & live;
				let t604 = x35;
				x35 = x35.wrapping_add(1u32);
				t213 = t213 & live;
			}
			if any(&live) {
				let t605 = live & x19;
				if any(&t605) {
					let t606 = t52 * x21;
					let t607 = x4 + t606;
					let t608 = words2(t607);
					stj_u32(t605, t56, |j| (x1 as *mut u8).add(t608[j] as usize * 1));
					let t609: R<2> = lo(x7);
					let t610 = x21 + t9;
					let t611 = t52 * t610;
					let t612 = x4 + t611;
					let t613 = words2(t612);
					stj_u32(t605, t609, |j| (x1 as *mut u8).add(t613[j] as usize * 1));
					let t614 = x21 + t10;
					let t615 = t52 * t614;
					let t616 = x4 + t615;
					let t617 = words2(t616);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t617[j] as usize * 1));
					let t618 = splat(3u32);
					let t619 = x21 + t618;
					let t620 = t52 * t619;
					let t621 = x4 + t620;
					let t622 = splat(255u32);
					let t623 = words2(t621);
					stj_u32(t605, t622, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
					let t624 = x21 + t52;
					let t625 = t52 * t624;
					let t626 = x4 + t625;
					let t627 = words2(t626);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t627[j] as usize * 1));
					let t628 = splat(5u32);
					let t629 = x21 + t628;
					let t630 = t52 * t629;
					let t631 = x4 + t630;
					let t632 = words2(t631);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t632[j] as usize * 1));
					let t633 = splat(6u32);
					let t634 = x21 + t633;
					let t635 = t52 * t634;
					let t636 = x4 + t635;
					let t637 = words2(t636);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t637[j] as usize * 1));
					let t638 = splat(7u32);
					let t639 = x21 + t638;
					let t640 = t52 * t639;
					let t641 = x4 + t640;
					let t642 = words2(t641);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t642[j] as usize * 1));
					let t643 = x4 + t82;
					let t644 = words2(t643);
					stj_u32(t605, x22, |j| (x1 as *mut u8).add(t644[j] as usize * 1));
					res = bsl_r(t605, t8, res);
					live = live & !t605;
				}
				if any(&live) {
					let t645 = t52 * x21;
					let t646 = x4 + t645;
					let t647 = splat(6u32);
					let t648 = words2(t646);
					stj_u32(live, t647, |j| (x1 as *mut u8).add(t648[j] as usize * 1));
					let t649: R<2> = lo(x7);
					let t650 = x21 + t9;
					let t651 = t52 * t650;
					let t652 = x4 + t651;
					let t653 = words2(t652);
					stj_u32(live, t649, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654 = x21 + t10;
					let t655 = t52 * t654;
					let t656 = x4 + t655;
					let t657 = words2(t656);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t657[j] as usize * 1));
					let t658 = splat(3u32);
					let t659 = x21 + t658;
					let t660 = t52 * t659;
					let t661 = x4 + t660;
					let t662 = splat(255u32);
					let t663 = words2(t661);
					stj_u32(live, t662, |j| (x1 as *mut u8).add(t663[j] as usize * 1));
					let t664 = x21 + t52;
					let t665 = t52 * t664;
					let t666 = x4 + t665;
					let t667 = words2(t666);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t667[j] as usize * 1));
					let t668 = splat(5u32);
					let t669 = x21 + t668;
					let t670 = t52 * t669;
					let t671 = x4 + t670;
					let t672 = words2(t671);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t672[j] as usize * 1));
					let t673 = x21 + t647;
					let t674 = t52 * t673;
					let t675 = x4 + t674;
					let t676 = words2(t675);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t676[j] as usize * 1));
					x74 = t8;
					x75 = 0u32;
					let mut t677 = live;
					loop {
						let t678 = splat(x75);
						let t679 = clt_r(t678, x20);
						t677 = t677 & t679;
						if !any(&t677) { break; }
						let t680 = splat64(((-1i32) as i64) as u64);
						let t681 = splat64(((-1i32) as i64) as u64);
						let t682 = splat(x75);
						x76 = i49fdd61e589a0cc7(l, lid0, t677, x0, x5, x6, t680, t681, t682);
						let t683 = ceq_r(x76, t1);
						let t684 = t677 & t683;
						{
							res = bsl_r(t684, t56, res);
							live = live & !t684;
						}
						let t685 = t677 & live;
						if any(&t685) {
							let t686 = cat_w(lo(x76), Z2);
							x78 = if44a73ca49bbc741(l, lid0, t685, x0, x5, t686, &mut x77);
							x79 = t8;
							let t687 = x21 + t56;
							let t688 = splat(4u32.wrapping_mul(x75));
							x80 = t687 + t688;
							let t689 = ceq_r(x78, t9);
							let t690 = t685 & t689;
							if any(&t690) {
								let t691: R<2>;
								let t692 = bits(&t690);
								if t692.count_ones() <= 2 {
									let t693 = words2(x4);
									let t694 = words2(x21);
									let t695 = words4(x77);
									let mut t696 = [0u32; 8];
									let mut t697 = t692;
									while t697 != 0 {
										let j = t697.trailing_zeros() as usize;
										t697 &= t697 - 1;
										let t698 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t693[j], t694[j], ((t695[8 + j] as u64) << 32 | t695[j] as u64) as i64);
										t696[j] = t698;
									}
									t691 = regs2(t696);
								} else {
									t691 = i54bcb1da4862f156(l, lid0, t690, x1, x4, x21, x77);
								}
								x81 = t691;
								let t699 = ceq_r(x81, t1);
								let t700 = t690 & t699;
								{
									res = bsl_r(t700, t647, res);
									live = live & !t700;
								}
								let t701 = t690 & live;
								if any(&t701) {
									x78 = bsl_r(t701, t10, x78);
									let t702 = x81 + t9;
									let t703 = t52 * t702;
									let t704 = x4 + t703;
									let t705 = ix_on(t701, t704);
									let t706 = ld_u32(x1 as *const u8, t705, 1);
									x79 = bsl_r(t701, t706, x79);
								}
							}
							let t707 = t685 & !t689;
							if any(&t707) {
								let t708 = ceq_r(x78, t647);
								let t709 = t707 & t708;
								{
									res = bsl_r(t709, t647, res);
									live = live & !t709;
								}
								let t710 = t707 & !t708;
								if any(&t710) {
									let t711 = ceq_r(x78, t8);
									let t712 = t710 & t711;
									{
										res = bsl_r(t712, t56, res);
										live = live & !t712;
									}
								}
							}
							let t713 = t685 & live;
							if any(&t713) {
								let t714 = splat(1u32.wrapping_shl(x75 as u32));
								let t715 = x74 | t714;
								x74 = bsl_r(t713, t715, x74);
								let t716 = t52 * x80;
								let t717 = x4 + t716;
								let t718 = words2(t717);
								stj_u32(t713, x78, |j| (x1 as *mut u8).add(t718[j] as usize * 1));
								let t719 = x80 + t9;
								let t720 = t52 * t719;
								let t721 = x4 + t720;
								let t722 = words2(t721);
								stj_u32(t713, x79, |j| (x1 as *mut u8).add(t722[j] as usize * 1));
								let t723: R<2> = lo(x77);
								let t724 = x80 + t10;
								let t725 = t52 * t724;
								let t726 = x4 + t725;
								let t727 = words2(t726);
								stj_u32(t713, t723, |j| (x1 as *mut u8).add(t727[j] as usize * 1));
								let t728 = shr64(x77, 32u64 as u32);
								let t729: R<2> = lo(t728);
								let t730 = x80 + t658;
								let t731 = t52 * t730;
								let t732 = x4 + t731;
								let t733 = words2(t732);
								stj_u32(t713, t729, |j| (x1 as *mut u8).add(t733[j] as usize * 1));
							}
						}
						let t734 = t677 & live;
						let t735 = x75;
						x75 = x75.wrapping_add(1u32);
						t677 = t677 & live;
					}
					if any(&live) {
						let t736 = splat(7u32);
						let t737 = x21 + t736;
						let t738 = t52 * t737;
						let t739 = x4 + t738;
						let t740 = words2(t739);
						stj_u32(live, x74, |j| (x1 as *mut u8).add(t740[j] as usize * 1));
						let t741 = x4 + t82;
						let t742 = words2(t741);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t742[j] as usize * 1));
						res = bsl_r(live, t8, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `merge_rowsout_items_n`.
pub(super) unsafe fn i085e2cdc78c82cd1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t13 = i86be5c68b4e5ff9a(l, lid0, live, t12);
		t4 = i77d0fa05e70b412e(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `wave_retract_write_inner`.
pub(super) unsafe fn i08a8037e0173ecd4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<4>; 16] = [Z4; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22] = [Z2; 8];
	let [mut x23, mut x26] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i0e289582c36cbcee(l, lid0, live, x11, x12, x10, x13, x14);
		let t11: R<2>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(4 * r))));
		} else {
			let mut t13 = Z2;
			if ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x12 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		x16 = t11;
		let t18 = splat(4294967295u32);
		let t19 = ceq_r(x15, t18);
		let t20 = splat(268435455u32);
		let t21 = ceq_r(x16, t20);
		let t22 = t19 | t21;
		let t23 = live & t22;
		{
			live = live & !t23;
		}
		if any(&live) {
			let t24: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t25 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t24 = R(core::array::from_fn(|r| vld1q_u32((t25 as *const u32).add(4 * r))));
			} else {
				let mut t26 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t27 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t28 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t26 = ldj_u32(|j| t27.add(j * t28) as *const u8);
				} else {
					let t29: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t30 = ix_on(live, t29);
					t26 = ld_u32(x12 as *const u8, t30, 1);
				}
				t24 = t26;
			}
			x17 = t24;
			let t31: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t32 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t31 = R(core::array::from_fn(|r| vld1q_u32((t32 as *const u32).add(4 * r))));
			} else {
				let mut t33 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t34 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t35 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t33 = ldj_u32(|j| t34.add(j * t35) as *const u8);
				} else {
					let t36: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t37 = ix_on(live, t36);
					t33 = ld_u32(x12 as *const u8, t37, 1);
				}
				t31 = t33;
			}
			x18 = t31;
			let t38 = splat64(x11 as usize as u64);
			x19 = iac98e9ce7091c25a(l, lid0, live, t38, x18, 2u32);
			let t39: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t40 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t39 = R(core::array::from_fn(|r| vld1q_u32((t40 as *const u32).add(4 * r))));
			} else {
				let mut t41 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t42 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t43 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t41 = ldj_u32(|j| t42.add(j * t43) as *const u8);
				} else {
					let t44: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t45 = ix_on(live, t44);
					t41 = ld_u32(x12 as *const u8, t45, 1);
				}
				t39 = t41;
			}
			x20 = t39;
			let t46 = splat64(x11 as usize as u64);
			x21 = iac98e9ce7091c25a(l, lid0, live, t46, x18, 1u32);
			let t47 = splat(6u32);
			let t48 = ceq_r(x17, t47);
			let mut t49 = Z2;
			let t50 = live & t48;
			let t51 = live & !t48;
			{
				let t52 = splat(1i32 as u32);
				t49 = bsl_r(t50, t52, t49);
			}
			{
				let t53 = splat((-1i32) as u32);
				t49 = bsl_r(t51, t53, t49);
			}
			x22 = t49;
			let t54 = splat(2u32);
			let t55 = t54 + x15;
			let t56 = ix_on(live, t55);
			let t57 = arg1 as *const u32;
			let mut t58 = Z2;
			let t59 = words2(t56);
			t58 = ldj_u32(|j| t57.add(t59[j] as usize) as *const u8);
			let t60 = splat64(arg0 as usize as u64);
			x23 = i09ae6b003498f218(l, lid0, live, t60, t58);
			let t61 = addrs_w(x23, live);
			x25 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = splat(x25);
				let t64 = clt_r(t63, x21);
				t62 = t62 & t64;
				if !any(&t62) { break; }
				let t65 = splat64(arg0 as usize as u64);
				let t66 = splat(x25);
				x26 = ia4c7ba2e38eb0621(l, lid0, t62, t65, x19, x20, t66);
				let t67 = splat(x25.wrapping_add(1u32));
				let t68 = clt_r(t67, x21);
				let t69 = t62 & t68;
				{
					let t70 = (x25 as u64).wrapping_mul(8u64) as usize / 8;
					x24[t70] = bsl_w(t69, x26, x24[t70]);
				}
				let t71 = splat(0i32 as u32);
				let t72: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t71[r]))));
				let t73 = splat(x25.wrapping_add(1u32));
				let t74 = ceq_r(t73, x21);
				let t75 = t72 & t74;
				let t76 = t62 & t75;
				if any(&t76) {
					let t77: R<2>;
					if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t76) {
						let t78 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
						t77 = R(core::array::from_fn(|r| vld1q_u32((t78 as *const u32).add(4 * r))));
					} else {
						let mut t79 = Z2;
						if ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t76) {
							let t80 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
							let t81 = (8u32.wrapping_mul(4u32) as usize) * 1;
							t79 = ldj_u32(|j| t80.add(j * t81) as *const u8);
						} else {
							let t82: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
							let t83 = ix_on(t76, t82);
							t79 = ld_u32(x12 as *const u8, t83, 1);
						}
						t77 = t79;
					}
					let t84 = t18 - t77;
					let t85 = cat_w(lo(t84), Z2);
					x26 = bsl_w(t76, t85, x26);
				}
				let t86 = bits(&t62);
				if t86.count_ones() <= 2 {
					let t87 = words4(x23);
					let t88 = words2(x16);
					let t89 = words4(x26);
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], x25, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as i64);
					}
				} else {
					let t91 = splat(x25);
					i7c9459bd73b0d288(l, lid0, t62, x23, x16, t91, x26);
				}
				let t92 = t62 & live;
				let t93 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			ibb48788fdacf9211(l, lid0, live, x23, x16, x22);
			if ((x14) != (4u32)) {
				return;
			}
			let t94 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t95 = i3155d5f1660c1e67(l, lid0, live, arg1, x12, t94, 2u32, x13, x14);
			let t96 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t97 = splat(1u32);
			let t98 = x21 - t97;
			let t99: R<2> = R(core::array::from_fn(|r| vshlq_u32(x15[r], vdupq_n_s32((28u32 & 31) as i32))));
			let t100 = x16 + t97;
			let t101 = t99 | t100;
			let t102 = splat64(t96 as usize as u64);
			let t103 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t104 = t95.as_ptr();
			i0f075ea9bdd6f45b(l, lid0, live, arg0, x11, t104, t102, x15, &mut x24, t98, t103, t101);
			let t105 = splat(0i32 as u32);
			let t106: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t105[r]))));
			let mut t107 = Z2;
			let t108 = live & t106;
			let t109 = live & !t106;
			{
				let t110 = splat(3u32);
				t107 = bsl_r(t108, t110, t107);
			}
			{
				let t111 = splat(4u32);
				t107 = bsl_r(t109, t111, t107);
			}
			let t112: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t113 = words2(t112);
			stj_u32(live, t107, |j| (x12 as *mut u8).add(t113[j] as usize * 1));
			let t114: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t105[r]))));
			let t115 = live & t114;
			{
				let t116: R<4>;
				let t117 = bits(&t115);
				if t117.count_ones() <= 2 {
					let mut t118 = [0u32; 16];
					let mut t119 = t117;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t121: u64 = t120 as usize as u64;
						t118[j] = t121 as u32;
						t118[8 + j] = (t121 >> 32) as u32;
					}
					t116 = regs4(t118);
				} else {
					let t122 = if760e5411abc21d8(l, lid0, t115, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t116 = splat64(t122 as usize as u64);
				}
				let t123 = splat((x12.wrapping_add(360usize) as *const u32).read_unaligned());
				i2889758599c467db(l, lid0, t115, t116, t123, x15, x23, x16);
			}
		}
	}
}

/// `ch_loc_src`.
#[inline]
pub(super) unsafe fn i08a8dcbf66ebc119(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t1 = splat(255u32);
	res = t0 & t1;
	return res;
}

/// `wv_head_col`.
pub(super) unsafe fn i08e2a46ea50e64a7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: u32) -> R<4> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = i5ea6efd146c1e7fe(l, lid0, live, x1, t4);
	let t6 = cne_r(t5, t1);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = i6710d8142efa820f(l, lid0, t7, arg0, x1, x4, x6, x7, x5);
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words2(x8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i810d499c41928af9(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat(x9);
			t9 = ia1359a0fdae0f49b(l, lid0, t7, x8, t15);
		}
		let t16 = i09b3db70ce41f8f1(l, lid0, t7, t8.as_ptr() as *const u8, 0u32, t9);
		res = bsl_w(t7, t16, res);
		live = live & !t7;
	}
	if any(&live) {
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words2(x7);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i3440cf059c1b5924(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = iddf31b00df11b380(l, lid0, live, arg0, x2, x10, x3);
		let t27: R<4>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x10);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t27 = regs4(t30);
		} else {
			t27 = i0f38248479890c42(l, lid0, live, x2, x10);
		}
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x8);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = regs2(t37);
		} else {
			let t40 = splat(x9);
			t34 = ia1359a0fdae0f49b(l, lid0, live, x8, t40);
		}
		let t41: R<4>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words4(t27);
			let t44 = words2(x7);
			let t45 = words2(t34);
			let mut t46 = [0u32; 16];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
				let t49 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x1, t48, ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t49[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t49[2]);
			}
			t41 = regs4(t46);
		} else {
			let t50 = iota(0u32);
			let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t50[r], vdupq_n_u32(168))));
			let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t50[r], vdupq_n_u32(168))));
			let t53 = cat_w(lo(t51), lo(t52));
			let t54 = splat64((t26.as_ptr() as *const u8) as usize as u64) + t53;
			let t55 = cat_w(lo(t54), hi(t54));
			t41 = i93e420f144ec6cbe(l, lid0, live, x1, t55, t27, x6, x7, t34);
		}
		res = bsl_w(live, t41, res);
		live = live & !live;
	}
	res
}

/// `n_out`.
#[inline]
pub(super) unsafe fn i09079509f58307b1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}


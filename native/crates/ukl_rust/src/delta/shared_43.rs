//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_ixopen`.
pub(super) unsafe fn iedc95c3f66dd6381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, arg5: *const u8) {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(220usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(228usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x10, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 8];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i7742afe5b101574c(l, lid0, splat(u32::MAX), x0, x1, x3);
				t5[j] = t7;
			}
			t3 = regs2(t5);
		} else {
			let t8 = i7742afe5b101574c(l, lid0, t0, x0, x1, x3);
			t3 = splat(t8);
		}
		x4 = t3;
		x5 = (x1.wrapping_add(16usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t9 = Z2;
		let t10 = x4 + t9;
		let t11 = splat(x5);
		let t12 = words2(t10);
		stj_u32(t0, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		x6 = 0u32;
		loop {
			if !(x6 < x5) { break; }
			let t13 = splat(((x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16) as u32);
			let t14 = words2(x4);
			stj_u16(t0, t13, |j| (x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u8).add(t14[j] as usize * 1));
			let t15 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if ((x3) >= (a1)) {
			x7 = (x1.wrapping_add(36usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t16: u32;
			if ((((x7) & (2u32))) != (0u32)) {
				t16 = a2.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			} else {
				t16 = 0u32;
			}
			x8 = t16;
			let t17: u32;
			if ((((x7) & (4u32))) != (0u32)) {
				t17 = a2;
			} else {
				t17 = 0u32;
			}
			x9 = t17;
			x10 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 4u32.wrapping_mul(a2), 8u32);
			x11 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 8u32.wrapping_mul(x8), 8u32);
			x12 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, x9, 8u32);
			let t18 = splat(4294967295u32);
			let t19 = ceq_r(x10, t18);
			let t20 = ceq_r(x11, t18);
			let t21 = t19 | t20;
			let t22 = ceq_r(x12, t18);
			let t23 = t21 | t22;
			let t24 = t0 & t23;
			{
				live = live & !t24;
			}
			let t25: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
			if any(&t25) {
				let t26 = splat(4u32);
				let t27 = x4 + t26;
				let t28 = splat(2u32);
				let t29 = words2(t27);
				stj_u32(t25, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
				let t30 = splat(40u32);
				let t31 = x4 + t30;
				let t32 = bits(&t25);
				if t32.count_ones() <= 2 {
					let t33 = words2(t31);
					let t34 = words2(x10);
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], a2, 4u32);
					}
				} else {
					let t36 = splat(a2);
					i56bee6919b727b41(l, lid0, t25, x0, t31, x10, t36, 4u32);
				}
				let t37 = splat(56u32);
				let t38 = x4 + t37;
				let t39 = bits(&t25);
				if t39.count_ones() <= 2 {
					let t40 = words2(t38);
					let t41 = words2(x11);
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t40[j], t41[j], x8, 8u32);
					}
				} else {
					let t43 = splat(x8);
					i56bee6919b727b41(l, lid0, t25, x0, t38, x11, t43, 8u32);
				}
				let t44 = splat(72u32);
				let t45 = x4 + t44;
				let t46 = bits(&t25);
				if t46.count_ones() <= 2 {
					let t47 = words2(t45);
					let t48 = words2(x12);
					let mut t49 = t46;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t47[j], t48[j], x9, 1u32);
					}
				} else {
					let t50 = splat(x9);
					i56bee6919b727b41(l, lid0, t25, x0, t45, x12, t50, 1u32);
				}
				t2 = t2 | t25;
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t51) {
			let mut t52: bool = x5 == 1u32;
			if t52 {
				t52 = (x0.wrapping_add((a3.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t53: bool = t52;
			if t53 {
				t53 = ((x0.wrapping_add((a3 as u64) as usize).wrapping_add(16usize) as *const u16).read_unaligned() as u32) == (x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			}
			if t53 {
				let t54 = splat(4u32);
				let t55 = x4 + t54;
				let t56 = splat(1u32);
				let t57 = words2(t55);
				stj_u32(t51, t56, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
				t2 = t2 | t51;
			}
			let t58: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
			if any(&t58) {
				x13 = i8eac44cf4742a1ab(l, lid0, t51, arg5, 1u32, 4u32.wrapping_mul(a4.wrapping_add(1u32)), 8u32);
				let t59: u32;
				if ((a2) > (1u32)) {
					t59 = a2;
				} else {
					t59 = 1u32;
				}
				x14 = i8eac44cf4742a1ab(l, lid0, t51, arg5, 1u32, 8u32.wrapping_mul(t59), 8u32);
				let t60 = splat(4294967295u32);
				let t61 = ceq_r(x13, t60);
				let t62 = ceq_r(x14, t60);
				let t63 = t61 | t62;
				let t64 = t51 & t63;
				{
					live = live & !t64;
				}
				let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
				if any(&t65) {
					let t66 = splat(24u32);
					let t67 = x4 + t66;
					let t68 = splat64(a4.wrapping_sub(1u32) as u64);
					let t69 = words2(t67);
					stj_u64(t65, t68, |j| (x0 as *mut u8).add(t69[j] as usize * 1));
					let t70 = splat(32u32);
					let t71 = x4 + t70;
					let t72 = bits(&t65);
					if t72.count_ones() <= 2 {
						let t73 = words2(t71);
						let t74 = words2(x13);
						let mut t75 = t72;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t73[j], t74[j], a4.wrapping_add(1u32), 4u32);
						}
					} else {
						let t76 = splat(a4.wrapping_add(1u32));
						i56bee6919b727b41(l, lid0, t65, x0, t71, x13, t76, 4u32);
					}
					let t77 = splat(40u32);
					let t78 = x4 + t77;
					let t79 = bits(&t65);
					if t79.count_ones() <= 2 {
						let t80 = words2(t78);
						let t81 = words2(x14);
						let mut t82 = t79;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t80[j], t81[j], a2, 4u32);
						}
					} else {
						let t83 = splat(a2);
						i56bee6919b727b41(l, lid0, t65, x0, t78, x14, t83, 4u32);
					}
					let t84 = splat(48u32);
					let t85 = x4 + t84;
					let t86 = splat(4u32.wrapping_mul(a2));
					let t87 = x14 + t86;
					let t88 = bits(&t65);
					if t88.count_ones() <= 2 {
						let t89 = words2(t85);
						let t90 = words2(t87);
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t89[j], t90[j], a2, 4u32);
						}
					} else {
						let t92 = splat(a2);
						i56bee6919b727b41(l, lid0, t65, x0, t85, t87, t92, 4u32);
					}
				}
			}
		}
		let t93 = t0 & live;
		let t94 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `wv_proposed`.
pub(super) unsafe fn iede69317d1a9cebb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 112);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 112);
	x6 = i781c451ddbdf025e(l, lid0, live, t7, x2);
	let t8 = Z2;
	x7 = t8;
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 112);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 112);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 112);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t15, 112);
	let t17 = ix_on(live, t0);
	let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 112);
	let t19 = ix_on(live, t0);
	let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 112);
	let t21 = ic0feac778f5355a9(l, lid0, live, t20, x1);
	let t22 = splat(4294967295u32);
	let t23 = ifef9623367d65c30(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
	let t24 = ix_on(live, t0);
	let t25 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 112);
	let t26 = ix_on(live, t0);
	let t27 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t26, 112);
	let t28 = ix_on(live, t0);
	let t29 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t28, 112);
	let t30 = splat(2u32);
	let t31 = i3440cf059c1b5924(l, lid0, live, t27, t29, t30);
	let t32: R<2> = lo(t31);
	let t33 = t25 + cat_w(t32, Z2);
	let t34 = lda_u32(t33, live);
	x9 = i2decb9f555bd8b30(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
	let t35 = ceq_r(x9, t22);
	let t36 = live & t35;
	{
		res = bsl_r(t36, t8, res);
		live = live & !t36;
	}
	if any(&live) {
		let t37 = splat(4u32);
		x10 = ceq_r(x6, t37);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 112);
		let t40: R<2>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let t42 = words4(t39);
			let t43 = words2(x5);
			let mut t44 = [0u32; 8];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = regs2(t44);
		} else {
			t40 = iac98e9ce7091c25a(l, lid0, live, t39, x5, 2u32);
		}
		x11 = t40;
		let t47 = ceq_r(x11, t22);
		let t48 = x10 & t47;
		let t49 = live & t48;
		{
			res = bsl_r(t49, t8, res);
			live = live & !t49;
		}
		if any(&live) {
			let mut t50 = Z2;
			let t51 = live & x10;
			let t52 = live & !x10;
			if any(&t51) {
				let t53 = ix_on(t51, t0);
				let t54 = ld_u64(x0b as *const u8, t53, 112);
				let t55: R<2>;
				let t56 = bits(&t51);
				if t56.count_ones() <= 2 {
					let t57 = words4(t54);
					let t58 = words2(x11);
					let mut t59 = [0u32; 8];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = regs2(t59);
				} else {
					t55 = icc4964c5f18c2c5d(l, lid0, t51, t54, x11);
				}
				t50 = bsl_r(t51, t55, t50);
			}
			{
				t50 = bsl_r(t52, t8, t50);
			}
			x12 = t50;
			let t62 = i088decedad931e94(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			x14 = ifa0fd9df13f4070d(l, lid0, live, t62.as_ptr() as *const u8, 0u32);
			let mut t63 = live;
			loop {
				let t64 = cne_r(x14, t22);
				t63 = t63 & t64;
				if !any(&t63) { break; }
				let mut t65 = Z2;
				let t66 = t63 & x10;
				let mut t67: R<2> = x10;
				if any(&t66) {
					let t68 = cge_r(x14, x12);
					let t69 = t66 & !t68;
					let mut t70: R<2> = t68;
					if any(&t69) {
						let t71 = ix_on(t69, t0);
						let t72 = ld_u64(x0b as *const u8, t71, 112);
						let t73 = ifb4fe82a4a368ba3(l, lid0, t69, t72, x11, x14);
						let t74 = !t73;
						t70 = bsl_r(t69, t74, t70);
					}
					t67 = bsl_r(t66, t70, t67);
				}
				let t75 = t63 & t67;
				if any(&t75) {
					t65 = t65 | t75;
				}
				let t76: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t63[r], live[r]), t65[r])));
				if any(&t76) {
					let t77 = i110719480b383b2f(l, lid0, t76, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t78 = !t77;
					let t79 = t76 & t78;
					if any(&t79) {
						t65 = t65 | t79;
					}
					let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t76[r], live[r]), t65[r])));
					if any(&t80) {
						let t81 = ix_on(t80, t0);
						let t82 = ld_u64(x0b as *const u8, t81, 112);
						let t83 = ix_on(t80, t0);
						let t84 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t83, 112);
						let t85 = ix_on(t80, t0);
						let t86 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t85, 112);
						let t87 = ix_on(t80, t0);
						let t88 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t87, 112);
						let t89 = ix_on(t80, t0);
						let t90 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t89, 112);
						let t91 = ix_on(t80, t0);
						let t92 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t91, 112);
						let t93: R<2>;
						let t94 = bits(&t80);
						if t94.count_ones() <= 2 {
							let t95 = words4(t92);
							let t96 = words2(x1);
							let mut t97 = [0u32; 8];
							let mut t98 = t94;
							while t98 != 0 {
								let j = t98.trailing_zeros() as usize;
								t98 &= t98 - 1;
								let t99 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t95[8 + j] as u64) << 32 | t95[j] as u64) as usize as *const u8, t96[j]);
								t97[j] = t99;
							}
							t93 = regs2(t97);
						} else {
							t93 = ic0feac778f5355a9(l, lid0, t80, t92, x1);
						}
						let t100 = ifef9623367d65c30(l, lid0, t80, t82, t84, t86, t88, t90, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t93);
						let t101 = x4 + x7;
						let t102 = iaebfd9c87c3aa4de(l, lid0, t80, t100.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t101);
						let t103 = x7 + t102;
						x7 = bsl_r(t80, t103, x7);
					}
				}
				let t104 = t63 & live;
				let t105 = ifa0fd9df13f4070d(l, lid0, t104, t62.as_ptr() as *const u8, 0u32);
				x14 = bsl_r(t104, t105, x14);
			}
			res = bsl_r(live, x7, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_of_stratum`.
pub(super) unsafe fn iedf2c6513a059b9b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0 = splat(if x3 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((x3) == (4294967295u32))) {
		let t1 = splat64(x0 as usize as u64);
		let t2 = i3235ebf0dfd9f4aa(l, lid0, live, t1, x2);
		let t3 = splat(12u32);
		let t4 = t2 + t3;
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0 as *const u8, t5, 1);
		let t7 = splat(x3);
		t0 = ceq_r(t6, t7);
	}
	res = t0;
	return res;
}

/// `enc_stats`.
pub(super) unsafe fn iedf2deec86078285(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u64(x0 as *const u8, t0, 1);
	let t2 = words4(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	let t4 = splat(8u32);
	let t5 = x1 + t4;
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0 as *const u8, t6, 1);
	let t8 = words4(t7);
	let t9 = bits(&live);
	if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
	let t10 = splat(16u32);
	let t11 = x1 + t10;
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0 as *const u8, t12, 1);
	let t14 = words4(t13);
	let t15 = bits(&live);
	if t15 != 0 { let j = 31 - t15.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((t14[8 + j] as u64) << 32 | t14[j] as u64); }
	let t16 = splat(24u32);
	let t17 = x1 + t16;
	let t18 = ix_on(live, t17);
	let t19 = ld_u64(x0 as *const u8, t18, 1);
	let t20 = words4(t19);
	let t21 = bits(&live);
	if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64); }
	let t22 = splat(32u32);
	let t23 = x1 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x0 as *const u8, t24, 1);
	let t26 = words4(t25);
	let t27 = bits(&live);
	if t27 != 0 { let j = 31 - t27.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((t26[8 + j] as u64) << 32 | t26[j] as u64); }
	let t28 = splat(40u32);
	let t29 = x1 + t28;
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	let t32 = words4(t31);
	let t33 = bits(&live);
	if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64); }
	let t34 = splat(48u32);
	let t35 = x1 + t34;
	let t36 = ix_on(live, t35);
	let t37 = ld_u64(x0 as *const u8, t36, 1);
	let t38 = words4(t37);
	let t39 = bits(&live);
	if t39 != 0 { let j = 31 - t39.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((t38[8 + j] as u64) << 32 | t38[j] as u64); }
	let t40 = splat(56u32);
	let t41 = x1 + t40;
	let t42 = ix_on(live, t41);
	let t43 = ld_u32(x0 as *const u8, t42, 1);
	let t44 = bits(&live);
	if t44 != 0 {
	    let j = 31 - t44.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(words2(t43)[j]);
	}
	let t45 = splat(60u32);
	let t46 = x1 + t45;
	let t47 = ix_on(live, t46);
	let t48 = ld_u32(x0 as *const u8, t47, 1);
	let t49 = bits(&live);
	if t49 != 0 {
	    let j = 31 - t49.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(words2(t48)[j]);
	}
	let t50 = splat(64u32);
	let t51 = x1 + t50;
	let t52 = ix_on(live, t51);
	let t53 = ld_u64(x0 as *const u8, t52, 1);
	let t54 = words4(t53);
	let t55 = bits(&live);
	if t55 != 0 { let j = 31 - t55.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64); }
	let t56 = splat(72u32);
	let t57 = x1 + t56;
	let t58 = ix_on(live, t57);
	let t59 = ld_u64(x0 as *const u8, t58, 1);
	let t60 = words4(t59);
	let t61 = bits(&live);
	if t61 != 0 { let j = 31 - t61.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64); }
	let t62 = splat(80u32);
	let t63 = x1 + t62;
	let t64 = ix_on(live, t63);
	let t65 = ld_u64(x0 as *const u8, t64, 1);
	let t66 = words4(t65);
	let t67 = bits(&live);
	if t67 != 0 { let j = 31 - t67.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `sk_count`.
pub(super) unsafe fn iee4d143567b94949(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ice2ec0769c6f4f4a(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z2;
	let t3 = words2(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i9d70ab63abee4082(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6 = t4 * t5;
	let t7 = t2 + t6;
	let t8 = words2(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `consolidate_enc_items_n`.
pub(super) unsafe fn iee4efeacb91cc54e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn iee58707c3c356a0e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 1u64.wrapping_shl((x1.wrapping_add(x0.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64) as u32);
	return res;
}

/// `wv_px_code`.
pub(super) unsafe fn iee72b981b358870e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ifc2dc792248371e5(l, lid0, live, x0, x3);
	x5 = ice037572c33bfb1c(l, lid0, live, x0, t0, x4);
	x6 = if0a5a4c89b79c623(l, lid0, live, x0, x5);
	let t1 = i3abc32d4dd4c7f9e(l, lid0, live, x6);
	let mut t2: bool = t1;
	if !t2 {
		let t3 = ifb066e14d7cc12e7(l, lid0, live, x0, x5);
		t2 = t3 != 255u32;
	}
	let mut t4: bool = t2;
	if !t4 {
		t4 = x6 == 7u32;
	}
	let mut t5: bool = t4;
	if !t5 {
		t5 = x6 == 5u32;
	}
	let mut t6: bool = t5;
	if !t6 {
		let t7 = i0f1bf1c1546fc93c(l, lid0, live, x0, x5);
		t6 = t7 == 2u32;
	}
	if t6 {
		res = Z2;
		return res;
	}
	let t8 = i363b06b5ed58c25c(l, lid0, live, x0, x5);
	x7 = i2b9699e1792e407b(l, lid0, live, x1, t8);
	let t9 = splat(4294967295u32);
	let t10 = ceq_r(x7, t9);
	let t11 = live & t10;
	{
		let t12 = Z2;
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = words2(x7);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t15[j], 4u32);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat64(x1 as usize as u64);
			t13 = iac98e9ce7091c25a(l, lid0, live, t19, x7, 4u32);
		}
		x8 = t13;
		let t20 = ceq_r(x8, t9);
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
		let t22 = splat(x2);
		let t23 = cne_r(t21, t22);
		let t24 = t20 | t23;
		let t25 = live & !t24;
		let mut t26: R<2> = t24;
		if any(&t25) {
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let t29 = words2(x8);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x1, t29[j]);
					t30[j] = if t32 { u32::MAX } else { 0 };
				}
				t27 = regs2(t30);
			} else {
				let t33 = splat64(x1 as usize as u64);
				t27 = i8012ae76150c141c(l, lid0, t25, t33, x8);
			}
			let t34 = !t27;
			t26 = bsl_r(t25, t34, t26);
		}
		let t35 = live & t26;
		{
			let t36 = Z2;
			res = bsl_r(t35, t36, res);
			live = live & !t35;
		}
		if any(&live) {
			let t37: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
			let t38: R<2>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 8];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), x0, x5);
					t40[j] = vgetq_lane_u32::<0>(t42[0]);
				}
				t38 = regs2(t40);
			} else {
				t38 = i5c98f649f3f9f57b(l, lid0, live, x0, x5);
			}
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t44 = t37 | t43;
			let t45 = splat(1u32);
			let t46 = t44 + t45;
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_parent`.
pub(super) unsafe fn iee7b516e4ee9501a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = ib8e24ae35c41914d(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	{
		t2 = bsl_r(t4, x2, t2);
	}
	res = t2;
	return res;
}

/// `sk_group_emit`.
pub(super) unsafe fn iee8fcca0b7354292(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z2; 10];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z2;
	let t3 = ceq_r(t1, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[r])));
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<2>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 8];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = regs2(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12 = clt_r(t10, t11);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14 = vmovl_u8(vld1_u8(t13.add(0)));
			let t15: R<2> = R([vmovl_u16(vget_low_u16(t14)), vmovl_u16(vget_high_u16(t14))]);
			let t16 = splat(x2);
			let t17 = t16 + x7;
			let t18 = t17 + t10;
			let t19 = words2(t18);
			stjf_u8(t15, |j| (x1 as *mut u8).add(t19[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t20 = live;
		loop {
			let t21 = iota(x8);
			let t22 = splat(256u32);
			let t23 = clt_r(t21, t22);
			t20 = t20 & t23;
			if !any(&t20) { break; }
			let t24 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t25: R<2>;
			if all(&t20) {
				let t26 = vmovl_u8(vld1_u8(t24.add(0)));
				t25 = R([vmovl_u16(vget_low_u16(t26)), vmovl_u16(vget_high_u16(t26))]);
			} else {
				let t27 = ix_on(t20, t21);
				t25 = ld_u8(x0.wrapping_add(80usize) as *const u8, t27, 1);
			}
			let t28 = splat(x2);
			let t29 = t28 + x7;
			let t30 = t29 + t21;
			let t31 = words2(t30);
			stj_u8(t20, t25, |j| (x1 as *mut u8).add(t31[j] as usize * 1));
			let t32 = t20 & live;
			x8 = x8.wrapping_add(x4);
		}
	}
	let t33 = splat(256u32);
	x7 = x7 + t33;
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t34 = iota(x10);
		let t35 = clt_r(t34, t33);
		let mut t36 = Z4;
		let t37 = !t35;
		if any(&t35) {
			let mut t38: R<2>;
			if all(&t35) {
				let t39 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t38 = R([vld1q_u32(t39.add(0)), vld1q_u32(t39.add(4))]);
			} else {
				let t40 = ix_on(t35, t34);
				let t41 = x0.wrapping_add(336usize) as *const u32;
				let mut t42 = Z2;
				let t43 = words2(t40);
				t42 = ldj_u32(|j| t41.add(t43[j] as usize) as *const u8);
				t38 = t42;
			}
			let t44 = sx64(t38);
			let t45: R<4>;
			let t46 = bits(&t35);
			if t46.count_ones() <= 2 {
				let t47 = words4(t44);
				let mut t48 = [0u32; 16];
				let mut t49 = t46;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = i421b93e78ad0d1d4(l, lid0, ((t47[8 + j] as u64) << 32 | t47[j] as u64) as i64);
					let t51: u64 = t50;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t45 = regs4(t48);
			} else {
				t45 = i26baeda43a1752b9(l, lid0, t35, t44);
			}
			t36 = bsl_w(t35, t45, t36);
		}
		{
			let t52 = splat64(0u64);
			t36 = bsl_w(t37, t52, t36);
		}
		x11 = t36;
		let t53 = clt_r(t34, t33);
		let mut t54 = Z2;
		let t55 = !t53;
		if any(&t53) {
			let t56: R<2>;
			let t57 = bits(&t53);
			if t57.count_ones() <= 2 {
				let t58 = words4(x11);
				let mut t59 = [0u32; 8];
				let mut t60 = t57;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t58[8 + j] as u64) << 32 | t58[j] as u64);
					t59[j] = t61;
				}
				t56 = regs2(t59);
			} else {
				t56 = iccde66a80b979156(l, lid0, t53, x11);
			}
			t54 = bsl_r(t53, t56, t54);
		}
		{
			t54 = bsl_r(t55, t2, t54);
		}
		let t62 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t54, x3, x4, arg8);
		let t63 = iota(0u32);
		x12_0 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 8);
		x12_4 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(4) as *const u8, t63, 8);
		let t64 = clt_r(t34, t33);
		let t65: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t64[r])));
		{
			let t66 = splat(x2);
			let t67 = t66 + x7;
			let t68 = t67 + x12_0;
			let t69: R<2>;
			let t70 = bits(&t65);
			if t70.count_ones() <= 2 {
				let t71 = words2(t68);
				let t72 = words4(x11);
				let mut t73 = [0u32; 8];
				let mut t74 = t70;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = ic5de1b2bef998174(l, lid0, x1, t71[j], (t72[8 + j] as u64) << 32 | t72[j] as u64);
					t73[j] = t75;
				}
				t69 = regs2(t73);
			} else {
				t69 = i6bfa34284e90deaa(l, lid0, t65, x1, t68, x11);
			}
		}
		x7 = x7 + x12_4;
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t76: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t77 = i421b93e78ad0d1d4(l, lid0, t76);
			let t78 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t77);
			let t79: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t80 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t79);
			x14 = x14.wrapping_add(t78.wrapping_add(t80));
			let t81 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t82 = ceq_r(t1, t2);
		let t83: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t82[r])));
		{
			let t84 = splat(x2);
			let t85 = t84 + x7;
			let t86: R<2>;
			let t87 = bits(&t83);
			let t88 = words2(t85);
			let mut t89 = [0u32; 8];
			let mut t90 = t87;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = ic5de1b2bef998174(l, lid0, x1, t88[j], x13 as u64);
				t89[j] = t91;
			}
			t86 = regs2(t89);
			x16 = t86;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t92: R<4>;
				let t93 = bits(&t83);
				let mut t94 = [0u32; 16];
				let mut t95 = t93;
				while t95 != 0 {
					let j = t95.trailing_zeros() as usize;
					t95 &= t95 - 1;
					let t96: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t97 = i421b93e78ad0d1d4(l, lid0, t96);
					let t98: u64 = t97;
					t94[j] = t98 as u32;
					t94[8 + j] = (t98 >> 32) as u32;
				}
				t92 = regs4(t94);
				let t99: R<2>;
				let t100 = bits(&t83);
				let t101 = words2(x16);
				let t102 = words4(t92);
				let mut t103 = [0u32; 8];
				let mut t104 = t100;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105 = ic5de1b2bef998174(l, lid0, x1, t101[j], (t102[8 + j] as u64) << 32 | t102[j] as u64);
					t103[j] = t105;
				}
				t99 = regs2(t103);
				let t106: R<2>;
				let t107 = bits(&t83);
				let t108 = words2(t99);
				let mut t109 = [0u32; 8];
				let mut t110 = t107;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t112 = ic5de1b2bef998174(l, lid0, x1, t108[j], t111);
					t109[j] = t112;
				}
				t106 = regs2(t109);
				x16 = t106;
				let t113 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t114 = splat(x14);
		res = x7 + t114;
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t115 = iota(x20);
			let t116 = splat(x18);
			let t117 = clt_r(t115, t116);
			if !all(&t117) { break; }
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t115, 16);
			let t119 = ne64(t118, splat64((-1i64) as u64));
			let t120 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t115, 16);
			let t121 = lt64s(splat64(0i64 as u64), t120);
			let t122 = t119 & t121;
			let mut t123 = Z2;
			let t124 = !t122;
			{
				let t125 = splat(1u32);
				t123 = bsl_r(t122, t125, t123);
			}
			{
				t123 = bsl_r(t124, t2, t123);
			}
			x19 = x19 + t123;
			x20 = x20.wrapping_add(x4);
		}
		let mut t126 = live;
		loop {
			let t127 = bits(&t126);
			if t127.count_ones() <= 2 {
				let mut t128 = t127;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = words2(x19);
					let mut x19_j: u32 = t129[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t130: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t130 {
							t130 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t131: u32;
						if t130 {
							t131 = 1u32;
						} else {
							t131 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t131);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t132 = words2(x19);
					t132[j] = x19_j as u32;
					x19 = regs2(t132);
				}
				break;
			}
			let t133 = iota(x20);
			let t134 = splat(x18);
			let t135 = clt_r(t133, t134);
			t126 = t126 & t135;
			if !any(&t126) { break; }
			let t136 = ix_on(t126, t133);
			let t137 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t136, 16);
			let t138 = ne64(t137, splat64((-1i64) as u64));
			let t139 = ix_on(t126, t133);
			let t140 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t139, 16);
			let t141 = lt64s(splat64(0i64 as u64), t140);
			let t142 = t138 & t141;
			let mut t143 = Z2;
			let t144 = t126 & t142;
			let t145 = t126 & !t142;
			{
				let t146 = splat(1u32);
				t143 = bsl_r(t144, t146, t143);
			}
			{
				t143 = bsl_r(t145, t2, t143);
			}
			let t147 = x19 + t143;
			x19 = bsl_r(t126, t147, x19);
			let t148 = t126 & live;
			x20 = x20.wrapping_add(x4);
		}
		let t149 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t149);
		let t150 = ceq_r(t1, t2);
		let t151: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t150[r])));
		{
			let t152 = splat(x2);
			let t153 = t152 + x7;
			let t154: R<2>;
			let t155 = bits(&t151);
			let t156 = words2(t153);
			let t157 = words2(x19);
			let mut t158 = [0u32; 8];
			let mut t159 = t155;
			while t159 != 0 {
				let j = t159.trailing_zeros() as usize;
				t159 &= t159 - 1;
				let t160 = ic5de1b2bef998174(l, lid0, x1, t156[j], (t157[j] as usize).wrapping_mul(1) as u64);
				t158[j] = t160;
			}
			t154 = regs2(t158);
		}
		let t161 = cat_w(lo(x19), Z2);
		let t162 = iccde66a80b979156(l, lid0, splat(u32::MAX), t161);
		x7 = x7 + t162;
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t163 = iota(x22);
			let t164 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t163, 16);
			let t165 = ne64(t164, splat64((-1i64) as u64));
			let t166 = splat(x18);
			let t167 = clt_r(t163, t166);
			let t168 = t167 & t165;
			let t169 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t163, 16);
			let t170 = lt64s(splat64(0i64 as u64), t169);
			x23 = t168 & t170;
			let mut t171 = Z2;
			let t172 = !x23;
			if any(&x23) {
				let t173 = ix_on(x23, t163);
				let t174 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t173, 16);
				let t175: R<2>;
				let t176 = bits(&x23);
				if t176.count_ones() <= 2 {
					let t177 = words4(t174);
					let mut t178 = [0u32; 8];
					let mut t179 = t176;
					while t179 != 0 {
						let j = t179.trailing_zeros() as usize;
						t179 &= t179 - 1;
						let t180 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t177[8 + j] as u64) << 32 | t177[j] as u64);
						t178[j] = t180;
					}
					t175 = regs2(t178);
				} else {
					t175 = iccde66a80b979156(l, lid0, x23, t174);
				}
				let t181 = ix_on(x23, t163);
				let t182 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t181, 16);
				let t183: R<2>;
				let t184 = bits(&x23);
				if t184.count_ones() <= 2 {
					let t185 = words4(t182);
					let mut t186 = [0u32; 8];
					let mut t187 = t184;
					while t187 != 0 {
						let j = t187.trailing_zeros() as usize;
						t187 &= t187 - 1;
						let t188 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t185[8 + j] as u64) << 32 | t185[j] as u64);
						t186[j] = t188;
					}
					t183 = regs2(t186);
				} else {
					t183 = iccde66a80b979156(l, lid0, x23, t182);
				}
				let t189 = t175 + t183;
				t171 = bsl_r(x23, t189, t171);
			}
			{
				t171 = bsl_r(t172, t2, t171);
			}
			let t190 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t171, x3, x4, arg8);
			let t191 = iota(0u32);
			x24_0 = ld_u32((t190.as_ptr() as *const u8) as *const u8, t191, 8);
			x24_4 = ld_u32((t190.as_ptr() as *const u8).wrapping_add(4) as *const u8, t191, 8);
			let t192: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[r])));
			if any(&t192) {
				let t193 = splat(x2);
				let t194 = t193 + x7;
				let t195 = t194 + x24_0;
				let t196 = ix_on(t192, t163);
				let t197 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t196, 16);
				let t198: R<2>;
				let t199 = bits(&t192);
				if t199.count_ones() <= 2 {
					let t200 = words2(t195);
					let t201 = words4(t197);
					let mut t202 = [0u32; 8];
					let mut t203 = t199;
					while t203 != 0 {
						let j = t203.trailing_zeros() as usize;
						t203 &= t203 - 1;
						let t204 = ic5de1b2bef998174(l, lid0, x1, t200[j], (t201[8 + j] as u64) << 32 | t201[j] as u64);
						t202[j] = t204;
					}
					t198 = regs2(t202);
				} else {
					t198 = i6bfa34284e90deaa(l, lid0, t192, x1, t195, t197);
				}
				let t205 = ix_on(t192, t163);
				let t206 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t205, 16);
				let t207: R<2>;
				let t208 = bits(&t192);
				if t208.count_ones() <= 2 {
					let t209 = words2(t198);
					let t210 = words4(t206);
					let mut t211 = [0u32; 8];
					let mut t212 = t208;
					while t212 != 0 {
						let j = t212.trailing_zeros() as usize;
						t212 &= t212 - 1;
						let t213 = ic5de1b2bef998174(l, lid0, x1, t209[j], (t210[8 + j] as u64) << 32 | t210[j] as u64);
						t211[j] = t213;
					}
					t207 = regs2(t211);
				} else {
					t207 = i6bfa34284e90deaa(l, lid0, t192, x1, t198, t206);
				}
			}
			x7 = x7 + x24_4;
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t214: *const u8;
	if x25 {
		t214 = x0.wrapping_add(2384usize);
	} else {
		t214 = x0.wrapping_add(51536usize);
	}
	x26 = t214;
	let t215: u32;
	if x25 {
		t215 = 4096u32;
	} else {
		t215 = 8192u32;
	}
	x27 = t215;
	x28 = t2;
	x29 = x3;
	loop {
		let t216 = iota(x29);
		let t217 = splat(x27);
		let t218 = clt_r(t216, t217);
		if !all(&t218) { break; }
		let t219 = (x26 as *const u32).add(x29 as usize);
		let t220: R<2> = R([vld1q_u32(t219.add(0)), vld1q_u32(t219.add(4))]);
		let t221 = cne_r(t220, t2);
		let mut t222 = Z2;
		let t223 = !t221;
		{
			let t224 = splat(1u32);
			t222 = bsl_r(t221, t224, t222);
		}
		{
			t222 = bsl_r(t223, t2, t222);
		}
		x28 = x28 + t222;
		x29 = x29.wrapping_add(x4);
	}
	let mut t225 = live;
	loop {
		let t226 = bits(&t225);
		if t226.count_ones() <= 2 {
			let mut t227 = t226;
			while t227 != 0 {
				let j = t227.trailing_zeros() as usize;
				t227 &= t227 - 1;
				let t228 = words2(x28);
				let mut x28_j: u32 = t228[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t229: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t229 = 1u32;
					} else {
						t229 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t229);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t230 = words2(x28);
				t230[j] = x28_j as u32;
				x28 = regs2(t230);
			}
			break;
		}
		let t231 = iota(x29);
		let t232 = splat(x27);
		let t233 = clt_r(t231, t232);
		t225 = t225 & t233;
		if !any(&t225) { break; }
		let mut t234: R<2>;
		if all(&t225) {
			let t235 = (x26 as *const u32).add(x29 as usize);
			t234 = R([vld1q_u32(t235.add(0)), vld1q_u32(t235.add(4))]);
		} else {
			let t236 = ix_on(t225, t231);
			let t237 = x26 as *const u32;
			let mut t238 = Z2;
			let t239 = words2(t236);
			t238 = ldj_u32(|j| t237.add(t239[j] as usize) as *const u8);
			t234 = t238;
		}
		let t240 = cne_r(t234, t2);
		let mut t241 = Z2;
		let t242 = t225 & t240;
		let t243 = t225 & !t240;
		{
			let t244 = splat(1u32);
			t241 = bsl_r(t242, t244, t241);
		}
		{
			t241 = bsl_r(t243, t2, t241);
		}
		let t245 = x28 + t241;
		x28 = bsl_r(t225, t245, x28);
		let t246 = t225 & live;
		x29 = x29.wrapping_add(x4);
	}
	let t247 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t247);
	let t248 = ceq_r(t1, t2);
	let t249: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t248[r])));
	{
		let t250 = splat(x2);
		let t251 = t250 + x7;
		let t252: R<2>;
		let t253 = bits(&t249);
		let t254 = words2(t251);
		let t255 = words2(x28);
		let mut t256 = [0u32; 8];
		let mut t257 = t253;
		while t257 != 0 {
			let j = t257.trailing_zeros() as usize;
			t257 &= t257 - 1;
			let t258 = ic5de1b2bef998174(l, lid0, x1, t254[j], (t255[j] as usize).wrapping_mul(1) as u64);
			t256[j] = t258;
		}
		t252 = regs2(t256);
		x30 = t252;
		if x25 {
			let t259: R<4>;
			let t260 = bits(&t249);
			let mut t261 = [0u32; 16];
			let mut t262 = t260;
			while t262 != 0 {
				let j = t262.trailing_zeros() as usize;
				t262 &= t262 - 1;
				let t263 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t264: u64 = t263;
				t261[j] = t264 as u32;
				t261[8 + j] = (t264 >> 32) as u32;
			}
			t259 = regs4(t261);
			let t265: R<2>;
			let t266 = bits(&t249);
			let t267 = words2(x30);
			let t268 = words4(t259);
			let mut t269 = [0u32; 8];
			let mut t270 = t266;
			while t270 != 0 {
				let j = t270.trailing_zeros() as usize;
				t270 &= t270 - 1;
				let t271 = ic5de1b2bef998174(l, lid0, x1, t267[j], (t268[8 + j] as u64) << 32 | t268[j] as u64);
				t269[j] = t271;
			}
			t265 = regs2(t269);
		}
	}
	let t272 = cat_w(lo(x28), Z2);
	let t273 = iccde66a80b979156(l, lid0, splat(u32::MAX), t272);
	let t274: u32;
	if x25 {
		let t275 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t274 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t275);
	} else {
		t274 = 0u32;
	}
	let t276 = splat(t274);
	let t277 = t273 + t276;
	x7 = x7 + t277;
	res = ia4c3a1814736d2f9(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `own_get`.
pub(super) unsafe fn ieea177f13d5cd47c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 312);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = ib2fb592e40915a2c(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 312);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 312);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ieed7a9f8320a919b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i1e5b5188ef48fa5e(l, lid0, t1, x0, t2);
	}
}

/// `consolidate_passes_items_n`.
pub(super) unsafe fn ief1e61236c7f4f8c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i87c56e5e4d20cdae(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `clif_col_at`.
pub(super) unsafe fn ief37e0268e2e6fe0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
	x8 = x5;
	x9 = x6 as u64;
	x10 = x9.wrapping_shr(((x8 & 63u32) as u64) as u32);
	x11 = x10.wrapping_add(1u64);
	x12 = i99da79998611ed9f(l, lid0, live, x11);
	x13 = 63u32.wrapping_sub(x12);
	x14 = 1u64;
	x15 = x14.wrapping_shl(((x13 & 63u32) as u64) as u32);
	x16 = x15.wrapping_add(18446744073709551615u64);
	x17 = x16.wrapping_shl(((x8 & 63u32) as u64) as u32);
	x18 = x9.wrapping_sub(x17);
	x19 = x8.wrapping_add(x13);
	x20 = x19.wrapping_add(18446744073709551614u64 as u32);
	x21 = x18.wrapping_shr(((x20 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x13.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x22 = t0;
	x23 = x22.wrapping_add(x21);
	let t1: u32;
	if ((((x20) & (63u32))) < (32u32)) {
		t1 = (x14 as u32).wrapping_shl((x20 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x24 = t1;
	x25 = x24.wrapping_add(18446744073709551615u64 as u32);
	x26 = (x18 as u32) & x25;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x23.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x27 = t2;
	x28 = x4.wrapping_add(x27);
	x29 = (x0.wrapping_add((x28.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x30 = x4.wrapping_add(x29);
	x31 = x7;
	x32 = x26.wrapping_mul(x31);
	x33 = x30.wrapping_add(x32);
	res = x33;
	return res;
}

/// `ix_less`.
pub(super) unsafe fn ief548923cab9670d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x8, mut x9, mut x11, mut x14, mut x15] = [Z2; 8];
	let [mut x6, mut x7, mut x12, mut x13] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t1, 120);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t4, 120);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = cne_r(x3, x4);
	let t8 = live & t7;
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 120);
		let t12 = cge_r(x3, t11);
		let t13 = live & t12;
		if any(&t13) {
			let t14 = ix_on(t13, t0);
			let t15 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 120);
			let t16 = ix_on(t13, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t16, 120);
			let t18 = x3 - t17;
			let t19: R<2>;
			let t20 = bits(&t13);
			if t20.count_ones() <= 2 {
				let t21 = words4(t15);
				let t22 = words2(t18);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ife423366230c8253(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = t25;
				}
				t19 = regs2(t23);
			} else {
				t19 = i01c3737e505defc3(l, lid0, t13, t15, t18);
			}
			x5 = t19;
			let t26 = ix_on(t13, t0);
			let t27 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t26, 120);
			let mut t28x = [0u32; 8];
			let mut t28y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t28x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t28y.as_mut_ptr().add(4 * r), t27[r]); }
			for j in 0..8 { t28x[j] = (t28x[j] as u32).checked_rem(t28y[j] as u32).unwrap_or(0) as u32; }
			let t29: R<2> = R([vld1q_u32(t28x.as_ptr().add(0)), vld1q_u32(t28x.as_ptr().add(4))]);
			x6 = i46ea72f10d470bc0(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t29, x5);
			let t30 = ix_on(t13, t0);
			let t31 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t30, 120);
			let mut t32x = [0u32; 8];
			let mut t32y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t32x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t32y.as_mut_ptr().add(4 * r), t31[r]); }
			for j in 0..8 { t32x[j] = (t32x[j] as u32).checked_rem(t32y[j] as u32).unwrap_or(0) as u32; }
			let t33: R<2> = R([vld1q_u32(t32x.as_ptr().add(0)), vld1q_u32(t32x.as_ptr().add(4))]);
			x7 = i46ea72f10d470bc0(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t33, x5);
			let t34 = ne64(x6, x7);
			let mut t35 = Z2;
			let t36 = t13 & t34;
			let t37 = t13 & !t34;
			{
				let t38 = lt64s(x6, x7);
				let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r])));
				t35 = bsl_r(t36, t39, t35);
			}
			{
				let t40 = clt_r(x1, x2);
				let t41: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r])));
				t35 = bsl_r(t37, t41, t35);
			}
			let t42 = tst_r(t35, t35);
			res = bsl_r(t13, t42, res);
			live = live & !t13;
		}
		if any(&live) {
			let t43 = ix_on(live, t0);
			let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 120);
			let t45 = cge_r(x3, t44);
			let t46 = live & t45;
			if any(&t46) {
				let t47 = ix_on(t46, t0);
				let t48 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t47, 120);
				let t49 = splat(120u32);
				let t50 = x3 * t49;
				x8 = t48 + t50;
				let t51 = ix_on(t46, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t51, 120);
				let t53 = Z2;
				let t54 = x8 + t53;
				let t55: R<2> = lo(t54);
				let t56 = t52 + cat_w(t55, Z2);
				x9 = lda_u32(t56, t46);
				x10 = 0u32;
				let mut t57 = t46;
				loop {
					let t58 = splat(x10);
					let t59 = clt_r(t58, x9);
					t57 = t57 & t59;
					if !any(&t57) { break; }
					let t60 = ix_on(t57, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 120);
					let t62: R<2> = lo(x8);
					let t63 = t61 + cat_w(t62, Z2);
					let t64 = t63 + splat64(8u64);
					let t65 = t64 + splat64(2u32.wrapping_mul(x10) as u64);
					x11 = lda_u16(t65, t57);
					let t66 = ix_on(t57, t0);
					let t67 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t66, 120);
					let mut t68x = [0u32; 8];
					let mut t68y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t68x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t68y.as_mut_ptr().add(4 * r), t67[r]); }
					for j in 0..8 { t68x[j] = (t68x[j] as u32).checked_rem(t68y[j] as u32).unwrap_or(0) as u32; }
					let t69: R<2> = R([vld1q_u32(t68x.as_ptr().add(0)), vld1q_u32(t68x.as_ptr().add(4))]);
					x12 = i46ea72f10d470bc0(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t69, x11);
					let t70 = ix_on(t57, t0);
					let t71 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t70, 120);
					let mut t72x = [0u32; 8];
					let mut t72y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t72x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t72y.as_mut_ptr().add(4 * r), t71[r]); }
					for j in 0..8 { t72x[j] = (t72x[j] as u32).checked_rem(t72y[j] as u32).unwrap_or(0) as u32; }
					let t73: R<2> = R([vld1q_u32(t72x.as_ptr().add(0)), vld1q_u32(t72x.as_ptr().add(4))]);
					x13 = i46ea72f10d470bc0(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t73, x11);
					let t74 = ne64(x12, x13);
					let t75 = t57 & t74;
					{
						let t76 = lt64s(x12, x13);
						res = bsl_r(t75, t76, res);
						live = live & !t75;
					}
					let t77 = t57 & live;
					let t78 = x10;
					x10 = x10.wrapping_add(1u32);
					t57 = t57 & live;
				}
				let t79 = t46 & live;
				if any(&t79) {
					let t80 = clt_r(x1, x2);
					res = bsl_r(t79, t80, res);
					live = live & !t79;
				}
			}
			if any(&live) {
				let t81 = ix_on(live, t0);
				let t82 = ld_u64(x0b as *const u8, t81, 120);
				let t83 = ix_on(live, t0);
				let t84 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 120);
				let t85 = splat(8u32);
				let t86 = t85 * x1;
				let t87 = t84 + t86;
				let t88: R<2> = lo(t87);
				let t89 = t82 + cat_w(t88, Z2);
				let t90 = lda_u64(t89, live);
				let t91: R<2> = lo(t90);
				let t92 = ix_on(live, t0);
				let t93 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t92, 120);
				x14 = t91 & t93;
				let t94 = ix_on(live, t0);
				let t95 = ld_u64(x0b as *const u8, t94, 120);
				let t96 = ix_on(live, t0);
				let t97 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t96, 120);
				let t98 = t85 * x2;
				let t99 = t97 + t98;
				let t100: R<2> = lo(t99);
				let t101 = t95 + cat_w(t100, Z2);
				let t102 = lda_u64(t101, live);
				let t103: R<2> = lo(t102);
				let t104 = ix_on(live, t0);
				let t105 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t104, 120);
				x15 = t103 & t105;
				let t106 = cne_r(x14, x15);
				let t107 = live & t106;
				{
					let t108 = clt_r(x14, x15);
					res = bsl_r(t107, t108, res);
					live = live & !t107;
				}
				if any(&live) {
					let t109 = clt_r(x1, x2);
					res = bsl_r(live, t109, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `clif_f16_end`.
pub(super) unsafe fn ief8c10e3a5df0f8b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = id421588afdbe737e(l, lid0, live, x0, x1, x2);
	let t0 = ia56642b7aee7f135(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `layer_of`.
pub(super) unsafe fn ief9a5e5d927dcf60(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i09ae6b003498f218(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i2f5f39f1efc582e8(l, lid0, live, x0);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t7 = words2(t2);
		stj_u8(t5, t6, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t7[j] as usize * 80));
		let t8 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = i6f108149736d4ed5(l, lid0, t5, x2);
		}
		let t17 = words2(t2);
		stj_u32(t5, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(t5, t2);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t20: R<2>;
		let t21 = bits(&t5);
		if t21.count_ones() <= 2 {
			let t22 = words4(x0);
			let t23 = words2(t19);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i66b3d4aeaecfe11a(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = ic22eaedf5ac4dfc6(l, lid0, t5, x0, t19);
		}
		let t27 = words2(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t27[j] as usize * 80));
		let t28 = ix_on(t5, t2);
		let t29 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t28, 80);
		let t30: R<2>;
		let t31 = bits(&t5);
		if t31.count_ones() <= 2 {
			let t32 = words4(x2);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
				t33[j] = t35;
			}
			t30 = regs2(t33);
		} else {
			t30 = ibac6f3f262721009(l, lid0, t5, x2);
		}
		let t36 = t29 + t30;
		let t37 = words2(t2);
		stj_u32(t5, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = x2 + splat64(344u64);
		let t39: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
		let t41 = words2(t2);
		stj_u32(t5, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t41[j] as usize * 80));
		let t42 = x2 + splat64(348u64);
		let t43: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
		let t45 = words2(t2);
		stj_u32(t5, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t45[j] as usize * 80));
		let t46 = x2 + splat64(344u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t48 = t46 + splat64(48u64);
		let t49: [usize; 8] = core::array::from_fn(|j| t47[j].wrapping_add(48u64 as u64 as usize));
		let t50 = words2(t2);
		stj_u64(t5, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t50[j] as usize * 80));
		let t51 = splat64(0u64);
		let t52 = words2(t2);
		stj_u64(t5, t51, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t52[j] as usize * 80));
		let t53 = Z2;
		let t54 = words2(t2);
		stj_u32(t5, t53, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t54[j] as usize * 80));
		let t55 = words2(t5);
		for j in 0..8 { if t55[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !t5;
	}
	if any(&live) {
		let t56 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t57 = words2(t2);
		stj_u8(live, t56, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t57[j] as usize * 80));
		let t58 = x2 + splat64(336u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61 = x2 + t60;
		let t62 = words2(t2);
		stj_u64(live, t61, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t62[j] as usize * 80));
		let t63 = x2 + splat64(344u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = words2(t2);
		stj_u64(live, t66, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t67[j] as usize * 80));
		let t68 = x2 + splat64(352u64);
		let t69: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
		let t71 = x2 + t70;
		let t72 = words2(t2);
		stj_u64(live, t71, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t72[j] as usize * 80));
		let t73 = ix_on(live, t2);
		let t74 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t73, 80);
		let t75: R<2>;
		let t76 = bits(&live);
		if t76.count_ones() <= 2 {
			let t77 = words4(t74);
			let mut t78 = [0u32; 8];
			let mut t79 = t76;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8);
				t78[j] = t80;
			}
			t75 = regs2(t78);
		} else {
			t75 = ied1a1717c6a5b3c8(l, lid0, live, t74);
		}
		let t81 = words2(t2);
		stj_u32(live, t75, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t81[j] as usize * 80));
		let t82 = x2 + splat64(444u64);
		let t83: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t84 = ldj_u32(|j| (t83[j] as *const u8) as *const u8);
		let t85 = words2(t2);
		stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 80));
		let t86 = ix_on(live, t2);
		let t87 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t86, 80);
		let t88 = Z2;
		let t89 = cne_r(t87, t88);
		let t90 = x2 + splat64(392u64);
		let t91: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t92 = ldj_u64(|j| (t91[j] as *const u8) as *const u8);
		let t93 = ne64(t92, splat64(0u64));
		let t94 = t89 & t93;
		let mut t95 = Z4;
		let t96 = live & t94;
		let t97 = live & !t94;
		{
			let t98 = x2 + splat64(392u64);
			let t99: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t100 = ldj_u64(|j| (t99[j] as *const u8) as *const u8);
			let t101 = x2 + t100;
			t95 = bsl_w(t96, t101, t95);
		}
		{
			let t102 = splat64(0u64);
			t95 = bsl_w(t97, t102, t95);
		}
		let t103 = words2(t2);
		stj_u64(live, t95, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t103[j] as usize * 80));
		let t104: R<2>;
		let t105 = bits(&live);
		if t105.count_ones() <= 2 {
			let t106 = words4(x2);
			let mut t107 = [0u32; 8];
			let mut t108 = t105;
			while t108 != 0 {
				let j = t108.trailing_zeros() as usize;
				t108 &= t108 - 1;
				let t109 = i6660b36bab760404(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
				t107[j] = t109;
			}
			t104 = regs2(t107);
		} else {
			t104 = i46ef57e543a83427(l, lid0, live, x2);
		}
		let t110 = words2(t2);
		stj_u32(live, t104, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t110[j] as usize * 80));
		let t111 = ix_on(live, t2);
		let t112 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t111, 80);
		let t113 = t112 + splat64(4u64);
		let t114 = lda_u32(t113, live);
		let t115 = splat(64u32);
		let t116 = t114 & t115;
		let t117 = cne_r(t116, t88);
		let mut t118 = Z2;
		let t119 = live & t117;
		let t120 = live & !t117;
		if any(&t119) {
			let t121 = ix_on(t119, t2);
			let t122 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t121, 80);
			let t123 = t122 + splat64(208u64);
			let t124 = lda_u32(t123, t119);
			t118 = bsl_r(t119, t124, t118);
		}
		{
			let t125 = splat(4294967295u32);
			t118 = bsl_r(t120, t125, t118);
		}
		let t126 = words2(t2);
		stj_u32(live, t118, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t126[j] as usize * 80));
		let t127 = x2 + splat64(432u64);
		let t128: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t129 = ldj_u32(|j| (t128[j] as *const u8) as *const u8);
		let t130 = words2(t2);
		stj_u32(live, t129, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t130[j] as usize * 80));
		let t131 = x2 + splat64(436u64);
		let t132: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t133 = ldj_u32(|j| (t132[j] as *const u8) as *const u8);
		let t134 = words2(t2);
		stj_u32(live, t133, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t134[j] as usize * 80));
		let t135 = x2 + splat64(432u64);
		let t136: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t137 = t135 + splat64(48u64);
		let t138: [usize; 8] = core::array::from_fn(|j| t136[j].wrapping_add(48u64 as u64 as usize));
		let t139 = words2(t2);
		stj_u64(live, t137, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t139[j] as usize * 80));
		let t140 = words2(live);
		for j in 0..8 { if t140[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `wave_semi_count_inner`.
pub(super) unsafe fn ief9d1dc028103a36(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z2; 2];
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ib23290c7d4749a89(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 3u32);
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3155d5f1660c1e67(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i7e64ed4ba6b8268e(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 3u32);
			let t22 = splat(805306368u32);
			let t23 = t22 | x15;
			let t24 = splat64(x12 as usize as u64);
			let t25 = splat(3u32);
			let t26 = i3440cf059c1b5924(l, lid0, live, t24, t0, t25);
			let t27 = words2(t26);
			stj_u32(live, t23, |j| (x12 as *mut u8).add(t27[j] as usize * 1));
		}
	}
}

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn iefa17ee6a8d06f1b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_writes`.
pub(super) unsafe fn ieff45cb2eb5b3c2b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x0, t0);
	let t2 = splat(4294967294u32);
	let t3 = cne_r(x0, t2);
	let t4 = t1 & t3;
	let t5 = splat(4294967293u32);
	let t6 = cne_r(x0, t5);
	let t7 = t4 & t6;
	let t8 = splat(4294967292u32);
	let t9 = cne_r(x0, t8);
	res = t7 & t9;
	return res;
}

/// `probe_built`.
pub(super) unsafe fn if00dbc03412af296(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>, x3: R<2>, x4b: *const u8, x4i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	let t1 = iota(x4i);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| (x4b as *mut u8).add(t2[j] as usize * 48));
	let t3 = Z2;
	let t4 = ceq_r(x3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6: R<4>;
		let t7 = bits(&t5);
		if t7.count_ones() <= 2 {
			let t8 = words2(x1);
			let t9 = words4(x2);
			let t10 = words2(x3);
			let mut t11 = [0u32; 16];
			let mut t12 = t7;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), x0, t8[j], (t9[8 + j] as u64) << 32 | t9[j] as u64, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
			}
			t6 = regs4(t11);
		} else {
			t6 = i977548d325894b7d(l, lid0, t5, x0, x1, x2, x3);
		}
		res = bsl_w(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		x5 = t0;
		x6 = x1;
		let mut t14 = live;
		loop {
			let t15 = splat(4294967295u32);
			let t16 = cne_r(x6, t15);
			t14 = t14 & t16;
			if !any(&t14) { break; }
			let t17 = splat64(x0 as usize as u64);
			let t18 = ief9a5e5d927dcf60(l, lid0, t14, t17, x6);
			let t19 = x5 + splat64(1u64);
			x5 = bsl_w(t14, t19, x5);
			let t20: R<2>;
			let t21 = bits(&t14);
			if t21.count_ones() <= 2 {
				let t22 = words4(x2);
				let t23 = words2(x3);
				let mut t24 = [0u32; 8];
				let mut t25 = t21;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26: *const u8 = ((t18.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t27 = i6bab11052000fd37(l, lid0, splat(u32::MAX), t26, (t22[8 + j] as u64) << 32 | t22[j] as u64, t23[j]);
					t24[j] = if t27 { u32::MAX } else { 0 };
				}
				t20 = regs2(t24);
			} else {
				t20 = i2c5dc87b2f70e820(l, lid0, t14, t18.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t28 = !t20;
			let t29 = t14 & t28;
			if any(&t29) {
				let t30 = ix_on(t29, t1);
				let t31 = ld_u64(x4b as *const u8, t30, 48);
				let t32 = iota(0u32);
				let t33 = ix_on(t29, t32);
				let t34 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t33, 80);
				let t35 = ix_on(t29, t32);
				let t36 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t35, 80);
				let t37 = t34 - t36;
				let t38: R<2> = lo(t37);
				let t39 = t31 + cat_w(t38, Z2);
				let t40 = words2(t1);
				stj_u64(t29, t39, |j| (x4b as *mut u8).add(t40[j] as usize * 48));
			}
			let t41 = iota(0u32);
			let t42 = ix_on(t14, t41);
			x6 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t42, 80);
			let t43 = t14 & live;
		}
		res = bsl_w(live, x5, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn if01c0561c98fa0d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i35bc10ea8643afa1(l, lid0, live, x0, x1, x2);
	res = i82fb0a6a0a57f8c2(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `wv_of_stratum`.
pub(super) unsafe fn if025995964fe273d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0: bool = x3 == 4294967295u32;
	if !t0 {
		let t1 = i62155d9512bf46fa(l, lid0, live, x0, x2);
		t0 = (x0.wrapping_add((t1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == x3;
	}
	res = t0;
	return res;
}

/// `state_end`.
pub(super) unsafe fn if026991bc18d4f25(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = Z2;
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6 = i65a42414a609f36e(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = bsl_r(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `text_len`.
pub(super) unsafe fn if07a14d06792504b(l: &Launch, lid0: u32, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = idfd99ab8a85b85a5(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn if08e35f1cfba5c48(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ib18d3d1961d02e55(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = id32b86ce211559fa(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `ukl_min`.
pub(super) unsafe fn if09668606600aa7b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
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

/// `st_op`.
#[inline]
pub(super) unsafe fn if0a5a4c89b79c623(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_xoutputs`.
pub(super) unsafe fn if0ace67cc1bc5230(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let [mut x5, mut x6, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	x5 = i57573a10148c7564(l, lid0, live, t2, x2);
	let t3 = Z2;
	x7 = t3;
	let t4 = splat(2u32);
	let t5 = ceq_r(x5, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9 = ied985cffd9b81bef(l, lid0, t7, x0b, x0i, x2, &mut x6, &mut x7);
		t6 = bsl_r(t7, t9, t6);
	}
	{
		let t10 = splat(4294967295u32);
		t6 = bsl_r(t8, t10, t6);
	}
	x8 = t6;
	let t11 = splat(4294967295u32);
	let t12 = cne_r(x8, t11);
	let t13 = live & t12;
	if any(&t13) {
		let t14 = iede69317d1a9cebb(l, lid0, t13, x0b, x0i, x2, x8, x3, x4);
		res = bsl_r(t13, t14, res);
		live = live & !t13;
	}
	if any(&live) {
		let t15 = splat(1u32);
		let t16 = ceq_r(x5, t15);
		let t17 = ceq_r(x5, t4);
		let t18 = t16 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = iaebfd9c87c3aa4de(l, lid0, t19, x0b, x0i, x2, 0i32 != 0, x3, x4);
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		if any(&live) {
			let t21 = splat(7u32);
			let t22 = ceq_r(x5, t21);
			let t23 = live & t22;
			if any(&t23) {
				let t24 = id703945b938bb515(l, lid0, t23, x0b, x0i, x1, x2);
				let mut t25 = Z2;
				let t26 = t23 & t24;
				let t27 = t23 & !t24;
				{
					t25 = bsl_r(t26, t15, t25);
				}
				{
					t25 = bsl_r(t27, t3, t25);
				}
				x6 = bsl_r(t23, t25, x6);
			}
			let t28 = live & !t22;
			if any(&t28) {
				let t29 = splat(4u32);
				let t30 = ceq_r(x5, t29);
				let t31 = t28 & t30;
				let mut t32: R<2> = t30;
				if any(&t31) {
					let t33 = ix_on(t31, t0);
					let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 112);
					let t35: R<2>;
					let t36 = bits(&t31);
					if t36.count_ones() <= 2 {
						let t37 = words4(t34);
						let t38 = words2(x2);
						let mut t39 = [0u32; 8];
						let mut t40 = t36;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
							t39[j] = t41;
						}
						t35 = regs2(t39);
					} else {
						t35 = i781c451ddbdf025e(l, lid0, t31, t34, x2);
					}
					let t42 = ceq_r(t35, t29);
					t32 = bsl_r(t31, t42, t32);
				}
				let t43 = t28 & t32;
				if any(&t43) {
					let t44 = if28eac354e26e0f5(l, lid0, t43, x0b, x0i, x2, 0u32);
					let t45 = !t44;
					let t46 = t43 & t45;
					let mut t47: R<2> = t45;
					if any(&t46) {
						let t48 = if28eac354e26e0f5(l, lid0, t46, x0b, x0i, x2, 1u32);
						let t49 = !t48;
						t47 = bsl_r(t46, t49, t47);
					}
					let mut t50 = Z2;
					let t51 = t43 & t47;
					let t52 = t43 & !t47;
					{
						t50 = bsl_r(t51, t15, t50);
					}
					{
						t50 = bsl_r(t52, t3, t50);
					}
					x6 = bsl_r(t43, t50, x6);
				}
				let t53 = t28 & !t32;
				if any(&t53) {
					let t54 = splat(3u32);
					let t55 = ceq_r(x5, t54);
					let t56 = ceq_r(x5, t29);
					let t57 = t55 | t56;
					let t58 = t53 & t57;
					if any(&t58) {
						let t59 = splat64(0u64);
						let t60 = iaebfd9c87c3aa4de(l, lid0, t58, x0b, x0i, x2, 1i32 != 0, t59, t3);
						let t61 = cgt_r(t60, t3);
						let t62 = ix_on(t58, t0);
						let t63 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t62, 112);
						let t64: R<2>;
						let t65 = bits(&t58);
						if t65.count_ones() <= 2 {
							let t66 = words4(t63);
							let t67 = words2(x2);
							let mut t68 = [0u32; 8];
							let mut t69 = t65;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j]);
								t68[j] = if t70 { u32::MAX } else { 0 };
							}
							t64 = regs2(t68);
						} else {
							t64 = i263e13c2604cb973(l, lid0, t58, t63, x2);
						}
						let t71: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r])));
						let t72: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t64[r])));
						let t73 = cne_r(t71, t72);
						let mut t74 = Z2;
						let t75 = t58 & t73;
						let t76 = t58 & !t73;
						{
							t74 = bsl_r(t75, t15, t74);
						}
						{
							t74 = bsl_r(t76, t3, t74);
						}
						x6 = bsl_r(t58, t74, x6);
					}
					let t77 = t53 & !t57;
					if any(&t77) {
						let t78 = ix_on(t77, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 112);
						let t80: R<2>;
						let t81 = bits(&t77);
						if t81.count_ones() <= 2 {
							let t82 = words4(t79);
							let t83 = words2(x2);
							let mut t84 = [0u32; 8];
							let mut t85 = t81;
							while t85 != 0 {
								let j = t85.trailing_zeros() as usize;
								t85 &= t85 - 1;
								let t86 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), ((t82[8 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
								t84[j] = t86;
							}
							t80 = regs2(t84);
						} else {
							t80 = i64766a7a4af7cd88(l, lid0, t77, t79, x2);
						}
						let t87: R<2>;
						let t88 = bits(&t77);
						if t88.count_ones() <= 2 {
							let t89 = words2(x2);
							let mut t90 = [0u32; 8];
							let mut t91 = t88;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = i810d499c41928af9(l, lid0, splat(u32::MAX), t89[j], 0u32);
								t90[j] = t92;
							}
							t87 = regs2(t90);
						} else {
							t87 = ia1359a0fdae0f49b(l, lid0, t77, x2, t3);
						}
						let t93 = i12ffc24ad52b2aea(l, lid0, t77, x0b, x0i, t87);
						let t94: R<2>;
						let t95 = bits(&t77);
						if t95.count_ones() <= 2 {
							let t96 = words2(x2);
							let mut t97 = [0u32; 8];
							let mut t98 = t95;
							while t98 != 0 {
								let j = t98.trailing_zeros() as usize;
								t98 &= t98 - 1;
								let t99 = i810d499c41928af9(l, lid0, splat(u32::MAX), t96[j], 1u32);
								t97[j] = t99;
							}
							t94 = regs2(t97);
						} else {
							t94 = ia1359a0fdae0f49b(l, lid0, t77, x2, t15);
						}
						let t100 = i12ffc24ad52b2aea(l, lid0, t77, x0b, x0i, t94);
						let t101: R<2>;
						let t102 = bits(&t77);
						if t102.count_ones() <= 2 {
							let t103 = words2(t80);
							let t104 = words4(t93);
							let t105 = words4(t100);
							let mut t106 = [0u32; 8];
							let mut t107 = t102;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i0cb4574049686a9f(l, lid0, splat(u32::MAX), t103[j], ((t104[8 + j] as u64) << 32 | t104[j] as u64) as i64, ((t105[8 + j] as u64) << 32 | t105[j] as u64) as i64);
								t106[j] = if t108 { u32::MAX } else { 0 };
							}
							t101 = regs2(t106);
						} else {
							t101 = i3c463b17d7d43b4e(l, lid0, t77, t80, t93, t100);
						}
						let mut t109 = Z2;
						let t110 = t77 & t101;
						let t111 = t77 & !t101;
						{
							t109 = bsl_r(t110, t15, t109);
						}
						{
							t109 = bsl_r(t111, t3, t109);
						}
						x6 = bsl_r(t77, t109, x6);
					}
				}
			}
			let t112 = ceq_r(x6, t15);
			let t113 = ne64(x3, splat64(0u64));
			let t114 = t112 & t113;
			let t115 = live & t114;
			if any(&t115) {
				let t116 = ix_on(t115, t0);
				let t117 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t116, 112);
				let t118 = ix_on(t115, t0);
				let t119 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t118, 112);
				let t120 = bits(&t115);
				if t120.count_ones() <= 2 {
					let t121 = words4(t117);
					let t122 = words2(t119);
					let t123 = words4(x3);
					let t124 = words2(x4);
					let mut t125 = t120;
					while t125 != 0 {
						let j = t125.trailing_zeros() as usize;
						t125 &= t125 - 1;
						i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], 1i32, 4294967295u32, 0u32);
					}
				} else {
					let t126 = splat(1i32 as u32);
					i3256699002eb6545(l, lid0, t115, t117, t119, x3, x4, t126, t11, t3);
				}
			}
			res = bsl_r(live, x6, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_entries`.
pub(super) unsafe fn if0d8b5b59f0be40f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, t6);
		t4 = bsl_r(t6, t11, t4);
	}
	res = t4;
	return res;
}

/// `seq_line`.
pub(super) unsafe fn if0f246f94cd13376(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 32]; 8] {
	let mut x4_28: u32 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 192);
	let t3 = clt_r(x1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t8, 192);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t10, 192);
		let t12 = t9 + t11;
		let t13 = clt_r(x1, t12);
		let mut t14 = Z2;
		let t15 = t6 & t13;
		let t16 = t6 & !t13;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = splat(2u32);
			t14 = bsl_r(t16, t18, t14);
		}
		t4 = bsl_r(t6, t14, t4);
	}
	x4_0 = t4;
	x4_4 = x1;
	x4_8 = x2;
	let t19 = ix_on(live, t0);
	let t20 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t19, 192);
	let t21 = clt_r(x1, t20);
	let mut t22 = Z2;
	let t23 = live & t21;
	let t24 = live & !t21;
	{
		let t25 = Z2;
		t22 = bsl_r(t23, t25, t22);
	}
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t26, 192);
		let t28 = ix_on(t24, t0);
		let t29 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t28, 192);
		let t30 = t27 + t29;
		let t31 = clt_r(x1, t30);
		let mut t32 = Z2;
		let t33 = t24 & t31;
		let t34 = t24 & !t31;
		if any(&t33) {
			let t35 = ix_on(t33, t0);
			let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 192);
			let t37 = x1 - t36;
			t32 = bsl_r(t33, t37, t32);
		}
		if any(&t34) {
			let t38 = ix_on(t34, t0);
			let t39 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t38, 192);
			let t40 = x1 - t39;
			let t41 = ix_on(t34, t0);
			let t42 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t41, 192);
			let t43 = t40 - t42;
			t32 = bsl_r(t34, t43, t32);
		}
		t22 = bsl_r(t24, t32, t22);
	}
	x4_12 = t22;
	let t44 = ix_on(live, t0);
	let t45 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t44, 192);
	let t46 = splat(2u32);
	let t47 = ceq_r(t45, t46);
	let mut t48 = Z2;
	let t49 = live & t47;
	let t50 = live & !t47;
	{
		let t51: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((12u32 & 31) as i32))));
		t48 = bsl_r(t49, t51, t48);
	}
	{
		let t52 = Z2;
		t48 = bsl_r(t50, t52, t48);
	}
	x4_16 = t48;
	let t53 = ix_on(live, t0);
	let t54 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t53, 192);
	let t55 = ceq_r(t54, t46);
	let mut t56 = Z2;
	let t57 = live & t55;
	let t58 = live & !t55;
	if any(&t57) {
		let t59 = ix_on(t57, t0);
		let t60 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t59, 192);
		let t61 = t60 - x4_16;
		let t62: R<2>;
		let t63 = bits(&t57);
		if t63.count_ones() <= 2 {
			let t64 = words2(t61);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 4096u32, t64[j]);
				t65[j] = t67;
			}
			t62 = regs2(t65);
		} else {
			let t68 = splat(4096u32);
			t62 = i3fbb7c903d16894b(l, lid0, t57, t68, t61);
		}
		t56 = bsl_r(t57, t62, t56);
	}
	if any(&t58) {
		let t69 = ix_on(t58, t0);
		let t70 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t69, 192);
		t56 = bsl_r(t58, t70, t56);
	}
	x4_20 = t56;
	let t71: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4_16[r], vdupq_n_s32(-7))));
	x4_24 = i4bda9d76e9432d3a(l, lid0, live, x0b, x0i, x1, t71, x2);
	x4_28 = 384u32;
	let mut t72 = [[0u8; 32]; 8];
	let t73 = words2(x4_0);
	let t74 = words2(x4_4);
	let t75 = words2(x4_8);
	let t76 = words2(x4_12);
	let t77 = words2(x4_16);
	let t78 = words2(x4_20);
	let t79 = words2(x4_24);
	for j in 0..8 { (t72[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t73[j]); (t72[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t74[j]); (t72[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t75[j]); (t72[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t76[j]); (t72[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t77[j]); (t72[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t78[j]); (t72[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t79[j]); (t72[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
	for j in 0..8 { { res[j] = (((t72.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `wv_end`.
pub(super) unsafe fn if13544873f84bf1e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x7 = i72803df6c5acb82f(l, lid0, live, t4, x6, t5);
	let t6 = splat64(x0 as usize as u64);
	let t7 = i57573a10148c7564(l, lid0, live, t6, x7);
	let t8 = i9bf1d2051ef4eca5(l, lid0, live, t7);
	let t9 = !t8;
	let t10 = live & t9;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words2(x7);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t12 = i57573a10148c7564(l, lid0, live, t18, x7);
		}
		let t19 = splat(8u32);
		let t20 = ceq_r(t12, t19);
		let t21 = live & t20;
		{
			let t22 = splat(4294967294u32);
			res = bsl_r(t21, t22, res);
			live = live & !t21;
		}
		if any(&live) {
			let t23 = splat(4294967295u32);
			x9 = t23;
			let t24: R<2>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = words2(x6);
				let mut t27 = [0u32; 8];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = regs2(t27);
			} else {
				t24 = i5ea6efd146c1e7fe(l, lid0, live, x0, x6);
			}
			let t30 = ceq_r(t24, t1);
			let t31 = live & t30;
			if any(&t31) {
				let t32: R<2>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = words2(x6);
					let mut t35 = [0u32; 8];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = regs2(t35);
				} else {
					let t38 = splat64(x0 as usize as u64);
					t32 = i3235ebf0dfd9f4aa(l, lid0, t31, t38, x6);
				}
				let t39 = splat(44u32);
				let t40 = t32 + t39;
				let t41 = ix_on(t31, t40);
				let t42 = ld_u32(x0 as *const u8, t41, 1);
				x8 = bsl_r(t31, t42, x8);
			}
			let t43 = live & !t30;
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x7);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = id903ea0259d66032(l, lid0, t43, t50, x7);
				}
				let t51: R<2>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = words2(t44);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = regs2(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i1a46d011370c78c3(l, lid0, t43, t57, t44);
				}
				x9 = bsl_r(t43, t51, x9);
				let t58 = ceq_r(x9, t23);
				let t59 = t43 & !t58;
				let mut t60: R<2> = t58;
				if any(&t59) {
					let t61: R<2>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = words2(x9);
						let mut t64 = [0u32; 8];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = regs2(t64);
					} else {
						let t67 = splat64(x1 as usize as u64);
						t61 = iac98e9ce7091c25a(l, lid0, t59, t67, x9, 4u32);
					}
					let t68 = ceq_r(t61, t23);
					t60 = bsl_r(t59, t68, t60);
				}
				let t69 = t43 & t60;
				{
					let t70 = splat(4294967293u32);
					res = bsl_r(t69, t70, res);
					live = live & !t69;
				}
				let t71 = t43 & live;
				if any(&t71) {
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let t74 = words2(x9);
						let mut t75 = [0u32; 8];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = regs2(t75);
					} else {
						let t78 = splat64(x1 as usize as u64);
						t72 = iac98e9ce7091c25a(l, lid0, t71, t78, x9, 4u32);
					}
					x8 = bsl_r(t71, t72, x8);
				}
			}
			if any(&live) {
				let t79 = ceq_r(x8, t23);
				let t80: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
				let t81 = splat(x5);
				let t82 = cne_r(t80, t81);
				let t83 = t79 | t82;
				let t84 = live & t83;
				{
					res = bsl_r(t84, t23, res);
					live = live & !t84;
				}
				if any(&live) {
					let t85 = cne_r(x9, t23);
					let t86 = live & t85;
					let mut t87: R<2> = t85;
					if any(&t86) {
						let t88: R<2>;
						let t89 = bits(&t86);
						if t89.count_ones() <= 2 {
							let t90 = words2(x7);
							let mut t91 = [0u32; 8];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = regs2(t91);
						} else {
							let t94 = splat64(x0 as usize as u64);
							t88 = ib20786128e90e4c4(l, lid0, t86, t94, x7);
						}
						t87 = bsl_r(t86, t88, t87);
					}
					let t95 = live & t87;
					if any(&t95) {
						let t96: R<2>;
						let t97 = bits(&t95);
						if t97.count_ones() <= 2 {
							let t98 = words2(x9);
							let mut t99 = [0u32; 8];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = regs2(t99);
						} else {
							let t102 = splat64(x1 as usize as u64);
							t96 = iac98e9ce7091c25a(l, lid0, t95, t102, x9, 7u32);
						}
						x10 = t96;
						let t103 = ceq_r(x10, t23);
						let mut t104 = Z2;
						let t105 = t95 & t103;
						let t106 = t95 & !t103;
						{
							t104 = bsl_r(t105, t23, t104);
						}
						if any(&t106) {
							let t107: R<2>;
							let t108 = bits(&t106);
							if t108.count_ones() <= 2 {
								let t109 = words2(x10);
								let mut t110 = [0u32; 8];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = regs2(t110);
							} else {
								let t113 = splat64(x1 as usize as u64);
								t107 = iac98e9ce7091c25a(l, lid0, t106, t113, x10, 4u32);
							}
							t104 = bsl_r(t106, t107, t104);
						}
						x11 = t104;
						let t114 = ceq_r(x11, t23);
						let t115: R<2> = R(core::array::from_fn(|r| vshlq_u32(x11[r], vdupq_n_s32(-3))));
						let t116 = splat(x5);
						let t117 = cne_r(t115, t116);
						let t118 = t114 | t117;
						let t119 = t95 & t118;
						{
							let t120 = splat(4294967292u32);
							res = bsl_r(t119, t120, res);
							live = live & !t119;
						}
					}
					if any(&live) {
						let t121: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
						res = bsl_r(live, t121, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn if13626cb31185d47(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn if13bdf5cd46a871b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i34e4134dbb25b0cc(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<2> = lo(t15);
			let t20: R<2> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z2), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27: R<4>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words4(x1);
					let t30 = words4(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = regs4(t31);
				} else {
					t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				}
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t35 = t10 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = x6 - t35;
		}
	}
	let t38: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t39 = cne_r(t38, t3);
	let t40 = live & t39;
	{
		let t41: R<4>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = words4(x1);
			let t44 = words4(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = regs4(t45);
		} else {
			t41 = i0a4e63736ece0b4f(l, lid0, t40, x1, x2);
		}
		x1 = bsl_w(t40, t41, x1);
	}
	let t49 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t49);
	return res;
}

/// `enc_b`.
pub(super) unsafe fn if18d8ec6b48c95ed(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: bool) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3;
	if t0 {
		t0 = a0 == 0u32;
	}
	let t1: i64;
	if t0 {
		t1 = idd083b38bdee8253(l, lid0, live, x0, a1.wrapping_add(x2), 0u32);
	} else {
		t1 = 0i64;
	}
	res = t1;
	return res;
}

/// `consolidate_xpasses_items_inner`.
pub(super) unsafe fn if192fb9d4f5709b4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ie526d3dee86cc62b(l, lid0, arg0);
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
							let t24 = ie4f9c64b44fae902(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie4f9c64b44fae902(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `po_subset`.
pub(super) unsafe fn if1cf36945f8fbd4c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	loop {
		if !(x5 < x2) { break; }
		if (((((x3).wrapping_shr(((((((x0.wrapping_add(((((x1).wrapping_add(114688u32)).wrapping_add(x5)) as u64) as usize) as *const u8).read_unaligned()) as u32)) as u64)) as u32)) & (1u64))) != (0u64)) {
			x4 = x4 | 1u32.wrapping_shl(x5 as u32);
		}
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `sk_label_slot`.
pub(super) unsafe fn if1e07663626b592f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i82d5e9f9a24ae36f(l, lid0, live, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn if1ec18b7a096dad7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i99de6788ab3190e5(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = i2479ca07a84346ca(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `po_cols`.
pub(super) unsafe fn if1f4199c45f5fdfe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: &mut R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x5, mut x6, mut x9] = [Z2; 3];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x5 = t0;
	x6 = ic9fb086fe5f7ba05(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(1u32);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	x7 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x7);
		let t4 = clt_r(t3, x6);
		let t5 = splat(if x7 < 16u32 { u32::MAX } else { 0 });
		let t6 = t4 & t5;
		t2 = t2 & t6;
		if !any(&t2) { break; }
		x9 = i4ec000103e886063(l, lid0, t2, x0, x1b, x1i, x2, x7, &mut x8);
		let t7 = splat(4u32);
		let t8 = ceq_r(x9, t7);
		let t9 = splat(5u32);
		let t10 = ceq_r(x9, t9);
		let t11 = t8 | t10;
		let t12 = t2 & t11;
		{
			let t13 = splat(1u32.wrapping_shl(x7 as u32));
			let t14 = x5 | t13;
			x5 = bsl_r(t12, t14, x5);
		}
		let t15 = t2 & !t11;
		if any(&t15) {
			let t16 = ceq_r(x9, t1);
			let t17 = t15 & t16;
			let mut t18: R<2> = t16;
			if any(&t17) {
				let t19 = i14edca7021cd8e9a(l, lid0, t17, x0, x1b, x1i, x8, x3);
				t18 = bsl_r(t17, t19, t18);
			}
			let t20 = t15 & t18;
			{
				let t21 = splat(1u32.wrapping_shl(x7 as u32));
				let t22 = x5 | t21;
				x5 = bsl_r(t20, t22, x5);
			}
			let t23 = t15 & !t18;
			{
				let t24 = ceq_r(x9, t1);
				let t25 = t23 & t24;
				{
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t25, t0, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				}
			}
		}
		let t26 = t2 & live;
		let t27 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `po_cost`.
#[inline]
pub(super) unsafe fn if221452dd2da9702(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = ie97479e23b5acb05(l, lid0, live, a0, 65536u64);
	res = i3945503ec1602e5e(l, lid0, live, t0, a1);
	return res;
}

/// `wave_head_header_items_n`.
#[inline]
pub(super) unsafe fn if23ca973d757a213(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}


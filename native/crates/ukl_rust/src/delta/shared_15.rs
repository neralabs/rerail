//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_group_remove`.
pub(super) unsafe fn id4e6f71a33b30daf(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let mut x13 = Z4;
	let mut live = splat(u32::MAX);
	x9 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x3, x4);
	if ((x9) == (0u32)) {
		return;
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) != (3u64)) {
		if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
		} else {
			let t0 = iota(x6);
			let t1 = Z2;
			let t2 = ceq_r(t0, t1);
			let t3 = live & t2;
			if any(&t3) {
				i5cf16e9b2b955266(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		return;
	}
	x10 = (x0 as *const u64).read_unaligned();
	let t4: u32;
	if ((x10) < (((x9) as u64))) {
		t4 = x10 as u32;
	} else {
		t4 = x9;
	}
	x11 = t4;
	x12 = x6;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7 = clt_r(t5, t6);
		if !all(&t7) { break; }
		let t8 = splat(x4);
		let t9 = splat(1u32);
		let t10 = i1ece14676a3f0859(l, lid0, splat(u32::MAX), x3, t8, t5, t9);
		let t11: R<2> = lo(t10);
		let t12 = splat(x2);
		let t13 = splat(x5);
		let t14 = ia6212ce1aa3e40ac(l, lid0, splat(u32::MAX), x1, t12, t11, t13);
		x13 = ia759442367c80db3(l, lid0, splat(u32::MAX), t14);
		let t15 = ice2ec0769c6f4f4a(l, lid0, splat(u32::MAX), x13);
		let t16 = i9d70ab63abee4082(l, lid0, splat(u32::MAX), x13);
		let t17: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t16[r])))));
		i5913919535e29cd7(l, lid0, splat(u32::MAX), x0.wrapping_add(336usize), t15, t17);
		let t18 = id3920262b53e903a(l, lid0, splat(u32::MAX), x13);
		let t19 = i43d0fbee369d1fce(l, lid0, splat(u32::MAX), x13);
		let t20 = ib0878767ac240d2f(l, lid0, splat(u32::MAX), t18, t19);
		iaff159e42d515186(l, lid0, splat(u32::MAX), x0.wrapping_add(51536usize), t20);
		x12 = x12.wrapping_add(x7);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x12);
		let t23 = splat(x11);
		let t24 = clt_r(t22, t23);
		t21 = t21 & t24;
		if !any(&t21) { break; }
		let t25: R<4>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x3, x4, x12.wrapping_add(j as u32), 1u32);
				t27[j] = vgetq_lane_u32::<0>(t29[0]);
				t27[8 + j] = vgetq_lane_u32::<0>(t29[2]);
			}
			t25 = regs4(t27);
		} else {
			let t30 = splat(x4);
			let t31 = splat(1u32);
			t25 = i1ece14676a3f0859(l, lid0, t21, x3, t30, t22, t31);
		}
		let t32: R<2> = lo(t25);
		let t33 = splat(x2);
		let t34 = splat(x5);
		let t35 = ia6212ce1aa3e40ac(l, lid0, t21, x1, t33, t32, t34);
		let t36: R<4>;
		let t37 = bits(&t21);
		if t37.count_ones() <= 2 {
			let t38 = words4(t35);
			let mut t39 = [0u32; 16];
			let mut t40 = t37;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i82d5e9f9a24ae36f(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as i64);
				let t42: u64 = t41;
				t39[j] = t42 as u32;
				t39[8 + j] = (t42 >> 32) as u32;
			}
			t36 = regs4(t39);
		} else {
			t36 = ia759442367c80db3(l, lid0, t21, t35);
		}
		x13 = t36;
		let t43: R<2>;
		let t44 = bits(&t21);
		if t44.count_ones() <= 2 {
			let t45 = words4(x13);
			let mut t46 = [0u32; 8];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = if13626cb31185d47(l, lid0, splat(u32::MAX), (t45[8 + j] as u64) << 32 | t45[j] as u64);
				t46[j] = t48;
			}
			t43 = regs2(t46);
		} else {
			t43 = ice2ec0769c6f4f4a(l, lid0, t21, x13);
		}
		let t49: R<2>;
		let t50 = bits(&t21);
		if t50.count_ones() <= 2 {
			let t51 = words4(x13);
			let mut t52 = [0u32; 8];
			let mut t53 = t50;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i64c2240d64edb36c(l, lid0, splat(u32::MAX), (t51[8 + j] as u64) << 32 | t51[j] as u64);
				t52[j] = t54 as u32;
			}
			t49 = regs2(t52);
		} else {
			t49 = i9d70ab63abee4082(l, lid0, t21, x13);
		}
		let t55: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t49[r])))));
		i5913919535e29cd7(l, lid0, t21, x0.wrapping_add(336usize), t43, t55);
		let t56: R<2>;
		let t57 = bits(&t21);
		if t57.count_ones() <= 2 {
			let t58 = words4(x13);
			let mut t59 = [0u32; 8];
			let mut t60 = t57;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = i9c95cad1ff42e2de(l, lid0, splat(u32::MAX), (t58[8 + j] as u64) << 32 | t58[j] as u64);
				t59[j] = t61;
			}
			t56 = regs2(t59);
		} else {
			t56 = id3920262b53e903a(l, lid0, t21, x13);
		}
		let t62: R<2>;
		let t63 = bits(&t21);
		if t63.count_ones() <= 2 {
			let t64 = words4(x13);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i57e3d928ef3cb995(l, lid0, splat(u32::MAX), (t64[8 + j] as u64) << 32 | t64[j] as u64);
				t65[j] = t67;
			}
			t62 = regs2(t65);
		} else {
			t62 = i43d0fbee369d1fce(l, lid0, t21, x13);
		}
		let t68: R<2>;
		let t69 = bits(&t21);
		if t69.count_ones() <= 2 {
			let t70 = words2(t56);
			let t71 = words2(t62);
			let mut t72 = [0u32; 8];
			let mut t73 = t69;
			while t73 != 0 {
				let j = t73.trailing_zeros() as usize;
				t73 &= t73 - 1;
				let t74 = i1e17bc04b79df553(l, lid0, splat(u32::MAX), t70[j], t71[j]);
				t72[j] = t74;
			}
			t68 = regs2(t72);
		} else {
			t68 = ib0878767ac240d2f(l, lid0, t21, t56, t62);
		}
		iaff159e42d515186(l, lid0, t21, x0.wrapping_add(51536usize), t68);
		let t75 = t21 & live;
		x12 = x12.wrapping_add(x7);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t76 = iota(x6);
		let t77 = Z2;
		let t78 = ceq_r(t76, t77);
		let t79 = live & t78;
		{
			if any(&t79) { (x0 as *mut u64).write_unaligned(x10.wrapping_sub(x11 as u64)); }
		}
	}
	if ((x11) != (0u32)) {
		x14 = x6;
		loop {
			let t80 = iota(x14);
			let t81 = splat(256u32);
			let t82 = clt_r(t80, t81);
			if !all(&t82) { break; }
			let t83 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let t84 = vmovl_u8(vld1_u8(t83.add(0)));
			let t85: R<2> = R([vmovl_u16(vget_low_u16(t84)), vmovl_u16(vget_high_u16(t84))]);
			let t86 = splat(32u32);
			let t87 = cle_r(t85, t86);
			if any(&t87) {
				let t88 = i8023114378e37f59(l, lid0, t87, x0, t80);
				let t89 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t87) {
					stjf_u8(t88, |j| (t89 as *mut u8).add(j));
				} else {
					stj_u8(t87, t88, |j| (t89 as *mut u8).add(j) as *mut u8);
				}
			}
			x14 = x14.wrapping_add(x7);
		}
		let mut t90 = live;
		loop {
			let t91 = iota(x14);
			let t92 = splat(256u32);
			let t93 = clt_r(t91, t92);
			t90 = t90 & t93;
			if !any(&t90) { break; }
			let t94 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let mut t95: R<2>;
			if all(&t90) {
				let t96 = vmovl_u8(vld1_u8(t94.add(0)));
				t95 = R([vmovl_u16(vget_low_u16(t96)), vmovl_u16(vget_high_u16(t96))]);
			} else {
				let t97 = ix_on(t90, t91);
				t95 = ld_u8(x0.wrapping_add(80usize) as *const u8, t97, 1);
			}
			let t98 = splat(32u32);
			let t99 = cle_r(t95, t98);
			let t100 = t90 & t99;
			if any(&t100) {
				let t101 = i8023114378e37f59(l, lid0, t100, x0, t91);
				let t102 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t100) {
					stjf_u8(t101, |j| (t102 as *mut u8).add(j));
				} else {
					stj_u8(t100, t101, |j| (t102 as *mut u8).add(j) as *mut u8);
				}
			}
			let t103 = t90 & live;
			x14 = x14.wrapping_add(x7);
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
}

/// `text_unicode`.
pub(super) unsafe fn id4ed996bcf8583a1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t1 & t5;
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = x2 + t8;
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = words2(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words2(x4);
					t16[j] = x4_j as u32;
					x4 = regs2(t16);
				}
				break;
			}
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21 = cne_r(t19, t20);
			let t22 = t17 & t21;
			t10 = t10 & t22;
			if !any(&t10) { break; }
			let t23 = t10 & live;
			let t24 = x4;
			x4 = x4 - t23;
		}
		let t25 = clt_r(x4, t0);
		let mut t26 = Z2;
		let t27 = t7 & t25;
		let t28 = t7 & !t25;
		{
			let t29 = x4 + t8;
			t26 = bsl_r(t27, t29, t26);
		}
		{
			t26 = bsl_r(t28, x4, t26);
		}
		x5 = bsl_r(t7, t26, x5);
	}
	let t30 = live & !t6;
	if any(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31: R<2>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = words2(x2);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = regs2(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = ia06205cb649db67e(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = bsl_r(t30, t31, x5);
		x4 = bsl_r(t30, t31, x4);
		let t38 = splat(4294967295u32);
		let t39 = ceq_r(x4, t38);
		let t40 = t30 & t39;
		{
			res = bsl_r(t40, t38, res);
			live = live & !t40;
		}
	}
	if any(&live) {
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words2(x3);
			let t44 = words2(x4);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i9a2495a57453add1(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = regs2(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i3e28a35b8784092f(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t49 = splat(4294967295u32);
		let t50 = ceq_r(x6, t49);
		let t51 = live & t50;
		{
			res = bsl_r(t51, t49, res);
			live = live & !t51;
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53 = cge_r(x6, t52);
			let t54 = splat(56320u32);
			let t55 = clt_r(x6, t54);
			let t56 = t53 & t55;
			let t57 = splat(1u32);
			let t58 = x5 + t57;
			let t59 = clt_r(t58, t0);
			let t60 = t56 & t59;
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64 = ceq_r(t62, t63);
			let t65 = t60 & t64;
			let t66 = x5 + t57;
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70 = ceq_r(t68, t69);
			let t71 = t65 & t70;
			let t72 = live & t71;
			if any(&t72) {
				let t73 = splat(2u32);
				let t74 = x5 + t73;
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words2(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = regs2(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = ia06205cb649db67e(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82 = ceq_r(x7, t49);
				let mut t83 = Z2;
				let t84 = t72 & t82;
				let t85 = t72 & !t82;
				{
					t83 = bsl_r(t84, t49, t83);
				}
				if any(&t85) {
					let t86 = x5 + t73;
					let t87: R<2>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = words2(t86);
						let t90 = words2(x7);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i9a2495a57453add1(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i3e28a35b8784092f(l, lid0, t85, t94, t86, x7);
					}
					t83 = bsl_r(t85, t87, t83);
				}
				x8 = t83;
				let t95 = cge_r(x8, t54);
				let t96 = splat(57344u32);
				let t97 = clt_r(x8, t96);
				let t98 = t95 & t97;
				let t99 = t72 & t98;
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t99, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t100 = x6 - t52;
					let t101: R<2> = R(core::array::from_fn(|r| vshlq_u32(t100[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t102 = splat(65536u32);
					let t103 = t102 + t101;
					let t104 = x8 - t54;
					let t105 = t103 + t104;
					res = bsl_r(t99, t105, res);
					live = live & !t99;
				}
			}
			if any(&live) {
				let t106: R<2>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = words2(x6);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = regs2(t109);
				} else {
					t106 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t112 = Z2;
				let t113 = live & t106;
				let t114 = live & !t106;
				{
					t112 = bsl_r(t113, x6, t112);
				}
				{
					t112 = bsl_r(t114, t49, t112);
				}
				res = bsl_r(live, t112, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn id4f1d0fb765d29fc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t0, 64);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u64(x0b as *const u8, t2, 64);
	res = iafb2cfadabd7f763(l, lid0, live, t3, x1, x2);
	return res;
}

/// `kctx`.
pub(super) unsafe fn id589ca3b593926d4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = a0;
	x1_8 = a1;
	x1_12 = a2;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn id5a932b1465afc85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = icaf6156530ff21ea(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn id5db5c6602de181a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 != 0u64;
	if t0 {
		t0 = (x2 as *const u32).read_unaligned() == 4294967295u32;
	}
	let t1: *const u8;
	if t0 {
		t1 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(320usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `consolidate_header_inner`.
pub(super) unsafe fn id5f34aa184b4acaa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(0usize), 1u32);
	}
}

/// `cache_hash`.
pub(super) unsafe fn id5f3bfe3600ac355(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: *const u8) -> R<2> {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t1: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t2 = splat(t1 as u32);
	let t3 = splat((t1 >> 32) as u32);
	let t4 = x0 ^ t2;
	let t5 = cat_w(t4, lo(t3));
	x5 = t5 * splat64(11400714819323198485u64);
	x5 = x5 ^ splat64(x3.wrapping_mul(14029467366897019727u64));
	let t6 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t6;
	let t7 = shr64(x5, 32u64 as u32);
	res = lo(t7);
	return res;
}

/// `replace_rows_replace_items_inner`.
pub(super) unsafe fn id6263c20656af2f2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0f7d46afe00846ee(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0f7d46afe00846ee(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_hash`.
pub(super) unsafe fn id77c983134412fd8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32) -> R<4> {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x0, x1, x2, (x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t1 = splat64(x0 as usize as u64);
		x5 = icc0936314fd6ce59(l, lid0, splat(u32::MAX), t1, 0u32, x5, t0);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `sk_labels_begin`.
pub(super) unsafe fn id84be3b65dfadb76(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `ix_ordered`.
#[inline]
pub(super) unsafe fn id89867702cc00b69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i3e218a46fd516bc2(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `k0_walk`.
pub(super) unsafe fn id8b78c3e4f938687(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z2; 16];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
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
		let t8 = Z2;
		x6 = t8;
		x7 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = t9 & t10;
			if !any(&t9) { break; }
			let t11 = i9171fdd4555ea32a(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = t9 & t13;
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = Z2;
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
			x7 = i6626f76e0bd068db(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = live & t22;
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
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
			let t27 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = live & t28;
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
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
				let t33 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = live & t34;
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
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
						x9 = i24d851fed0fb3c4f(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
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
						let t43 = bits(&live);
						if t43.count_ones() <= 2 {
							let t44 = words4((*x0)[21]);
							let t45 = words2(x2);
							let t46 = words4(x8);
							let mut t47 = t43;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 0u32, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[j] as usize).wrapping_mul(1) as u64) as i64, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64, 0i64, 0i64, 0i64);
							}
						} else {
							let t48 = cat_w(lo(x2), Z2);
							let t49 = splat64(0i64 as u64);
							ifba7792ff4535f2b(l, lid0, live, x1b, x1i, 0u32, (*x0)[21], t48, x8, 0i64, t49, t49);
						}
						x10 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x5, 30u32);
						let t50 = cne_r(x10, t7);
						let t51 = live & t50;
						if any(&t51) {
							let mut t52 = t51;
							loop {
								let t53 = splat((-1i32) as u32);
								x11 = i674f1c8a16cdf34b(l, lid0, t52, &mut (*x0), x1b, x1i, x2, t53, x10, &mut (*x3));
								let t54 = cne_r(x11, t7);
								let t55 = t52 & t54;
								{
									res = bsl_r(t55, x11, res);
									live = live & !t55;
								}
								t52 = t52 & live;
								if any(&t52) {
									let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t52 = t52 & t56;
								}
								if !any(&t52) { break; }
							}
						}
						if any(&live) {
							x12 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x2, 27u32);
							let t57 = ceq_r(x12, t7);
							let t58 = live & t57;
							{
								res = bsl_r(t58, t7, res);
								live = live & !t58;
							}
							if any(&live) {
								let t59 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x12);
								let t60 = splat(23u32);
								let t61 = cne_r(t59, t60);
								let t62 = live & t61;
								if any(&t62) {
									let mut t63 = t62;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t63, x12, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t64 = splat(8u32);
										res = bsl_r(t63, t64, res);
										live = live & !t63;
										t63 = t63 & live;
										if any(&t63) {
											let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t63 = t63 & t65;
										}
										if !any(&t63) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									x14 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x12);
									let mut t66 = live;
									loop {
										let t67 = cne_r(x14, t7);
										t66 = t66 & t67;
										if !any(&t66) { break; }
										let mut t68 = Z2;
										let t69 = i8e84bd9ea86c3364(l, lid0, t66, &mut (*x0), x14);
										let t70 = !t69;
										let t71 = t66 & t70;
										if any(&t71) {
											t68 = t68 | t71;
										}
										let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t66[r], live[r]), t68[r])));
										if any(&t72) {
											x15 = i26389103b56b3f6b(l, lid0, t72, &mut (*x0), x14);
											let t73 = splat(25u32);
											let t74 = ceq_r(x15, t73);
											let t75 = t72 & t74;
											if any(&t75) {
												let mut t76 = t75;
												loop {
													let t77 = (*x0)[22];
													x16 = i12ed893f20686b5c(l, lid0, t76, &mut (*x0), x1b, x1i, x2, x13, t77, x14, &mut (*x3));
													let t78 = cne_r(x16, t7);
													let t79 = t76 & t78;
													{
														res = bsl_r(t79, x16, res);
														live = live & !t79;
													}
													t76 = t76 & live;
													if any(&t76) {
														let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t76 = t76 & t80;
													}
													if !any(&t76) { break; }
												}
											}
											let t81 = t72 & !t74;
											if any(&t81) {
												let t82 = splat(26u32);
												let t83 = ceq_r(x15, t82);
												let t84 = t81 & t83;
												if any(&t84) {
													x17 = ic314471a03fce3c3(l, lid0, t84, &mut (*x0), x14, 33u32);
													let t85 = ceq_r(x17, t7);
													let t86 = t84 & t85;
													if any(&t86) {
														let mut t87 = t86;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t87, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t88 = splat(9u32);
															res = bsl_r(t87, t88, res);
															live = live & !t87;
															t87 = t87 & live;
															if any(&t87) {
																let t89 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t87 = t87 & t89;
															}
															if !any(&t87) { break; }
														}
													}
													let t90: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t84[r], live[r]), t68[r])));
													if any(&t90) {
														let t91 = i26389103b56b3f6b(l, lid0, t90, &mut (*x0), x17);
														let t92 = cne_r(t91, t73);
														let t93 = t90 & t92;
														if any(&t93) {
															let mut t94 = t93;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t94, x17, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t95 = splat(10u32);
																res = bsl_r(t94, t95, res);
																live = live & !t94;
																t94 = t94 & live;
																if any(&t94) {
																	let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t94 = t94 & t96;
																}
																if !any(&t94) { break; }
															}
														}
														let t97: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t90[r], live[r]), t68[r])));
														if any(&t97) {
															let mut t98 = t97;
															loop {
																let t99 = (*x0)[23];
																x18 = i12ed893f20686b5c(l, lid0, t98, &mut (*x0), x1b, x1i, x2, x13, t99, x17, &mut (*x3));
																let t100 = cne_r(x18, t7);
																let t101 = t98 & t100;
																{
																	res = bsl_r(t101, x18, res);
																	live = live & !t101;
																}
																t98 = t98 & live;
																if any(&t98) {
																	let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t98 = t98 & t102;
																}
																if !any(&t98) { break; }
															}
														}
													}
												}
												let t103 = t81 & !t83;
												if any(&t103) {
													let t104 = splat(27u32);
													let t105 = ceq_r(x15, t104);
													let t106 = t103 & t105;
													if any(&t106) {
														x19 = ic314471a03fce3c3(l, lid0, t106, &mut (*x0), x14, 35u32);
														let t107 = ceq_r(x19, t7);
														let t108 = t106 & t107;
														if any(&t108) {
															let mut t109 = t108;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t109, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t110 = splat(11u32);
																res = bsl_r(t109, t110, res);
																live = live & !t109;
																t109 = t109 & live;
																if any(&t109) {
																	let t111 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t109 = t109 & t111;
																}
																if !any(&t109) { break; }
															}
														}
														let t112: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t106[r], live[r]), t68[r])));
														if any(&t112) {
															let t113 = sx64(x13);
															let t114 = i22cef3328d9f3b3f(l, lid0, t112, &mut (*x0), x19);
															let t115 = bits(&t112);
															if t115.count_ones() <= 2 {
																let t116 = words4((*x0)[21]);
																let t117 = words2(x2);
																let t118 = words4(t113);
																let t119 = words4((*x0)[24]);
																let t120 = words4(t114);
																let mut t121 = t115;
																while t121 != 0 {
																	let j = t121.trailing_zeros() as usize;
																	t121 &= t121 - 1;
																	i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, ((t116[8 + j] as u64) << 32 | t116[j] as u64) as i64, ((t117[j] as usize).wrapping_mul(1) as u64) as i64, ((t118[8 + j] as u64) << 32 | t118[j] as u64) as i64, (-1i32) as i64, ((t119[8 + j] as u64) << 32 | t119[j] as u64) as i64, ((t120[8 + j] as u64) << 32 | t120[j] as u64) as i64);
																}
															} else {
																let t122 = cat_w(lo(x2), Z2);
																ifba7792ff4535f2b(l, lid0, t112, x1b, x1i, 1u32, (*x0)[21], t122, t113, (-1i32) as i64, (*x0)[24], t114);
															}
															x20 = 0u32;
															let mut t123 = t112;
															loop {
																let t124 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t123 = t123 & t124;
																if !any(&t123) { break; }
																let t125: u32;
																if ((x20) == (0u32)) {
																	t125 = 34u32;
																} else {
																	t125 = 36u32;
																}
																x21 = ic314471a03fce3c3(l, lid0, t123, &mut (*x0), x14, t125);
																let t126 = ceq_r(x21, t7);
																let t127 = t123 & t126;
																if any(&t127) {
																	let mut t128 = t127;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t128, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t129 = splat(12u32);
																		res = bsl_r(t128, t129, res);
																		live = live & !t128;
																		t128 = t128 & live;
																		if any(&t128) {
																			let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t128 = t128 & t130;
																		}
																		if !any(&t128) { break; }
																	}
																}
																let t131 = t123 & live;
																if any(&t131) {
																	let t132 = sx64(x13);
																	let t133 = bits(&t131);
																	if t133.count_ones() <= 2 {
																		let t134 = words4((*x0)[21]);
																		let t135 = words2(x2);
																		let t136 = words4(t132);
																		let t137 = words2(x21);
																		let mut t138 = t133;
																		while t138 != 0 {
																			let j = t138.trailing_zeros() as usize;
																			t138 &= t138 - 1;
																			i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t134[8 + j] as u64) << 32 | t134[j] as u64) as i64, ((t135[j] as usize).wrapping_mul(1) as u64) as i64, ((t136[8 + j] as u64) << 32 | t136[j] as u64) as i64, (-1i32) as i64, x20 as i64, ((t137[j] as usize).wrapping_mul(1) as u64) as i64);
																		}
																	} else {
																		let t139 = cat_w(lo(x2), Z2);
																		let t140 = splat64((x20 as i64) as u64);
																		let t141 = cat_w(lo(x21), Z2);
																		ifba7792ff4535f2b(l, lid0, t131, x1b, x1i, 2u32, (*x0)[21], t139, t132, (-1i32) as i64, t140, t141);
																	}
																	let mut t142 = t131;
																	loop {
																		x22 = i9b3c2caa9de92fcc(l, lid0, t142, &mut (*x0), x1b, x1i, x21, &mut (*x3));
																		let t143 = cne_r(x22, t7);
																		let t144 = t142 & t143;
																		{
																			res = bsl_r(t144, x22, res);
																			live = live & !t144;
																		}
																		t142 = t142 & live;
																		if any(&t142) {
																			let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t142 = t142 & t145;
																		}
																		if !any(&t142) { break; }
																	}
																}
																let t146 = t123 & live;
																let t147 = x20;
																x20 = x20.wrapping_add(1u32);
																t123 = t123 & live;
															}
														}
													}
													let t148 = t103 & !t105;
													if any(&t148) {
														let mut t149 = t148;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t149, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t150 = splat(13u32);
															res = bsl_r(t149, t150, res);
															live = live & !t149;
															t149 = t149 & live;
															if any(&t149) {
																let t151 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t149 = t149 & t151;
															}
															if !any(&t149) { break; }
														}
													}
												}
											}
											let t152: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t72[r], live[r]), t68[r])));
											if any(&t152) {
												let t153 = x13;
												x13 = x13 - t152;
											}
										}
										let t154 = t66 & live;
										let t155 = i6626f76e0bd068db(l, lid0, t154, &mut (*x0), x12, x14);
										x14 = bsl_r(t154, t155, x14);
										t66 = t66 & live;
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

/// `order_open_items_inner`.
pub(super) unsafe fn id936cc5c422c2c56(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibead4ddb914da01d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibead4ddb914da01d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `named_row`.
pub(super) unsafe fn id93ab289ad30e0cd(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [0u8; 12];
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 3] = [Z2; 3];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a1);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a2);
	x5 = Z2;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t0: u32 = ((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x8);
			let t1 = splat(a3 as u32);
			let t2 = splat(t0);
			let t3 = i82205ec7756e7dbc(l, lid0, live, arg0, t1, x2, t2);
			let t4 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t4] = bsl_w(live, t3, x7[t4]);
			let t5 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t6 = a4 as u32;
		let t7 = i211768decfaebef3(l, lid0, live, arg0, t6, &mut x7, &mut x9);
		let t8 = live & t7;
		{
			let t9 = splat(1u32.wrapping_shl(x6 as u32));
			let t10 = x5 | t9;
			x5 = bsl_r(t8, t10, x5);
			let t11 = iota(x3i);
			let t12 = words2(t11);
			stj_u32(t8, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 12));
		}
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn id9880e14d048917a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0d21aa6378918d48(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn id99151583d553e8f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x7 = lda_u32(t4, live);
	x8 = i20806e5a1a1214f9(l, lid0, live, x0, x4, x6);
	let t5: R<4>;
	let t6 = bits(&live);
	let t7 = words4(x0);
	let t8 = words2(x8);
	let t9 = words2(x7);
	let t10 = words2(x5);
	let mut t11 = [0u32; 16];
	let mut t12 = t6;
	while t12 != 0 {
		let j = t12.trailing_zeros() as usize;
		t12 &= t12 - 1;
		let t13 = ic8eea3aa1b823a87(l, lid0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], t9[j], t10[j]);
		t11[j] = vgetq_lane_u32::<0>(t13[0]);
		t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
	}
	t5 = regs4(t11);
	x9 = t5;
	res = x9;
	return res;
}

/// `keys_of`.
pub(super) unsafe fn id9d23cc5afbd9b0a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 184] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 184];
	let mut x2: u32 = 0;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: [u8; 184] = [0u8; 184];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = i20fd5c7dce12d036(l, lid0, live, x0);
	x3 = 0i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
		x5 = i0b6ba7e4077188ea(l, lid0, live, a0, x4, t0);
		x6 = x5 == x2;
		x7 = 0u32;
		loop {
			let mut t1: bool = x7 < x5;
			if t1 {
				t1 = x6;
			}
			if !t1 { break; }
			x6 = ((x1.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x7;
			let t2 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let mut t3: bool = x3;
		if !t3 {
			t3 = x6;
		}
		x3 = t3;
		let t4 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(4usize).wrapping_add((t4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x5);
		let t5 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t6: bool = x2 <= 8u32;
	if t6 {
		t6 = !x3;
	}
	if t6 {
		x8 = 0u32;
		loop {
			if !(x8 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x8);
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(4usize).wrapping_add((t8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 184]).read_unaligned();
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn idba3517b20a6818b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words2(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7 = clt_r(x0, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t10 = splat(192u32);
			let t11 = t10 | t9;
			let t12 = splat(63u32);
			let t13 = x0 & t12;
			let t14 = t0 | t13;
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(t14[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t16 = t11 | t15;
			let t17 = iota(x1i);
			let t18 = words2(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = bsl_r(t8, t19, res);
			live = live & !t8;
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21 = clt_r(x0, t20);
			let t22 = live & t21;
			if any(&t22) {
				let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t24 = splat(224u32);
				let t25 = t24 | t23;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t27 = splat(63u32);
				let t28 = t26 & t27;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t31 = t25 | t30;
				let t32 = x0 & t27;
				let t33 = t0 | t32;
				let t34: R<2> = R(core::array::from_fn(|r| vshlq_u32(t33[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t35 = t31 | t34;
				let t36 = iota(x1i);
				let t37 = words2(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = bsl_r(t22, t38, res);
				live = live & !t22;
			}
			if any(&live) {
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t40 = splat(240u32);
				let t41 = t40 | t39;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t43 = splat(63u32);
				let t44 = t42 & t43;
				let t45 = t0 | t44;
				let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t47 = t41 | t46;
				let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t49 = t48 & t43;
				let t50 = t0 | t49;
				let t51: R<2> = R(core::array::from_fn(|r| vshlq_u32(t50[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t52 = t47 | t51;
				let t53 = x0 & t43;
				let t54 = t0 | t53;
				let t55: R<2> = R(core::array::from_fn(|r| vshlq_u32(t54[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t56 = t52 | t55;
				let t57 = iota(x1i);
				let t58 = words2(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = bsl_r(live, t59, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `rr_of`.
pub(super) unsafe fn idbdb701b7e3bab3e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	if90ce4306912dfb4(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(32usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `layer_get`.
#[inline]
pub(super) unsafe fn idbe9467dddd04711(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	ied0335fec0661bcb(l, lid0, live, a0, 1u32);
	res = idffe825b81b7c7dd(l, lid0, live, a1, x1, x2);
	return res;
}

/// `order_rank_inner`.
pub(super) unsafe fn idc3c128ccc75dc6b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = i1e1976674f5819b7(l, lid0, live, arg0, arg1, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i3e9503474fa25b8f(l, lid0, live, t11.as_ptr());
		let t13 = i46ae2be9bd83fe91(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(92usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15 = t14 * t13;
		let t16 = splat(t12);
		let t17 = t16 + t15;
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()));
		let t19 = words2(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `src_diff`.
pub(super) unsafe fn idd5462b4c34a1d04(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i529b6981f76f2f69(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = ic7614a969a5f1f40(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let mut t3 = Z2;
	let t4 = live & x3;
	let t5 = live & !x3;
	{
		let t6 = splat((-1i32) as u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(1i32 as u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `state_first`.
#[inline]
pub(super) unsafe fn ide3eea2d640c05ea(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i29449ef87ecca910(l, lid0, live, arg0, x1, x2, x3);
	res = iaf8702e59c98be71(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn ide852d724afa2979(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i20d14bc56b1efc2d(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
			}
			t15 = regs4(t19);
		} else {
			let t22 = splat(5u32);
			t15 = iafb2cfadabd7f763(l, lid0, live, t14, x3, t22);
		}
		let t23: R<2> = lo(t15);
		x4 = t7 + t23;
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 64);
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words4(t25);
			let t29 = words2(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
			}
			t26 = regs4(t30);
		} else {
			let t33 = splat(3u32);
			t26 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t33);
		}
		x5 = lo(t26);
		x6 = x4;
		x7 = x4 + x5;
		let mut t34 = live;
		loop {
			let t35 = clt_r(x6, x7);
			t34 = t34 & t35;
			if !any(&t34) { break; }
			let t36 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32(-1))));
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t37, 64);
			i44c231b308580042(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 64);
			let t41: R<4>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = words4(t40);
				let t44 = words2(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[2]);
				}
				t41 = regs4(t45);
			} else {
				let t48 = splat(1u32);
				t41 = iafb2cfadabd7f763(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<2> = lo(t41);
			let t50 = clt_r(t49, x2);
			let t51 = t34 & t50;
			{
				let t52 = splat(1u32);
				let t53 = x8 + t52;
				x6 = bsl_r(t51, t53, x6);
			}
			let t54 = t34 & !t50;
			{
				x7 = bsl_r(t54, x8, x7);
			}
		}
		let t55 = x4 + x5;
		let t56 = clt_r(x6, t55);
		let t57 = live & t56;
		let mut t58: R<2> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 64);
			let t61: R<4>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = words4(t60);
				let t64 = words2(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[2]);
				}
				t61 = regs4(t65);
			} else {
				let t68 = splat(1u32);
				t61 = iafb2cfadabd7f763(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<2> = lo(t61);
			let t70 = ceq_r(t69, x2);
			t58 = bsl_r(t57, t70, t58);
		}
		res = bsl_r(live, t58, res);
		live = live & !live;
	}
	res
}

/// `desc_row`.
pub(super) unsafe fn idfa1a83c27d7ed48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `merge_header_items_n`.
#[inline]
pub(super) unsafe fn idfc176ee4725f05b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_next`.
pub(super) unsafe fn idfd99ab8a85b85a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t2 = live & t1;
	{
		let t3 = Z2;
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t5 = splat(1u32);
		let t6 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9 = cne_r(x3, t8);
		let t10: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[r])));
		let t11 = live & t10;
		if any(&t11) {
			let t12 = splat(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = Z2;
				let t20 = t16 & t18;
				let t21 = t16 & !t18;
				{
					let t22 = splat(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = Z2;
					let t26 = t21 & t24;
					let t27 = t21 & !t24;
					{
						let t28 = splat(3u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						let t29 = splat(4u32);
						t25 = bsl_r(t27, t29, t25);
					}
					t19 = bsl_r(t21, t25, t19);
				}
				t14 = bsl_r(t16, t19, t14);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
				let t34 = t32 & t33;
				t30 = t30 & t34;
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t36 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t40 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t39;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t41 = t30 & live;
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = live & !t11;
		}
		if any(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
			let t44 = live & t43;
			if any(&t44) {
				let t45 = iccbc0c3bac0a0114(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = live & !t44;
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t50: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r])));
				let t51: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r])));
				let t52: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r])));
				let t53: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r])));
				let t54: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r])));
				let t55: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r])));
				let t56 = t55;
				't57: {
					let t58: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z))));
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = iccbc0c3bac0a0114(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = live & !t58;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1)))));
					if any(&t61) {
						let t62 = iccbc0c3bac0a0114(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = live & !t61;
					}
					let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2)))));
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = iccbc0c3bac0a0114(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = live & !t63;
					}
					let t66: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3)))));
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = iccbc0c3bac0a0114(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = live & !t66;
					}
					let t69: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4)))));
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = iccbc0c3bac0a0114(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = live & !t69;
					}
					let t72: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5)))));
					if any(&t72) {
						let t73 = id4ed996bcf8583a1(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = Z2;
						let t77 = t72 & t75;
						let t78 = t72 & !t75;
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any(&t78) {
							let t79 = iccbc0c3bac0a0114(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = live & !t72;
					}
					let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6)))));
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t82 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t5;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t83 = iccbc0c3bac0a0114(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = live & !t80;
					}
				}
			}
		}
	}
	res
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn idffe825b81b7c7dd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ifb775c7899067a58(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn ie00bdf17a9f084ef(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ib08d0af99551e023(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `side_b`.
pub(super) unsafe fn ie0aca342e0e9e438(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `docs_seal`.
#[inline]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `span_at`.
#[inline]
pub(super) unsafe fn ie0ed307f4b175115(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x1 & (!x2.wrapping_sub(1u32))) as i64).wrapping_add(((x0.wrapping_add((x1 as u64) as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64)) as u32;
	return res;
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn ie1307111acd75c03(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4c1727501ae4e403(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = id9d23cc5afbd9b0a(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t7.as_ptr() as *const u32).read_unaligned().wrapping_mul(t8));
		t4 = t6.wrapping_add(t9);
	}
	res = t4;
	return res;
}

/// `merge_ranges_items_inner`.
pub(super) unsafe fn ie164add1dbaa182c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7a3d0294dd52a8d0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7a3d0294dd52a8d0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `stats_of`.
pub(super) unsafe fn ie2154e8c23f0b53a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 36] {
	let mut x2 = [0u8; 36];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [u8; 36] = [0u8; 36];
	if !any(&live) { return res; }
	let t0 = ib9507f17ac7b4be4(l, lid0, live, x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	let t1 = i9d514009506246fc(l, lid0, live, x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = ieae8c45a690e4b58(l, lid0, live, x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x3 = 0u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t3: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t4 = iab27b13fd62717fc(l, lid0, live, x0, t3);
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t5 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 36]).read_unaligned();
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ie2a372baf766c48d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<4> {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		t0 = idbe9467dddd04711(l, lid0, live, x0, x1, a0);
	}
	res = t0;
	return res;
}

/// `cache_index_room`.
pub(super) unsafe fn ie2d6c786589e560b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i27e58c64bb71e7c3(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `sk_decode_cleared`.
#[inline]
pub(super) unsafe fn ie2e650408f56415c(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x4 = i544b2f19d30962d2(l, lid0, x0, x1, x2, x3, 1i32 != 0);
	if !(x4) {
		iea1a89895a6ffe6b(l, lid0, x0);
	}
	res = x4;
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ie34c4b48ba7d2636(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i38c0e33d6ec6cb7e(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(x2.wrapping_add(1u32));
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `refs_header_items_inner`.
pub(super) unsafe fn ie3a2d20b8373367f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i17c745d6183412e9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i17c745d6183412e9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn ie527b10443531526(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(328u32);
	let t3 = t2 + t1;
	res = cat_w(lo(t3), Z2);
	return res;
}

/// `merge_places_items_inner`.
pub(super) unsafe fn ie551781a8f530672(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id21287f66924857e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id21287f66924857e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_tg_agree`.
pub(super) unsafe fn ie582e0d07ffefe09(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, arg8: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = bits(&t3);
		if t4 != 0 {
		    let j = 31 - t4.leading_zeros() as usize;
		    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x0)[j]);
		}
	}
	i07563fa947a53de0(l, lid0, live);
	x3 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i07563fa947a53de0(l, lid0, live);
	res = x3;
	return res;
}

/// `consolidate_rowsout_items_n`.
pub(super) unsafe fn ie5cbd6069885764c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4c1727501ae4e403(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = id9d23cc5afbd9b0a(l, lid0, live, t0.as_ptr());
		let t7 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t5, (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}

/// `rr_entry`.
pub(super) unsafe fn ie6b064f2456bffec(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i84342b91e35797ad(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(336u32);
	let t5 = t4 + t3;
	let t6: R<2> = lo(t5);
	let t7 = (*x0)[3] + cat_w(t6, Z2);
	res = lda_u32(t7, live);
	return res;
}

/// `phase_dscan`.
pub(super) unsafe fn ie6dc338a1aad12d7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	let t0 = i09079509f58307b1(l, lid0, splat(u32::MAX), x0);
	x5 = t0.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	let t1 = splat64(0u64);
	x6 = t1;
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = x2.wrapping_add(x7);
		let t2 = iota(x8);
		let t3 = splat(x5);
		let t4 = clt_r(t2, t3);
		let mut t5 = Z4;
		let t6 = !t4;
		if any(&t4) {
			let t7: R<4>;
			if (8u32) == 8u32 && ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
				let t8 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
				let t9 = vld2q_u32((t8 as *const u32).add(0));
				let t10 = vld2q_u32((t8 as *const u32).add(8));
				t7 = R([t9.0, t10.0, t9.1, t10.1]);
			} else {
				let mut t11 = Z4;
				if ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
					let t12 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
					let t13 = (8u32 as usize) * 1;
					t11 = ldj_u64(|j| t12.add(j * t13) as *const u8);
				} else {
					let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
					let t15 = ix_on(t4, t14);
					t11 = ld_u64((x1 as *const *const u8).read_unaligned() as *const u8, t15, 1);
				}
				t7 = t11;
			}
			t5 = bsl_w(t4, t7, t5);
		}
		{
			t5 = bsl_w(t6, t1, t5);
		}
		x9 = t5;
		let t16 = i24f7515e5b43807d(l, lid0, x9, x2, x3, arg8_x4);
		let t17 = iota(0u32);
		x10_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 16);
		x10_8 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t17, 16);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x5) as u64)) {
		} else if ((x8) as u64 + 7) < ((x5) as u64) {
			let t18 = x6 + x10_0;
			let t19: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t20 = words2(t19);
			stjf_u64(t18, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t20[j] as usize * 1));
		} else {
			let t21 = splat(x5);
			let t22 = clt_r(t2, t21);
			let t23 = live & t22;
			{
				let t24 = x6 + x10_0;
				let t25: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t26 = words2(t25);
				stj_u64(t23, t24, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t26[j] as usize * 1));
			}
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t27 = iota(x2);
		let t28 = Z2;
		let t29 = cne_r(t27, t28);
		let t30 = live & t29;
		{
			live = live & !t30;
		}
		if any(&live) {
			let t31 = words4(x6);
			let t32 = bits(&live);
			if t32 != 0 { let j = 31 - t32.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned((t31[8 + j] as u64) << 32 | t31[j] as u64); }
			let t33 = words4(x6);
			let t34 = bits(&live);
			if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add(40usize) as *mut u64).write_unaligned((t33[8 + j] as u64) << 32 | t33[j] as u64); }
		}
	}
}

/// `drop_parts_header_inner`.
pub(super) unsafe fn ie6eb5e1cd0f36a2b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i704ac8abc6cffb6f(l, lid0, live, t11, t12);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i061c7744cd05c1d4(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `clif_t_ld`.
pub(super) unsafe fn ie75edc22f2c4ec81(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = i40f0a2e2ea178c11(l, lid0, live, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = i344bf3fe82f86c8c(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn ie83aca704b3666ee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = i65d3f2a85b7d1d24(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = cne_r(t16, t0);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x8, t18);
		let t20 = t17 & t19;
		t15 = t15 & t20;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23 = clt_r(t22, x8);
			t21 = t21 & t23;
			if !any(&t21) { break; }
			let t24 = cge_r(x4, x5);
			let t25 = splat(x3);
			let t26 = t25 + x4;
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t24 | t32;
			let t34 = t21 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t21 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = x4 - t36;
			t21 = t21 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t39 = ceq_r(x8, t0);
		let t40 = ceq_r(x4, x5);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `cache_index_one`.
pub(super) unsafe fn ie883873d3317f3e4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	loop {
		let t7 = splat(4u32);
		let t8 = t7 * x7;
		let t9 = splat(x3);
		let t10 = t9 + t8;
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z2;
		let t14 = cne_r(t12, t13);
		let t15 = t14 & live;
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17 = x7 + t16;
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = t17 & t18;
	}
	let t19 = splat(4u32);
	let t20 = t19 * x7;
	let t21 = splat(x3);
	let t22 = t21 + t20;
	let t23 = splat(x1);
	let t24 = words2(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `k0_index_for`.
pub(super) unsafe fn ie8c4148a3aa998d1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `sk_page_add`.
pub(super) unsafe fn ie951e060103e5fb2(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = i5bb967b4933df6de(l, lid0, splat(u32::MAX), x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ie952ef4b7529861b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x1.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_clear`.
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `text_utf8`.
pub(super) unsafe fn iea4ea46c36fcc1b9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x0) < (128u32)) {
		(x1 as *mut u32).write_unaligned(x0);
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		(x1 as *mut u32).write_unaligned((192u32 | x0.wrapping_shr(6u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(8u32 as u32));
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		(x1 as *mut u32).write_unaligned(((224u32 | x0.wrapping_shr(12u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(16u32 as u32));
		res = 3u32;
		return res;
	}
	(x1 as *mut u32).write_unaligned((((240u32 | x0.wrapping_shr(18u32 as u32)) | (128u32 | (x0.wrapping_shr(12u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(16u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(24u32 as u32));
	res = 4u32;
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
pub(super) unsafe fn iea504be7be73463c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}


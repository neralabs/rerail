//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `delta_sort_from`.
pub(super) unsafe fn ic33f2daa860d4a89(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2 = ix_on(live, t1);
	let t3 = ld_u32(x0 as *const u8, t2, 1);
	let t4 = Z2;
	let t5 = cne_r(t3, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		t6 = bsl_r(t7, x3, t6);
	}
	{
		t6 = bsl_r(t8, x2, t6);
	}
	res = t6;
	return res;
}

/// `ix_entry`.
pub(super) unsafe fn ic37c384237ff6536(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4 = t2 + t3;
	let t5 = i958261177daa9237(l, lid0, live, x0, t4, 8u32);
	let t6 = splat(120u32);
	let t7 = x2 * t6;
	res = t5 + t7;
	return res;
}

/// `k0_pass_scan_inner`.
pub(super) unsafe fn ic37d6289a661a5c5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<4>; 25] = [Z4; 25];
	let mut x28 = [[0u8; 136]; 8];
	let mut x29: [R<2>; 8] = [Z2; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z2; 8];
	let [mut x20, mut x23] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	x19 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
	x20 = splat64(9223372036854775807u64);
	x21 = 0u32;
	loop {
		if !(x21 < x19) { break; }
		x22 = x9.wrapping_add(x21);
		let t15 = iota(x22);
		let t16 = splat(x19);
		let t17 = clt_r(t15, t16);
		let mut t18: R<2> = t17;
		if any(&t17) {
			let t19: R<2>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 8];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
					t21[j] = t23;
				}
				t19 = regs2(t21);
			} else {
				let t24 = ia4ac07dfdbc72a06(l, lid0, t17, x18);
				t19 = splat(t24);
			}
			let t25: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t26 = t19 + t25;
			let t27 = ix_on(t17, t26);
			let t28 = ld_u32(x15 as *const u8, t27, 1);
			let t29 = splat(4294967295u32);
			let t30 = ceq_r(t28, t29);
			t18 = bsl_r(t17, t30, t18);
		}
		let mut t31 = Z4;
		let t32 = !t18;
		{
			let t33 = cat_w(lo(t15), Z2);
			t31 = bsl_w(t18, t33, t31);
		}
		{
			let t34 = splat64(9223372036854775807u64);
			t31 = bsl_w(t32, t34, t31);
		}
		x23 = t31;
		x23 = i7a86efdfb2349e63(l, lid0, 1u32, x23, x9, x10, arg8);
		let t35 = lt64(x23, x20);
		let mut t36 = Z4;
		let t37 = !t35;
		{
			t36 = bsl_w(t35, x23, t36);
		}
		{
			t36 = bsl_w(t37, x20, t36);
		}
		x20 = t36;
		x21 = x21.wrapping_add(x10);
	}
	let t38 = ne64(x20, splat64(9223372036854775807u64));
	if any(&t38) {
		let t39 = iota(x9);
		let t40 = Z2;
		let t41 = cne_r(t39, t40);
		let t42 = t38 & t41;
		{
			live = live & !t42;
		}
		let t43 = t38 & live;
		if any(&t43) {
			x26 = splat(4294967295u32);
			let t44: R<2> = lo(x20);
			x27 = i060c7150359da7b7(l, lid0, t43, arg0, arg1, arg2, t44, &mut x24, &mut x25);
			let t45 = words2(t43);
			for j in 0..8 { if t45[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t46 = words2(t43);
			for j in 0..8 { if t46[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t47 = iota(0u32);
			let t48 = words2(t47);
			stj_u32(t43, t40, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t48[j] as usize * 136));
			let t49 = words2(t43);
			for j in 0..8 { if t49[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t50 = words2(t47);
			stj_u32(t43, t40, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t50[j] as usize * 136));
			let t51 = words2(t43);
			for j in 0..8 { if t51[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t52 = splat64(0u64);
			let t53 = words2(t47);
			stj_u64(t43, t52, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t53[j] as usize * 136));
			let t54 = splat(if 0i32 != 0 { 1 } else { 0 });
			let t55 = words2(t47);
			stj_u8(t43, t54, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t55[j] as usize * 136));
			let t56 = splat(0i32 as u32);
			let t57 = words2(t47);
			stj_u32(t43, t56, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t57[j] as usize * 136));
			let t58 = x28.as_mut_ptr() as *const u8;
			let t59 = i211182fef7644898(l, lid0, t43, &mut x24, t58, 0u32, x27, &mut x26);
			let t60 = bits(&t43);
			if t60 != 0 {
			    let j = 31 - t60.leading_zeros() as usize;
			    (x15.wrapping_add(328usize) as *mut u32).write_unaligned(words2(t59)[j]);
			}
			let t61 = words2(x26);
			let t62 = bits(&t43);
			if t62 != 0 { let j = 31 - t62.leading_zeros() as usize; (x15.wrapping_add(320usize) as *mut u64).write_unaligned((t61[j] as usize).wrapping_mul(1) as u64); }
			let t63 = bits(&t43);
			if t63 != 0 {
			    let j = 31 - t63.leading_zeros() as usize;
			    (x15.wrapping_add(332usize) as *mut u32).write_unaligned(words2(x25)[j]);
			}
			let t64 = words4(x24[21]);
			let t65 = bits(&t43);
			if t65 != 0 { let j = 31 - t65.leading_zeros() as usize; (x15.wrapping_add(344usize) as *mut i64).write_unaligned(((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64); }
			live = live & !t43;
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 8u32) { break; }
			let t66 = (x30 as u64).wrapping_mul(4u64) as usize / 4;
			let t67 = Z2;
			x29[t66] = bsl_r(live, t67, x29[t66]);
			let t68 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			if !(x31 < x19) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 8u32) { break; }
				let t69 = iota(x32);
				let t70 = splat(x19);
				let t71 = clt_r(t69, t70);
				let mut t72 = Z2;
				let t73 = live & t71;
				let t74 = live & !t71;
				if any(&t73) {
					let t75: R<2>;
					let t76 = bits(&t73);
					if t76.count_ones() <= 2 {
						let mut t77 = [0u32; 8];
						let mut t78 = t76;
						while t78 != 0 {
							let j = t78.trailing_zeros() as usize;
							t78 &= t78 - 1;
							let t79 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
							t77[j] = t79;
						}
						t75 = regs2(t77);
					} else {
						let t80 = ia4ac07dfdbc72a06(l, lid0, t73, x18);
						t75 = splat(t80);
					}
					let t81: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t82 = t75 + t81;
					let t83 = ix_on(t73, t82);
					let t84 = ld_u32(x15 as *const u8, t83, 1);
					t72 = bsl_r(t73, t84, t72);
				}
				{
					let t85 = Z2;
					t72 = bsl_r(t74, t85, t72);
				}
				x34 = t72;
				let t86 = i0f499d605d2cc203(l, lid0, live, x34, x9, x10, arg8);
				let t87 = iota(0u32);
				let t88 = ix_on(live, t87);
				x35_0 = ld_u32((t86.as_ptr() as *const u8) as *const u8, t88, 8);
				let t89 = ix_on(live, t87);
				x35_4 = ld_u32((t86.as_ptr() as *const u8).wrapping_add(4) as *const u8, t89, 8);
				let t90 = splat(x19);
				let t91 = clt_r(t69, t90);
				let t92 = live & t91;
				{
					let t93 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t94 = x29[t93] + x35_0;
					let t95: R<2>;
					let t96 = bits(&t92);
					if t96.count_ones() <= 2 {
						let mut t97 = [0u32; 8];
						let mut t98 = t96;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
							t97[j] = t99;
						}
						t95 = regs2(t97);
					} else {
						let t100 = ia4ac07dfdbc72a06(l, lid0, t92, x18);
						t95 = splat(t100);
					}
					let t101: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t102 = t95 + t101;
					let t103 = words2(t102);
					stj_u32(t92, t94, |j| (x15 as *mut u8).add(t103[j] as usize * 1));
				}
				let t104 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
				let t105 = x29[t104] + x35_4;
				x29[t104] = bsl_r(live, t105, x29[t104]);
				let t106 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t107 = iota(x9);
		let t108 = Z2;
		let t109 = ceq_r(t107, t108);
		let t110 = live & t109;
		{
			x36 = t108;
			x37 = 0u32;
			loop {
				if !(x37 < 8u32) { break; }
				let t111 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
				let t112 = ceq_r(x29[t111], t108);
				let mut t113 = Z2;
				let t114 = t110 & t112;
				let t115 = t110 & !t112;
				{
					t113 = bsl_r(t114, t108, t113);
				}
				if any(&t115) {
					let t116: R<4>;
					let t117 = bits(&t115);
					let mut t118 = [0u32; 16];
					let mut t119 = t117;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t121 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t120);
						let t122: u64 = t121 as usize as u64;
						t118[j] = t122 as u32;
						t118[8 + j] = (t122 >> 32) as u32;
					}
					t116 = regs4(t118);
					let t123 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t124 = i4f68bfb41868674e(l, lid0, t115, t116, x29[t123]);
					t113 = bsl_r(t115, t124, t113);
				}
				x38 = t113;
				let t125 = bits(&t110);
				if t125 != 0 {
				    let j = 31 - t125.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x38)[j]);
				}
				let t126 = splat(4294967295u32);
				let t127 = ceq_r(x38, t126);
				let mut t128 = Z2;
				let t129 = t110 & t127;
				let t130 = t110 & !t127;
				{
					t128 = bsl_r(t129, t126, t128);
				}
				{
					let t131 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t132 = x38 + x29[t131];
					t128 = bsl_r(t130, t132, t128);
				}
				let t133 = bits(&t110);
				if t133 != 0 {
				    let j = 31 - t133.leading_zeros() as usize;
				    (x15.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as usize) as *mut u32).write_unaligned(words2(t128)[j]);
				}
				let t134 = ceq_r(x38, t126);
				let mut t135 = Z2;
				let t136 = t110 & t134;
				let t137 = t110 & !t134;
				{
					t135 = bsl_r(t136, t108, t135);
				}
				{
					let t138 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					t135 = bsl_r(t137, x29[t138], t135);
				}
				x36 = x36 + t135;
				let t139 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t140 = words2(x36);
			let t141 = bits(&t110);
			if t141 != 0 { let j = 31 - t141.leading_zeros() as usize; (x15.wrapping_add(336usize) as *mut u64).write_unaligned((t140[j] as usize).wrapping_mul(1) as u64); }
		}
		i07563fa947a53de0(l, lid0, live);
		x39 = x9;
		let mut t142 = live;
		loop {
			let t143 = iota(x39);
			let t144 = splat(x19);
			let t145 = clt_r(t143, t144);
			t142 = t142 & t145;
			if !any(&t142) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 8u32) { break; }
				let t146: R<2>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t146 = splat(4294967295u32);
				} else {
					let t147: R<2>;
					let t148 = bits(&t142);
					if t148.count_ones() <= 2 {
						let mut t149 = [0u32; 8];
						let mut t150 = t148;
						while t150 != 0 {
							let j = t150.trailing_zeros() as usize;
							t150 &= t150 - 1;
							let t151 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
							t149[j] = t151;
						}
						t147 = regs2(t149);
					} else {
						let t152 = ia4ac07dfdbc72a06(l, lid0, t142, x18);
						t147 = splat(t152);
					}
					let t153: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t154 = t147 + t153;
					let t155 = ix_on(t142, t154);
					let t156 = ld_u32(x15 as *const u8, t155, 1);
					let t157 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t146 = t157 + t156;
				}
				let t158: R<2>;
				let t159 = bits(&t142);
				if t159.count_ones() <= 2 {
					let mut t160 = [0u32; 8];
					let mut t161 = t159;
					while t161 != 0 {
						let j = t161.trailing_zeros() as usize;
						t161 &= t161 - 1;
						let t162 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
						t160[j] = t162;
					}
					t158 = regs2(t160);
				} else {
					let t163 = ia4ac07dfdbc72a06(l, lid0, t142, x18);
					t158 = splat(t163);
				}
				let t164: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t165 = t158 + t164;
				let t166 = words2(t165);
				stj_u32(t142, t146, |j| (x15 as *mut u8).add(t166[j] as usize * 1));
				let t167 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t168 = t142 & live;
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `cand_id`.
pub(super) unsafe fn ic40afa50343b8ed3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, mut x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_40: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat(a2);
		let t4 = t3 + x2;
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = x2 - t5;
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = t6 & t8;
			if !any(&t6) { break; }
			let t9 = if60d0cd9fb8d3eb0(l, lid0, t6, arg0, x3);
			x4_16 = (t9.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
			x4_40 = (t9.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
			let t10: R<2>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 8];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), x4_16);
					t12[j] = t14;
				}
				t10 = regs2(t12);
			} else {
				let t15 = i155e2e3d3c310fd2(l, lid0, t6, x4_16);
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<2>;
			let t17 = bits(&t6);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i75e0822080ef6781(l, lid0, splat(u32::MAX), x4_16);
					t18[j] = t20;
				}
				t16 = regs2(t18);
			} else {
				let t21 = i75e0822080ef6781(l, lid0, t6, x4_16);
				t16 = splat(t21);
			}
			x6 = t16 - x5;
			let t22 = clt_r(x2, x6);
			let t23 = t6 & t22;
			if any(&t23) {
				let t24 = x5 + x2;
				let t25: R<4>;
				let t26 = bits(&t23);
				if t26.count_ones() <= 2 {
					let t27 = words2(t24);
					let mut t28 = [0u32; 16];
					let mut t29 = t26;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), x4_16, t27[j], 1u32);
						t28[j] = vgetq_lane_u32::<0>(t30[0]);
						t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
					}
					t25 = regs4(t28);
				} else {
					let t31 = splat64(x4_16 as usize as u64);
					let t32 = splat(1u32);
					t25 = iafb2cfadabd7f763(l, lid0, t23, t31, t24, t32);
				}
				x7 = lo(t25);
				let t33 = splat(a2);
				let t34 = clt_r(x7, t33);
				let mut t35 = Z2;
				let t36 = t23 & t34;
				let t37 = t23 & !t34;
				{
					t35 = bsl_r(t36, x7, t35);
				}
				{
					let t38 = splat(4294967295u32);
					t35 = bsl_r(t37, t38, t35);
				}
				res = bsl_r(t23, t35, res);
				live = live & !t23;
			}
			let t39 = t6 & live;
			if any(&t39) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t40 = t6 & live;
			t6 = t6 & live;
		}
		if any(&live) {
			let t41 = splat(4294967295u32);
			res = bsl_r(live, t41, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_doc`.
pub(super) unsafe fn ic47ae1d56dc436fa(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 168] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8 = ieaa4684079f48d61(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t5, x2);
	res = (t8.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `k0_pass_docs_items_inner`.
pub(super) unsafe fn ic4cea768bfe8a10c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i260430ce61f49ef4(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i260430ce61f49ef4(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `sk_few_add`.
pub(super) unsafe fn ic5306290487b759d(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: i64) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = 0u32;
	't0: loop {
		if !((x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
		if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (x1)) {
			(x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2));
			res = 1i32 != 0;
			return res;
		}
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	if (((x0.wrapping_add(16usize) as *const u64).read_unaligned()) == (64u64)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
	(x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2);
	let t2 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_add(1u64));
	res = 1i32 != 0;
	return res;
}

/// `k0_walk`.
pub(super) unsafe fn ic56fb53a894394cb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x10 = [[0u8; 24]; 8];
	let mut x21 = [[0u8; 48]; 8];
	let mut x24 = [[0u8; 48]; 8];
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [Z2; 15];
	let [mut x4, mut x8, mut x14] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = id0fda6ac88ec5cb5(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t10, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t11 = splat(4u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
			t10 = t10 & live;
			if any(&t10) {
				let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = t10 & t12;
			}
			if !any(&t10) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = Z2;
		x6 = t14;
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(x4);
			let t18 = words2(x2);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t15 = regs2(t19);
		} else {
			t15 = i72547d548afc46df(l, lid0, live, x4, x2);
		}
		x7 = t15;
		let mut t22 = live;
		loop {
			let t23 = cne_r(x7, t13);
			t22 = t22 & t23;
			if !any(&t22) { break; }
			let t24: R<2>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let t26 = words4(x4);
				let t27 = words2(x7);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i3c2be5ec5c907793(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = regs2(t28);
			} else {
				t24 = i13b170812632ec14(l, lid0, t22, x4, x7);
			}
			let t31 = splat(26u32);
			let t32 = ceq_r(t24, t31);
			let t33 = t22 & t32;
			{
				let t34 = ceq_r(x6, t14);
				let mut t35 = Z2;
				let t36 = t33 & t34;
				let t37 = t33 & !t34;
				{
					t35 = bsl_r(t36, x7, t35);
				}
				{
					t35 = bsl_r(t37, x5, t35);
				}
				x5 = bsl_r(t33, t35, x5);
				let t38 = x6;
				x6 = x6 - t33;
			}
			let t39 = t22 & live;
			let t40: R<2>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = words4(x4);
				let t43 = words2(x2);
				let t44 = words2(x7);
				let mut t45 = [0u32; 8];
				let mut t46 = t41;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j]);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
				}
				t40 = regs2(t45);
			} else {
				t40 = ib76dbaa90689c1a3(l, lid0, t39, x4, x2, x7);
			}
			x7 = t40;
		}
		let t48 = splat(1u32);
		let t49 = cne_r(x6, t48);
		let t50 = live & t49;
		if any(&t50) {
			let mut t51 = t50;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t51, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t52 = splat(5u32);
				res = bsl_r(t51, t52, res);
				live = live & !t51;
				t51 = t51 & live;
				if any(&t51) {
					let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t51 = t51 & t53;
				}
				if !any(&t51) { break; }
			}
		}
		if any(&live) {
			let t54: R<2>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let t56 = words4(x4);
				let t57 = words2(x5);
				let mut t58 = [0u32; 8];
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 29u32);
					t58[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = regs2(t58);
			} else {
				t54 = i7f7e7f8eb739d3e6(l, lid0, live, x4, x5, 29u32);
			}
			let t61 = cne_r(t54, t13);
			let t62 = live & t61;
			if any(&t62) {
				let mut t63 = t62;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t63, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t64 = splat(6u32);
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
				let t66: R<2>;
				let t67 = bits(&live);
				if t67.count_ones() <= 2 {
					let t68 = words4(x4);
					let t69 = words2(x2);
					let mut t70 = [0u32; 8];
					let mut t71 = t67;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], 28u32);
						t70[j] = vgetq_lane_u32::<0>(t72[0]);
					}
					t66 = regs2(t70);
				} else {
					t66 = i7f7e7f8eb739d3e6(l, lid0, live, x4, x2, 28u32);
				}
				let t73 = cne_r(t66, t13);
				let t74 = live & t73;
				if any(&t74) {
					let mut t75 = t74;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t75, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t76 = splat(7u32);
						res = bsl_r(t75, t76, res);
						live = live & !t75;
						t75 = t75 & live;
						if any(&t75) {
							let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t75 = t75 & t77;
						}
						if !any(&t75) { break; }
					}
				}
				if any(&live) {
					let mut t78 = live;
					loop {
						x9 = i6fa713d18f89fa95(l, lid0, t78, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t79 = cne_r(x9, t13);
						let t80 = t78 & t79;
						{
							res = bsl_r(t80, x9, res);
							live = live & !t80;
						}
						t78 = t78 & live;
						if any(&t78) {
							let t81 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t78 = t78 & t81;
						}
						if !any(&t78) { break; }
					}
					if any(&live) {
						loop {
							let t82 = words2(live);
							for j in 0..8 { if t82[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t83 = ix_on(live, t0);
							let t84 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t83, 200);
							let t85 = iota(0u32);
							let t86 = words2(t85);
							stj_u64(live, t84, |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t86[j] as usize * 24));
							let t87 = cat_w(lo(x2), Z2);
							let t88 = words2(t85);
							stj_u64(live, t87, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t88[j] as usize * 24));
							let t89 = words2(t85);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t89[j] as usize * 24));
							let t90 = bits(&live);
							if t90.count_ones() <= 2 {
								let mut t91 = t90;
								while t91 != 0 {
									let j = t91.trailing_zeros() as usize;
									t91 &= t91 - 1;
									let t92: *const u8 = ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									i6d7b1bc93df7a6fd(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 0u32, t92);
								}
							} else {
								let t93: R<2> = R(core::array::from_fn(|r| vmulq_u32(t85[r], vdupq_n_u32(24))));
								let t94: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t85[r], vdupq_n_u32(24))));
								let t95 = cat_w(lo(t93), lo(t94));
								let t96 = splat64((x10.as_mut_ptr() as *const u8) as usize as u64) + t95;
								let t97 = cat_w(lo(t96), hi(t96));
								i24c3fadc1cee757c(l, lid0, live, x1b, x1i, 0u32, t97);
							}
							if !(0i32 != 0) { break; }
						}
						let t98: R<2>;
						let t99 = bits(&live);
						if t99.count_ones() <= 2 {
							let t100 = words4(x4);
							let t101 = words2(x5);
							let mut t102 = [0u32; 8];
							let mut t103 = t99;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j], 30u32);
								t102[j] = vgetq_lane_u32::<0>(t104[0]);
							}
							t98 = regs2(t102);
						} else {
							t98 = i7f7e7f8eb739d3e6(l, lid0, live, x4, x5, 30u32);
						}
						x11 = t98;
						let t105 = cne_r(x11, t13);
						let t106 = live & t105;
						if any(&t106) {
							let mut t107 = t106;
							loop {
								let t108 = splat64(((-1i32) as i64) as u64);
								x12 = i5ddc01889e812328(l, lid0, t107, x0b, x0i, x1b, x1i, x2, t108, x11, &mut (*x3));
								let t109 = cne_r(x12, t13);
								let t110 = t107 & t109;
								{
									res = bsl_r(t110, x12, res);
									live = live & !t110;
								}
								t107 = t107 & live;
								if any(&t107) {
									let t111 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t107 = t107 & t111;
								}
								if !any(&t107) { break; }
							}
						}
						if any(&live) {
							let t112: R<2>;
							let t113 = bits(&live);
							if t113.count_ones() <= 2 {
								let t114 = words4(x4);
								let t115 = words2(x2);
								let mut t116 = [0u32; 8];
								let mut t117 = t113;
								while t117 != 0 {
									let j = t117.trailing_zeros() as usize;
									t117 &= t117 - 1;
									let t118 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], 27u32);
									t116[j] = vgetq_lane_u32::<0>(t118[0]);
								}
								t112 = regs2(t116);
							} else {
								t112 = i7f7e7f8eb739d3e6(l, lid0, live, x4, x2, 27u32);
							}
							x13 = t112;
							let t119 = ceq_r(x13, t13);
							let t120 = live & t119;
							{
								res = bsl_r(t120, t13, res);
								live = live & !t120;
							}
							if any(&live) {
								let t121: R<2>;
								let t122 = bits(&live);
								if t122.count_ones() <= 2 {
									let t123 = words4(x4);
									let t124 = words2(x13);
									let mut t125 = [0u32; 8];
									let mut t126 = t122;
									while t126 != 0 {
										let j = t126.trailing_zeros() as usize;
										t126 &= t126 - 1;
										let t127 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j]);
										t125[j] = vgetq_lane_u32::<0>(t127[0]);
									}
									t121 = regs2(t125);
								} else {
									t121 = id0fda6ac88ec5cb5(l, lid0, live, x4, x13);
								}
								let t128 = splat(23u32);
								let t129 = cne_r(t121, t128);
								let t130 = live & t129;
								if any(&t130) {
									let mut t131 = t130;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t131, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t132 = splat(8u32);
										res = bsl_r(t131, t132, res);
										live = live & !t131;
										t131 = t131 & live;
										if any(&t131) {
											let t133 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t131 = t131 & t133;
										}
										if !any(&t131) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									let t134: R<2>;
									let t135 = bits(&live);
									if t135.count_ones() <= 2 {
										let t136 = words4(x4);
										let t137 = words2(x13);
										let mut t138 = [0u32; 8];
										let mut t139 = t135;
										while t139 != 0 {
											let j = t139.trailing_zeros() as usize;
											t139 &= t139 - 1;
											let t140 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j]);
											t138[j] = vgetq_lane_u32::<0>(t140[0]);
										}
										t134 = regs2(t138);
									} else {
										t134 = i72547d548afc46df(l, lid0, live, x4, x13);
									}
									x15 = t134;
									let mut t141 = live;
									loop {
										let t142 = cne_r(x15, t13);
										t141 = t141 & t142;
										if !any(&t141) { break; }
										let mut t143 = Z2;
										let t144: R<2>;
										let t145 = bits(&t141);
										if t145.count_ones() <= 2 {
											let t146 = words4(x4);
											let t147 = words2(x15);
											let mut t148 = [0u32; 8];
											let mut t149 = t145;
											while t149 != 0 {
												let j = t149.trailing_zeros() as usize;
												t149 &= t149 - 1;
												let t150 = i634a554b1170625f(l, lid0, splat(u32::MAX), ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8, t147[j]);
												t148[j] = vgetq_lane_u32::<0>(t150[0]);
											}
											t144 = regs2(t148);
										} else {
											t144 = i221d7c11e4a5eef4(l, lid0, t141, x4, x15);
										}
										let t151 = !t144;
										let t152 = t141 & t151;
										if any(&t152) {
											t143 = t143 | t152;
										}
										let t153: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t141[r], live[r]), t143[r])));
										if any(&t153) {
											let t154: R<2>;
											let t155 = bits(&t153);
											if t155.count_ones() <= 2 {
												let t156 = words4(x4);
												let t157 = words2(x15);
												let mut t158 = [0u32; 8];
												let mut t159 = t155;
												while t159 != 0 {
													let j = t159.trailing_zeros() as usize;
													t159 &= t159 - 1;
													let t160 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), ((t156[8 + j] as u64) << 32 | t156[j] as u64) as usize as *const u8, t157[j]);
													t158[j] = vgetq_lane_u32::<0>(t160[0]);
												}
												t154 = regs2(t158);
											} else {
												t154 = id0fda6ac88ec5cb5(l, lid0, t153, x4, x15);
											}
											x16 = t154;
											let t161 = splat(25u32);
											let t162 = ceq_r(x16, t161);
											let t163 = t153 & t162;
											if any(&t163) {
												let mut t164 = t163;
												loop {
													let t165 = ix_on(t164, t0);
													let t166 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t165, 200);
													x17 = i43e7db9422073b71(l, lid0, t164, x0b, x0i, x1b, x1i, x2, x14, t166, x15, &mut (*x3));
													let t167 = cne_r(x17, t13);
													let t168 = t164 & t167;
													{
														res = bsl_r(t168, x17, res);
														live = live & !t168;
													}
													t164 = t164 & live;
													if any(&t164) {
														let t169 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t164 = t164 & t169;
													}
													if !any(&t164) { break; }
												}
											}
											let t170 = t153 & !t162;
											if any(&t170) {
												let t171 = splat(26u32);
												let t172 = ceq_r(x16, t171);
												let t173 = t170 & t172;
												if any(&t173) {
													let t174: R<2>;
													let t175 = bits(&t173);
													if t175.count_ones() <= 2 {
														let t176 = words4(x4);
														let t177 = words2(x15);
														let mut t178 = [0u32; 8];
														let mut t179 = t175;
														while t179 != 0 {
															let j = t179.trailing_zeros() as usize;
															t179 &= t179 - 1;
															let t180 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t176[8 + j] as u64) << 32 | t176[j] as u64) as usize as *const u8, t177[j], 33u32);
															t178[j] = vgetq_lane_u32::<0>(t180[0]);
														}
														t174 = regs2(t178);
													} else {
														t174 = i7f7e7f8eb739d3e6(l, lid0, t173, x4, x15, 33u32);
													}
													x18 = t174;
													let t181 = ceq_r(x18, t13);
													let t182 = t173 & t181;
													if any(&t182) {
														let mut t183 = t182;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t183, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t184 = splat(9u32);
															res = bsl_r(t183, t184, res);
															live = live & !t183;
															t183 = t183 & live;
															if any(&t183) {
																let t185 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t183 = t183 & t185;
															}
															if !any(&t183) { break; }
														}
													}
													let t186: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t173[r], live[r]), t143[r])));
													if any(&t186) {
														let t187: R<2>;
														let t188 = bits(&t186);
														if t188.count_ones() <= 2 {
															let t189 = words4(x4);
															let t190 = words2(x18);
															let mut t191 = [0u32; 8];
															let mut t192 = t188;
															while t192 != 0 {
																let j = t192.trailing_zeros() as usize;
																t192 &= t192 - 1;
																let t193 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), ((t189[8 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j]);
																t191[j] = vgetq_lane_u32::<0>(t193[0]);
															}
															t187 = regs2(t191);
														} else {
															t187 = id0fda6ac88ec5cb5(l, lid0, t186, x4, x18);
														}
														let t194 = cne_r(t187, t161);
														let t195 = t186 & t194;
														if any(&t195) {
															let mut t196 = t195;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t196, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t197 = splat(10u32);
																res = bsl_r(t196, t197, res);
																live = live & !t196;
																t196 = t196 & live;
																if any(&t196) {
																	let t198 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t196 = t196 & t198;
																}
																if !any(&t196) { break; }
															}
														}
														let t199: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t186[r], live[r]), t143[r])));
														if any(&t199) {
															let mut t200 = t199;
															loop {
																let t201 = ix_on(t200, t0);
																let t202 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t201, 200);
																x19 = i43e7db9422073b71(l, lid0, t200, x0b, x0i, x1b, x1i, x2, x14, t202, x18, &mut (*x3));
																let t203 = cne_r(x19, t13);
																let t204 = t200 & t203;
																{
																	res = bsl_r(t204, x19, res);
																	live = live & !t204;
																}
																t200 = t200 & live;
																if any(&t200) {
																	let t205 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t200 = t200 & t205;
																}
																if !any(&t200) { break; }
															}
														}
													}
												}
												let t206 = t170 & !t172;
												if any(&t206) {
													let t207 = splat(27u32);
													let t208 = ceq_r(x16, t207);
													let t209 = t206 & t208;
													if any(&t209) {
														let t210: R<2>;
														let t211 = bits(&t209);
														if t211.count_ones() <= 2 {
															let t212 = words4(x4);
															let t213 = words2(x15);
															let mut t214 = [0u32; 8];
															let mut t215 = t211;
															while t215 != 0 {
																let j = t215.trailing_zeros() as usize;
																t215 &= t215 - 1;
																let t216 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t212[8 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8, t213[j], 35u32);
																t214[j] = vgetq_lane_u32::<0>(t216[0]);
															}
															t210 = regs2(t214);
														} else {
															t210 = i7f7e7f8eb739d3e6(l, lid0, t209, x4, x15, 35u32);
														}
														x20 = t210;
														let t217 = ceq_r(x20, t13);
														let t218 = t209 & t217;
														if any(&t218) {
															let mut t219 = t218;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t219, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t220 = splat(11u32);
																res = bsl_r(t219, t220, res);
																live = live & !t219;
																t219 = t219 & live;
																if any(&t219) {
																	let t221 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t219 = t219 & t221;
																}
																if !any(&t219) { break; }
															}
														}
														let t222: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t209[r], live[r]), t143[r])));
														if any(&t222) {
															loop {
																let t223 = words2(t222);
																for j in 0..8 { if t223[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t224 = ix_on(t222, t0);
																let t225 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t224, 200);
																let t226 = iota(0u32);
																let t227 = words2(t226);
																stj_u64(t222, t225, |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t227[j] as usize * 48));
																let t228 = cat_w(lo(x2), Z2);
																let t229 = words2(t226);
																stj_u64(t222, t228, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t229[j] as usize * 48));
																let t230 = words2(t226);
																stj_u64(t222, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t230[j] as usize * 48));
																let t231 = splat64(((-1i32) as i64) as u64);
																let t232 = words2(t226);
																stj_u64(t222, t231, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t232[j] as usize * 48));
																let t233 = ix_on(t222, t0);
																let t234 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t233, 200);
																let t235 = words2(t226);
																stj_u64(t222, t234, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t235[j] as usize * 48));
																let t236: R<4>;
																let t237 = bits(&t222);
																if t237.count_ones() <= 2 {
																	let t238 = words2(x20);
																	let mut t239 = [0u32; 16];
																	let mut t240 = t237;
																	while t240 != 0 {
																		let j = t240.trailing_zeros() as usize;
																		t240 &= t240 - 1;
																		let t241 = id5bdcfecad002ffa(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t238[j]);
																		let t242: u64 = t241 as u64;
																		t239[j] = t242 as u32;
																		t239[8 + j] = (t242 >> 32) as u32;
																	}
																	t236 = regs4(t239);
																} else {
																	t236 = i0507a62c8f65f5b6(l, lid0, t222, x0b, x0i, x20);
																}
																let t243 = words2(t226);
																stj_u64(t222, t236, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t243[j] as usize * 48));
																let t244 = bits(&t222);
																if t244.count_ones() <= 2 {
																	let mut t245 = t244;
																	while t245 != 0 {
																		let j = t245.trailing_zeros() as usize;
																		t245 &= t245 - 1;
																		let t246: *const u8 = ((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
																		i6d7b1bc93df7a6fd(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, t246);
																	}
																} else {
																	let t247: R<2> = R(core::array::from_fn(|r| vmulq_u32(t226[r], vdupq_n_u32(48))));
																	let t248: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t226[r], vdupq_n_u32(48))));
																	let t249 = cat_w(lo(t247), lo(t248));
																	let t250 = splat64((x21.as_mut_ptr() as *const u8) as usize as u64) + t249;
																	let t251 = cat_w(lo(t250), hi(t250));
																	i24c3fadc1cee757c(l, lid0, t222, x1b, x1i, 1u32, t251);
																}
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t252 = t222;
															loop {
																let t253 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t252 = t252 & t253;
																if !any(&t252) { break; }
																let t254: u32;
																if ((x22) == (0u32)) {
																	t254 = 34u32;
																} else {
																	t254 = 36u32;
																}
																let t255: R<2>;
																let t256 = bits(&t252);
																if t256.count_ones() <= 2 {
																	let t257 = words4(x4);
																	let t258 = words2(x15);
																	let mut t259 = [0u32; 8];
																	let mut t260 = t256;
																	while t260 != 0 {
																		let j = t260.trailing_zeros() as usize;
																		t260 &= t260 - 1;
																		let t261 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8, t258[j], t254);
																		t259[j] = vgetq_lane_u32::<0>(t261[0]);
																	}
																	t255 = regs2(t259);
																} else {
																	t255 = i7f7e7f8eb739d3e6(l, lid0, t252, x4, x15, t254);
																}
																x23 = t255;
																let t262 = ceq_r(x23, t13);
																let t263 = t252 & t262;
																if any(&t263) {
																	let mut t264 = t263;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t264, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t265 = splat(12u32);
																		res = bsl_r(t264, t265, res);
																		live = live & !t264;
																		t264 = t264 & live;
																		if any(&t264) {
																			let t266 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t264 = t264 & t266;
																		}
																		if !any(&t264) { break; }
																	}
																}
																let t267 = t252 & live;
																if any(&t267) {
																	loop {
																		let t268 = words2(t267);
																		for j in 0..8 { if t268[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t269 = ix_on(t267, t0);
																		let t270 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t269, 200);
																		let t271 = iota(0u32);
																		let t272 = words2(t271);
																		stj_u64(t267, t270, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t272[j] as usize * 48));
																		let t273 = cat_w(lo(x2), Z2);
																		let t274 = words2(t271);
																		stj_u64(t267, t273, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t274[j] as usize * 48));
																		let t275 = words2(t271);
																		stj_u64(t267, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t275[j] as usize * 48));
																		let t276 = splat64(((-1i32) as i64) as u64);
																		let t277 = words2(t271);
																		stj_u64(t267, t276, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t277[j] as usize * 48));
																		let t278 = splat64((x22 as i64) as u64);
																		let t279 = words2(t271);
																		stj_u64(t267, t278, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t279[j] as usize * 48));
																		let t280 = cat_w(lo(x23), Z2);
																		let t281 = words2(t271);
																		stj_u64(t267, t280, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t281[j] as usize * 48));
																		let t282 = bits(&t267);
																		if t282.count_ones() <= 2 {
																			let mut t283 = t282;
																			while t283 != 0 {
																				let j = t283.trailing_zeros() as usize;
																				t283 &= t283 - 1;
																				let t284: *const u8 = ((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
																				i6d7b1bc93df7a6fd(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, t284);
																			}
																		} else {
																			let t285: R<2> = R(core::array::from_fn(|r| vmulq_u32(t271[r], vdupq_n_u32(48))));
																			let t286: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t271[r], vdupq_n_u32(48))));
																			let t287 = cat_w(lo(t285), lo(t286));
																			let t288 = splat64((x24.as_mut_ptr() as *const u8) as usize as u64) + t287;
																			let t289 = cat_w(lo(t288), hi(t288));
																			i24c3fadc1cee757c(l, lid0, t267, x1b, x1i, 2u32, t289);
																		}
																		if !(0i32 != 0) { break; }
																	}
																	let mut t290 = t267;
																	loop {
																		x25 = i52b9fb07c02b44bf(l, lid0, t290, x0b, x0i, x1b, x1i, x23, &mut (*x3));
																		let t291 = cne_r(x25, t13);
																		let t292 = t290 & t291;
																		{
																			res = bsl_r(t292, x25, res);
																			live = live & !t292;
																		}
																		t290 = t290 & live;
																		if any(&t290) {
																			let t293 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t290 = t290 & t293;
																		}
																		if !any(&t290) { break; }
																	}
																}
																let t294 = t252 & live;
																let t295 = x22;
																x22 = x22.wrapping_add(1u32);
																t252 = t252 & live;
															}
														}
													}
													let t296 = t206 & !t208;
													if any(&t296) {
														let mut t297 = t296;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t297, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t298 = splat(13u32);
															res = bsl_r(t297, t298, res);
															live = live & !t297;
															t297 = t297 & live;
															if any(&t297) {
																let t299 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t297 = t297 & t299;
															}
															if !any(&t297) { break; }
														}
													}
												}
											}
											let t300: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t153[r], live[r]), t143[r])));
											if any(&t300) {
												let t301 = x14 + splat64(1i64 as u64);
												let t302 = x14;
												x14 = bsl_w(t300, t301, x14);
											}
										}
										let t303 = t141 & live;
										let t304: R<2>;
										let t305 = bits(&t303);
										if t305.count_ones() <= 2 {
											let t306 = words4(x4);
											let t307 = words2(x13);
											let t308 = words2(x15);
											let mut t309 = [0u32; 8];
											let mut t310 = t305;
											while t310 != 0 {
												let j = t310.trailing_zeros() as usize;
												t310 &= t310 - 1;
												let t311 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), ((t306[8 + j] as u64) << 32 | t306[j] as u64) as usize as *const u8, t307[j], t308[j]);
												t309[j] = vgetq_lane_u32::<0>(t311[0]);
											}
											t304 = regs2(t309);
										} else {
											t304 = ib76dbaa90689c1a3(l, lid0, t303, x4, x13, x15);
										}
										x15 = bsl_r(t303, t304, x15);
										t141 = t141 & live;
									}
									if any(&live) {
										res = bsl_r(live, t13, res);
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

/// `phase_ixoffs`.
pub(super) unsafe fn ic5a395eb705d185c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t1, 200);
	let t3 = splat(1u32);
	let t4 = t2 + t3;
	let t5 = iota(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t5[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t7, 200);
	let t9 = t8 + t3;
	let mut t10x = [0u32; 8];
	let mut t10y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t10x.as_mut_ptr().add(4 * r), t5[r]); vst1q_u32(t10y.as_mut_ptr().add(4 * r), t9[r]); }
	for j in 0..8 { t10x[j] = (t10x[j] as u32).checked_rem(t10y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t10x.as_ptr().add(0)), vld1q_u32(t10x.as_ptr().add(4))]);
	x7 = ic37c384237ff6536(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = i6b0591fa7b8f6120(l, lid0, live, x0, x2b, x2i, x5);
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		x8 = Z2;
		let t13 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t13, 200);
		let mut t14 = live;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = words2(x3);
					let mut x3_j: u32 = t17[j];
					let t18 = words2(x5);
					let mut x5_j: u32 = t18[j];
					let t19 = words2(x6);
					let mut x6_j: u32 = t19[j];
					let t20 = words2(x8);
					let mut x8_j: u32 = t20[j];
					let t21 = words2(x9);
					let mut x9_j: u32 = t21[j];
					let t22 = words2(x10);
					let mut x10_j: u32 = t22[j];
					let t23 = words2(x11);
					let mut x11_j: u32 = t23[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64) as u64).wrapping_add(188u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(196u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t24 = words2(x8);
					t24[j] = x8_j as u32;
					x8 = regs2(t24);
					let mut t25 = words2(x9);
					t25[j] = x9_j as u32;
					x9 = regs2(t25);
					let mut t26 = words2(x10);
					t26[j] = x10_j as u32;
					x10 = regs2(t26);
					let mut t27 = words2(x11);
					t27[j] = x11_j as u32;
					x11 = regs2(t27);
				}
				break;
			}
			let t28 = clt_r(x8, x9);
			t14 = t14 & t28;
			if !any(&t14) { break; }
			let t29 = x8 + x9;
			x10 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			let t30 = iota(x1i);
			let t31 = ix_on(t14, t30);
			let t32 = ld_u64(x1b as *const u8, t31, 40);
			let t33 = ix_on(t14, t0);
			let t34 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t33, 200);
			let t35 = x5 * t34;
			let t36 = t35 + x10;
			let t37 = splat(4u32);
			let t38 = t37 * t36;
			let t39 = x3 + t38;
			let t40: R<2> = lo(t39);
			let t41 = t32 + cat_w(t40, Z2);
			x11 = lda_u32(t41, t14);
			let t42 = ix_on(t14, t30);
			let t43 = ld_u64(x1b as *const u8, t42, 40);
			let t44 = ix_on(t14, t30);
			let t45 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t44, 40);
			let t46 = splat(8u32);
			let t47 = t46 * x11;
			let t48 = t45 + t47;
			let t49: R<2> = lo(t48);
			let t50 = t43 + cat_w(t49, Z2);
			let t51 = lda_u64(t50, t14);
			let t52: R<2> = lo(t51);
			let t53 = ix_on(t14, t0);
			let t54 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t53, 200);
			let t55 = t54 - t3;
			let t56 = t52 & t55;
			let t57 = clt_r(t56, x6);
			let t58 = t14 & t57;
			{
				let t59 = x10 + t3;
				x8 = bsl_r(t58, t59, x8);
			}
			let t60 = t14 & !t57;
			{
				x9 = bsl_r(t60, x10, x9);
			}
		}
		let t61 = splat(32u32);
		let t62 = x7 + t61;
		let t63 = i958261177daa9237(l, lid0, live, x0, t62, 4u32);
		let t64 = splat(4u32);
		let t65 = t64 * x6;
		let t66 = t63 + t65;
		let t67 = words2(t66);
		stj_u32(live, x8, |j| (x0 as *mut u8).add(t67[j] as usize * 1));
	}
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ic5c78929f8acc955(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ied776bcf0e71166d(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `sk_vput`.
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `consolidate_sort_items_n`.
pub(super) unsafe fn ic64bc985f75654c7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
	res = i6044151e8e36741c(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn ic65a01c882b55ec6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ic854225e04112459(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `delta_sort_to`.
pub(super) unsafe fn ic69443f126937187(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `phase_stats`.
pub(super) unsafe fn ic730f620b21342fa(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z4; 3];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		if !(x8 >= (x2.wrapping_add(12usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) { break; }
		x8 = x8.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x9 = x8.checked_div((x2.wrapping_add(24usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).unwrap_or(0);
	x10 = x8.checked_rem((x2.wrapping_add(24usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).unwrap_or(0);
	x11 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x0, (x2.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if ((((x10).wrapping_add(1u32)).wrapping_mul(1024u32)) < (x11)) {
		t1 = x10.wrapping_add(1u32).wrapping_mul(1024u32);
	} else {
		t1 = x11;
	}
	x12 = t1;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x15 = x4.wrapping_add(x10.wrapping_mul(1024u32));
	loop {
		let t2 = iota(x15);
		let t3 = splat(x12);
		let t4 = clt_r(t2, t3);
		if !all(&t4) { break; }
		let t5 = splat((x2.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t6 = splat(x9);
		x16 = i1ece14676a3f0859(l, lid0, splat(u32::MAX), x0, t5, t2, t6);
		let t7 = lt64s(x16, x13);
		let mut t8 = Z4;
		let t9 = !t7;
		{
			t8 = bsl_w(t7, x16, t8);
		}
		{
			t8 = bsl_w(t9, x13, t8);
		}
		x13 = t8;
		let t10 = lt64s(x14, x16);
		let mut t11 = Z4;
		let t12 = !t10;
		{
			t11 = bsl_w(t10, x16, t11);
		}
		{
			t11 = bsl_w(t12, x14, t11);
		}
		x14 = t11;
		x15 = x15.wrapping_add(x5);
	}
	let mut t13 = live;
	loop {
		let t14 = iota(x15);
		let t15 = splat(x12);
		let t16 = clt_r(t14, t15);
		t13 = t13 & t16;
		if !any(&t13) { break; }
		let t17: R<4>;
		let t18 = bits(&t13);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x0, (x2.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned(), x15.wrapping_add(j as u32), x9);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
			}
			t17 = regs4(t19);
		} else {
			let t22 = splat((x2.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat(x9);
			t17 = i1ece14676a3f0859(l, lid0, t13, x0, t22, t14, t23);
		}
		x16 = t17;
		let t24 = lt64s(x16, x13);
		let mut t25 = Z4;
		let t26 = t13 & t24;
		let t27 = t13 & !t24;
		{
			t25 = bsl_w(t26, x16, t25);
		}
		{
			t25 = bsl_w(t27, x13, t25);
		}
		x13 = bsl_w(t13, t25, x13);
		let t28 = lt64s(x14, x16);
		let mut t29 = Z4;
		let t30 = t13 & t28;
		let t31 = t13 & !t28;
		{
			t29 = bsl_w(t30, x16, t29);
		}
		{
			t29 = bsl_w(t31, x14, t29);
		}
		x14 = bsl_w(t13, t29, x14);
		let t32 = t13 & live;
		x15 = x15.wrapping_add(x5);
	}
	x13 = i24871e9c6b1eb006(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i24871e9c6b1eb006(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
		return;
	} else {
		let t33 = iota(x4);
		let t34 = Z2;
		let t35 = cne_r(t33, t34);
		let t36 = live & t35;
		{
			live = live & !t36;
		}
		if any(&live) {
			let t37 = words4(x13);
			let t38 = bits(&live);
			if t38 != 0 { let j = 31 - t38.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(16usize) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *mut i64).write_unaligned(((t37[8 + j] as u64) << 32 | t37[j] as u64) as i64); }
			let t39 = words4(x14);
			let t40 = bits(&live);
			if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(16usize) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x3)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as i64); }
		}
	}
}

/// `src_written`.
pub(super) unsafe fn ic7577fa7d4c22765(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1: bool = false;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = 1i32 != 0;
	x2 = 0u32;
	loop {
		if !(x2 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t0: bool = x1;
		if t0 {
			let t1 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x2);
			t0 = t1 == 8u32;
		}
		x1 = t0;
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let mut t3: bool = x1;
	if t3 {
		t3 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t5: bool = t4;
	if t5 {
		let t6 = i20fd5c7dce12d036(l, lid0, live, x0);
		t5 = t6 <= 16u32;
	}
	res = t5;
	return res;
}

/// `src_item`.
pub(super) unsafe fn ic7614a969a5f1f40(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 64]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = if60d0cd9fb8d3eb0(l, lid0, live, a0, a1);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x4_16 = (t0.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
	x4_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x4_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x4_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x4_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x4_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x4_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x4_48 = (t0.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
	x4_52 = (t0.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
	x4_56 = (t0.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
	x4_60 = (t0.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x6 = x4_36.wrapping_sub(x4_32);
		let mut t3 = [0u8; 64];
		(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
		(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
		(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
		(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
		(t3.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
		(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
		(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
		(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
		(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
		(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
		(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
		(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
		let t4: R<2>;
		let t5 = bits(&t1);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i8546fc99ad1db293(l, lid0, splat(u32::MAX), t3.as_ptr());
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i8546fc99ad1db293(l, lid0, t1, t3.as_ptr());
			t4 = splat(t9);
		}
		x7 = t4;
		let t10 = splat(x6);
		let t11 = t10 + x7;
		let t12 = clt_r(x1, t11);
		let t13 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t14 = t12 | t13;
		let t15 = t1 & t14;
		if any(&t15) {
			let t16 = splat(x6);
			let t17 = cge_r(x1, t16);
			(*x3) = bsl_r(t15, t17, *x3);
			let mut t18 = Z2;
			let t19 = t15 & (*x3);
			let t20 = t15 & !(*x3);
			if any(&t19) {
				let t21: R<2>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 8];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), x4_16);
						t23[j] = t25;
					}
					t21 = regs2(t23);
				} else {
					let t26 = i155e2e3d3c310fd2(l, lid0, t19, x4_16);
					t21 = splat(t26);
				}
				let t27 = t21 + x1;
				let t28 = splat(x6);
				let t29 = t27 - t28;
				let t30: R<4>;
				let t31 = bits(&t19);
				if t31.count_ones() <= 2 {
					let t32 = words2(t29);
					let mut t33 = [0u32; 16];
					let mut t34 = t31;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), x4_16, t32[j], 1u32);
						t33[j] = vgetq_lane_u32::<0>(t35[0]);
						t33[8 + j] = vgetq_lane_u32::<0>(t35[2]);
					}
					t30 = regs4(t33);
				} else {
					let t36 = splat64(x4_16 as usize as u64);
					let t37 = splat(1u32);
					t30 = iafb2cfadabd7f763(l, lid0, t19, t36, t29, t37);
				}
				let t38: R<2> = lo(t30);
				t18 = bsl_r(t19, t38, t18);
			}
			{
				let t39 = splat(x4_32);
				let t40 = t39 + x1;
				t18 = bsl_r(t20, t40, t18);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t15, t18, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let mut t41 = [0u8; 64];
			(t41.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t41.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t41.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t41.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t41.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
			(t41.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t41.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t41.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t41.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t41.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t41.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t41.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t41.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t41.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t41.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			let t42 = words2(t15);
			for j in 0..8 { if t42[j] != 0 { res[j] = (t41.as_ptr() as *const [u8; 64]).read_unaligned(); } }
			live = live & !t15;
		}
		let t43 = t1 & live;
		if any(&t43) {
			let t44 = splat(x6);
			let t45 = t44 + x7;
			x1 = x1 - t45;
			let t46 = if60d0cd9fb8d3eb0(l, lid0, t43, a0, x4_40);
			x4_0 = (t46.as_ptr() as *const u32).read_unaligned();
			x4_4 = (t46.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
			x4_8 = (t46.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
			x4_12 = (t46.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
			x4_16 = (t46.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
			x4_24 = (t46.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
			x4_28 = (t46.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
			x4_32 = (t46.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
			x4_36 = (t46.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
			x4_40 = (t46.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
			x4_44 = (t46.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
			x4_48 = (t46.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			x4_52 = (t46.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
			x4_56 = (t46.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
			x4_60 = (t46.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		}
		let t47 = t1 & live;
		let t48 = x5;
		x5 = x5.wrapping_add(1u32);
		t1 = t1 & live;
	}
	res
}

/// `sw_of`.
pub(super) unsafe fn ic7a7950f2e7b8bd6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<2>) -> [[u8; 40]; 8] {
	let mut x5: u32 = 0;
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_36: u32 = 0;
	let [mut x4, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [Z2; 8];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = id485d043f084d5f2(l, lid0, live, 320u32);
	x4 = splat(t0.wrapping_add(4194304u32));
	x5 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3_8 = x4;
	let t1 = splat(8u32.wrapping_mul(x1));
	let t2 = x4 + t1;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t2);
	x3_12 = x4;
	let t3 = splat(8u32.wrapping_mul(x5.wrapping_add(1u32)));
	let t4 = x4 + t3;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t4);
	x3_16 = x4;
	let t5 = i407b4bff98b9e255(l, lid0, live, x1);
	let t6 = splat(16u32.wrapping_mul(t5));
	let t7 = x4 + t6;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t7);
	x3_20 = x4;
	let t8 = splat(8u32);
	let t9 = t8 * x2;
	let t10 = x4 + t9;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t10);
	x3_24 = x4;
	let t11 = splat(4u32);
	let t12 = t11 * x2;
	let t13 = x4 + t12;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t13);
	x3_28 = x4;
	let t14 = t11 * x2;
	let t15 = x4 + t14;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t15);
	x3_32 = x4;
	let mut t16 = [[0u8; 40]; 8];
	let t17 = words2(x3_8);
	let t18 = words2(x3_12);
	let t19 = words2(x3_16);
	let t20 = words2(x3_20);
	let t21 = words2(x3_24);
	let t22 = words2(x3_28);
	let t23 = words2(x3_32);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0); (t16[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t17[j]); (t16[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t18[j]); (t16[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t19[j]); (t16[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t20[j]); (t16[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t21[j]); (t16[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t22[j]); (t16[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t23[j]); (t16[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..8 { { res[j] = (((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `intern_scan_inner`.
pub(super) unsafe fn ic7aa1fde5479a19d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x39, mut x40, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x51, mut x52, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [Z2; 30];
	let mut x30 = Z4;
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = id7ed4aa4dea2675c(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = ifcad5b58eb78c146(l, lid0, splat(u32::MAX), t16);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i45693f05a5128d5e(l, lid0, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	let t18 = ib316ba7b47acd3cf(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x18.wrapping_sub(1u32));
	let t19 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = i321969ec677cac39(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
	let t21 = splat(4294967295u32);
	let t22 = ceq_r(t20, t21);
	let mut t23 = Z2;
	let t24 = !t22;
	{
		let t25 = splat(x18);
		t23 = bsl_r(t22, t25, t23);
	}
	{
		let t26 = Z2;
		t23 = bsl_r(t24, t26, t23);
	}
	x20 = t23;
	let t27 = splat(2u32);
	let t28 = x20 + t27;
	let t29 = i1535c0e19d3e7517(l, lid0, splat(u32::MAX), x17);
	let t30 = splat(2u32.wrapping_mul(t29));
	x21 = t28 + t30;
	x22 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x23 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x24 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t31 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x25 = t31.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t32 = live;
	loop {
		let t33 = splat(x27);
		let t34 = clt_r(t33, x21);
		t32 = t32 & t34;
		if !any(&t32) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_28 = t21;
		let t35 = iota(x28);
		let t36 = clt_r(t35, x21);
		let t37 = t32 & t36;
		if any(&t37) {
			let t38 = ib4f0b94237d6259d(l, lid0, t37, t15.as_ptr(), x17, x20, t35);
			let t39 = iota(0u32);
			let t40 = ix_on(t37, t39);
			let t41 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t40, 32);
			x29_0 = bsl_r(t37, t41, x29_0);
			let t42 = ix_on(t37, t39);
			let t43 = ld_u32((t38.as_ptr() as *const u8).wrapping_add(4) as *const u8, t42, 32);
			x29_4 = bsl_r(t37, t43, x29_4);
			let t44 = ix_on(t37, t39);
			let t45 = ld_u32((t38.as_ptr() as *const u8).wrapping_add(8) as *const u8, t44, 32);
			x29_8 = bsl_r(t37, t45, x29_8);
			let t46 = ix_on(t37, t39);
			let t47 = ld_u32((t38.as_ptr() as *const u8).wrapping_add(12) as *const u8, t46, 32);
			x29_12 = bsl_r(t37, t47, x29_12);
			let t48 = ix_on(t37, t39);
			let t49 = ld_u32((t38.as_ptr() as *const u8).wrapping_add(16) as *const u8, t48, 32);
			x29_16 = bsl_r(t37, t49, x29_16);
			let t50 = ix_on(t37, t39);
			let t51 = ld_u32((t38.as_ptr() as *const u8).wrapping_add(20) as *const u8, t50, 32);
			x29_20 = bsl_r(t37, t51, x29_20);
			let t52 = ix_on(t37, t39);
			let t53 = ld_u8((t38.as_ptr() as *const u8).wrapping_add(24) as *const u8, t52, 32);
			let t54 = tst_r(t53, t53);
			x29_24 = bsl_r(t37, t54, x29_24);
			let t55 = ix_on(t37, t39);
			let t56 = ld_u8((t38.as_ptr() as *const u8).wrapping_add(25) as *const u8, t55, 32);
			let t57 = tst_r(t56, t56);
			x29_25 = bsl_r(t37, t57, x29_25);
			let t58 = ix_on(t37, t39);
			let t59 = ld_u16((t38.as_ptr() as *const u8).wrapping_add(26) as *const u8, t58, 32);
			x29_26 = bsl_r(t37, t59, x29_26);
			let t60 = ix_on(t37, t39);
			let t61 = ld_u32((t38.as_ptr() as *const u8).wrapping_add(28) as *const u8, t60, 32);
			x29_28 = bsl_r(t37, t61, x29_28);
		}
		let mut t62 = Z4;
		let t63 = t32 & x29_24;
		let t64 = t32 & !x29_24;
		if any(&t63) {
			let mut t65 = [[0u8; 32]; 8];
			let t66 = words2(x29_0);
			let t67 = words2(x29_4);
			let t68 = words2(x29_8);
			let t69 = words2(x29_12);
			let t70 = words2(x29_16);
			let t71 = words2(x29_20);
			let t72 = words2(x29_24);
			let t73 = words2(x29_25);
			let t74 = words2(x29_26);
			let t75 = words2(x29_28);
			for j in 0..8 { (t65[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t66[j]); (t65[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t67[j]); (t65[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t68[j]); (t65[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t69[j]); (t65[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t70[j]); (t65[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t71[j]); (t65[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t72[j] != 0); (t65[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t73[j] != 0); (t65[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t74[j] as u16); (t65[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t75[j]); }
			let t76: R<4>;
			let t77 = bits(&t63);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 16];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t65.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t81 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t80);
					t78[j] = vgetq_lane_u32::<0>(t81[0]);
					t78[8 + j] = vgetq_lane_u32::<0>(t81[2]);
				}
				t76 = regs4(t78);
			} else {
				t76 = i92e04dbaf0be5e16(l, lid0, t63, t65.as_ptr() as *const u8, 0u32);
			}
			t62 = bsl_w(t63, t76, t62);
		}
		{
			let t82 = splat64(0u64);
			t62 = bsl_w(t64, t82, t62);
		}
		x30 = t62;
		let mut t83 = Z2;
		let t84 = t32 & x29_24;
		let t85 = t32 & !x29_24;
		if any(&t84) {
			let mut t86 = [[0u8; 32]; 8];
			let t87 = words2(x29_0);
			let t88 = words2(x29_4);
			let t89 = words2(x29_8);
			let t90 = words2(x29_12);
			let t91 = words2(x29_16);
			let t92 = words2(x29_20);
			let t93 = words2(x29_24);
			let t94 = words2(x29_25);
			let t95 = words2(x29_26);
			let t96 = words2(x29_28);
			for j in 0..8 { (t86[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t87[j]); (t86[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t88[j]); (t86[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t89[j]); (t86[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t90[j]); (t86[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t91[j]); (t86[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t92[j]); (t86[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t93[j] != 0); (t86[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t94[j] != 0); (t86[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t95[j] as u16); (t86[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t96[j]); }
			let t97: R<2>;
			let t98 = bits(&t84);
			if t98.count_ones() <= 2 {
				let t99 = words4(x30);
				let mut t100 = [0u32; 8];
				let mut t101 = t98;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102: *const u8 = ((t86.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t103 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t17.as_ptr(), t102, (t99[8 + j] as u64) << 32 | t99[j] as u64);
					t100[j] = vgetq_lane_u32::<0>(t103[0]);
				}
				t97 = regs2(t100);
			} else {
				t97 = i0fe92a222daf68b8(l, lid0, t84, t17.as_ptr(), t86.as_ptr() as *const u8, 0u32, x30);
			}
			t83 = bsl_r(t84, t97, t83);
		}
		{
			t83 = bsl_r(t85, t21, t83);
		}
		x31 = t83;
		let t104 = x29_24 & x29_25;
		let t105 = ceq_r(x31, t21);
		x32 = t104 & t105;
		let mut t106 = Z2;
		let t107 = t32 & x32;
		let t108 = t32 & !x32;
		{
			t106 = bsl_r(t107, t35, t106);
		}
		{
			t106 = bsl_r(t108, t21, t106);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t109 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t110 = 2u32 as usize;
			stj_u32(t32, t106, |j| t109.add(j * t110) as *mut u8);
		} else {
			let t111: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t112 = words2(t111);
			stj_u32(t32, t106, |j| (arg8_x7 as *mut u32).add(t112[j] as usize) as *mut u8);
		}
		let t113: R<2> = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t114 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t115 = 2u32 as usize;
			stj_u32(t32, t113, |j| t114.add(j * t115) as *mut u8);
		} else {
			let t116: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t117 = words2(t116);
			stj_u32(t32, t113, |j| (arg8_x7 as *mut u32).add(t117[j] as usize) as *mut u8);
		}
		i07563fa947a53de0(l, lid0, t32);
		x33 = t21;
		x34 = 0u32;
		let mut t118 = t32;
		loop {
			let t119 = iota(x9);
			let t120 = splat(x34);
			let t121 = cgt_r(t119, t120);
			let t122 = x32 & t121;
			let t123 = ceq_r(x33, t21);
			let t124 = t122 & t123;
			t118 = t118 & t124;
			if !any(&t118) { break; }
			let mut t125 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t126: R<2> = lo(x30);
				let t127 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x34).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t125 = ceq_r(t127, t126);
			}
			let t128 = t118 & t125;
			let mut t129: R<2> = t125;
			if any(&t128) {
				let t130: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t131 = splat(t130);
				let t132 = ib4f0b94237d6259d(l, lid0, t128, t15.as_ptr(), x17, x20, t131);
				let mut t133 = [[0u8; 32]; 8];
				let t134 = words2(x29_0);
				let t135 = words2(x29_4);
				let t136 = words2(x29_8);
				let t137 = words2(x29_12);
				let t138 = words2(x29_16);
				let t139 = words2(x29_20);
				let t140 = words2(x29_24);
				let t141 = words2(x29_25);
				let t142 = words2(x29_26);
				let t143 = words2(x29_28);
				for j in 0..8 { (t133[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t134[j]); (t133[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t135[j]); (t133[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t136[j]); (t133[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t137[j]); (t133[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t138[j]); (t133[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t139[j]); (t133[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t140[j] != 0); (t133[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t141[j] != 0); (t133[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t142[j] as u16); (t133[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t143[j]); }
				let t144: R<2>;
				let t145 = bits(&t128);
				if t145.count_ones() <= 2 {
					let mut t146 = [0u32; 8];
					let mut t147 = t145;
					while t147 != 0 {
						let j = t147.trailing_zeros() as usize;
						t147 &= t147 - 1;
						let t148: *const u8 = ((t132.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t149: *const u8 = ((t133.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t150 = ic8393712a0f7cce7(l, lid0, splat(u32::MAX), t148, t149);
						t146[j] = if t150 { u32::MAX } else { 0 };
					}
					t144 = regs2(t146);
				} else {
					t144 = i0ade756fd28cff23(l, lid0, t128, t132.as_ptr() as *const u8, 0u32, t133.as_ptr() as *const u8, 0u32);
				}
				t129 = bsl_r(t128, t144, t129);
			}
			let t151 = t118 & t129;
			{
				let t152 = splat(x34);
				x33 = bsl_r(t151, t152, x33);
			}
			let t153 = t118 & live;
			let t154 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		let t155 = ceq_r(x33, t21);
		x35 = x32 & t155;
		let mut t156 = Z2;
		let t157 = t32 & x35;
		let t158 = t32 & !x35;
		if any(&t157) {
			let mut t159 = [[0u8; 32]; 8];
			let t160 = words2(x29_0);
			let t161 = words2(x29_4);
			let t162 = words2(x29_8);
			let t163 = words2(x29_12);
			let t164 = words2(x29_16);
			let t165 = words2(x29_20);
			let t166 = words2(x29_24);
			let t167 = words2(x29_25);
			let t168 = words2(x29_26);
			let t169 = words2(x29_28);
			for j in 0..8 { (t159[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t160[j]); (t159[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t161[j]); (t159[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t162[j]); (t159[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t163[j]); (t159[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t164[j]); (t159[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t165[j]); (t159[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t166[j] != 0); (t159[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t167[j] != 0); (t159[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t168[j] as u16); (t159[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t169[j]); }
			let t170: R<2>;
			let t171 = bits(&t157);
			if t171.count_ones() <= 2 {
				let mut t172 = [0u32; 8];
				let mut t173 = t171;
				while t173 != 0 {
					let j = t173.trailing_zeros() as usize;
					t173 &= t173 - 1;
					let t174: *const u8 = ((t159.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t175 = if07a14d06792504b(l, lid0, t174);
					t172[j] = vgetq_lane_u32::<0>(t175[0]);
				}
				t170 = regs2(t172);
			} else {
				t170 = i7290521960c4fbd7(l, lid0, t157, t159.as_ptr() as *const u8, 0u32);
			}
			t156 = bsl_r(t157, t170, t156);
		}
		{
			let t176 = Z2;
			t156 = bsl_r(t158, t176, t156);
		}
		x36 = t156;
		let mut t177 = Z2;
		let t178 = t32 & x35;
		let t179 = t32 & !x35;
		{
			let t180 = splat(1u32);
			t177 = bsl_r(t178, t180, t177);
		}
		{
			let t181 = Z2;
			t177 = bsl_r(t179, t181, t177);
		}
		let t182 = i0f499d605d2cc203(l, lid0, t32, t177, x9, x10, arg8);
		let t183 = iota(0u32);
		let t184 = ix_on(t32, t183);
		x37_0 = ld_u32((t182.as_ptr() as *const u8) as *const u8, t184, 8);
		let t185 = i0f499d605d2cc203(l, lid0, t32, x36, x9, x10, arg8);
		let t186 = ix_on(t32, t183);
		x38_0 = ld_u32((t185.as_ptr() as *const u8) as *const u8, t186, 8);
		let t187: R<2>;
		let t188 = bits(&t32);
		if t188.count_ones() <= 2 {
			let mut t189 = [0u32; 8];
			let mut t190 = t188;
			while t190 != 0 {
				let j = t190.trailing_zeros() as usize;
				t190 &= t190 - 1;
				let t191 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t189[j] = t191;
			}
			t187 = regs2(t189);
		} else {
			let t192 = i0770a6795668aa05(l, lid0, t32, t17.as_ptr(), 32u32);
			t187 = splat(t192);
		}
		x39 = t187;
		let t193: R<2>;
		let t194 = bits(&t32);
		if t194.count_ones() <= 2 {
			let mut t195 = [0u32; 8];
			let mut t196 = t194;
			while t196 != 0 {
				let j = t196.trailing_zeros() as usize;
				t196 &= t196 - 1;
				let t197 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t195[j] = t197;
			}
			t193 = regs2(t195);
		} else {
			let t198 = i0770a6795668aa05(l, lid0, t32, t17.as_ptr(), 40u32);
			t193 = splat(t198);
		}
		x40 = t193;
		let t199: R<2>;
		let t200 = bits(&t32);
		if t200.count_ones() <= 2 {
			let mut t201 = [0u32; 8];
			let mut t202 = t200;
			while t202 != 0 {
				let j = t202.trailing_zeros() as usize;
				t202 &= t202 - 1;
				let t203 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t201[j] = t203;
			}
			t199 = regs2(t201);
		} else {
			let t204 = i0770a6795668aa05(l, lid0, t32, t17.as_ptr(), 56u32);
			t199 = splat(t204);
		}
		x41 = t199;
		let t205 = x39 + x37_0;
		let t206 = splat(x23);
		let t207 = clt_r(t205, t206);
		let t208 = x35 & t207;
		let t209 = x40 + x38_0;
		let t210 = t209 + x36;
		let t211 = splat(x24);
		let t212 = cle_r(t210, t211);
		let t213 = t208 & t212;
		let t214 = x41 + x37_0;
		let t215 = splat(x25);
		let t216 = clt_r(t214, t215);
		x42 = t213 & t216;
		x43 = t21;
		let t217 = t32 & x42;
		if any(&t217) {
			let t218: R<2>;
			let t219 = bits(&t217);
			if t219.count_ones() <= 2 {
				let mut t220 = [0u32; 8];
				let mut t221 = t219;
				while t221 != 0 {
					let j = t221.trailing_zeros() as usize;
					t221 &= t221 - 1;
					let t222 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t220[j] = t222;
				}
				t218 = regs2(t220);
			} else {
				let t223 = ib161abb0e61ee47a(l, lid0, t217, t17.as_ptr(), 88u32, 1u32);
				t218 = splat(t223);
			}
			let t224 = t218 + x40;
			x44 = t224 + x38_0;
			x45 = x29_8;
			let mut t225 = t217;
			loop {
				let mut t226 = [[0u8; 32]; 8];
				let t227 = words2(x29_0);
				let t228 = words2(x29_4);
				let t229 = words2(x29_8);
				let t230 = words2(x29_12);
				let t231 = words2(x29_16);
				let t232 = words2(x29_20);
				let t233 = words2(x29_24);
				let t234 = words2(x29_25);
				let t235 = words2(x29_26);
				let t236 = words2(x29_28);
				for j in 0..8 { (t226[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t227[j]); (t226[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t228[j]); (t226[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t229[j]); (t226[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t230[j]); (t226[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t231[j]); (t226[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t232[j]); (t226[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t233[j] != 0); (t226[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t234[j] != 0); (t226[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t235[j] as u16); (t226[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t236[j]); }
				let t237 = t226.as_ptr() as *const u8;
				let t238 = i65d3f2a85b7d1d24(l, lid0, t225, t237, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t225, t238, x47);
				let t239 = Z2;
				let t240 = cne_r(t238, t239);
				let t241 = cne_r(x47, t21);
				let t242 = t240 & t241;
				t225 = t225 & t242;
				if !any(&t225) { break; }
				x48 = 0u32;
				let mut t243 = t225;
				loop {
					let t244 = splat(x48);
					let t245 = clt_r(t244, x47);
					t243 = t243 & t245;
					if !any(&t243) { break; }
					let t246: R<2> = R(core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x48) & 31) as i32)))));
					let t247: R<2> = R(core::array::from_fn(|r| vandq_u32(t246[r], vdupq_n_u32(255))));
					let t248 = x44;
					x44 = x44 - t243;
					let t249 = words2(t248);
					stj_u8(t243, t247, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t249[j] as usize * 1));
					let t250 = t243 & live;
					let t251 = x48;
					x48 = x48.wrapping_add(1u32);
				}
			}
			let t252 = x40 + x38_0;
			let t253 = t252 + x36;
			let t254: R<2>;
			let t255 = bits(&t217);
			if t255.count_ones() <= 2 {
				let mut t256 = [0u32; 8];
				let mut t257 = t255;
				while t257 != 0 {
					let j = t257.trailing_zeros() as usize;
					t257 &= t257 - 1;
					let t258 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t256[j] = t258;
				}
				t254 = regs2(t256);
			} else {
				let t259 = ib161abb0e61ee47a(l, lid0, t217, t17.as_ptr(), 64u32, 8u32);
				t254 = splat(t259);
			}
			let t260 = x39 + x37_0;
			let t261 = splat(8u32);
			let t262 = t261 * t260;
			let t263 = t254 + t262;
			let t264 = cat_w(lo(t253), Z2);
			let t265 = words2(t263);
			stj_u64(t217, t264, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t265[j] as usize * 1));
			let t266: R<2>;
			let t267 = bits(&t217);
			if t267.count_ones() <= 2 {
				let mut t268 = [0u32; 8];
				let mut t269 = t267;
				while t269 != 0 {
					let j = t269.trailing_zeros() as usize;
					t269 &= t269 - 1;
					let t270 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t268[j] = t270;
				}
				t266 = regs2(t268);
			} else {
				let t271 = ib161abb0e61ee47a(l, lid0, t217, t17.as_ptr(), 72u32, 8u32);
				t266 = splat(t271);
			}
			let t272 = x39 + x37_0;
			let t273 = t261 * t272;
			let t274 = t266 + t273;
			let t275 = words2(t274);
			stj_u64(t217, x30, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t275[j] as usize * 1));
			let t276 = splat(x22);
			let t277 = t276 + x39;
			let t278 = t277 + x37_0;
			x43 = bsl_r(t217, t278, x43);
		}
		let t279 = (x26 as *mut u32).add(x9 as usize);
		if all(&t32) {
			vst1q_u32(t279.add(0), x43[0]);
			vst1q_u32(t279.add(4), x43[1]);
		} else {
			stj_u32(t32, x43, |j| t279.add(j) as *mut u8);
		}
		let mut t280 = Z2;
		let t281 = t32 & x42;
		let t282 = t32 & !x42;
		{
			let t283 = splat(1u32);
			t280 = bsl_r(t281, t283, t280);
		}
		{
			let t284 = Z2;
			t280 = bsl_r(t282, t284, t280);
		}
		x49 = i095ce40603a4dd25(l, lid0, t32, t280, x9, x10, arg8);
		let mut t285 = Z2;
		let t286 = t32 & x42;
		let t287 = t32 & !x42;
		{
			t285 = bsl_r(t286, x36, t285);
		}
		{
			let t288 = Z2;
			t285 = bsl_r(t287, t288, t285);
		}
		x50 = i095ce40603a4dd25(l, lid0, t32, t285, x9, x10, arg8);
		i33c4e8cd5e2c45f5(l, lid0, t32);
		let t289 = iota(x9);
		let t290 = Z2;
		let t291 = ceq_r(t289, t290);
		let t292 = t32 & t291;
		{
			let t293 = bits(&t292);
			let t294 = words2(x39);
			let t295 = words2(x41);
			let t296 = words2(x40);
			let mut t297 = t293;
			while t297 != 0 {
				let j = t297.trailing_zeros() as usize;
				t297 &= t297 - 1;
				i6539dc1390e92472(l, lid0, t17.as_ptr(), x22, t294[j], x49, t295[j], t296[j], x50);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, t32);
		let t298 = cne_r(x29_28, t21);
		let t299 = x29_24 & t298;
		let t300 = t32 & t299;
		if any(&t300) {
			x51 = x31;
			let t301 = !x29_25;
			let t302 = ceq_r(x31, t21);
			let t303 = t301 & t302;
			let t304 = t300 & t303;
			if any(&t304) {
				let mut t305 = [[0u8; 32]; 8];
				let t306 = words2(x29_0);
				let t307 = words2(x29_4);
				let t308 = words2(x29_8);
				let t309 = words2(x29_12);
				let t310 = words2(x29_16);
				let t311 = words2(x29_20);
				let t312 = words2(x29_24);
				let t313 = words2(x29_25);
				let t314 = words2(x29_26);
				let t315 = words2(x29_28);
				for j in 0..8 { (t305[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t306[j]); (t305[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t307[j]); (t305[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t308[j]); (t305[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t309[j]); (t305[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t310[j]); (t305[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t311[j]); (t305[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t312[j] != 0); (t305[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t313[j] != 0); (t305[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t314[j] as u16); (t305[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t315[j]); }
				let t316: R<2>;
				let t317 = bits(&t304);
				if t317.count_ones() <= 2 {
					let t318 = words4(x30);
					let mut t319 = [0u32; 8];
					let mut t320 = t317;
					while t320 != 0 {
						let j = t320.trailing_zeros() as usize;
						t320 &= t320 - 1;
						let t321: *const u8 = ((t305.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t322 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t17.as_ptr(), t321, (t318[8 + j] as u64) << 32 | t318[j] as u64);
						t319[j] = vgetq_lane_u32::<0>(t322[0]);
					}
					t316 = regs2(t319);
				} else {
					t316 = i0fe92a222daf68b8(l, lid0, t304, t17.as_ptr(), t305.as_ptr() as *const u8, 0u32, x30);
				}
				x52 = t316;
				let t323 = cne_r(x52, t21);
				let t324 = splat(x22);
				let t325 = t324 + x39;
				let t326 = t325 + x37_0;
				let t327 = clt_r(x52, t326);
				let t328 = t323 & t327;
				let mut t329 = Z2;
				let t330 = t304 & t328;
				let t331 = t304 & !t328;
				{
					t329 = bsl_r(t330, x52, t329);
				}
				{
					t329 = bsl_r(t331, t290, t329);
				}
				x51 = bsl_r(t304, t329, x51);
			}
			let t332 = t300 & !t303;
			if any(&t332) {
				let t333 = t332 & x35;
				{
					x51 = bsl_r(t333, x43, x51);
				}
				let t334 = t332 & !x35;
				if any(&t334) {
					let t335 = t334 & x32;
					if any(&t335) {
						let t336 = ix_on(t335, x33);
						let t337 = x26 as *const u32;
						let mut t338 = Z2;
						let t339 = words2(t336);
						t338 = ldj_u32(|j| t337.add(t339[j] as usize) as *const u8);
						x51 = bsl_r(t335, t338, x51);
					}
				}
			}
			let t340 = words2(x29_28);
			stj_u32(t300, x51, |j| (x17 as *mut u8).add(t340[j] as usize * 1));
		}
		i07563fa947a53de0(l, lid0, t32);
		let t341 = t32 & live;
		x27 = x27.wrapping_add(x10);
	}
}

/// `text_same`.
pub(super) unsafe fn ic8393712a0f7cce7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: i32 = 0;
	let mut x5: i32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i1f71eeb1ac36348e(l, lid0, live, x0);
	let t1 = i1f71eeb1ac36348e(l, lid0, live, x1);
	't2: loop {
		if !true { break; }
		x4 = i230608452341d22c(l, lid0, live, t0.as_ptr());
		x5 = i230608452341d22c(l, lid0, live, t1.as_ptr());
		if ((x4) != (x5)) {
			res = 0i32 != 0;
			return res;
		}
		if ((x4) < (0i32)) {
			res = x4 == (-1i32);
			return res;
		}
	}
	res
}

/// `rr_number`.
pub(super) unsafe fn ic84b9b29cf2d7e19(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: &mut R<4>) -> R<2> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z2; 5];
	let [mut x6, mut x7, mut x3_0] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i5d43f91b8a0c5eca(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11 = clt_r(x4, x3_12);
		let t12: R<2> = lo(x4);
		let t13 = x3_0 + cat_w(t12, Z2);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16 = ceq_r(t14, t15);
		x5 = t11 & t16;
		let t17 = clt_r(x4, x3_12);
		let t18: R<2> = lo(x4);
		let t19 = x3_0 + cat_w(t18, Z2);
		let t20 = lda_u8(t19, live);
		let t21 = ceq_r(t20, t15);
		let t22: R<2> = lo(x4);
		let t23 = x3_0 + cat_w(t22, Z2);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t21 | t26;
		let t28 = t17 & t27;
		let t29 = live & t28;
		{
			let t30 = x4;
			x4 = x4 - t29;
		}
		let t31 = ceq_r(x4, x3_12);
		let t32 = live & t31;
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z4;
			let t35 = live & x5;
			let t36 = live & !x5;
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = bsl_w(t35, t37, t34);
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = bsl_w(t36, t38, t34);
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40 = clt_r(x4, x3_12);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41: R<2> = lo(x4);
				let t42 = x3_0 + cat_w(t41, Z2);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = t43 - t44;
				let t45 = splat(9u32);
				let t46 = cgt_r(x8, t45);
				let t47: R<2> = lo(x8);
				let t48 = x7 - cat_w(t47, Z2);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[2]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(4), t48[1]); vst1q_u32(t50xh.as_mut_ptr().add(4), t48[3]); vst1q_u32(t50yl.as_mut_ptr().add(4), t49[1]); vst1q_u32(t50yh.as_mut_ptr().add(4), Z);
				for j in 0..8 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<2> = R([vld1q_u32(t50xl.as_ptr().add(0)), vld1q_u32(t50xl.as_ptr().add(4))]);
				let t52: R<2> = R([vld1q_u32(t50xh.as_ptr().add(0)), vld1q_u32(t50xh.as_ptr().add(4))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55 = t46 | t54;
				let t56 = t39 & t55;
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t56, t57, res);
					live = live & !t56;
				}
				let t58 = t39 & live;
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<2> = lo(x8);
					let t61 = t59 + cat_w(t60, Z2);
					x6 = bsl_w(t58, t61, x6);
				}
				let t62 = t39 & live;
				let t63 = splat(1u32);
				let t64 = x4 + t63;
				let t65 = x4;
				x4 = t64;
				t39 = t39 & live;
			}
			if any(&live) {
				let mut t66 = Z4;
				let t67 = live & x5;
				let t68 = live & !x5;
				{
					let t69 = splat64(0u64) - x6;
					t66 = bsl_w(t67, t69, t66);
				}
				{
					t66 = bsl_w(t68, x6, t66);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t66, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t70, res);
				live = live & !live;
			}
		}
	}
	res
}


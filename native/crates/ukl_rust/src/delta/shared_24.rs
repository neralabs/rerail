//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_filter_write_inner`.
pub(super) unsafe fn i72bab107d0c16665(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z2; 8];
	let mut x18 = Z4;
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
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t16 = splat(5u32);
		let t17 = cne_r(t15, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = ibd4f8481fb585b67(l, lid0, live, x11, t19, x12, x10, x14, 5u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(x15, t20);
			let t22 = live & t21;
			{
				live = live & !t22;
			}
			if any(&live) {
				let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ibd9704073a446717(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = i7e971682b1fe31dd(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z4;
				let t28 = live & x17;
				let t29 = live & !x17;
				if any(&t28) {
					let t30: R<4>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 16];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[8 + j] = (t35 >> 32) as u32;
						}
						t30 = regs4(t32);
					} else {
						let t36 = if760e5411abc21d8(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = bsl_w(t28, t30, t27);
				}
				if any(&t29) {
					let t37: R<4>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 16];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[8 + j] = (t42 >> 32) as u32;
						}
						t37 = regs4(t39);
					} else {
						let t43 = if760e5411abc21d8(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = bsl_w(t29, t37, t27);
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = x13 & t45;
				let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = i1735e90de608c4cd(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 5u32);
				let t50 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = if4a43c56b26c0eba(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 5u32, x18, x19);
				x22 = x19 + x21;
				let mut t54 = live;
				loop {
					let t55 = x19 + x20;
					let t56 = clt_r(x22, t55);
					t54 = t54 & t56;
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = words4(x18);
						let t59 = words2(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							if95e4e6dd2e959f3(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i086009866102a0b9(l, lid0, t54, x18, x22);
					}
					let t61 = t54 & live;
					let t62 = splat(1u32);
					let t63 = x22 + t62;
					let t64 = x22;
					x22 = t63;
				}
				let mut t65: bool = 5u32 == 1u32;
				if !t65 {
					t65 = 5u32 == 2u32;
				}
				let t66 = !x17;
				let t67: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t65 { u32::MAX } else { 0 }), t66[r])));
				let t68 = Z2;
				let t69 = cne_r(x21, t68);
				let t70 = t67 & t69;
				let t71 = live & t70;
				{
					let t72: R<4>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 16];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t77: u64 = t76 as usize as u64;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t72 = regs4(t74);
					} else {
						let t78 = if760e5411abc21d8(l, lid0, t71, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t72 = splat64(t78 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t71, t72, 328u32, x21);
				}
				let mut t79: bool = 5u32 == 1u32;
				if !t79 {
					t79 = 5u32 == 2u32;
				}
				let t80 = !x17;
				let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t79 { u32::MAX } else { 0 }), t80[r])));
				let t82 = cne_r(x21, t68);
				let t83 = t81 & t82;
				let t84 = live & t83;
				let mut t85: R<2> = t83;
				if any(&t84) {
					let t86: R<2>;
					let t87 = bits(&t84);
					if t87.count_ones() <= 2 {
						let t88 = words2(x15);
						let mut t89 = [0u32; 8];
						let mut t90 = t87;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i14e1b1f88298d9e3(l, lid0, splat(u32::MAX), x11, t88[j]);
							t89[j] = if t91 { u32::MAX } else { 0 };
						}
						t86 = regs2(t89);
					} else {
						t86 = i086fb20c1506afcf(l, lid0, t84, x11, x15);
					}
					t85 = bsl_r(t84, t86, t85);
				}
				let t92 = live & t85;
				{
					let t93: R<4>;
					let t94 = bits(&t92);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 16];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t98: u64 = t97 as usize as u64;
							t95[j] = t98 as u32;
							t95[8 + j] = (t98 >> 32) as u32;
						}
						t93 = regs4(t95);
					} else {
						let t99 = if760e5411abc21d8(l, lid0, t92, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t93 = splat64(t99 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t92, t93, 376u32, x21);
				}
				let t100 = !x17;
				let t101: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 5u32 == 2u32 { u32::MAX } else { 0 }), t100[r])));
				let mut t102 = Z2;
				let t103 = live & t101;
				let t104 = live & !t101;
				if any(&t103) {
					let t105: R<4>;
					let t106 = bits(&t103);
					if t106.count_ones() <= 2 {
						let mut t107 = [0u32; 16];
						let mut t108 = t106;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t110: u64 = t109 as usize as u64;
							t107[j] = t110 as u32;
							t107[8 + j] = (t110 >> 32) as u32;
						}
						t105 = regs4(t107);
					} else {
						let t111 = if760e5411abc21d8(l, lid0, t103, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t105 = splat64(t111 as usize as u64);
					}
					let t112 = i5e07743418679495(l, lid0, t103, arg0, x11, t105, t26.as_ptr(), x12, x10, x15);
					t102 = bsl_r(t103, t112, t102);
				}
				{
					t102 = bsl_r(t104, t68, t102);
				}
				x23 = t102;
				let t113 = cne_r(x23, t68);
				let t114 = live & t113;
				{
					let t115: R<4>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let mut t117 = [0u32; 16];
						let mut t118 = t116;
						while t118 != 0 {
							let j = t118.trailing_zeros() as usize;
							t118 &= t118 - 1;
							let t119 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t120: u64 = t119 as usize as u64;
							t117[j] = t120 as u32;
							t117[8 + j] = (t120 >> 32) as u32;
						}
						t115 = regs4(t117);
					} else {
						let t121 = if760e5411abc21d8(l, lid0, t114, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t115 = splat64(t121 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t114, t115, 336u32, x23);
				}
			}
		}
	}
}

/// `wv_ent_next`.
#[inline]
pub(super) unsafe fn i7332e7bc956a35f8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x0, x1.wrapping_sub(1u32));
	res = (x0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x2.wrapping_add(1u32).wrapping_add(0u32))) as u64) as usize) as *const i64).read_unaligned() as u32;
	return res;
}

/// `delta_runs_shape_of`.
pub(super) unsafe fn i73421e08a0bddd8a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `wave_retract_scan_inner`.
pub(super) unsafe fn i7356ff83ff3135dd(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: bool = false;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: bool = false;
	let [mut x28, mut x29] = [Z2; 2];
	let mut x22 = Z4;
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
		x15 = id97af64fc56f8a79(l, lid0, live, x12);
		if ((x14) == (4u32)) {
			let mut t11: bool = (x12.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t11 {
				t11 = (x12.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t11 {
				return;
			}
			x16 = (x12.wrapping_add(364usize) as *const u32).read_unaligned();
			x17 = (x12.wrapping_add(368usize) as *const u32).read_unaligned();
			x18 = 0u32;
			loop {
				if !(x18 < x15) { break; }
				x19 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x20 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				x21 = x20 != 0u32;
				let mut t12: bool = x16 == 1u32;
				if t12 {
					t12 = x19 == 1u32;
				}
				let mut t13: bool = t12;
				if t13 {
					t13 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x17;
				}
				if t13 {
					let t14: u32;
					if !(x21) {
						t14 = 5u32;
					} else {
						let t15: u32;
						if (((4294967295u32).wrapping_sub(x20)) <= (x17)) {
							t15 = 2u32;
						} else {
							t15 = 7u32;
						}
						t14 = t15;
					}
					(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t14);
				} else {
					let mut t16: bool = x16 == 2u32;
					if t16 {
						t16 = x19 == 3u32;
					}
					let mut t17: bool = t16;
					if t17 {
						t17 = x21;
					}
					if t17 {
						(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t18 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		x22 = splat64(0u64);
		x23 = 0u32;
		't19: loop {
			if !(x23 < 8u32) { break; }
			't20: {
				x24 = 0u32;
				x25 = 0u32;
				x26 = 0u32;
				't21: loop {
					if !(x26 < x15) { break; }
					't22: {
						let t23 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x26, x13, x14);
						if ((t23) != (x23)) {
							break 't22;
						}
						x27 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x26).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
						let t24 = i4de9470dc72e4c0a(l, lid0, live, x27);
						let t25: u32;
						if t24 {
							t25 = 1u32;
						} else {
							t25 = 0u32;
						}
						let t26 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						let t27: u32;
						if t26 {
							t27 = 1u32;
						} else {
							t27 = 0u32;
						}
						x24 = x24.wrapping_add(t25.wrapping_add(t27));
						let t28 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						if t28 {
							let t29 = x25;
							x25 = x25.wrapping_add(1u32);
						}
					}
					let t30 = x26;
					x26 = x26.wrapping_add(1u32);
				}
				if ((x14) == (4u32)) {
					(x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x23)) as u64) as usize) as *mut u32).write_unaligned(x25);
				}
				if ((x24) == (0u32)) {
					break 't20;
				}
				let t31: u32 = (arg1.wrapping_add((2u32.wrapping_add(x23) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t32 = if760e5411abc21d8(l, lid0, live, arg0, t31);
				x28 = i365322609480ee58(l, lid0, live, t32, x24);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x28, t33);
				let mut t35 = Z2;
				let t36 = live & t34;
				let t37 = live & !t34;
				{
					let t38 = splat(268435455u32);
					t35 = bsl_r(t36, t38, t35);
				}
				{
					t35 = bsl_r(t37, x28, t35);
				}
				x29 = t35;
				x30 = 0u32;
				't39: loop {
					if !(x30 < 2u32) { break; }
					x31 = 0u32;
					't40: loop {
						if !(x31 < x15) { break; }
						't41: {
							let t42 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x31, x13, x14);
							if ((t42) != (x23)) {
								break 't41;
							}
							x32 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
							x33 = i4de9470dc72e4c0a(l, lid0, live, x32);
							x34 = i0592d0bdf8f5b70c(l, lid0, live, x32);
							let t43: i32;
							if ((x30) != (0u32)) {
								t43 = (!x34) as i32;
							} else {
								t43 = (!x33) as i32;
							}
							if ((t43) != 0) {
								break 't41;
							}
							let mut t44: bool = x30 != 0u32;
							if t44 {
								t44 = x33;
							}
							if t44 {
								let t45 = bits(&live);
								if t45 != 0 {
								    let j = 31 - t45.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(6u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							} else {
								let t46 = bits(&live);
								if t46 != 0 {
								    let j = 31 - t46.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							}
							let t47 = splat(268435455u32);
							let t48 = cne_r(x29, t47);
							let t49 = live & t48;
							{
								let t50 = x29;
								x29 = x29 - t49;
								let t51 = x22 + splat64(1u64);
								let t52 = x22;
								x22 = bsl_w(t49, t51, x22);
							}
						}
						let t53 = x31;
						x31 = x31.wrapping_add(1u32);
					}
					let t54 = x30;
					x30 = x30.wrapping_add(1u32);
				}
			}
			let t55 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t56 = splat64((x12.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
		let t57 = words4(t56);
		let t58 = bits(&live);
		if t58 != 0 { let j = 31 - t58.leading_zeros() as usize; (x12.wrapping_add(344usize) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); }
	}
}

/// `refused`.
#[inline]
pub(super) unsafe fn i736016fbe3cc6873(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `wn_heap`.
pub(super) unsafe fn i73a7a1d54d197ea5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> [[u8; 8]; 8] {
	let [mut x3_0, mut x3_4] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	let t0 = i100028daf032426a(l, lid0, live, x0, 36u32);
	let t1 = splat(8u32);
	let t2 = x1 + t1;
	let t3 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t4 = splat(8u32.wrapping_mul(t3));
	let t5 = t2 + t4;
	let t6 = splat(12u32);
	let t7 = t5 + t6;
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10 = splat(384u32.wrapping_add(t0));
	x3_0 = t10 + t9;
	x3_4 = x2;
	let mut t11 = [[0u8; 8]; 8];
	let t12 = words2(x3_0);
	let t13 = words2(x3_4);
	for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t12[j]); (t11[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t13[j]); }
	for j in 0..8 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `k0_total`.
#[inline]
pub(super) unsafe fn i73aee4535311dec9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `span_len`.
#[inline]
pub(super) unsafe fn i73dce52077d13813(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_gfind`.
#[inline(never)]
pub(super) unsafe fn i73dd01ec948a113e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>, x12: u32, x13: u32) -> R<2> {
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x15, mut x17] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x14 = (x7.wrapping_add(328usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i3368b0118ef1341c(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, x11);
	let t1 = splat(x14);
	x15 = t0 & t1;
	x16 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x16 <= x14 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words2(x15);
			let mut t7 = [0u32; 8];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i8822c234cfc1ffca(l, lid0, splat(u32::MAX), x7, t6[j], 0u32);
				t7[j] = t9;
			}
			t4 = regs2(t7);
		} else {
			t4 = i31d303d93b7d97e8(l, lid0, t2, x7, x15, 0u32);
		}
		let t10 = ix_on(t2, t4);
		x17 = ld_u32(x7 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x17, t11);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x17 - t16;
			let t18 = i81ae8abd0d6e722c(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, x11, t17, x12, x13);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x15, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x15 + t16;
				let t22 = splat(x14);
				x15 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x16;
		x16 = x16.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `layer_of`.
pub(super) unsafe fn i73e42819266dde6d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, x0, x1);
	let t0 = id5db5c6602de181a(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t0);
	let t1 = idd17666eae9f8eed(l, lid0, live, x2);
	if t1 {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
		let t2 = ia1d39e564367d042(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t2);
		let t3 = i66b3d4aeaecfe11a(l, lid0, live, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t3);
		let t4 = ib982d6185cf64269(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(t4));
		((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(344usize).wrapping_add(48usize));
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize));
	let t5 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t5);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let mut t6: bool = ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32;
	if t6 {
		t6 = (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64;
	}
	let t7: *const u8;
	if t6 {
		t7 = x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize);
	} else {
		t7 = 0u64 as u64 as usize as *const u8;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(t7);
	let t8 = i6660b36bab760404(l, lid0, live, x2);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(t8);
	let t9: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t9 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t9 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(432usize).wrapping_add(48usize));
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn i73fa7489af46464e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i52a52a764aff6ca5(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t9, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t10 = splat(3u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
			t9 = t9 & live;
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = t9 & t11;
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<4>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words2(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = regs4(t15);
		} else {
			let t19: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
			let t20: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
			let t21 = cat_w(lo(t19), lo(t20));
			let t22 = splat64(x0b as usize as u64) + t21;
			let t23 = cat_w(lo(t22), hi(t22));
			t12 = i1191676f798a88c6(l, lid0, live, t23, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t12, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i7403ab9df5a606ff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z4;
	x4 = i05d8562f3c727123(l, lid0, live, x0, x1, x2);
	x5 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = i994290b359c24673(l, lid0, live, x4);
	let t0 = id24ad362ddeee67f(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<4>;
	if ((x7) == (x6)) {
		let t2: R<4>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 16];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[8 + j] = (t7 >> 32) as u32;
		}
		t2 = regs4(t4);
		t1 = t2;
	} else {
		t1 = splat64(x7);
	}
	res = t1;
	return res;
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn i740c5120214a7304(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if71d5b67cf53d272(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if71d5b67cf53d272(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_is_statement`.
pub(super) unsafe fn i741d2d3e57ad0b95(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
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
				let t9 = ib8e24ae35c41914d(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = regs2(t7);
		} else {
			let t10 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t11 = splat64(x0.wrapping_add(40usize) as usize as u64);
			t5 = i1c8cc5d5b29e0c7f(l, lid0, t3, t10, t11, t0);
		}
		let t12 = ceq_r(t5, t1);
		t4 = bsl_r(t3, t12, t4);
	}
	let t13 = live & t4;
	let mut t14: R<2> = t4;
	if any(&t13) {
		let t15: R<2>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 8];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t15 = regs2(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t15 = i2ec516cdbf5d05e8(l, lid0, t13, t20, t0);
		}
		t14 = bsl_r(t13, t15, t14);
	}
	res = t14;
	return res;
}

/// `wv_value`.
pub(super) unsafe fn i74403984cfc85eac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<4> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x6 = x5 & 255u32;
	x7 = x5.wrapping_shr(8u32 as u32) & 255u32;
	x8 = x5.wrapping_shr(16u32 as u32) & 255u32;
	if ((x7) == (255u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x7) == (253u32)) {
		let t0 = i42df9b8a8d868343(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		let t1 = ida16f58f53057246(l, lid0, live, (x1.wrapping_add(32usize) as *const *const u8).read_unaligned(), (x3.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned());
		res = splat64(t1 as u64);
		return res;
	}
	let mut t2: bool = x7 == 6u32;
	if !t2 {
		t2 = x6 == 255u32;
	}
	let t3: u32;
	if t2 {
		t3 = 0u32;
	} else {
		let t4 = i42df9b8a8d868343(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		t3 = (x3.wrapping_add((t4 as u64) as usize) as *const u32).read_unaligned();
	}
	x9 = t3;
	res = i91d14f89f450aa66(l, lid0, live, x0, x1, x2, x7, x9, x8);
	return res;
}

/// `probe_outside`.
pub(super) unsafe fn i74427ceadd78a169(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = i7a129ee4ae12ad9c(l, lid0, live, x1b, x1i, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14 = t10 | t13;
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `ch_chain_reads`.
pub(super) unsafe fn i74be8e1716df262a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = x1.wrapping_add(48u32);
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x4 < x5) { break; }
		let mut t1: bool = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x2;
		if t1 {
			t1 = ((x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == 255u32;
		}
		if t1 {
			res = 1i32 != 0;
			return res;
		}
		x3 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `px_at`.
#[inline]
pub(super) unsafe fn i74cc5bcae0ac2465(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x0;
	let t2 = splat(328u32);
	res = t2 + t1;
	return res;
}

/// `merge_encwords_items_n`.
pub(super) unsafe fn i74dca5b7c086c34c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_0 = (t5.as_ptr() as *const *const u8).read_unaligned();
	x9_60 = (t5.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = (x9_0.wrapping_add((x9_60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `wv_ekey`.
pub(super) unsafe fn i75046964538a1f62(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = splat(x5);
		let t6 = i38a333560578e18c(l, lid0, t3, x0b, x0i, x1, t5);
		t2 = bsl_w(t3, t6, t2);
	}
	if any(&t4) {
		let t7 = iota(x0i);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u64(x0b as *const u8, t8, 120);
		let t10 = ix_on(t4, t7);
		let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 120);
		let t12 = splat(x5);
		let t13 = iea76f0c8991c66be(l, lid0, t4, t9, t11, x2, x3, x4, t12);
		t2 = bsl_w(t4, t13, t2);
	}
	res = t2;
	return res;
}

/// `chains_count_inner`.
pub(super) unsafe fn i753d455ac501f6fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let [mut x13, mut x17] = [Z2; 2];
	let [mut x14, mut x15] = [Z4; 2];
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
		let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
		let t12 = cat_w(lo(t11), Z2);
		let t13 = i232d6db3e563b71e(l, lid0, live, arg5, 11u32, t12);
		let t14 = !t13;
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = i75f67c85c0cc976a(l, lid0, live, arg0, arg2);
			x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = Z2;
			x13 = t17;
			let t18 = iec62c99b447070c7(l, lid0, live, t16.as_ptr(), t0);
			let t19 = splat(4294967295u32);
			let t20 = cne_r(t18, t19);
			let t21 = live & t20;
			if any(&t21) {
				let t22 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t23 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				x14 = ib22974c45b223b2c(l, lid0, t21, t22, t23, t0, t17);
				let t24 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				let t26 = splat(1u32);
				x15 = ib22974c45b223b2c(l, lid0, t21, t24, t25, t0, t26);
				let t27 = ic2501c0538e846b5(l, lid0, t21, t16.as_ptr(), x14, x15);
				let t28 = words2(t21);
				for j in 0..8 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x17 = i57f635dfcafdb72d(l, lid0, t21, x16.as_mut_ptr() as *const u8, 0u32);
				let mut t29 = t21;
				loop {
					let t30 = cne_r(x17, t19);
					t29 = t29 & t30;
					if !any(&t29) { break; }
					let t31 = splat64(x12 as usize as u64);
					let t32 = i0384e824da11eec9(l, lid0, t29, t16.as_ptr(), t31, x17);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						t33 = bsl_r(t34, t26, t33);
					}
					{
						t33 = bsl_r(t35, t17, t33);
					}
					let t36 = x13 + t33;
					x13 = bsl_r(t29, t36, x13);
					let t37 = t29 & live;
					x17 = i57f635dfcafdb72d(l, lid0, t37, x16.as_mut_ptr() as *const u8, 0u32);
				}
			}
			let t38: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(24u32).wrapping_add(2560u32).wrapping_add(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
			let t39 = words2(t38);
			stj_u32(live, x13, |j| (x12 as *mut u8).add(t39[j] as usize * 1));
		}
	}
}

/// `k0_lit`.
pub(super) unsafe fn i75803de1237530d7(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: &mut R<2>, x7: &mut R<2>) -> R<2> {
	let mut x8: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 15];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x9 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x5);
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
	let t1 = splat(25u32);
	let t2 = ceq_r(x9, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = (*x0)[23];
		let t5 = i77fb611ef62ff32c(l, lid0, t3, &mut (*x0), x1b, x1i, x2, x3, x4, t4, x5, &mut (*x7));
		res = bsl_r(t3, t5, res);
		live = live & !t3;
	}
	if any(&live) {
		let t6 = splat(26u32);
		let t7 = ceq_r(x9, t6);
		let t8 = live & t7;
		if any(&t8) {
			x10 = i860bfbfeb8515542(l, lid0, t8, &mut (*x0), x5, 33u32);
			let t9 = ceq_r(x10, t0);
			let t10 = t8 & t9;
			if any(&t10) {
				let mut t11 = t10;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t11, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t12 = splat(9u32);
					res = bsl_r(t11, t12, res);
					live = live & !t11;
					t11 = t11 & live;
					if any(&t11) {
						let t13 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t11 = t11 & t13;
					}
					if !any(&t11) { break; }
				}
			}
			let t14 = t8 & live;
			if any(&t14) {
				let t15 = i99a4191c8c8b927e(l, lid0, t14, &mut (*x0), x10);
				let t16 = cne_r(t15, t1);
				let t17 = t14 & t16;
				if any(&t17) {
					let mut t18 = t17;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t18, x10, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t19 = splat(10u32);
						res = bsl_r(t18, t19, res);
						live = live & !t18;
						t18 = t18 & live;
						if any(&t18) {
							let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t18 = t18 & t20;
						}
						if !any(&t18) { break; }
					}
				}
				let t21 = t14 & live;
				if any(&t21) {
					let t22 = (*x0)[24];
					let t23 = i77fb611ef62ff32c(l, lid0, t21, &mut (*x0), x1b, x1i, x2, x3, x4, t22, x10, &mut (*x7));
					res = bsl_r(t21, t23, res);
					live = live & !t21;
				}
			}
		}
		if any(&live) {
			let t24 = splat(27u32);
			let t25 = cne_r(x9, t24);
			let t26 = live & t25;
			if any(&t26) {
				let mut t27 = t26;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t27, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t28 = splat(13u32);
					res = bsl_r(t27, t28, res);
					live = live & !t27;
					t27 = t27 & live;
					if any(&t27) {
						let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t27 = t27 & t29;
					}
					if !any(&t27) { break; }
				}
			}
			if any(&live) {
				x11 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 35u32);
				let t30 = ceq_r(x11, t0);
				let t31 = live & t30;
				if any(&t31) {
					let mut t32 = t31;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t32, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t33 = splat(11u32);
						res = bsl_r(t32, t33, res);
						live = live & !t32;
						t32 = t32 & live;
						if any(&t32) {
							let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t32 = t32 & t34;
						}
						if !any(&t32) { break; }
					}
				}
				if any(&live) {
					x12 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 34u32);
					x13 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 36u32);
					let t35 = ceq_r(x13, t0);
					let mut t36 = Z2;
					let t37 = live & t35;
					let t38 = live & !t35;
					{
						let t39 = Z2;
						t36 = bsl_r(t37, t39, t36);
					}
					if any(&t38) {
						let t40 = i99a4191c8c8b927e(l, lid0, t38, &mut (*x0), x13);
						t36 = bsl_r(t38, t40, t36);
					}
					x14 = t36;
					let t41 = ceq_r(x12, t0);
					let mut t42 = Z2;
					let t43 = live & t41;
					let t44 = live & !t41;
					{
						let t45 = Z2;
						t42 = bsl_r(t43, t45, t42);
					}
					if any(&t44) {
						let t46 = i99a4191c8c8b927e(l, lid0, t44, &mut (*x0), x12);
						t42 = bsl_r(t44, t46, t42);
					}
					x15 = t42;
					let t47 = splat(35u32);
					let t48 = ceq_r(x14, t47);
					let t49 = ceq_r(x15, t47);
					let t50 = t48 | t49;
					let t51 = live & t50;
					if any(&t51) {
						let t52 = ide7203f96e6b3b64(l, lid0, t51, &mut (*x0), x11);
						let t53 = ne64(t52, (*x0)[27]);
						let t54 = t51 & t53;
						if any(&t54) {
							let mut t55 = t54;
							loop {
								let t56 = ceq_r(x14, t47);
								let mut t57 = Z2;
								let t58 = t55 & t56;
								let t59 = t55 & !t56;
								{
									t57 = bsl_r(t58, x13, t57);
								}
								{
									t57 = bsl_r(t59, x12, t57);
								}
								(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t55, t57, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
								let t60 = splat(20u32);
								res = bsl_r(t55, t60, res);
								live = live & !t55;
								t55 = t55 & live;
								if any(&t55) {
									let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t55 = t55 & t61;
								}
								if !any(&t55) { break; }
							}
						}
						let t62 = t51 & live;
						if any(&t62) {
							(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(t62, x5, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
							res = bsl_r(t62, t0, res);
							live = live & !t62;
						}
					}
					if any(&live) {
						let t63 = splat(31u32);
						let t64 = ceq_r(x14, t63);
						let t65 = splat(32u32);
						let t66 = ceq_r(x14, t65);
						let t67 = t64 | t66;
						let t68 = live & t67;
						let mut t69: R<2> = t67;
						if any(&t68) {
							let t70 = ide7203f96e6b3b64(l, lid0, t68, &mut (*x0), x11);
							let t71 = eq64(t70, (*x0)[27]);
							t69 = bsl_r(t68, t71, t69);
						}
						let t72 = live & t69;
						if any(&t72) {
							let t73 = ceq_r(x12, t0);
							let t74 = t72 & t73;
							if any(&t74) {
								let mut t75 = t74;
								loop {
									(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t75, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
									let t76 = splat(12u32);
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
							let t78 = t72 & live;
							if any(&t78) {
								let t79 = ceq_r(x14, t63);
								let t80 = t78 & t79;
								if any(&t80) {
									x16 = i860bfbfeb8515542(l, lid0, t80, &mut (*x0), x13, 39u32);
									let t81 = ceq_r(x16, t0);
									let t82 = t80 & t81;
									if any(&t82) {
										let mut t83 = t82;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t83, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t84 = splat(16u32);
											res = bsl_r(t83, t84, res);
											live = live & !t83;
											t83 = t83 & live;
											if any(&t83) {
												let t85 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t83 = t83 & t85;
											}
											if !any(&t83) { break; }
										}
									}
									let t86 = t80 & live;
									if any(&t86) {
										let t87 = sx64(x3);
										let t88 = sx64(x4);
										let t89 = ide7203f96e6b3b64(l, lid0, t86, &mut (*x0), x16);
										let t90 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t86, x1b, x1i, 1u32, (*x0)[22], t90, t87, t88, (*x0)[26], t89);
										x17 = i860bfbfeb8515542(l, lid0, t86, &mut (*x0), x13, 30u32);
										let t91 = cne_r(x17, t0);
										let t92 = t86 & t91;
										if any(&t92) {
											let mut t93 = t92;
											loop {
												x18 = i8e88928ebc58f560(l, lid0, t93, &mut (*x0), x1b, x1i, x2, x3, x4, x17, &mut (*x7));
												let t94 = cne_r(x18, t0);
												let t95 = t93 & t94;
												{
													res = bsl_r(t95, x18, res);
													live = live & !t95;
												}
												t93 = t93 & live;
												if any(&t93) {
													let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													t93 = t93 & t96;
												}
												if !any(&t93) { break; }
											}
										}
									}
								}
								let t97 = t78 & !t79;
								if any(&t97) {
									x19 = i860bfbfeb8515542(l, lid0, t97, &mut (*x0), x13, 35u32);
									let t98 = ceq_r(x19, t0);
									let t99 = t97 & t98;
									if any(&t99) {
										let mut t100 = t99;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t100, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t101 = splat(17u32);
											res = bsl_r(t100, t101, res);
											live = live & !t100;
											t100 = t100 & live;
											if any(&t100) {
												let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t100 = t100 & t102;
											}
											if !any(&t100) { break; }
										}
									}
									let t103 = t97 & live;
									if any(&t103) {
										let t104 = sx64(x3);
										let t105 = sx64(x4);
										let t106 = ide7203f96e6b3b64(l, lid0, t103, &mut (*x0), x19);
										let t107 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t103, x1b, x1i, 1u32, (*x0)[22], t107, t104, t105, (*x0)[26], t106);
										x20 = 0u32;
										let mut t108 = t103;
										loop {
											let t109 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
											t108 = t108 & t109;
											if !any(&t108) { break; }
											let t110: u32;
											if ((x20) == (0u32)) {
												t110 = 34u32;
											} else {
												t110 = 36u32;
											}
											x21 = i860bfbfeb8515542(l, lid0, t108, &mut (*x0), x13, t110);
											let t111 = ceq_r(x21, t0);
											let t112 = t108 & t111;
											if any(&t112) {
												let mut t113 = t112;
												loop {
													(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t113, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
													let t114 = splat(18u32);
													res = bsl_r(t113, t114, res);
													live = live & !t113;
													t113 = t113 & live;
													if any(&t113) {
														let t115 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t113 = t113 & t115;
													}
													if !any(&t113) { break; }
												}
											}
											let t116 = t108 & live;
											if any(&t116) {
												let t117 = sx64(x3);
												let t118 = sx64(x4);
												let t119 = cat_w(lo(x2), Z2);
												let t120 = splat64((x20 as i64) as u64);
												let t121 = cat_w(lo(x21), Z2);
												i291dc1c62342b9aa(l, lid0, t116, x1b, x1i, 2u32, (*x0)[22], t119, t117, t118, t120, t121);
												let mut t122 = t116;
												loop {
													x22 = i31473e0e80c748a9(l, lid0, t122, &mut (*x0), x1b, x1i, x21, &mut (*x7));
													let t123 = cne_r(x22, t0);
													let t124 = t122 & t123;
													{
														res = bsl_r(t124, x22, res);
														live = live & !t124;
													}
													t122 = t122 & live;
													if any(&t122) {
														let t125 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t122 = t122 & t125;
													}
													if !any(&t122) { break; }
												}
											}
											let t126 = t108 & live;
											let t127 = x20;
											x20 = x20.wrapping_add(1u32);
											t108 = t108 & live;
										}
									}
								}
								let t128 = t78 & live;
								if any(&t128) {
									let t129 = sx64(x3);
									let t130 = sx64(x4);
									let t131 = cat_w(lo(x2), Z2);
									let t132 = splat64(((-1i32) as i64) as u64);
									let t133 = cat_w(lo(x12), Z2);
									i291dc1c62342b9aa(l, lid0, t128, x1b, x1i, 2u32, (*x0)[22], t131, t129, t130, t132, t133);
									let t134 = i31473e0e80c748a9(l, lid0, t128, &mut (*x0), x1b, x1i, x12, &mut (*x7));
									res = bsl_r(t128, t134, res);
									live = live & !t128;
								}
							}
						}
						if any(&live) {
							let t135 = sx64(x3);
							let t136 = sx64(x4);
							let t137 = ide7203f96e6b3b64(l, lid0, live, &mut (*x0), x11);
							let t138 = cat_w(lo(x2), Z2);
							i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t138, t135, t136, (*x0)[25], t137);
							x23 = 0u32;
							let mut t139 = live;
							loop {
								let t140 = splat(if x23 < 2u32 { u32::MAX } else { 0 });
								t139 = t139 & t140;
								if !any(&t139) { break; }
								let t141: R<2>;
								if ((x23) == (0u32)) {
									t141 = x12;
								} else {
									t141 = x13;
								}
								x24 = t141;
								let t142 = ceq_r(x24, t0);
								let t143 = t139 & t142;
								if any(&t143) {
									let mut t144 = t143;
									loop {
										(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t144, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
										let t145 = splat(12u32);
										res = bsl_r(t144, t145, res);
										live = live & !t144;
										t144 = t144 & live;
										if any(&t144) {
											let t146 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t144 = t144 & t146;
										}
										if !any(&t144) { break; }
									}
								}
								let t147 = t139 & live;
								if any(&t147) {
									let t148 = sx64(x3);
									let t149 = sx64(x4);
									let t150 = cat_w(lo(x2), Z2);
									let t151 = splat64((x23 as i64) as u64);
									let t152 = cat_w(lo(x24), Z2);
									i291dc1c62342b9aa(l, lid0, t147, x1b, x1i, 2u32, (*x0)[22], t150, t148, t149, t151, t152);
									let mut t153 = t147;
									loop {
										x25 = i31473e0e80c748a9(l, lid0, t153, &mut (*x0), x1b, x1i, x24, &mut (*x7));
										let t154 = cne_r(x25, t0);
										let t155 = t153 & t154;
										{
											res = bsl_r(t155, x25, res);
											live = live & !t155;
										}
										t153 = t153 & live;
										if any(&t153) {
											let t156 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t153 = t153 & t156;
										}
										if !any(&t153) { break; }
									}
								}
								let t157 = t139 & live;
								let t158 = x23;
								x23 = x23.wrapping_add(1u32);
								t139 = t139 & live;
							}
							if any(&live) {
								res = bsl_r(live, t0, res);
								live = live & !live;
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `rel_end`.
#[inline]
pub(super) unsafe fn i75e0822080ef6781(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i155e2e3d3c310fd2(l, lid0, live, x0);
	let t1 = i30fbe18febf78706(l, lid0, live, x0, 0u32);
	res = t0.wrapping_add(t1);
	return res;
}

/// `hp_pop_near`.
#[inline(never)]
pub(super) unsafe fn i75f2702f3a48ee43(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let [mut x3, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x2 - t0;
	let t2 = x2;
	x2 = t1;
	let t3 = Z2;
	let t4 = ceq_r(x2, t3);
	let t5 = live & t4;
	{
		res = bsl_r(t5, t3, res);
		live = live & !t5;
	}
	if any(&live) {
		let t6 = iota(x1i);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x1b as *const u8, t7, 8);
		let t9 = splat(8u32);
		let t10 = t9 * x2;
		let t11 = t8 + t10;
		let t12 = ix_on(live, t11);
		x3 = ld_u64(x0 as *const u8, t12, 1);
		x4 = t3;
		let mut t13 = live;
		let mut t14 = Z2;
		loop {
			let t15 = splat(if true { u32::MAX } else { 0 });
			t13 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t13[r], t14[r]), t15[r])));
			if !any(&t13) { break; }
			let t16 = splat(4294967295u32);
			x5 = t16;
			x6 = 1u32;
			loop {
				if !(x6 <= 2u32) { break; }
				let t17 = splat(2u32);
				let t18 = t17 * x4;
				let t19 = splat(x6);
				let t20 = t18 + t19;
				x7 = t17 * t20;
				let t21 = clt_r(x7, x2);
				let t22 = t13 & t21;
				let mut t23: R<2> = t21;
				if any(&t22) {
					let t24 = ceq_r(x5, t16);
					let t25 = t22 & !t24;
					let mut t26: R<2> = t24;
					if any(&t25) {
						let t27 = ix_on(t25, t6);
						let t28 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t27, 8);
						let t29 = ix_on(t25, t6);
						let t30 = ld_u32(x1b as *const u8, t29, 8);
						let t31 = t9 * x7;
						let t32 = t30 + t31;
						let t33 = ix_on(t25, t32);
						let t34 = ld_u64(x0 as *const u8, t33, 1);
						let t35 = ix_on(t25, t6);
						let t36 = ld_u32(x1b as *const u8, t35, 8);
						let t37 = t9 * x5;
						let t38 = t36 + t37;
						let t39 = ix_on(t25, t38);
						let t40 = ld_u64(x0 as *const u8, t39, 1);
						let t41: R<2>;
						let t42 = bits(&t25);
						if t42.count_ones() <= 2 {
							let t43 = words2(t28);
							let t44 = words4(t34);
							let t45 = words4(t40);
							let mut t46 = [0u32; 8];
							let mut t47 = t42;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i088676441a878bd2(l, lid0, splat(u32::MAX), t43[j], ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[8 + j] as u64) << 32 | t45[j] as u64) as i64);
								t46[j] = if t48 { u32::MAX } else { 0 };
							}
							t41 = regs2(t46);
						} else {
							t41 = i1a17f54535bbaa2f(l, lid0, t25, t28, t34, t40);
						}
						t26 = bsl_r(t25, t41, t26);
					}
					t23 = bsl_r(t22, t26, t23);
				}
				let t49 = t13 & t23;
				{
					x5 = bsl_r(t49, x7, x5);
				}
				let t50 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t51 = ceq_r(x5, t16);
			let t52 = t13 & !t51;
			let mut t53: R<2> = t51;
			if any(&t52) {
				let t54 = ix_on(t52, t6);
				let t55 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t54, 8);
				let t56 = ix_on(t52, t6);
				let t57 = ld_u32(x1b as *const u8, t56, 8);
				let t58 = t9 * x5;
				let t59 = t57 + t58;
				let t60 = ix_on(t52, t59);
				let t61 = ld_u64(x0 as *const u8, t60, 1);
				let t62: R<2>;
				let t63 = bits(&t52);
				if t63.count_ones() <= 2 {
					let t64 = words2(t55);
					let t65 = words4(t61);
					let t66 = words4(x3);
					let mut t67 = [0u32; 8];
					let mut t68 = t63;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i088676441a878bd2(l, lid0, splat(u32::MAX), t64[j], ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64);
						t67[j] = if t69 { u32::MAX } else { 0 };
					}
					t62 = regs2(t67);
				} else {
					t62 = i1a17f54535bbaa2f(l, lid0, t52, t55, t61, x3);
				}
				let t70 = !t62;
				t53 = bsl_r(t52, t70, t53);
			}
			let t71 = t13 & t53;
			if any(&t71) {
				t14 = t14 | t71;
			}
			let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t13[r], live[r]), t14[r])));
			if any(&t72) {
				let t73 = ix_on(t72, t6);
				let t74 = ld_u32(x1b as *const u8, t73, 8);
				let t75 = t9 * x5;
				let t76 = t74 + t75;
				let t77 = ix_on(t72, t76);
				let t78 = ld_u64(x0 as *const u8, t77, 1);
				let t79 = ix_on(t72, t6);
				let t80 = ld_u32(x1b as *const u8, t79, 8);
				let t81 = splat(2u32);
				let t82 = t81 * x4;
				let t83 = t9 * t82;
				let t84 = t80 + t83;
				let t85 = words2(t84);
				stj_u64(t72, t78, |j| (x0 as *mut u8).add(t85[j] as usize * 1));
				let t86: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-1))));
				x4 = bsl_r(t72, t86, x4);
				let t87 = x5 + t0;
				let t88 = clt_r(t87, x2);
				let t89 = t72 & t88;
				let mut t90: R<2> = t88;
				if any(&t89) {
					let t91 = ix_on(t89, t6);
					let t92 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t91, 8);
					let t93 = ix_on(t89, t6);
					let t94 = ld_u32(x1b as *const u8, t93, 8);
					let t95 = x5 + t0;
					let t96 = t9 * t95;
					let t97 = t94 + t96;
					let t98 = ix_on(t89, t97);
					let t99 = ld_u64(x0 as *const u8, t98, 1);
					let t100: R<2>;
					let t101 = bits(&t89);
					if t101.count_ones() <= 2 {
						let t102 = words2(t92);
						let t103 = words4(t99);
						let t104 = words4(x3);
						let mut t105 = [0u32; 8];
						let mut t106 = t101;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = i088676441a878bd2(l, lid0, splat(u32::MAX), t102[j], ((t103[8 + j] as u64) << 32 | t103[j] as u64) as i64, ((t104[8 + j] as u64) << 32 | t104[j] as u64) as i64);
							t105[j] = if t107 { u32::MAX } else { 0 };
						}
						t100 = regs2(t105);
					} else {
						t100 = i1a17f54535bbaa2f(l, lid0, t89, t92, t99, x3);
					}
					t90 = bsl_r(t89, t100, t90);
				}
				let t108 = t72 & t90;
				if any(&t108) {
					let t109 = ix_on(t108, t6);
					let t110 = ld_u32(x1b as *const u8, t109, 8);
					let t111 = x5 + t0;
					let t112 = t9 * t111;
					let t113 = t110 + t112;
					let t114 = ix_on(t108, t113);
					x8 = ld_u64(x0 as *const u8, t114, 1);
					let t115 = ix_on(t108, t6);
					let t116 = ld_u32(x1b as *const u8, t115, 8);
					let t117 = x5 + t0;
					let t118 = t9 * t117;
					let t119 = t116 + t118;
					let t120 = words2(t119);
					stj_u64(t108, x3, |j| (x0 as *mut u8).add(t120[j] as usize * 1));
					x3 = bsl_w(t108, x8, x3);
				}
			}
			let t121: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t13[r], live[r]), t14[r])));
		}
		let t122 = ix_on(live, t6);
		let t123 = ld_u32(x1b as *const u8, t122, 8);
		let t124 = splat(2u32);
		let t125 = t124 * x4;
		let t126 = t9 * t125;
		let t127 = t123 + t126;
		let t128 = words2(t127);
		stj_u64(live, x3, |j| (x0 as *mut u8).add(t128[j] as usize * 1));
		res = bsl_r(live, x2, res);
		live = live & !live;
	}
	res
}

/// `ch_kf`.
pub(super) unsafe fn i75f67c85c0cc976a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
    let a8: u64 = (x1.wrapping_add(64usize) as *const u64).read_unaligned();
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = i0ae0b7a31a7cd734(l, lid0, live, a0);
	x2_12 = i0ae0b7a31a7cd734(l, lid0, live, a1);
	x2_16 = i0ae0b7a31a7cd734(l, lid0, live, a2);
	x2_20 = i0ae0b7a31a7cd734(l, lid0, live, a3);
	x2_24 = i0ae0b7a31a7cd734(l, lid0, live, a4);
	x2_28 = i0ae0b7a31a7cd734(l, lid0, live, a5);
	x2_32 = i0ae0b7a31a7cd734(l, lid0, live, a6);
	x2_36 = i0ae0b7a31a7cd734(l, lid0, live, a7);
	x2_40 = i0ae0b7a31a7cd734(l, lid0, live, a8);
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn i7628bb1e317619ac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i31dbde9244ca8182(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	if42df3193fc9e619(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `merge_passes_items_n`.
pub(super) unsafe fn i767fbd2cdd00b70c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i87c56e5e4d20cdae(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `wave_filter_count_items_n`.
#[inline]
pub(super) unsafe fn i76832db87f7c5878(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `merge_passes_more`.
pub(super) unsafe fn i769624db7d0884ff(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

/// `ungiven_one`.
pub(super) unsafe fn i76ba62ef6f89f1f9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z2;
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
		x7 = 0u32;
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t9[j] = t11;
			}
			t7 = regs2(t9);
		} else {
			let t12 = ib982d6185cf64269(l, lid0, live, x3);
			t7 = splat(t12);
		}
		x8 = t7;
		let mut t13 = live;
		loop {
			let t14 = splat(x7);
			let t15 = clt_r(t14, x8);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16: R<2>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, x7);
					t18[j] = t20 as u32;
				}
				t16 = regs2(t18);
			} else {
				let t21 = i529b6981f76f2f69(l, lid0, t13, x3, x7);
				t16 = splat(t21 as u32);
			}
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t16[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t13 & t23;
			let mut t25: R<2> = t23;
			if any(&t24) {
				let t26 = splat(x7);
				let t27 = i595b1e5e251a40d0(l, lid0, t24, arg0, x1, t2, x3, t26, x4);
				t25 = bsl_r(t24, t27, t25);
			}
			let t28 = t13 & t25;
			{
				let t29 = Z2;
				res = bsl_r(t28, t29, res);
				live = live & !t28;
			}
			let t30 = t13 & live;
			let t31 = x7;
			x7 = x7.wrapping_add(1u32);
			t13 = t13 & live;
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t32 = splat64(arg0 as usize as u64);
					let t33 = splat(x1);
					let t34 = splat(x9);
					let t35 = ia4c7ba2e38eb0621(l, lid0, live, t32, t33, t2, t34);
					let t36 = bits(&live);
					if t36.count_ones() <= 2 {
						let t37 = words2(x6);
						let t38 = words4(t35);
						let mut t39 = t36;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t37[j], x9, ((t38[8 + j] as u64) << 32 | t38[j] as u64) as i64);
						}
					} else {
						let t40 = splat64(x5 as usize as u64);
						let t41 = splat(x9);
						i7c9459bd73b0d288(l, lid0, live, t40, x6, t41, t35);
					}
					let t42 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t43 = splat64(x5 as usize as u64);
				let t44 = splat((-1i32) as u32);
				ifdb3816370b19eb4(l, lid0, live, t43, x6, t44);
			}
			let t45 = splat(1u32);
			res = bsl_r(live, t45, res);
			live = live & !live;
		}
	}
	res
}

/// `po_keyed`.
pub(super) unsafe fn i7736f6dab0564665(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x4, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = i9e51a5d49d9a1b7e(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	x4 = ib7524483d4d3c9fb(l, lid0, live, x0, t2, x1b.wrapping_add(72u64 as usize), x1i, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	{
		let t9 = splat(2u32);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		x5 = 0u32;
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x1b as *const u8, t10, 128);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x4);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], 12u32);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i1d6107b802806e0e(l, lid0, live, t11, x4, 12u32);
		}
		x6 = t12;
		let mut t19 = live;
		loop {
			let t20 = splat(x5);
			let t21 = clt_r(t20, x6);
			t19 = t19 & t21;
			if !any(&t19) { break; }
			let t22 = ix_on(t19, t0);
			let t23 = ld_u64(x1b as *const u8, t22, 128);
			let t24: R<4>;
			let t25 = bits(&t19);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x4);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j], x5);
					let t31: u64 = t30 as u64;
					t28[j] = t31 as u32;
					t28[8 + j] = (t31 >> 32) as u32;
				}
				t24 = regs4(t28);
			} else {
				let t32 = splat(x5);
				t24 = i7210498683b14960(l, lid0, t19, t23, x4, t32);
			}
			let t33 = ia0daabd5d1522c3f(l, lid0, t19, x0, x1b, x1i, t24, x3);
			let t34 = !t33;
			let t35 = t19 & t34;
			{
				let t36 = Z2;
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			let t37 = t19 & live;
			let t38 = x5;
			x5 = x5.wrapping_add(1u32);
			t19 = t19 & live;
		}
		if any(&live) {
			let t39 = splat(1u32);
			res = bsl_r(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `ix_entry`.
#[inline]
pub(super) unsafe fn i7742afe5b101574c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `src_of`.
pub(super) unsafe fn i7761051ecbad1227(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 48]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: *const u8 = core::ptr::null();
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let [mut x6, mut x4_44] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4_16 = t0.wrapping_add(432usize);
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_24 = x4_8.wrapping_add(344usize);
		x4_40 = (x2 as *const u32).read_unaligned();
		let t1 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_44 = splat(t1);
		x4_32 = 4294967295u32;
		x4_36 = 0u32;
		let mut t2 = [[0u8; 48]; 8];
		let t3 = words2(x4_44);
		for j in 0..8 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_32 = x5_0;
	x4_36 = x5_4;
	x4_40 = x5_8;
	let t4 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t5 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t6 = idd17666eae9f8eed(l, lid0, live, t5);
	let t7: u32;
	if t6 {
		t7 = 344u32;
	} else {
		t7 = 432u32;
	}
	x4_24 = t4.wrapping_add((t7 as u64) as usize);
	x4_44 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t8 = splat64(arg0 as usize as u64);
		let t9 = ief9a5e5d927dcf60(l, lid0, live, t8, x6);
		let t10 = iota(0u32);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		let t15 = t12 - t14;
		let t16 = i20da1b892bfed53a(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		let t17 = t15 + t16;
		x4_44 = x4_44 + t17;
		let t18 = ix_on(live, t10);
		x6 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t19 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t20 = [[0u8; 48]; 8];
	let t21 = words2(x4_44);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t20[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t20[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t20[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t20[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t20[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t20[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t20[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t21[j]); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
	return res;
}

/// `wv_given`.
pub(super) unsafe fn i776fef9ef8b94324(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<2>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i3440cf059c1b5924(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28 = t27 * t26;
		let t29 = Z2;
		let t30 = t28 + t29;
		let t31 = splat(4u32);
		let t32 = t31 * t30;
		let t33 = splat(480u32);
		let t34 = t33 + t32;
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37 = cne_r(t36, x3);
		t9 = bsl_r(t8, t37, t9);
	}
	let t38 = live & !t9;
	let mut t39: R<2> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 120);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 120);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 120);
		let t46: R<2>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = words4(t43);
			let t49 = words2(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = regs2(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i3440cf059c1b5924(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<2> = lo(t46);
		let t55 = t41 + cat_w(t54, Z2);
		let t56 = lda_u32(t55, t38);
		let t57: R<2>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = words2(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t63 = i474a265e40a40c8b(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = regs2(t60);
		} else {
			t57 = iffd565b27a8150c6(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64 = !t57;
		t39 = bsl_r(t38, t64, t39);
	}
	let t65 = live & t39;
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t65, t66, res);
		live = live & !t65;
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 120);
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = words4(t68);
			let t72 = words2(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = regs2(t73);
		} else {
			t69 = iac98e9ce7091c25a(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 120);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 120);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 120);
		let t82: R<2>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = words4(t79);
			let t85 = words2(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = regs2(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i3440cf059c1b5924(l, lid0, live, t79, t81, t89);
		}
		let t90: R<2> = lo(t82);
		let t91 = t77 + cat_w(t90, Z2);
		x5 = lda_u32(t91, live);
		let t92 = ceq_r(x4, t6);
		let t93 = live & t92;
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t93, t94, res);
			live = live & !t93;
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 120);
				let t98: R<2>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = words4(t97);
					let t101 = words2(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = icbe997ebadc373c4(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106 = clt_r(t105, t98);
				t95 = t95 & t106;
				if !any(&t95) { break; }
				let t107: R<2>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = words2(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i810d499c41928af9(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = regs2(t110);
				} else {
					let t113 = splat(x6);
					t107 = ia1359a0fdae0f49b(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 120);
				let t116: R<2> = lo(x7);
				let t117 = t115 + cat_w(t116, Z2);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119 = ceq_r(x8, t118);
				let t120 = t95 & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 120);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 120);
					let t126 = splat(x6);
					let t127 = iea76f0c8991c66be(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 120);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 120);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 120);
					let t134 = splat(4u32);
					let t135 = x7 + t134;
					let t136: R<2> = lo(t135);
					let t137 = t133 + cat_w(t136, Z2);
					let t138 = lda_u32(t137, t120);
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
					let t140 = splat(255u32);
					let t141 = t139 & t140;
					let t142 = iea76f0c8991c66be(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = bsl_r(t120, t143, t121);
				}
				let t144 = t95 & t121;
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t144, t145, res);
					live = live & !t144;
				}
				let t146 = t95 & live;
				if any(&t146) {
					let t147 = splat(4u32);
					let t148 = ceq_r(x8, t147);
					let t149 = splat(5u32);
					let t150 = ceq_r(x8, t149);
					let t151 = t148 | t150;
					let t152 = t146 & t151;
					let mut t153: R<2> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 120);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 120);
						let t158 = splat(x6);
						let t159 = iea76f0c8991c66be(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 120);
						let t162: R<4>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = words4(t161);
							let t165 = words2(x7);
							let mut t166 = [0u32; 16];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[8 + j] = (t169 >> 32) as u32;
							}
							t162 = regs4(t166);
						} else {
							t162 = i4cd05dd80ba711de(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = bsl_r(t152, t170, t153);
					}
					let t171 = t146 & t153;
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t171, t172, res);
						live = live & !t171;
					}
				}
				let t173 = t95 & live;
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = t95 & live;
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t175, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `merge_enc_items_n`.
pub(super) unsafe fn i77af2356d3756bb7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `umax`.
#[inline]
pub(super) unsafe fn i77d0fa05e70b412e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `st_key_ar`.
pub(super) unsafe fn i77d7cf80b0d45d07(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i39bde8eeb991a296(l, lid0, live, x0, x1);
	let t1 = ifa672fa33a2f1002(l, lid0, live, x0, x1);
	let t2: u32;
	if t1 {
		t2 = 1u32;
	} else {
		t2 = 0u32;
	}
	res = t0.wrapping_sub(t2);
	return res;
}

/// `po_own`.
pub(super) unsafe fn i77d86b25f7fd4c21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let [mut x3, mut x6, mut x7, mut x9] = [Z2; 4];
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t1, 128);
	let t3 = splat(48u32);
	x3 = t2 + t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x1b as *const u8, t4, 128);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x1b as *const u8, t6, 128);
	let t8 = i9e51a5d49d9a1b7e(l, lid0, live, x0, t7, x1b.wrapping_add(72u64 as usize), x1i, x2);
	let t9 = x1b.wrapping_add(72u64 as usize);
	i808c742637b2f003(l, lid0, live, x0, t5, t9, x1i, t8, &mut x4, &mut x5);
	x6 = lo(x4);
	x7 = lo(x5);
	x8 = 0u32;
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x1b as *const u8, t10, 128);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t12, 128);
	let t14 = splat(24u32);
	let t15 = t13 + t14;
	let t16: R<2> = lo(t15);
	let t17 = t11 + cat_w(t16, Z2);
	x9 = lda_u32(t17, live);
	let mut t18 = live;
	loop {
		let t19 = splat(x8);
		let t20 = clt_r(t19, x9);
		t18 = t18 & t20;
		if !any(&t18) { break; }
		let t21 = ix_on(t18, t0);
		let t22 = ld_u64(x1b as *const u8, t21, 128);
		let t23 = splat(16u32);
		let t24 = x3 + t23;
		let t25: R<2> = lo(t24);
		let t26 = t22 + cat_w(t25, Z2);
		let t27 = lda_u32(t26, t18);
		let t28 = ceq_r(t27, x6);
		let t29 = ix_on(t18, t0);
		let t30 = ld_u64(x1b as *const u8, t29, 128);
		let t31 = splat(20u32);
		let t32 = x3 + t31;
		let t33: R<2> = lo(t32);
		let t34 = t30 + cat_w(t33, Z2);
		let t35 = lda_u32(t34, t18);
		let t36 = ceq_r(t35, x7);
		let t37 = t28 & t36;
		let t38 = t18 & t37;
		if any(&t38) {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u64(x1b as *const u8, t39, 128);
			let t41 = splat(12u32);
			let t42 = x3 + t41;
			let t43: R<2> = lo(t42);
			let t44 = t40 + cat_w(t43, Z2);
			let t45 = lda_u32(t44, t38);
			let t46 = splat(268435456u32);
			let t47 = t45 & t46;
			let t48 = Z2;
			let t49 = cne_r(t47, t48);
			res = bsl_r(t38, t49, res);
			live = live & !t38;
		}
		let t50 = t18 & live;
		if any(&t50) {
			let t51 = ix_on(t50, t0);
			let t52 = ld_u64(x1b as *const u8, t51, 128);
			let t53: R<2>;
			let t54 = bits(&t50);
			if t54.count_ones() <= 2 {
				let t55 = words4(t52);
				let t56 = words2(x3);
				let mut t57 = [0u32; 8];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = if14152933540cd73(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j]);
					t57[j] = t59;
				}
				t53 = regs2(t57);
			} else {
				t53 = i7070d7e2f660838b(l, lid0, t50, t52, x3);
			}
			x3 = t53;
		}
		let t60 = t18 & live;
		let t61 = x8;
		x8 = x8.wrapping_add(1u32);
		t18 = t18 & live;
	}
	if any(&live) {
		let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t62, res);
		live = live & !live;
	}
	res
}

/// `k0_atom`.
pub(super) unsafe fn i77fb611ef62ff32c(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<4>, x6: R<2>, x7: &mut R<2>) -> R<2> {
	let [mut x9, mut x10] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x9 = i84d31ea10e7221d1(l, lid0, t0, &mut (*x0), x6, &mut x8, &mut (*x7));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x9, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x9, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = sx64(x3);
		let t6 = sx64(x4);
		let t7 = cat_w(lo(x2), Z2);
		i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t7, t5, t6, x5, x8);
		x10 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x6, 30u32);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(x10, t8);
		let mut t10 = Z2;
		let t11 = live & t9;
		let t12 = live & !t9;
		{
			t10 = bsl_r(t11, t8, t10);
		}
		if any(&t12) {
			let t13 = i8e88928ebc58f560(l, lid0, t12, &mut (*x0), x1b, x1i, x2, x3, x4, x10, &mut (*x7));
			t10 = bsl_r(t12, t13, t10);
		}
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `st_side`.
pub(super) unsafe fn i781c451ddbdf025e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t6 = splat(255u32);
	res = t5 & t6;
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i783b7f0ee032e565(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = i7f1a38ec8da207b9(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z2;
		let t4 = cne_r(t2, t3);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t1 = t1 & t7;
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9 = clt_r(t8, x5);
			let t10 = t9 & t1;
			if !any(&t10) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = lo(t13);
			let t15 = shl64(cat_w(t14, Z2), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = bsl_w(t1, t16, x2);
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<4>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = words4(x1);
					let t20 = words4(x2);
					let mut t21 = [0u32; 16];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t19[8 + j] as u64) << 32 | t19[j] as u64, (t20[8 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[8 + j] = (t24 >> 32) as u32;
					}
					t17 = regs4(t21);
				} else {
					t17 = i0a4e63736ece0b4f(l, lid0, t1, x1, x2);
				}
				x1 = bsl_w(t1, t17, x1);
				x2 = bsl_w(t1, t0, x2);
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i0a4e63736ece0b4f(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t27);
	return res;
}


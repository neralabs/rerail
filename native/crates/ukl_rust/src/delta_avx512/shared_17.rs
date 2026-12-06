//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `plan_order_patterns_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c3535d3df2a4975(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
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
	let mut x29: bool = false;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u32 = 0;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (x11.wrapping_add(516usize) as *const u32).read_unaligned();
		x15 = (x11.wrapping_add(512usize) as *const u32).read_unaligned();
		x16 = 0u32;
		loop {
			if !(x16 < x15) { break; }
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t11 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		let t12 = i73d71893faf8a852(l, lid0, live, x11, (x11.wrapping_add(480usize) as *const u32).read_unaligned());
		(x11.wrapping_add(508usize) as *mut u32).write_unaligned(t12);
		x17 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
		x18 = 0u32;
		x19 = (x11.wrapping_add(484usize) as *const u32).read_unaligned();
		't13: loop {
			if !(x18 < x19) { break; }
			't14: {
				if (((x12.wrapping_add(((((336u32).wrapping_add((1704u32).wrapping_mul(x18))).wrapping_add(16u32)) as u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					break 't14;
				}
				x20 = (x11.wrapping_add(((x11.wrapping_add(((x11.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x20) > (x17)) {
					x17 = x20;
				}
			}
			let t15 = x18;
			x18 = x18.wrapping_add(1u32);
		}
		(x11.wrapping_add(528usize) as *mut u32).write_unaligned(x17);
		x21 = 336u32.wrapping_add(1704u32.wrapping_mul((x11.wrapping_add(484usize) as *const u32).read_unaligned())).wrapping_add(4u32.wrapping_mul((x11.wrapping_add(484usize) as *const u32).read_unaligned()));
		x22 = 0u32;
		x23 = 0u32;
		x24 = (x13.wrapping_add(320usize) as *const u32).read_unaligned();
		't16: loop {
			if !(x23 < x24) { break; }
			't17: {
				x25 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
				x26 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(3u32))) as u64) as usize) as *const u32).read_unaligned();
				x27 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				let t18: u32;
				if ((x26) != (4294967295u32)) {
					t18 = x26;
				} else {
					t18 = x27;
				}
				x28 = t18;
				let mut t19: bool = x25 == 0u32;
				if !t19 {
					t19 = x28 == 4294967295u32;
				}
				if t19 {
					break 't17;
				}
				x29 = 0i32 != 0;
				x30 = 0u32;
				't20: loop {
					let mut t21: bool = x30 < x15;
					if t21 {
						t21 = !x29;
					}
					if !t21 { break; }
					't22: {
						if (((x11.wrapping_add((((x14).wrapping_add((8u32).wrapping_mul(x30))) as u64) as usize) as *const u32).read_unaligned()) != (x25)) {
							break 't22;
						}
						x31 = (x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x30)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
						x32 = x31.wrapping_shr(16u32 as u32);
						x33 = x31.wrapping_shr(8u32 as u32) & 255u32;
						x34 = 0u32;
						x35 = 0u64;
						x36 = 0u32;
						loop {
							if !(x36 < 16u32) { break; }
							if (((((x32).wrapping_shr((x36) as u32)) & (1u32))) != (0u32)) {
								x35 = x35 | (x36 as u64).wrapping_shl((4u32.wrapping_mul(x34) as u64) as u32);
								let t23 = x34;
								x34 = x34.wrapping_add(1u32);
							}
							let t24 = x36;
							x36 = x36.wrapping_add(1u32);
						}
						if ((x33) != (0u32)) {
							x35 = x35 | (x33.wrapping_sub(1u32) as u64).wrapping_shl((4u32.wrapping_mul(x34) as u64) as u32);
							let t25 = x34;
							x34 = x34.wrapping_add(1u32);
						}
						let t26 = i9b383bed230ac782(l, lid0, live, arg0, x28, x35, x34);
						x29 = !t26;
					}
					let t27 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				if x29 {
					(x12.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned(x25);
					let t28 = x22;
					x22 = x22.wrapping_add(1u32);
				}
			}
			let t29 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		(x12.wrapping_add(324usize) as *mut u32).write_unaligned(x22);
	}
}

/// `wave_head_window_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c4dee6530f56e93(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x22: [R<1>; 6] = [Z1; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x37: u64 = 0;
	let [mut x23, mut x24, mut x25, mut x26, mut x34, mut x35, mut x36, mut x38, mut x39, mut x42, mut x44, mut x45] = [Z1; 12];
	let [mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x40, mut x41, mut x43, mut x46, mut x47] = [Z2; 12];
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x20 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ie9b6294900e29a40(l, lid0, live, arg1, t11, t12, 5u32, x19, 2u32, t13);
		let t15 = t14.as_ptr();
		x23 = if91651d71b610af2(l, lid0, live, arg0, x11, x12, x13, x14, t15, x15, x16, t0, x18, x19, &mut x22);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vceqq_u32(x23[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x24 = x22[1];
			x25 = x22[0];
			x26 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t19 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t20 = splat(1u32);
			let t21: R<1> = R([vaddq_u32(x24[0], t20[0])]);
			let t22 = splat(8u32);
			let t23: R<1> = R([vmulq_u32(t22[0], t21[0])]);
			let t24: R<1> = R([vaddq_u32(t19[0], t23[0])]);
			let t25 = ix_on(live, t24);
			x27 = ld_u64(x16 as *const u8, t25, 1);
			let t26: R<1> = R([x27[0]]);
			let t27 = i3454b666cfa3062e(l, lid0, live, x16, x23, 1u32);
			let t28 = ix_on(live, t27);
			let t29 = ld_u32(x16 as *const u8, t28, 1);
			let t30 = sx64(t29);
			let t31: R<1> = R([t26[0]]);
			x28 = cat_w(t31, Z1) + t30;
			let t32 = shr64(x27, 32u64 as u32);
			let t33: R<1> = R([t32[0]]);
			let t34 = i3454b666cfa3062e(l, lid0, live, x16, x23, 2u32);
			let t35 = ix_on(live, t34);
			let t36 = ld_u32(x16 as *const u8, t35, 1);
			let t37 = sx64(t36);
			let t38: R<1> = R([t33[0]]);
			x29 = cat_w(t38, Z1) + t37;
			let t39 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t40 = splat(5u32);
			let t41: R<1> = R([vaddq_u32(x24[0], t40[0])]);
			let t42: R<1> = R([vmulq_u32(t22[0], t41[0])]);
			let t43: R<1> = R([vaddq_u32(t39[0], t42[0])]);
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x16 as *const u8, t44, 1);
			let t46: R<1> = R([t45[0]]);
			x30 = cat_w(lo(t46), Z1);
			let t47 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t48 = splat(2u32);
			let t49: R<1> = R([vaddq_u32(x24[0], t48[0])]);
			let t50: R<1> = R([vmulq_u32(t22[0], t49[0])]);
			let t51: R<1> = R([vaddq_u32(t47[0], t50[0])]);
			let t52 = ix_on(live, t51);
			x31 = ld_u64(x16 as *const u8, t52, 1);
			let t53 = splat64(0i64 as u64);
			x33 = t53;
			let t54 = i3454b666cfa3062e(l, lid0, live, x16, x23, 3u32);
			let t55 = ix_on(live, t54);
			let t56 = ld_u32(x16 as *const u8, t55, 1);
			x34 = i23bbc4f920737b3e(l, lid0, live, x16, t56, x24, x25);
			let t57 = Z1;
			x35 = t57;
			let t58 = i3454b666cfa3062e(l, lid0, live, x16, x23, 3u32);
			let t59 = words1(t58);
			stj_u32(live, x34, |j| (x16 as *mut u8).add(t59[j] as usize * 1));
			let t60 = ifdc3e647ce911520(l, lid0, live, x20);
			if !(t60) {
				x32 = x28;
				x33 = i5323374fd293c9c9(l, lid0, live, x16, x34, x24);
			} else {
				x36 = ie2aff8f1643826b0(l, lid0, live, x17, x16, x26, x22[2], x24);
				let t61: R<1> = R([vcneq_u32(x36[0], t16[0])]);
				let t62 = splat(if x20 == 5u32 { u32::MAX } else { 0 });
				let t63: R<1> = R([vandq_u32(t61[0], t62[0])]);
				let t64: R<1> = R([vandq_u32(live[0], t63[0])]);
				if any(&t64) {
					let t65: R<1> = R([x31[0]]);
					if1ef1f2a2a561cdc(l, lid0, t64, x17, x36, t65);
				}
				let t66: R<1> = R([vceqq_u32(x36[0], t16[0])]);
				let t67: R<1> = R([vandq_u32(live[0], t66[0])]);
				if any(&t67) {
					let t68: R<1> = R([x31[0]]);
					let t69 = i00462e36cf3f13e2(l, lid0, t67, x17, x16, x26, x22[2], x24, t68);
					x36 = R([vbslq_u32(t67[0], t69[0], x36[0])]);
				}
				let t70 = i0d81873318838a68(l, lid0, live, x17, x36, x25);
				let t71: R<1> = R([vaddq_u32(x36[0], t22[0])]);
				let t72 = i10464fd7240d0ad5(l, lid0, live, x17, 0u32);
				let t73 = splat(8u32.wrapping_mul(t72));
				let t74: R<1> = R([vaddq_u32(t71[0], t73[0])]);
				let t75 = splat(20u32);
				let t76: R<1> = R([vaddq_u32(t74[0], t75[0])]);
				let t77 = ix_on(live, t76);
				x38 = ld_u32(x17 as *const u8, t77, 1);
				x32 = x28 - x30;
				let t78: R<1> = R([x38[0]]);
				let t79 = cat_w(t78, Z1) - x32;
				let t80 = lt64s(x32, t79);
				let t81: R<1> = R([vandq_u32(live[0], t80[0])]);
				if any(&t81) {
					let t82 = iaf6cd94945876a9e(l, lid0, t81, x17, x16, x26, x36, x25, x22[2], x24);
					x38 = R([vbslq_u32(t81[0], t82[0], x38[0])]);
				}
				x39 = x34;
				let mut t83 = live;
				loop {
					let t84: R<1> = R([vcneq_u32(x39[0], t57[0])]);
					t83 = R([vandq_u32(t83[0], t84[0])]);
					if !any(&t83) { break; }
					let t85: R<2>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
						let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t89 = [0u32; 32];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i474a90082156f088(l, lid0, x16, t87[j], t88[j]);
							let t92: u64 = t91 as u64;
							t89[j] = t92 as u32;
							t89[16 + j] = (t92 >> 32) as u32;
						}
						t85 = core::mem::transmute::<[u32; 32], R<2>>(t89);
					} else {
						t85 = i5323374fd293c9c9(l, lid0, t83, x16, x39, x24);
					}
					x40 = t85;
					let t93: R<1> = R([vsubq_u32(x39[0], t20[0])]);
					let t94 = splat(4u32);
					let t95: R<1> = R([vmulq_u32(t94[0], t93[0])]);
					let t96: R<1> = R([vaddq_u32(t95[0], t48[0])]);
					let t97: R<1> = R([vmulq_u32(t94[0], t96[0])]);
					let t98 = splat(384u32);
					let t99: R<1> = R([vaddq_u32(t98[0], t97[0])]);
					let t100 = ix_on(t83, t99);
					let t101 = ld_u32(x16 as *const u8, t100, 1);
					let t102: R<1> = R([vsubq_u32(x39[0], t20[0])]);
					let t103: R<1> = R([vmulq_u32(t94[0], t102[0])]);
					let t104: R<1> = R([vaddq_u32(t103[0], t20[0])]);
					let t105: R<1> = R([vmulq_u32(t94[0], t104[0])]);
					let t106: R<1> = R([vaddq_u32(t98[0], t105[0])]);
					let t107 = ix_on(t83, t106);
					let t108 = ld_u32(x16 as *const u8, t107, 1);
					let t109 = sx64(t108);
					let t110: R<1> = R([t101[0]]);
					x41 = cat_w(t110, Z1) + t109;
					let t111: R<1>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
						let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t115 = [0u32; 16];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i980e1ba3199b9e14(l, lid0, x16, t113[j], t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 16], R<1>>(t115);
					} else {
						t111 = i2102b9b2a062ae0a(l, lid0, t83, x16, x39, x24);
					}
					x39 = t111;
					x42 = lt64s(x32, x31);
					let t118: R<1> = R([vmvnq_u32(x42[0])]);
					let t119: R<1> = R([vandq_u32(t83[0], t118[0])]);
					if any(&t119) {
						x43 = t53;
						let t120 = x22[2];
						let t121 = 0i32 != 0;
						let t122 = ib908f0e65f4e088b(l, lid0, t119, x17, x16, x26, x36, x25, t120, x24, t121, &mut x38, &mut x43);
						let t123: R<1>;
						let t124 = bits(&t119);
						if t124.count_ones() <= 2 {
							let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t126 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
							let t127 = core::mem::transmute::<R<2>, [u32; 32]>(x43);
							let mut t128 = [0u32; 16];
							let mut t129 = t124;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t125[j], ((t126[16 + j] as u64) << 32 | t126[j] as u64) as i64, ((t127[16 + j] as u64) << 32 | t127[j] as u64) as i64);
								t128[j] = if t130 { u32::MAX } else { 0 };
							}
							t123 = core::mem::transmute::<[u32; 16], R<1>>(t128);
						} else {
							t123 = ibc9696348bf0613f(l, lid0, t119, x25, x40, x43);
						}
						x42 = R([vbslq_u32(t119[0], t123[0], x42[0])]);
						let t131: R<1> = R([vandq_u32(t119[0], x42[0])]);
						if any(&t131) {
							let t132: R<1>;
							let t133 = bits(&t131);
							if t133.count_ones() <= 2 {
								let t134 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
								let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x22[2]);
								let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
								let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x43);
								let mut t138 = [0u32; 16];
								let mut t139 = t133;
								while t139 != 0 {
									let j = t139.trailing_zeros() as usize;
									t139 &= t139 - 1;
									let t140 = ic7eabcbec12d9eb2(l, lid0, x17, x16, t134[j], t135[j], t136[j], ((t137[16 + j] as u64) << 32 | t137[j] as u64) as i64);
									t138[j] = vgetq_lane_u32::<0>(t140[0]);
								}
								t132 = core::mem::transmute::<[u32; 16], R<1>>(t138);
							} else {
								let t141 = splat64(x17 as usize as u64);
								t132 = i673b64811a02beb8(l, lid0, t131, t141, x16, x26, x22[2], x24, x43);
							}
							x44 = t132;
							let t142: R<1> = R([vaddq_u32(x44[0], t22[0])]);
							let t143: R<1>;
							let t144 = bits(&t131);
							if t144.count_ones() <= 2 {
								let mut t145 = [0u32; 16];
								let mut t146 = t144;
								while t146 != 0 {
									let j = t146.trailing_zeros() as usize;
									t146 &= t146 - 1;
									let t147 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
									t145[j] = t147;
								}
								t143 = core::mem::transmute::<[u32; 16], R<1>>(t145);
							} else {
								let t148 = i10464fd7240d0ad5(l, lid0, t131, x17, 0u32);
								t143 = splat(t148);
							}
							let t149: R<1> = R([vaddq_u32(t143[0], t20[0])]);
							let t150: R<1> = R([vmulq_u32(t22[0], t149[0])]);
							let t151: R<1> = R([vaddq_u32(t142[0], t150[0])]);
							let t152 = ix_on(t131, t151);
							let t153 = ld_u32(x17 as *const u8, t152, 1);
							let t154: R<1> = R([t153[0]]);
							let t155 = x29 + cat_w(t154, Z1);
							x29 = R(core::array::from_fn(|r| vbslq_u32(t131[0], t155[r], x29[r])));
							iaa9e96f521ce21b4(l, lid0, t131, x17, x44);
							let t156: R<1>;
							let t157 = bits(&t131);
							if t157.count_ones() <= 2 {
								let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x38);
								let mut t159 = [0u32; 16];
								let mut t160 = t157;
								while t160 != 0 {
									let j = t160.trailing_zeros() as usize;
									t160 &= t160 - 1;
									let t161: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t162 = ic52704c0f7a0921d(l, lid0, x17, t161, t158[j]);
									t159[j] = t162;
								}
								t156 = core::mem::transmute::<[u32; 16], R<1>>(t159);
							} else {
								t156 = i36b61c5ec47a852e(l, lid0, t131, x17, t70.as_ptr() as *const u8, 0u32, x38);
							}
							x38 = R([vbslq_u32(t131[0], t156[0], x38[0])]);
							let t163 = x32 - splat64(1i64 as u64);
							let t164 = x32;
							x32 = R(core::array::from_fn(|r| vbslq_u32(t131[0], t163[r], x32[r])));
						}
					}
					let t165: R<1>;
					let t166 = bits(&t83);
					if t166.count_ones() <= 2 {
						let t167 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
						let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x22[2]);
						let t169 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t170 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
						let mut t171 = [0u32; 16];
						let mut t172 = t166;
						while t172 != 0 {
							let j = t172.trailing_zeros() as usize;
							t172 &= t172 - 1;
							let t173 = ic7eabcbec12d9eb2(l, lid0, x17, x16, t167[j], t168[j], t169[j], ((t170[16 + j] as u64) << 32 | t170[j] as u64) as i64);
							t171[j] = vgetq_lane_u32::<0>(t173[0]);
						}
						t165 = core::mem::transmute::<[u32; 16], R<1>>(t171);
					} else {
						let t174 = splat64(x17 as usize as u64);
						t165 = i673b64811a02beb8(l, lid0, t83, t174, x16, x26, x22[2], x24, x40);
					}
					x45 = t165;
					let t175: R<1> = R([vcneq_u32(x45[0], t16[0])]);
					let t176: R<1> = R([vandq_u32(x42[0], t175[0])]);
					let t177: R<1> = R([vandq_u32(t83[0], t176[0])]);
					{
						let t178: R<1> = R([x41[0]]);
						let t179: R<1> = R([vaddq_u32(x45[0], t22[0])]);
						let t180: R<1>;
						let t181 = bits(&t177);
						if t181.count_ones() <= 2 {
							let mut t182 = [0u32; 16];
							let mut t183 = t181;
							while t183 != 0 {
								let j = t183.trailing_zeros() as usize;
								t183 &= t183 - 1;
								let t184 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
								t182[j] = t184;
							}
							t180 = core::mem::transmute::<[u32; 16], R<1>>(t182);
						} else {
							let t185 = i10464fd7240d0ad5(l, lid0, t177, x17, 0u32);
							t180 = splat(t185);
						}
						let t186: R<1> = R([vaddq_u32(t180[0], t20[0])]);
						let t187: R<1> = R([vmulq_u32(t22[0], t186[0])]);
						let t188: R<1> = R([vaddq_u32(t179[0], t187[0])]);
						let t189 = words1(t188);
						stj_u32(t177, t178, |j| (x17 as *mut u8).add(t189[j] as usize * 1));
					}
					let t190: R<1> = R([vbicq_u32(t83[0], t176[0])]);
					if any(&t190) {
						let t191: R<1> = R([vandq_u32(t190[0], x42[0])]);
						if any(&t191) {
							let t192: R<1>;
							let t193 = bits(&t191);
							if t193.count_ones() <= 2 {
								let t194 = core::mem::transmute::<R<1>, [u32; 16]>(x38);
								let t195 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
								let mut t196 = [0u32; 16];
								let mut t197 = t193;
								while t197 != 0 {
									let j = t197.trailing_zeros() as usize;
									t197 &= t197 - 1;
									let t198: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t199 = if61dbf92631dc002(l, lid0, splat(u32::MAX), x17, t198, t194[j], ((t195[16 + j] as u64) << 32 | t195[j] as u64) as i64);
									t196[j] = t199;
								}
								t192 = core::mem::transmute::<[u32; 16], R<1>>(t196);
							} else {
								t192 = i62dba7958b5f03f5(l, lid0, t191, x17, t70.as_ptr() as *const u8, 0u32, x38, x40);
							}
							x38 = R([vbslq_u32(t191[0], t192[0], x38[0])]);
							let t200: R<1> = R([x41[0]]);
							i352d25ff9b17a8bd(l, lid0, t191, x17, x16, x26, x22[2], x24, x40, t200);
						}
						let t201: R<1> = R([vbicq_u32(t190[0], x42[0])]);
						{
							let t202 = x29 + x41;
							x29 = R(core::array::from_fn(|r| vbslq_u32(t201[0], t202[r], x29[r])));
						}
					}
					let t203: R<1> = R([vandq_u32(t83[0], x42[0])]);
					{
						let t204 = x32 + splat64(1i64 as u64);
						let t205 = x32;
						x32 = R(core::array::from_fn(|r| vbslq_u32(t203[0], t204[r], x32[r])));
					}
					let t206: R<1> = R([vandq_u32(t83[0], live[0])]);
				}
				let t207: R<1> = R([vaddq_u32(x36[0], t22[0])]);
				let t208 = i10464fd7240d0ad5(l, lid0, live, x17, 0u32);
				let t209 = splat(8u32.wrapping_mul(t208));
				let t210: R<1> = R([vaddq_u32(t207[0], t209[0])]);
				let t211: R<1> = R([vaddq_u32(t210[0], t75[0])]);
				let t212 = words1(t211);
				stj_u32(live, x38, |j| (x17 as *mut u8).add(t212[j] as usize * 1));
				let t213 = eq64(x32, splat64(0i64 as u64));
				let t214: R<1> = R([vandq_u32(live[0], t213[0])]);
				if any(&t214) {
					let t215 = eq64(x29, splat64(0i64 as u64));
					let mut t216 = Z1;
					let t217: R<1> = R([vandq_u32(t214[0], t215[0])]);
					let t218: R<1> = R([vbicq_u32(t214[0], t215[0])]);
					{
						t216 = R([vbslq_u32(t217[0], t20[0], t216[0])]);
					}
					{
						t216 = R([vbslq_u32(t218[0], t48[0], t216[0])]);
					}
					x35 = R([vbslq_u32(t214[0], t216[0], x35[0])]);
					i9d21df7faef4d82f(l, lid0, t214, x17, x16, x26, x36, x25, x22[2], x24);
					let t219: R<1> = R([vceqq_u32(x35[0], t20[0])]);
					let t220: R<1> = R([vandq_u32(t214[0], t219[0])]);
					if any(&t220) {
						i85a1f2dfbfe58d0b(l, lid0, t220, x17, x36);
					}
					let t221: R<1> = R([vbicq_u32(t214[0], t219[0])]);
					{
						let t222: R<1> = R([vaddq_u32(x36[0], t22[0])]);
						let t223: R<1>;
						let t224 = bits(&t221);
						if t224.count_ones() <= 2 {
							let mut t225 = [0u32; 16];
							let mut t226 = t224;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
								t225[j] = t227;
							}
							t223 = core::mem::transmute::<[u32; 16], R<1>>(t225);
						} else {
							let t228 = i10464fd7240d0ad5(l, lid0, t221, x17, 0u32);
							t223 = splat(t228);
						}
						let t229: R<1> = R([vmulq_u32(t22[0], t223[0])]);
						let t230: R<1> = R([vaddq_u32(t222[0], t229[0])]);
						let t231: R<1> = R([vaddq_u32(t230[0], t57[0])]);
						let t232 = words1(t231);
						stj_u32(t221, t57, |j| (x17 as *mut u8).add(t232[j] as usize * 1));
						let t233: R<1> = R([x29[0]]);
						let t234: R<1> = R([vaddq_u32(x36[0], t22[0])]);
						let t235: R<1>;
						let t236 = bits(&t221);
						if t236.count_ones() <= 2 {
							let mut t237 = [0u32; 16];
							let mut t238 = t236;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
								t237[j] = t239;
							}
							t235 = core::mem::transmute::<[u32; 16], R<1>>(t237);
						} else {
							let t240 = i10464fd7240d0ad5(l, lid0, t221, x17, 0u32);
							t235 = splat(t240);
						}
						let t241: R<1> = R([vmulq_u32(t22[0], t235[0])]);
						let t242: R<1> = R([vaddq_u32(t234[0], t241[0])]);
						let t243 = splat(4u32);
						let t244: R<1> = R([vaddq_u32(t242[0], t243[0])]);
						let t245 = words1(t244);
						stj_u32(t221, t233, |j| (x17 as *mut u8).add(t245[j] as usize * 1));
					}
				}
				let t246: R<1> = R([vbicq_u32(live[0], t213[0])]);
				if any(&t246) {
					x46 = t53;
					x47 = t53;
					let t247 = x22[2];
					let t248 = 1i32 != 0;
					let t249 = ib908f0e65f4e088b(l, lid0, t246, x17, x16, x26, x36, x25, t247, x24, t248, &mut x38, &mut x46);
					let t250 = x22[2];
					let t251 = 0i32 != 0;
					let t252 = ib908f0e65f4e088b(l, lid0, t246, x17, x16, x26, x36, x25, t250, x24, t251, &mut x38, &mut x47);
					x33 = R(core::array::from_fn(|r| vbslq_u32(t246[0], x46[r], x33[r])));
					let t253: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t254: R<1>;
					let t255 = bits(&t246);
					if t255.count_ones() <= 2 {
						let mut t256 = [0u32; 16];
						let mut t257 = t255;
						while t257 != 0 {
							let j = t257.trailing_zeros() as usize;
							t257 &= t257 - 1;
							let t258 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t256[j] = t258;
						}
						t254 = core::mem::transmute::<[u32; 16], R<1>>(t256);
					} else {
						let t259 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t254 = splat(t259);
					}
					let t260: R<1> = R([vmulq_u32(t22[0], t254[0])]);
					let t261: R<1> = R([vaddq_u32(t253[0], t260[0])]);
					let t262: R<1> = R([vaddq_u32(t261[0], t75[0])]);
					let t263 = words1(t262);
					stj_u32(t246, x38, |j| (x17 as *mut u8).add(t263[j] as usize * 1));
					let t264: R<1> = R([x32[0]]);
					let t265: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t266: R<1>;
					let t267 = bits(&t246);
					if t267.count_ones() <= 2 {
						let mut t268 = [0u32; 16];
						let mut t269 = t267;
						while t269 != 0 {
							let j = t269.trailing_zeros() as usize;
							t269 &= t269 - 1;
							let t270 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t268[j] = t270;
						}
						t266 = core::mem::transmute::<[u32; 16], R<1>>(t268);
					} else {
						let t271 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t266 = splat(t271);
					}
					let t272: R<1> = R([vmulq_u32(t22[0], t266[0])]);
					let t273: R<1> = R([vaddq_u32(t265[0], t272[0])]);
					let t274: R<1> = R([vaddq_u32(t273[0], t57[0])]);
					let t275 = words1(t274);
					stj_u32(t246, t264, |j| (x17 as *mut u8).add(t275[j] as usize * 1));
					let t276: R<1> = R([x29[0]]);
					let t277: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t278: R<1>;
					let t279 = bits(&t246);
					if t279.count_ones() <= 2 {
						let mut t280 = [0u32; 16];
						let mut t281 = t279;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t280[j] = t282;
						}
						t278 = core::mem::transmute::<[u32; 16], R<1>>(t280);
					} else {
						let t283 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t278 = splat(t283);
					}
					let t284: R<1> = R([vmulq_u32(t22[0], t278[0])]);
					let t285: R<1> = R([vaddq_u32(t277[0], t284[0])]);
					let t286 = splat(4u32);
					let t287: R<1> = R([vaddq_u32(t285[0], t286[0])]);
					let t288 = words1(t287);
					stj_u32(t246, t276, |j| (x17 as *mut u8).add(t288[j] as usize * 1));
					let t289: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t290: R<1>;
					let t291 = bits(&t246);
					if t291.count_ones() <= 2 {
						let mut t292 = [0u32; 16];
						let mut t293 = t291;
						while t293 != 0 {
							let j = t293.trailing_zeros() as usize;
							t293 &= t293 - 1;
							let t294 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t292[j] = t294;
						}
						t290 = core::mem::transmute::<[u32; 16], R<1>>(t292);
					} else {
						let t295 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t290 = splat(t295);
					}
					let t296: R<1> = R([vmulq_u32(t22[0], t290[0])]);
					let t297: R<1> = R([vaddq_u32(t289[0], t296[0])]);
					let t298 = splat(32u32);
					let t299: R<1> = R([vaddq_u32(t297[0], t298[0])]);
					let t300 = words1(t299);
					stj_u64(t246, x33, |j| (x17 as *mut u8).add(t300[j] as usize * 1));
					let t301: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t302: R<1>;
					let t303 = bits(&t246);
					if t303.count_ones() <= 2 {
						let mut t304 = [0u32; 16];
						let mut t305 = t303;
						while t305 != 0 {
							let j = t305.trailing_zeros() as usize;
							t305 &= t305 - 1;
							let t306 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t304[j] = t306;
						}
						t302 = core::mem::transmute::<[u32; 16], R<1>>(t304);
					} else {
						let t307 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t302 = splat(t307);
					}
					let t308: R<1> = R([vmulq_u32(t22[0], t302[0])]);
					let t309: R<1> = R([vaddq_u32(t301[0], t308[0])]);
					let t310 = splat(40u32);
					let t311: R<1> = R([vaddq_u32(t309[0], t310[0])]);
					let t312 = words1(t311);
					stj_u64(t246, x47, |j| (x17 as *mut u8).add(t312[j] as usize * 1));
					let t313: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t314: R<1>;
					let t315 = bits(&t246);
					if t315.count_ones() <= 2 {
						let mut t316 = [0u32; 16];
						let mut t317 = t315;
						while t317 != 0 {
							let j = t317.trailing_zeros() as usize;
							t317 &= t317 - 1;
							let t318 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t316[j] = t318;
						}
						t314 = core::mem::transmute::<[u32; 16], R<1>>(t316);
					} else {
						let t319 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t314 = splat(t319);
					}
					let t320: R<1> = R([vmulq_u32(t22[0], t314[0])]);
					let t321: R<1> = R([vaddq_u32(t313[0], t320[0])]);
					let t322 = splat(24u32);
					let t323: R<1> = R([vaddq_u32(t321[0], t322[0])]);
					let t324 = ix_on(t246, t323);
					let t325 = ld_u32(x17 as *const u8, t324, 1);
					let t326: R<1> = R([vorrq_u32(t325[0], t20[0])]);
					let t327: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t328: R<1>;
					let t329 = bits(&t246);
					if t329.count_ones() <= 2 {
						let mut t330 = [0u32; 16];
						let mut t331 = t329;
						while t331 != 0 {
							let j = t331.trailing_zeros() as usize;
							t331 &= t331 - 1;
							let t332 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t330[j] = t332;
						}
						t328 = core::mem::transmute::<[u32; 16], R<1>>(t330);
					} else {
						let t333 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t328 = splat(t333);
					}
					let t334: R<1> = R([vmulq_u32(t22[0], t328[0])]);
					let t335: R<1> = R([vaddq_u32(t327[0], t334[0])]);
					let t336: R<1> = R([vaddq_u32(t335[0], t322[0])]);
					let t337 = words1(t336);
					stj_u32(t246, t326, |j| (x17 as *mut u8).add(t337[j] as usize * 1));
				}
			}
			let t338: R<1> = R([x32[0]]);
			let t339: R<1> = R([x29[0]]);
			let t340: R<1> = R([t339[0]]);
			let t341 = shl64(cat_w(t340, Z1), 32u64 as u32);
			let t342: R<1> = R([t338[0]]);
			let t343 = cat_w(t342, Z1) | t341;
			let t344 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t345 = splat(6u32);
			let t346: R<1> = R([vaddq_u32(x24[0], t345[0])]);
			let t347: R<1> = R([vmulq_u32(t22[0], t346[0])]);
			let t348: R<1> = R([vaddq_u32(t344[0], t347[0])]);
			let t349 = words1(t348);
			stj_u64(live, t343, |j| (x16 as *mut u8).add(t349[j] as usize * 1));
			let t350 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t351 = splat(7u32);
			let t352: R<1> = R([vaddq_u32(x24[0], t351[0])]);
			let t353: R<1> = R([vmulq_u32(t22[0], t352[0])]);
			let t354: R<1> = R([vaddq_u32(t350[0], t353[0])]);
			let t355 = words1(t354);
			stj_u64(live, x33, |j| (x16 as *mut u8).add(t355[j] as usize * 1));
			let t356 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t357: R<1> = R([vaddq_u32(x24[0], t22[0])]);
			let t358: R<1> = R([vmulq_u32(t22[0], t357[0])]);
			let t359: R<1> = R([vaddq_u32(t356[0], t358[0])]);
			let t360 = cat_w(lo(x35), Z1);
			let t361 = words1(t359);
			stj_u64(live, t360, |j| (x16 as *mut u8).add(t361[j] as usize * 1));
		}
	}
}

/// `sk_group_add_own_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c61aa3c7d0f9cf3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = iff1080a8c3cf3c10(l, lid0, live, x1, x5, x2);
		idd3d466807323926(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `k_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c6ac821d056dfff(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1 = [0u8; 36];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x1.as_mut_ptr() as *const u8) as *mut u8, 0, 36); }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(6u32);
	res = ((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_ranks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c95651209267f6c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = if75c70fdfb518d91(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if75c70fdfb518d91(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `probe_of2`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c9f629ea6ab4098(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<2>, x4: u32, x5: R<2>) -> [[u8; 208]; 16] {
	let mut x6 = [[0u8; 208]; 16];
	let mut live = k;
	let mut res: [[u8; 208]; 16] = [[0u8; 208]; 16];
	if !any(&live) { return res; }
	let t0 = ibc1ed14890ec2f46(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = splat(2u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = splat64((x2 as u64) | (x4 as u64).wrapping_shl(4u64 as u32));
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	let t8 = words1(t3);
	stj_u64(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t8[j] as usize * 208));
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `k0_pass_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cb1ec191fedf8e5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ic9b2a2b6cf15b18b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9b2a2b6cf15b18b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cc31d54e4656c4e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = Z1;
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t5 = splat(1u32);
		let t6: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t6[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9: R<1> = R([vcneq_u32(x3[0], t8[0])]);
		let t10: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12 = splat(128u32);
			let t13: R<1> = R([vcltq_u32(x3[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t5[0], t14[0])]);
			}
			{
				let t17 = splat(224u32);
				let t18: R<1> = R([vcltq_u32(x3[0], t17[0])]);
				let mut t19 = Z1;
				let t20: R<1> = R([vandq_u32(t16[0], t18[0])]);
				let t21: R<1> = R([vbicq_u32(t16[0], t18[0])]);
				{
					let t22 = splat(2u32);
					t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
				}
				{
					let t23 = splat(240u32);
					let t24: R<1> = R([vcltq_u32(x3[0], t23[0])]);
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(t21[0], t24[0])]);
					let t27: R<1> = R([vbicq_u32(t21[0], t24[0])]);
					{
						let t28 = splat(3u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						let t29 = splat(4u32);
						t25 = R([vbslq_u32(t27[0], t29[0], t25[0])]);
					}
					t19 = R([vbslq_u32(t21[0], t25[0], t19[0])]);
				}
				t14 = R([vbslq_u32(t16[0], t19[0], t14[0])]);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t11[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32: R<1> = R([vcltq_u32(t31[0], x4[0])]);
				let t33: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
				let t34: R<1> = R([vandq_u32(t32[0], t33[0])]);
				t30 = R([vandq_u32(t30[0], t34[0])]);
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t36: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t36[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t40: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t39[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t40[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t41: R<1> = R([vandq_u32(t30[0], live[0])]);
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t11[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t43: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t44: R<1> = R([vandq_u32(live[0], t43[0])]);
			if any(&t44) {
				let t45 = i7d881ea48724f194(l, lid0, t44, t8, &mut (*x2));
				res = R([vbslq_u32(t44[0], t45[0], res[0])]);
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t47: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6)]);
				let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[0])]);
				let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[0])]);
				let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[0])]);
				let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[0])]);
				let t54: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[0])]);
				let t55: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t54[0])]);
				let t56 = t55;
				't57: {
					let t58: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], Z))]);
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i7d881ea48724f194(l, lid0, t58, t59, &mut (*x2));
						res = R([vbslq_u32(t58[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t58[0])]);
					}
					let t61: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(1)))]);
					if any(&t61) {
						let t62 = i7d881ea48724f194(l, lid0, t61, t8, &mut (*x2));
						res = R([vbslq_u32(t61[0], t62[0], res[0])]);
						live = R([vbicq_u32(live[0], t61[0])]);
					}
					let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(2)))]);
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i7d881ea48724f194(l, lid0, t63, t64, &mut (*x2));
						res = R([vbslq_u32(t63[0], t65[0], res[0])]);
						live = R([vbicq_u32(live[0], t63[0])]);
					}
					let t66: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(3)))]);
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i7d881ea48724f194(l, lid0, t66, t67, &mut (*x2));
						res = R([vbslq_u32(t66[0], t68[0], res[0])]);
						live = R([vbicq_u32(live[0], t66[0])]);
					}
					let t69: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(4)))]);
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i7d881ea48724f194(l, lid0, t69, t70, &mut (*x2));
						res = R([vbslq_u32(t69[0], t71[0], res[0])]);
						live = R([vbicq_u32(live[0], t69[0])]);
					}
					let t72: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(5)))]);
					if any(&t72) {
						let t73 = i1da042293aaab877(l, lid0, t72, x0, &mut (*x1));
						x7 = R([vbslq_u32(t72[0], t73[0], x7[0])]);
						let t74 = splat(4294967295u32);
						let t75: R<1> = R([vceqq_u32(x7[0], t74[0])]);
						let mut t76 = Z1;
						let t77: R<1> = R([vandq_u32(t72[0], t75[0])]);
						let t78: R<1> = R([vbicq_u32(t72[0], t75[0])]);
						{
							t76 = R([vbslq_u32(t77[0], t74[0], t76[0])]);
						}
						if any(&t78) {
							let t79 = i7d881ea48724f194(l, lid0, t78, x7, &mut (*x2));
							t76 = R([vbslq_u32(t78[0], t79[0], t76[0])]);
						}
						res = R([vbslq_u32(t72[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t72[0])]);
					}
					let t80: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(6)))]);
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t82: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t80[0], t82[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t83 = i7d881ea48724f194(l, lid0, t80, t8, &mut (*x2));
						res = R([vbslq_u32(t80[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
				}
			}
		}
	}
	res
}

/// `rr_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cd3f952feb2586f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(40u64);
	x3 = id22ba007aeb83b19(l, lid0, live, t1, t2, x2);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	let t5 = x0 + splat64(40u64);
	let t6 = id22ba007aeb83b19(l, lid0, live, t4, t5, x1);
	let t7: R<1> = R([vcltq_u32(x3[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		t8 = R([vbslq_u32(t9[0], x3[0], t8[0])]);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = R([vbslq_u32(t10[0], t11[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cd57f57ba400b85(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i0ea53484ad1218db(l, lid0, live, t4, x1);
}

/// `ukl_sg_min_native`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce11e8ecc33cbf9(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let mut t2: u32 = u32::MAX;
	for j in 0..16 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.min(x); } }
	res = t2 as u32;
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8aae76d67fdb1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d0f8e1e1330d108(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i730ff9f0933b731c(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rec_a`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3fc0f9a8c091bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d5b55b594a36129(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i4f183bad7316eb74(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = ia2f8af3df000698f(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = i9a3d9782dc05f988(l, lid0, t4, t6, t7, x3, t8);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t9[r], t3[r])));
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i8da124ecc0d6ebc5(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d7abf1f3b9c786e(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `clif_rows_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d811ae6bb673851(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z1; 11];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x5 = lda_u32(t4, live);
	x6 = x5;
	x7 = R([vaddq_u32(x3[0], t1[0])]);
	let t5 = splat(18446744073709551608u64 as u32);
	x8 = R([vandq_u32(x7[0], t5[0])]);
	let t6 = splat(8u32);
	x9 = R([vmulq_u32(x6[0], t6[0])]);
	x10 = R([vaddq_u32(x8[0], x9[0])]);
	x11 = x4;
	let t7 = splat(776u32);
	x12 = R([vmulq_u32(x11[0], t7[0])]);
	x13 = R([vaddq_u32(x10[0], x12[0])]);
	res = x13;
	return res;
}

/// `plan_lines_fold_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d975ea4e7f4692f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(484usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_memo_counts`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4de660a89ca89e3f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x4) >= (64u32)) {
		return;
	}
	x6 = 0u32;
	't0: loop {
		if !(x6 < x3) { break; }
		't1: {
			let t2 = ida1ddee9d697f8f3(l, lid0, live, x1, x6, 3u32);
			x7 = (x1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned();
			let t3 = ida1ddee9d697f8f3(l, lid0, live, x1, x6, 0u32);
			x8 = (x1.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned();
			let mut t4: bool = x7.wrapping_shr(28u32 as u32) != x5;
			if !t4 {
				t4 = x8 == 4294967295u32;
			}
			if t4 {
				break 't1;
			}
			x9 = 336u32.wrapping_add(1704u32.wrapping_mul(x8)).wrapping_add(4u32.wrapping_mul(x4));
			x10 = (x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *const u32).read_unaligned();
			let t5: u32;
			if ((x10) == (4294967295u32)) {
				t5 = x10;
			} else {
				t5 = x10.wrapping_add(1u32);
			}
			(x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *mut u32).write_unaligned(t5);
			let t6 = i6f91336f2336839a(l, lid0, live, x0, x1, x6, x4);
			if !(t6) {
				x11 = ((x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_add((x7 & 268435455u32) as u64);
				let t7: u32;
				if ((x11) > (4294967295u64)) {
					t7 = 4294967295u32;
				} else {
					t7 = x11 as u32;
				}
				(x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *mut u32).write_unaligned(t7);
			}
		}
		let t8 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `house_probe_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e08250c9b31b211(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_tg_reduce64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e10f74ab2c336b8(l: &Launch, lid0: u32, x0: u32, mut x1: R<2>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x5 = x2 & 15u32;
	x6 = x2 >> 4;
	x7 = x3.checked_div(16u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		let t0 = i662b0223043f9759(l, lid0, x1, x8);
		x1 = i0c8f0abfc36d3c6c(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 15))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let t5: R<1> = R([x1[0]]);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<1> = R([t7[0]]);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t8)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x9 = ((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		x9 = if46d1f2ab5c86547(l, lid0, x0, x9, t10);
		let t11 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	res = splat64(x9);
	return res;
}

/// `scan_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e13ea720b731370(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, mut x4: R<1>) -> [[u8; 32]; 16] {
	let mut x12 = [[0u8; 56]; 16];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x5_26: u16 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20, mut x5_24, mut x5_25, mut x5_28] = [Z1; 13];
	let mut live = k;
	let mut res: [[u8; 32]; 16] = [[0u8; 32]; 16];
	if !any(&live) { return res; }
	x5_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x5_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x5_28 = t0;
	let t1: R<1> = R([vcltq_u32(x4[0], x3[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ie607bbebe758a2a0(l, lid0, t2, (x0.wrapping_add(24usize) as *const *const u8).read_unaligned(), x4);
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 24);
		x5_0 = R([vbslq_u32(t2[0], t6[0], x5_0[0])]);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t7, 24);
		x5_4 = R([vbslq_u32(t2[0], t8[0], x5_4[0])]);
		let t9 = ix_on(t2, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		x5_8 = R([vbslq_u32(t2[0], t10[0], x5_8[0])]);
		let t11 = ix_on(t2, t4);
		let t12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t11, 24);
		x5_12 = R([vbslq_u32(t2[0], t12[0], x5_12[0])]);
		let t13 = ix_on(t2, t4);
		let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t13, 24);
		x5_16 = R([vbslq_u32(t2[0], t14[0], x5_16[0])]);
		let t15 = ix_on(t2, t4);
		let t16 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(20) as *const u8, t15, 24);
		x5_20 = R([vbslq_u32(t2[0], t16[0], x5_20[0])]);
		let mut t17 = [[0u8; 32]; 16];
		let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
		let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
		let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
		let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
		let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
		let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
		let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
		for j in 0..16 { (t17[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t18[j]); (t17[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t17[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t22[j]); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t23[j]); (t17[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t24[j] != 0); (t17[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t25[j] != 0); (t17[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t17[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t26[j]); }
		let t27 = core::mem::transmute::<R<1>, [u32; 16]>(t2);
		for j in 0..16 { if t27[j] != 0 { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = R([vsubq_u32(x4[0], x3[0])]);
		x6 = (x2.wrapping_add(320usize) as *const u32).read_unaligned();
		x7 = (x2.wrapping_add(324usize) as *const u32).read_unaligned();
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x4[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = i6e79adbd32c800ab(l, lid0, t30, x2, 328u32, 328u32.wrapping_add(x6));
			let t32 = splat((t31.as_ptr() as *const u32).read_unaligned());
			x5_0 = R([vbslq_u32(t30[0], t32[0], x5_0[0])]);
			let t33 = splat((t31.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x5_4 = R([vbslq_u32(t30[0], t33[0], x5_4[0])]);
			let t34 = splat((t31.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x5_8 = R([vbslq_u32(t30[0], t34[0], x5_8[0])]);
			let t35 = splat((t31.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x5_12 = R([vbslq_u32(t30[0], t35[0], x5_12[0])]);
			let t36 = splat((t31.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x5_16 = R([vbslq_u32(t30[0], t36[0], x5_16[0])]);
			let t37 = splat((t31.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x5_20 = R([vbslq_u32(t30[0], t37[0], x5_20[0])]);
			let t38 = splat(320u32);
			x5_28 = R([vbslq_u32(t30[0], t38[0], x5_28[0])]);
			let mut t39 = [[0u8; 32]; 16];
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
			let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
			let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
			for j in 0..16 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); (t39[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t42[j]); (t39[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t43[j]); (t39[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t44[j]); (t39[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t45[j]); (t39[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t46[j] != 0); (t39[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t47[j] != 0); (t39[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t39[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t48[j]); }
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
			for j in 0..16 { if t49[j] != 0 { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t50 = splat(1u32);
			let t51: R<1> = R([vceqq_u32(x4[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			if any(&t52) {
				let t53 = i6e79adbd32c800ab(l, lid0, t52, x2, 328u32.wrapping_add(x6), 328u32.wrapping_add(x6).wrapping_add(x7));
				let t54 = splat((t53.as_ptr() as *const u32).read_unaligned());
				x5_0 = R([vbslq_u32(t52[0], t54[0], x5_0[0])]);
				let t55 = splat((t53.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x5_4 = R([vbslq_u32(t52[0], t55[0], x5_4[0])]);
				let t56 = splat((t53.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x5_8 = R([vbslq_u32(t52[0], t56[0], x5_8[0])]);
				let t57 = splat((t53.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x5_12 = R([vbslq_u32(t52[0], t57[0], x5_12[0])]);
				let t58 = splat((t53.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x5_16 = R([vbslq_u32(t52[0], t58[0], x5_16[0])]);
				let t59 = splat((t53.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x5_20 = R([vbslq_u32(t52[0], t59[0], x5_20[0])]);
				let t60 = splat(324u32);
				x5_28 = R([vbslq_u32(t52[0], t60[0], x5_28[0])]);
				let mut t61 = [[0u8; 32]; 16];
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
				let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
				let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
				let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
				let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
				let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
				for j in 0..16 { (t61[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t62[j]); (t61[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t61[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t66[j]); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t67[j]); (t61[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t68[j] != 0); (t61[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t69[j] != 0); (t61[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t61[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t70[j]); }
				let t71 = core::mem::transmute::<R<1>, [u32; 16]>(t52);
				for j in 0..16 { if t71[j] != 0 { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				let t72 = splat(2u32);
				let t73: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				x8 = R([vshlq_u32(t73[0], vdupq_n_s32(-1))]);
				let t74: R<2>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut t77 = [0u32; 32];
					let mut t78 = t75;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, t76[j]);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[16 + j] = (t80 >> 32) as u32;
					}
					t74 = core::mem::transmute::<[u32; 32], R<2>>(t77);
				} else {
					let t81 = splat64(x0 as usize as u64);
					t74 = ie94bf0d23aeb4259(l, lid0, live, t81, x8);
				}
				x9 = R([t74[0]]);
				let t82: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				let t83: R<1> = R([vandq_u32(t82[0], vdupq_n_u32(1u32))]);
				let t84 = splat(4u32);
				let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
				let t86: R<1> = R([vaddq_u32(x9[0], t85[0])]);
				let t87 = ix_on(live, t86);
				x10 = ld_u32(x1 as *const u8, t87, 1);
				let t88: R<1> = R([vsubq_u32(x4[0], t72[0])]);
				let t89: R<1> = R([vandq_u32(t88[0], vdupq_n_u32(1u32))]);
				x11 = R([vceqq_u32(t89[0], t50[0])]);
				let mut t90 = Z1;
				let t91: R<1> = R([vandq_u32(live[0], x11[0])]);
				let t92: R<1> = R([vbicq_u32(live[0], x11[0])]);
				{
					t90 = R([vbslq_u32(t91[0], t84[0], t90[0])]);
				}
				{
					t90 = R([vbslq_u32(t92[0], t28[0], t90[0])]);
				}
				x5_28 = R([vaddq_u32(x9[0], t90[0])]);
				let mut t93 = Z1;
				let t94: R<1> = R([vandq_u32(live[0], x11[0])]);
				let t95: R<1> = R([vbicq_u32(live[0], x11[0])]);
				{
					let t96: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					let t97: R<1> = R([vshrq_n_u32::<31>(t96[0])]);
					t93 = R([vbslq_u32(t94[0], t97[0], t93[0])]);
				}
				{
					let t98: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					let t99 = splat(4294967294u32);
					let t100: R<1> = R([vceqq_u32(x10[0], t99[0])]);
					let t101: R<1> = R([vorrq_u32(t98[0], t100[0])]);
					let t102: R<1> = R([vshrq_n_u32::<31>(t101[0])]);
					t93 = R([vbslq_u32(t95[0], t102[0], t93[0])]);
				}
				x5_24 = R([vtstq_u32(t93[0], t93[0])]);
				let t103: R<1> = R([vmvnq_u32(x5_24[0])]);
				let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
				if any(&t104) {
					let t105 = i6e79adbd32c800ab(l, lid0, t104, x1, 0u32, 0u32);
					let t106 = splat((t105.as_ptr() as *const u32).read_unaligned());
					x5_0 = R([vbslq_u32(t104[0], t106[0], x5_0[0])]);
					let t107 = splat((t105.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x5_4 = R([vbslq_u32(t104[0], t107[0], x5_4[0])]);
					let t108 = splat((t105.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x5_8 = R([vbslq_u32(t104[0], t108[0], x5_8[0])]);
					let t109 = splat((t105.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x5_12 = R([vbslq_u32(t104[0], t109[0], x5_12[0])]);
					let t110 = splat((t105.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x5_16 = R([vbslq_u32(t104[0], t110[0], x5_16[0])]);
					let t111 = splat((t105.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x5_20 = R([vbslq_u32(t104[0], t111[0], x5_20[0])]);
					let mut t112 = [[0u8; 32]; 16];
					let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
					let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
					let t115 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
					let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
					let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
					let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
					let t119 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
					let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
					let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
					for j in 0..16 { (t112[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t113[j]); (t112[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t114[j]); (t112[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t115[j]); (t112[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t116[j]); (t112[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t119[j] != 0); (t112[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t120[j] != 0); (t112[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t112[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t121[j]); }
					let t122 = core::mem::transmute::<R<1>, [u32; 16]>(t104);
					for j in 0..16 { if t122[j] != 0 { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], t104[0])]);
				}
				if any(&live) {
					let t123 = if58ba0d11fdca884(l, lid0, live, x0, x8);
					let t124 = core::mem::transmute::<R<1>, [u32; 16]>(live);
					for j in 0..16 { if t124[j] != 0 { core::ptr::copy(((t123.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t125 = Z1;
					let t126: R<1> = R([vandq_u32(live[0], x11[0])]);
					let t127: R<1> = R([vbicq_u32(live[0], x11[0])]);
					if any(&t126) {
						let t128 = iota(0u32);
						let t129 = ix_on(t126, t128);
						let t130 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t129, 56);
						t125 = R([vbslq_u32(t126[0], t130[0], t125[0])]);
					}
					if any(&t127) {
						let t131 = iota(0u32);
						let t132 = ix_on(t127, t131);
						let t133 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t132, 56);
						t125 = R([vbslq_u32(t127[0], t133[0], t125[0])]);
					}
					x5_24 = R([vtstq_u32(t125[0], t125[0])]);
					let t134: R<1> = R([vceqq_u32(x10[0], t0[0])]);
					x5_25 = R([vorrq_u32(x11[0], t134[0])]);
					let mut t135 = Z2;
					let t136: R<1> = R([vandq_u32(live[0], x11[0])]);
					let t137: R<1> = R([vbicq_u32(live[0], x11[0])]);
					{
						let t138 = iota(0u32);
						let t139: R<1> = R([vmulq_u32(t138[0], vdupq_n_u32(56))]);
						let t140: R<1> = R([vmulhiq_u32(t138[0], vdupq_n_u32(56))]);
						let t141 = cat_w(lo(t139), lo(t140));
						let t142 = splat64((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t141;
						let t143 = cat_w(lo(t142), hi(t142));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t136[0], t143[r], t135[r])));
					}
					{
						let t144 = iota(0u32);
						let t145: R<1> = R([vmulq_u32(t144[0], vdupq_n_u32(56))]);
						let t146: R<1> = R([vmulhiq_u32(t144[0], vdupq_n_u32(56))]);
						let t147 = cat_w(lo(t145), lo(t146));
						let t148 = splat64((x12.as_mut_ptr() as *const u8) as usize as u64) + t147;
						let t149 = cat_w(lo(t148), hi(t148));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t137[0], t149[r], t135[r])));
					}
					x5_0 = lda_u32(t135, live);
					let t150 = t135 + splat64(4u64);
					x5_4 = lda_u32(t150, live);
					let t151 = t135 + splat64(8u64);
					x5_8 = lda_u32(t151, live);
					let t152 = t135 + splat64(12u64);
					x5_12 = lda_u32(t152, live);
					let t153 = t135 + splat64(16u64);
					x5_16 = lda_u32(t153, live);
					let t154 = t135 + splat64(20u64);
					x5_20 = lda_u32(t154, live);
					let mut t155 = [[0u8; 32]; 16];
					let t156 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
					let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
					let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x5_8);
					let t159 = core::mem::transmute::<R<1>, [u32; 16]>(x5_12);
					let t160 = core::mem::transmute::<R<1>, [u32; 16]>(x5_16);
					let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x5_20);
					let t162 = core::mem::transmute::<R<1>, [u32; 16]>(x5_24);
					let t163 = core::mem::transmute::<R<1>, [u32; 16]>(x5_25);
					let t164 = core::mem::transmute::<R<1>, [u32; 16]>(x5_28);
					for j in 0..16 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t162[j] != 0); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t163[j] != 0); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t164[j]); }
					let t165 = core::mem::transmute::<R<1>, [u32; 16]>(live);
					for j in 0..16 { if t165[j] != 0 { res[j] = (((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `by_pos`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e465fa279c09936(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vaddq_u32(t0[0], x1[0])]);
	let t2 = iota(x2.wrapping_add(a0));
	res = i253e0dd0264d720e(l, lid0, live, x0, t1, t2);
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e4e09772ec9ec45(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i57debe07090db760(l, lid0, live, arg0, x2);
	res = iedeb8262966b3b5c(l, lid0, live, t0);
	return res;
}

/// `fx_checked_here`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e503677a2c387a7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(5u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], t3[0])]);
	let t6 = splat(480u32);
	let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
	let t8 = ix_on(live, t7);
	x2 = ld_u32(a0 as *const u8, t8, 1);
	let mut t9: bool = a1 == 4u32;
	if t9 {
		t9 = a2 == 1u32;
	}
	if t9 {
		let t10 = splat(1u32);
		let t11: R<1> = R([vceqq_u32(x2[0], t10[0])]);
		let t12: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t12[0], t4[0])]);
		let t14: R<1> = R([vmulq_u32(t4[0], t13[0])]);
		let t15: R<1> = R([vaddq_u32(t6[0], t14[0])]);
		let t16 = ix_on(live, t15);
		let t17 = ld_u32(a0 as *const u8, t16, 1);
		let t18 = splat(a3);
		let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		res = R([vandq_u32(t11[0], t19[0])]);
		return res;
	}
	if ((a1) == (4u32)) {
		let t20 = splat(3u32);
		res = R([vceqq_u32(x2[0], t20[0])]);
		return res;
	}
	if ((a1) == (5u32)) {
		res = R([vceqq_u32(x2[0], t0[0])]);
		return res;
	}
	let t21 = Z1;
	res = R([vceqq_u32(x2[0], t21[0])]);
	return res;
}

/// `st_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7f85ed6c92bde8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t6 = splat(255u32);
	res = R([vandq_u32(t5[0], t6[0])]);
	return res;
}

/// `probe_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e991017319cafd6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32, x3: R<2>) -> [[u8; 208]; 16] {
	let mut x4 = [[0u8; 208]; 16];
	let mut live = k;
	let mut res: [[u8; 208]; 16] = [[0u8; 208]; 16];
	if !any(&live) { return res; }
	let t0 = i808dbb2f1da53745(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = splat64(x2 as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea0ba58beddf592(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i802454d4e888592b(l, lid0, live, x0);
	let t1 = i4fc4a558b1a67e64(l, lid0, live, x0, 0u32);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `sk_end_few`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea6c23c99a3b0f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & (!4096i64.wrapping_sub(1i64));
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = i0811a12302195364(l, lid0, live, x1);
	x6 = i0811a12302195364(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let mut t0: bool = x5;
		if t0 {
			t0 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() >= x3;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) < 4096i64;
		}
		x5 = t1;
		let mut t2: bool = x6;
		if t2 {
			let t3: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			t2 = i0811a12302195364(l, lid0, live, t3);
		}
		x6 = t2;
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	if x5 {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			(x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
			let t5 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		(x0.wrapping_add(24usize) as *mut i64).write_unaligned(x3);
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
		(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t6: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t6 = 1u32;
			} else {
				t6 = 0u32;
			}
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t6 as u64));
			(x0.wrapping_add(2384usize).wrapping_add((((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) as u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64)));
			let t7 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t8 = i6872a027d986fbe8(l, lid0, live, x0, x1, x2);
		(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
		(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
	} else {
		if x6 {
			i81cd153d6211179d(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t9: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t10: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i35b2ba8b658743f1(l, lid0, live, x0, t9, t10);
				let t11 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t12 = id4f92de0a7d7b1fd(l, lid0, live, x0, x1, x2);
		} else {
			i799eab891560be4c(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t13: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t14: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i5762d2261d77eb42(l, lid0, live, x0, t13, t14);
				let t15 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			i5762d2261d77eb42(l, lid0, live, x0, x1, x2);
			id69a61805849c379(l, lid0, live, x0);
		}
	}
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eaf8151f7556cfb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i65bfa0175d23efec(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `side_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ecaf2ebb6448d25(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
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

/// `ch_negates_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ed3710db664f1da(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = i60a2dbc96efbf7d7(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x6 = x5.wrapping_add(48u32);
	x7 = 0u32;
	x8 = (x0.wrapping_add((x5.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x7 < x8) { break; }
		x9 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t1: bool = (x10.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
		if t1 {
			t1 = (x10 & 255u32) == 255u32;
		}
		let mut t2: bool = t1;
		if t2 {
			let mut t3: bool = x9 == x4;
			if !t3 {
				t3 = i0addb789063fc5d4(l, lid0, live, x0, x1, x2, x9, x4);
			}
			t2 = t3;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		x6 = x6.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x6.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `change_rows_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ed785b49774c94f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wn_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4efa26a845fecaf2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool, x5: i64, x6: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x7 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 0u32);
	x8 = 0u32;
	loop {
		if !(x8 < x7) { break; }
		let t0: i64;
		if ((x8) < (x3)) {
			t0 = (x1.wrapping_add((x2.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const i64).read_unaligned();
		} else {
			t0 = 0i64;
		}
		(x6.wrapping_add((x8 as u64).wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t0);
		let t1 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	if x4 {
		(x6.wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x5);
	}
	let t2: u32;
	if x4 {
		t2 = 1u32;
	} else {
		t2 = 0u32;
	}
	res = x7.wrapping_add(t2);
	return res;
}

/// `runs_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f183bad7316eb74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	let t0: i64;
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		t0 = (x0.wrapping_add(x3.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *const i64).read_unaligned();
	} else {
		t0 = (x0.wrapping_add(x3.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned() as i64;
	}
	res = t0;
	return res;
}

/// `fx_runs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f45542bc6df6184(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 56);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 56);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i24e21c856eda1733(l, lid0, live, x0, t10);
	return res;
}

/// `wv_xemit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f478a473be8b1f3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 144);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 144);
		let t7: R<1> = R([vaddq_u32(x5[0], x6[0])]);
		let t8 = ix_on(t1, t2);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 144);
		let t10: R<1>;
		let t11 = bits(&t1);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = t16;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t10 = iad5df55d7c5124bd(l, lid0, t1, t9, x1);
		}
		let t17 = bits(&t1);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t4);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t25 = t17;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				i98747490a51aa722(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j] as i32, t23[j], t24[j]);
			}
		} else {
			i530c0a62a65041a1(l, lid0, t1, t4, t6, x4, t7, x3, t10, x2);
		}
	}
	let t26 = splat(1u32);
	res = R([vaddq_u32(x6[0], t26[0])]);
	return res;
}

/// `merge_digests_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f4d2301e1c101ba(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i20f84c9e63179739(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = i9f1df5d194b99a0f(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ib27b4457c0149f1e(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	ie7555d4ddd7d9c88(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `clif_rel_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fc4a558b1a67e64(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = ia453644f7f2680f4(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `sk_register`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fcc8480e509d425(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3: R<1> = R([vmulq_u32(x1[0], t2[0])]);
		let t4 = splat(x2);
		let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
		let t6 = splat(1u32);
		let t7: R<1> = R([vsubq_u32(t5[0], t6[0])]);
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z1;
		let t11 = words1(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z1;
		let t13: R<1> = R([vcgtq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t0[0], t13[0])]);
		{
			let t15 = splat((x2 as u8) as u32);
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_xemit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fe33aa207b2ca18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i32, x4: *const u8, x5: u32, x6: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x4) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ic5dbd219deeb38f0(l, lid0, live, a2, x1);
		i98747490a51aa722(l, lid0, live, a0, a1, x4, x5.wrapping_add(x6), x3, t0, x2);
	}
	res = x6.wrapping_add(1u32);
	return res;
}

/// `text_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fe3cb890fe2c230(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = ibe52f8ac600b8d44(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3: R<1> = R([vcneq_u32(t2[0], t0[0])]);
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let t7: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t1[0], t7[0], x4[0])]);
	}
	res = x4;
	return res;
}


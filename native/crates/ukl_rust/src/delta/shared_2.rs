//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_semi_count_items_inner`.
pub(super) unsafe fn i08520b3fdd6f31d5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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

/// `wv_hole`.
pub(super) unsafe fn i086009866102a0b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x4: u32 = 0;
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x2 = i1b770397930c0f71(l, lid0, live, x0);
	let t0 = Z2;
	x3 = i3440cf059c1b5924(l, lid0, live, x0, x1, t0);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = 4294967295u32;
		} else {
			t4 = 0u32;
		}
		let t5 = splat(4u32.wrapping_mul(x4));
		let t6 = x3 + t5;
		let t7: R<2> = lo(t6);
		let t8 = x0 + cat_w(t7, Z2);
		let t9 = splat(t4);
		sta_u32(t8, t1, t9);
		let t10 = t1 & live;
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `wv_scans`.
pub(super) unsafe fn i086fb20c1506afcf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x2, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	x2 = ld_u32(x0 as *const u8, t0, 1);
	let t1 = splat(1u32);
	let t2 = cne_r(x2, t1);
	let t3 = splat(2u32);
	let t4 = cne_r(x2, t3);
	let t5 = t2 & t4;
	let t6 = live & !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i64766a7a4af7cd88(l, lid0, t6, t14, x1);
		}
		let t15 = splat(255u32);
		let t16 = cne_r(t8, t15);
		t7 = bsl_r(t6, t16, t7);
	}
	let t17 = live & !t7;
	let mut t18: R<2> = t7;
	if any(&t17) {
		let t19: R<2>;
		let t20 = bits(&t17);
		if t20.count_ones() <= 2 {
			let t21 = words2(x1);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x0, t21[j]);
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			t19 = i781c451ddbdf025e(l, lid0, t17, t25, x1);
		}
		let t26 = ceq_r(t19, t3);
		t18 = bsl_r(t17, t26, t18);
	}
	let t27 = live & t18;
	{
		let t28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t27, t28, res);
		live = live & !t27;
	}
	if any(&live) {
		x3 = 0u32;
		let t29: R<2>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = words2(x1);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x0, t31[j]);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x0 as usize as u64);
			t29 = icbe997ebadc373c4(l, lid0, live, t35, x1);
		}
		x4 = t29;
		let mut t36 = live;
		loop {
			let t37 = splat(x3);
			let t38 = clt_r(t37, x4);
			t36 = t36 & t38;
			if !any(&t36) { break; }
			let t39: R<2>;
			let t40 = bits(&t36);
			if t40.count_ones() <= 2 {
				let t41 = words2(x1);
				let mut t42 = [0u32; 8];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = i810d499c41928af9(l, lid0, splat(u32::MAX), t41[j], x3);
					t42[j] = t44;
				}
				t39 = regs2(t42);
			} else {
				let t45 = splat(x3);
				t39 = ia1359a0fdae0f49b(l, lid0, t36, x1, t45);
			}
			let t46 = ix_on(t36, t39);
			x5 = ld_u32(x0 as *const u8, t46, 1);
			let t47 = ceq_r(x5, t3);
			let t48 = splat(4u32);
			let t49 = ceq_r(x5, t48);
			let t50 = t47 | t49;
			let t51 = splat(5u32);
			let t52 = ceq_r(x5, t51);
			let t53 = t50 | t52;
			let t54 = t36 & t53;
			{
				let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t54, t55, res);
				live = live & !t54;
			}
			let t56 = t36 & live;
			let t57 = x3;
			x3 = x3.wrapping_add(1u32);
			t36 = t36 & live;
		}
		if any(&live) {
			let t58 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t58, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_varint`.
pub(super) unsafe fn i08719beb2fe0c168(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if x2 < 64u32 { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x3 = i1553032534d0b7f9(l, lid0, t1, x0b, x0i);
		let t3 = splat(127u32);
		let t4 = x3 & t3;
		let t5: R<2> = lo(t4);
		let t6 = shl64(cat_w(t5, Z2), (x2 as u64) as u32);
		x1 = x1 | t6;
		let t7 = splat(128u32);
		let t8 = x3 & t7;
		let t9 = Z2;
		let t10 = ceq_r(t8, t9);
		let t11 = t1 & t10;
		{
			res = bsl_w(t11, x1, res);
			live = live & !t11;
		}
		let t12 = t1 & live;
		x2 = x2.wrapping_add(7u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t13 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t14 = iota(x0i);
		let t15 = words2(t14);
		stj_u8(live, t13, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t15[j] as usize * 24));
		res = bsl_w(live, t0, res);
		live = live & !live;
	}
	res
}

/// `enc_b`.
pub(super) unsafe fn i0881f5d584297174(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = x3 & t4;
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t9, 32);
		let t11 = t10 + x2;
		let t12 = i8eb8ac1a0e4737b7(l, lid0, t7, x0b, x0i, t11, t3);
		t6 = bsl_w(t7, t12, t6);
	}
	{
		let t13 = splat64(0i64 as u64);
		t6 = bsl_w(t8, t13, t6);
	}
	res = t6;
	return res;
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

/// `consolidate_enckeys_inner`.
pub(super) unsafe fn i093592d198c3e47d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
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
		let t11 = i57a1c2a52ee79454(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i67fb54258533faf9(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i5b2ca7b4eb107ddd(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `ukl_tg_sum`.
pub(super) unsafe fn i095ce40603a4dd25(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i67b9bdc4ea8e86ce(l, lid0, live, x0);
		return res;
	}
	x7 = i67b9bdc4ea8e86ce(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t8 = words2(x8);
				t8[j] = x8_j as u32;
				x8 = regs2(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = t4 & t11;
		if !any(&t4) { break; }
		let mut t12: R<2>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z2;
			let t17 = words2(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = x8 + t12;
		x8 = bsl_r(t4, t18, x8);
		let t19 = t4 & live;
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i67b9bdc4ea8e86ce(l, lid0, live, x8);
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `wave_gate_gate_inner`.
pub(super) unsafe fn i096503ebf4769a94(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: bool = false;
	let mut x16: bool = false;
	let mut x17: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23, mut x24] = [Z2; 5];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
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
		let mut t11 = live;
		let mut t12 = Z2;
		loop {
			let mut t13 = Z2;
			x11 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
			x12 = (arg2 as *const u32).read_unaligned();
			let mut t14: bool = x12 == 4u32;
			if !t14 {
				t14 = x12 == 3u32;
			}
			if t14 {
				let t15: R<4>;
				let t16 = bits(&t11);
				if t16.count_ones() <= 2 {
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t20: u64 = t19 as usize as u64;
						t17[j] = t20 as u32;
						t17[8 + j] = (t20 >> 32) as u32;
					}
					t15 = regs4(t17);
				} else {
					let t21 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t15 = splat64(t21 as usize as u64);
				}
				let t22: R<2>;
				let t23 = bits(&t11);
				if t23.count_ones() <= 2 {
					let t24 = words4(t15);
					let mut t25 = [0u32; 8];
					let mut t26 = t23;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = id97af64fc56f8a79(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
						t25[j] = t27;
					}
					t22 = regs2(t25);
				} else {
					t22 = i4ced0396fb2023ef(l, lid0, t11, t15);
				}
				let t28 = splat(4u32);
				let t29 = t28 * t22;
				let t30 = splat(384u32);
				let t31 = t30 + t29;
				let t32 = cat_w(lo(t31), Z2);
				let t33 = ic39b5577d2f0ba3d(l, lid0, t11, arg5, 10u32, t32);
				if !(t33) {
					t12 = t12 | t11;
				}
				let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t34) {
					let t35: R<4>;
					let t36 = bits(&t11);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 16];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[8 + j] = (t40 >> 32) as u32;
						}
						t35 = regs4(t37);
					} else {
						let t41 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					let t42 = t35 + splat64(320u64);
					let t43 = Z2;
					sta_u32(t42, t11, t43);
					if ((x12) == (3u32)) {
						t12 = t12 | t11;
					}
				}
			}
			let t44: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
			if any(&t44) {
				let t45: R<4>;
				let t46 = bits(&t11);
				if t46.count_ones() <= 2 {
					let mut t47 = [0u32; 16];
					let mut t48 = t46;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t50: u64 = t49 as usize as u64;
						t47[j] = t50 as u32;
						t47[8 + j] = (t50 >> 32) as u32;
					}
					t45 = regs4(t47);
				} else {
					let t51 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t45 = splat64(t51 as usize as u64);
				}
				x13 = t45;
				let t52 = addrs_w(x13, t11);
				let t53: R<4>;
				let t54 = bits(&t11);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = regs4(t55);
				} else {
					let t59 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t53 = splat64(t59 as usize as u64);
				}
				x14 = t53;
				let t60 = addrs_w(x14, t11);
				let t61 = x14 + splat64(352u64);
				let t62: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
				let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
				let t64 = Z2;
				let t65 = ceq_r(t63, t64);
				let t66 = t11 & !t65;
				let mut t67: R<2> = t65;
				if any(&t66) {
					let t68 = x14 + splat64(356u64);
					let t69: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
					let t70 = ldj_u32(|j| (t69[j] as *const u8) as *const u8);
					let t71 = cne_r(t70, t64);
					t67 = bsl_r(t66, t71, t67);
				}
				let t72 = t67 & t11;
				if any(&t72) {
					t12 = t12 | t11;
				}
				let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t73) {
					let t74 = x14 + splat64(324u64);
					let t75: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(324u64 as u64 as usize));
					let t76 = ldj_u32(|j| (t75[j] as *const u8) as *const u8);
					let t77 = cne_r(t76, t64);
					let t78 = t77 & t11;
					if any(&t78) {
						let t79 = x14 + splat64(356u64);
						let t80: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
						let t81 = splat(1u32);
						sta_u32(t79, t11, t81);
						t12 = t12 | t11;
					}
					let t82: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
					if any(&t82) {
						x15 = 0i32 != 0;
						x16 = 0i32 != 0;
						x17 = 0u32;
						't83: loop {
							if !(x17 < 8u32) { break; }
							't84: {
								let t85: R<2>;
								let t86 = bits(&t11);
								if t86.count_ones() <= 2 {
									let t87 = words4(x13);
									let mut t88 = [0u32; 8];
									let mut t89 = t86;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, x11.wrapping_mul(8u32).wrapping_add(x17));
										t88[j] = if t90 { u32::MAX } else { 0 };
									}
									t85 = regs2(t88);
								} else {
									let t91 = splat(x11.wrapping_mul(8u32).wrapping_add(x17));
									t85 = i8012ae76150c141c(l, lid0, t11, x13, t91);
								}
								let t92 = !t85;
								let t93 = t92 & t11;
								if any(&t93) {
									break 't84;
								}
								let t94: R<4>;
								let t95 = bits(&t11);
								if t95.count_ones() <= 2 {
									let mut t96 = [0u32; 16];
									let mut t97 = t95;
									while t97 != 0 {
										let j = t97.trailing_zeros() as usize;
										t97 &= t97 - 1;
										let t98: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
										let t99 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t98);
										let t100: u64 = t99 as usize as u64;
										t96[j] = t100 as u32;
										t96[8 + j] = (t100 >> 32) as u32;
									}
									t94 = regs4(t96);
								} else {
									let t101: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
									let t102 = if760e5411abc21d8(l, lid0, t11, arg0, t101);
									t94 = splat64(t102 as usize as u64);
								}
								x18 = t94;
								let t103 = addrs_w(x18, t11);
								let t104: R<2>;
								let t105 = bits(&t11);
								if t105.count_ones() <= 2 {
									let t106 = words4(x18);
									let mut t107 = [0u32; 8];
									let mut t108 = t105;
									while t108 != 0 {
										let j = t108.trailing_zeros() as usize;
										t108 &= t108 - 1;
										let t109 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
										t107[j] = if t109 { u32::MAX } else { 0 };
									}
									t104 = regs2(t107);
								} else {
									t104 = idf1bf0d3e4699a50(l, lid0, t11, x18);
								}
								x19 = t104;
								let mut t110 = Z2;
								let t111 = t11 & x19;
								let t112 = t11 & !x19;
								if any(&t111) {
									let t113: R<2>;
									let t114 = bits(&t111);
									if t114.count_ones() <= 2 {
										let t115 = words4(x18);
										let mut t116 = [0u32; 8];
										let mut t117 = t114;
										while t117 != 0 {
											let j = t117.trailing_zeros() as usize;
											t117 &= t117 - 1;
											let t118 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
											t116[j] = t118;
										}
										t113 = regs2(t116);
									} else {
										t113 = ibac6f3f262721009(l, lid0, t111, x18);
									}
									t110 = bsl_r(t111, t113, t110);
								}
								{
									t110 = bsl_r(t112, t64, t110);
								}
								x20 = t110;
								let mut t119 = Z2;
								let t120 = t11 & x19;
								let t121 = t11 & !x19;
								{
									let t122 = x18 + splat64(340u64);
									let t123: [usize; 8] = core::array::from_fn(|j| t103[j].wrapping_add(340u64 as u64 as usize));
									let t124 = ldj_u32(|j| (t123[j] as *const u8) as *const u8);
									t119 = bsl_r(t120, t124, t119);
								}
								{
									t119 = bsl_r(t121, t64, t119);
								}
								x21 = t119;
								x22 = 384u32.wrapping_add(8u32.wrapping_mul(x17));
								let t125 = x14 + splat64(x22.wrapping_add(4u32) as u64);
								let t126: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
								x23 = ldj_u32(|j| (t126[j] as *const u8) as *const u8);
								let t127 = cgt_r(x21, t64);
								let t128 = t127 & t11;
								if any(&t128) {
									x16 = 1i32 != 0;
								}
								let t129 = cgt_r(x20, x23);
								let t130 = t129 & t11;
								if any(&t130) {
									x15 = 1i32 != 0;
								}
								if ((x12) == (2u32)) {
									let t131 = x14 + splat64(x22 as u64);
									let t132: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22 as u64) as u64 as usize));
									sta_u32(t131, t11, x23);
									let t133 = x14 + splat64(x22.wrapping_add(4u32) as u64);
									let t134: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
									sta_u32(t133, t11, x20);
								}
							}
							let t135 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						if ((x12) == (2u32)) {
							t12 = t12 | t11;
						}
						let t136: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
						if any(&t136) {
							if x16 {
								let t137 = x14 + splat64(356u64);
								let t138: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
								let t139 = splat(2u32);
								sta_u32(t137, t11, t139);
								t12 = t12 | t11;
							}
							let t140: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
							if any(&t140) {
								let t141 = x14 + splat64(364u64);
								let t142: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
								let t143 = ldj_u32(|j| (t142[j] as *const u8) as *const u8);
								let t144 = splat(1u32);
								let t145 = ceq_r(t143, t144);
								let t146 = t145 & t11;
								if any(&t146) {
									let t147 = x14 + splat64(372u64);
									let t148: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									x24 = ldj_u32(|j| (t148[j] as *const u8) as *const u8);
									let t149 = x14 + splat64(372u64);
									let t150: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									sta_u32(t149, t11, t64);
									let t151 = cne_r(x24, t64);
									let t152 = t151 & t11;
									if any(&t152) {
										let t153 = splat(4294967295u32);
										let t154 = t153 - x24;
										let t155 = x14 + splat64(368u64);
										let t156: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(368u64 as u64 as usize));
										sta_u32(t155, t11, t154);
									} else {
										let t157 = x14 + splat64(364u64);
										let t158: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
										let t159 = splat(2u32);
										sta_u32(t157, t11, t159);
									}
								} else {
									let t160 = x14 + splat64(364u64);
									let t161: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
									sta_u32(t160, t11, t64);
									if !(x15) {
										let t162 = x14 + splat64(356u64);
										let t163: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t162, t11, t144);
										t12 = t12 | t11;
									}
								}
								let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
								if any(&t164) {
									let t165 = x14 + splat64(352u64);
									let t166: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
									let t167 = ldj_u32(|j| (t166[j] as *const u8) as *const u8);
									let t168 = splat(1024u32);
									let t169 = cge_r(t167, t168);
									let t170 = t169 & t11;
									if any(&t170) {
										let t171 = x14 + splat64(356u64);
										let t172: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t171, t11, t144);
										i2329d7a816eb4e40(l, lid0, t11, x14, arg5, 6u32);
										t12 = t12 | t11;
									}
									let t173: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
									if any(&t173) {
										let t174 = x14 + splat64(352u64);
										let t175: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										let t176 = ldj_u32(|j| (t175[j] as *const u8) as *const u8);
										let t177 = t176 + t144;
										let t178 = x14 + splat64(352u64);
										let t179: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										sta_u32(t178, t11, t177);
									}
								}
							}
						}
					}
				}
			}
			t11 = t11 & !t12;
			if any(&t11) {
				let t180 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t11 = t11 & t180;
			}
			if !any(&t11) { break; }
		}
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = 320u32.wrapping_add(4u32.wrapping_mul((arg2.wrapping_add(8usize) as *const u32).read_unaligned()));
		if (((x26).wrapping_add(4u32)) <= ((arg5.wrapping_add((11u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			let mut t181: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t181 {
				t181 = (x25.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
			}
			let t182: u32;
			if t181 {
				t182 = 1u32;
			} else {
				t182 = 0u32;
			}
			let t183 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t183.wrapping_add((x26 as u64) as usize) as *mut u32).write_unaligned(t182);
		}
	}
}

/// `ch_recursive`.
#[inline]
pub(super) unsafe fn i096d57dcd8e05760(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x4 = ia771a51d9d1d86ea(l, lid0, live, x0, x2, x3);
	res = iafa195ded4dd3959(l, lid0, live, x0, x1, x2, x4, x4);
	return res;
}

/// `wv_row_hash`.
pub(super) unsafe fn i0995e700c79ea242(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2654435769u32);
	x10 = t0 ^ x9;
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<2>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = words2(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = regs2(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = icbe997ebadc373c4(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10 = clt_r(t9, t2);
		t1 = t1 & t10;
		if !any(&t1) { break; }
		x12 = i6c47b3a1e2772825(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<2> = lo(x12);
		let t12 = x10 ^ t11;
		let t13 = splat(2246822519u32);
		let t14 = t12 * t13;
		x10 = bsl_r(t1, t14, x10);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<2> = lo(t15);
		let t17 = x10 ^ t16;
		let t18 = splat(3266489917u32);
		let t19 = t17 * t18;
		x10 = bsl_r(t1, t19, x10);
		let t20 = t1 & live;
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x10 ^ t22;
	return res;
}

/// `rr_entry`.
pub(super) unsafe fn i0a0b04b9abf0f60c(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 34], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i852ffd34a2747af9(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<4>; 29])), x1);
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(336u32);
	let t5 = t4 + t3;
	let t6: R<2> = lo(t5);
	let t7 = (*x0)[3] + cat_w(t6, Z2);
	res = lda_u32(t7, live);
	return res;
}

/// `src_place`.
pub(super) unsafe fn i0a1d0ab473e42538(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let t1 = iota(x5);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	x7 = t3 * x6;
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<2> = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	x8 = t5 * x4;
	let t6: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = t1 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = splat(4u32);
				let t33 = t32 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x1 + cat_w(t35, Z2);
				let t37 = lda_u32(t36, t29);
				let t38 = i548c77de3e1dded3(l, lid0, t29, x0b, x0i, t37, x9);
				let t39 = t29 & t38;
				{
					let t40 = splat(1u32);
					let t41 = x15 + t40;
					x13 = bsl_r(t39, t41, x13);
				}
				let t42 = t29 & !t38;
				{
					x14 = bsl_r(t42, x15, x14);
				}
			}
			let t43 = x13 - x12;
			let t44 = x10 + t43;
			x10 = bsl_r(t22, t44, x10);
		}
		let t45 = t17 & live;
		let t46 = x12 + x4;
		x12 = bsl_r(t45, t46, x12);
	}
	res = x10;
	return res;
}

/// `wave_head_settle_items_inner`.
pub(super) unsafe fn i0a210019d9fd2f19(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8e130cc70f0c6372(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8e130cc70f0c6372(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_insert_patterns`.
pub(super) unsafe fn i0a22a8f616ca2636(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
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
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(484usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(480usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(488usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	't0: loop {
		if !(x6 < x1) { break; }
		't1: {
			x7 = 2576u32.wrapping_add(16u32.wrapping_mul(x6));
			x8 = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned();
			x9 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			if (((x0.wrapping_add((((x7).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
				break 't1;
			}
			x10 = i1bd4b5372ff48a64(l, lid0, live, x0, x1, x4, x6);
			x11 = 0u32;
			't2: loop {
				if !(x11 < x9) { break; }
				't3: {
					x12 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x8.wrapping_add(x11))) as u64) as usize) as *const u32).read_unaligned();
					x13 = (x0.wrapping_add((x12.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
					x14 = x12.wrapping_add(48u32);
					let mut t4: bool = x10;
					if t4 {
						let t5 = i991df96d0f74333b(l, lid0, live, x0, x12);
						t4 = t5 == 3u32;
					}
					if t4 {
						break 't3;
					}
					i9d3cf762b0b59a8f(l, lid0, live, x0, x12);
					x15 = 0u32;
					't6: loop {
						if !(x15 < x13) { break; }
						x16 = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned();
						x17 = (x0.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
						x18 = (x0.wrapping_add((x14.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x19 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x20 = (x0.wrapping_add((x14.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						let mut t7: bool = x16 == 2u32;
						if t7 {
							t7 = (x19 & 33423360u32) != 0u32;
						}
						if t7 {
							x21 = (x0.wrapping_add((x14.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
							x22 = ib9586f6cc7133904(l, lid0, live, x0, x14);
							x23 = 0u32;
							't8: loop {
								if !(x23 < 8u32) { break; }
								if (((((x19).wrapping_shr(((17u32).wrapping_add(x23)) as u32)) & (1u32))) != (0u32)) {
									let t9 = ic0f7c4606b1d1be4(l, lid0, live, x0, x22, x21, 1u32);
									x24 = (x0.wrapping_add((x22.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
									let mut t10: bool = x24 != 0u32;
									if t10 {
										let t11: u32 = (x0.wrapping_add((x22.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | x24.wrapping_shl(16u32 as u32);
										t10 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, (x0.wrapping_add((x22.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned(), t11);
									}
									if t10 {
										let t12 = x5;
										x5 = x5.wrapping_add(1u32);
									}
								}
								if (((x19).wrapping_shr((((17u32).wrapping_add(x23)).wrapping_add(1u32)) as u32)) == (0u32)) {
									break 't8;
								}
								x22 = ib9586f6cc7133904(l, lid0, live, x0, x22);
								let t13 = x23;
								x23 = x23.wrapping_add(1u32);
							}
						}
						let mut t14: bool = x16 != 5u32;
						if t14 {
							t14 = x16 != 7u32;
						}
						let mut t15: bool = t14;
						if t15 {
							t15 = x16 != 9u32;
						}
						let mut t16: bool = t15;
						if t16 {
							t16 = (x19 & 255u32) == 255u32;
						}
						let mut t17: bool = t16;
						if t17 {
							t17 = x20 != 0u32;
						}
						let mut t18: bool = t17;
						if t18 {
							t18 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x17, x18 | x20.wrapping_shl(16u32 as u32));
						}
						if t18 {
							let t19 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x25 = 0u32;
						x26 = 0u32;
						loop {
							if !(x26 < x18) { break; }
							x27 = (x0.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x26)))) as u64) as usize) as *const u32).read_unaligned();
							let mut t20: bool = x27 == 1u32;
							if !t20 {
								t20 = x27 == 4u32;
							}
							let mut t21: bool = t20;
							if !t21 {
								t21 = x27 == 5u32;
							}
							if t21 {
								x25 = x25 | 1u32.wrapping_shl(x26 as u32);
							}
							let t22 = x26;
							x26 = x26.wrapping_add(1u32);
						}
						let mut t23: bool = x16 == 1u32;
						if t23 {
							t23 = (x19.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
						}
						let mut t24: bool = t23;
						if t24 {
							t24 = (x19 & 255u32) == 255u32;
						}
						let mut t25: bool = t24;
						if t25 {
							t25 = x25 != 0u32;
						}
						let mut t26: bool = t25;
						if t26 {
							t26 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x17, x18 | x25.wrapping_shl(16u32 as u32));
						}
						if t26 {
							let t27 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x14 = x14.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x18))));
						let t28 = x15;
						x15 = x15.wrapping_add(1u32);
					}
				}
				let t29 = x11;
				x11 = x11.wrapping_add(1u32);
			}
		}
		let t30 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `runs_first`.
#[inline]
pub(super) unsafe fn i0a4d444644e35857(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i72350347cc867eff(l, lid0, live, x0);
	let t1 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	let t2 = icb00ca30815f117c(l, lid0, live, t0.wrapping_add((t1 as u64).wrapping_mul(4u64) as usize));
	res = t2 == x1.wrapping_add(1u32);
	return res;
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn i0a4e63736ece0b4f(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 ^ x1;
	x0 = t0 * splat64(11400714819323198485u64);
	let t1 = shr64(x0, 29u64 as u32);
	res = x0 ^ t1;
	return res;
}

/// `sk_group_add_own_rows`.
pub(super) unsafe fn i0a9494967eef8b11(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = iec15ca239631ed5d(l, lid0, live, x1, x5, x2);
		i7f8378865352840d(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `consolidate_xpasses_inner`.
pub(super) unsafe fn i0acc369b9405f5ca(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15 = Z2;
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
		let t11 = i57a1c2a52ee79454(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = ib3fd310d2b406559(l, lid0, live, t21, 24u32, t22);
		let t23 = clt_r(t0, x15);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = i4b04de308366e025(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<2>;
			let t35 = bits(&t24);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = words4(t27);
				let t42 = words4(t29);
				let t43 = words2(t31);
				let t44 = words2(t33);
				let t45 = words2(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					i61293251d7a0c423(l, lid0, t47, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i19ab2297ca75ab39(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48 = live & !t23;
		if any(&t48) {
			let t49 = i4367f4c19bc20b8b(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = if794bd387916a327(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = if71359aadf1d9fd1(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = if71359aadf1d9fd1(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65 = t61 + t64;
			let t66: R<2>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = regs2(t68);
			} else {
				t66 = i85c279888c4e1613(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72 = t65 * t66;
			let t73 = t0 - x15;
			i832fdd1f772c19af(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `order_fences_items_n`.
pub(super) unsafe fn i0ade1cf382c99876(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_112: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_112 = (t0.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_112;
	}
	res = t1;
	return res;
}

/// `ch_head`.
#[inline]
pub(super) unsafe fn i0ae0b7a31a7cd734(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (18446744073709551615u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x0 as u32;
	}
	res = t0;
	return res;
}

/// `delta_sort_again`.
pub(super) unsafe fn i0ae9de9c8bf4cb17(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(16u32.wrapping_mul(x3));
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() ^ 1u32);
	res = 16u32.wrapping_mul(x3) < x2;
	return res;
}

/// `rr_child`.
pub(super) unsafe fn i0b010f8b7f2bb112(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i8c3dee87bf7742df(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words2(x3);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i7da9cde435c5ddae(l, lid0, splat(u32::MAX), x0, t5[j]);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat64(x0 as usize as u64);
			t3 = ifba2ebb051417312(l, lid0, t0, t9, x3);
		}
		let t10 = splat(x2);
		let t11 = ceq_r(t3, t10);
		let t12 = t0 & t11;
		{
			res = bsl_r(t12, x3, res);
			live = live & !t12;
		}
		let t13 = t0 & live;
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words2(x3);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), x0, x1, t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t14 = regs2(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			let t21 = splat(x1);
			t14 = i2ee9ccd76df894b7(l, lid0, t13, t20, t21, x3);
		}
		x3 = t14;
		t0 = t0 & live;
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `member_kill`.
pub(super) unsafe fn i0b241a2aa2e75059(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = [[0u8; 200]; 8];
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t2[r])));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t4, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9: R<2>;
		let t10 = bits(&t4);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			t9 = ied1a1717c6a5b3c8(l, lid0, t4, t8);
		}
		let t15 = t9 + x2;
		let t16: R<4>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = words4(t6);
			let t19 = words2(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t22[2]);
			}
			t16 = regs4(t20);
		} else {
			let t23 = splat(1u32);
			t16 = iafb2cfadabd7f763(l, lid0, t4, t6, t15, t23);
		}
		let t24: R<2> = lo(t16);
		res = bsl_r(t4, t24, res);
		live = live & !t4;
	}
	if any(&live) {
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x1b as *const u8, t25, 80);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words4(t26);
			let t30 = words2(x2);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i0a4d444644e35857(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = if t33 { u32::MAX } else { 0 };
			}
			t27 = regs2(t31);
		} else {
			t27 = ic2cfa652d24348c0(l, lid0, live, t26, x2);
		}
		let t34 = !t27;
		let t35 = live & !t34;
		let mut t36: R<2> = t34;
		if any(&t35) {
			let t37 = ix_on(t35, t0);
			let t38 = ld_u64(x1b as *const u8, t37, 80);
			let t39: R<2>;
			let t40 = bits(&t35);
			if t40.count_ones() <= 2 {
				let t41 = words4(t38);
				let t42 = words2(x2);
				let mut t43 = [0u32; 8];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
					t43[j] = t45 as u32;
				}
				t39 = regs2(t43);
			} else {
				t39 = i3cb15ad2945a3dbc(l, lid0, t35, t38, x2);
			}
			let t46 = splat(0i32 as u32);
			let t47: R<2> = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(t39[r]), vreinterpretq_s32_u32(t46[r]))));
			t36 = bsl_r(t35, t47, t36);
		}
		let t48 = live & t36;
		{
			let t49 = splat(4294967295u32);
			res = bsl_r(t48, t49, res);
			live = live & !t48;
		}
		if any(&live) {
			let t50 = ix_on(live, t0);
			let t51 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t50, 80);
			let t52 = ix_on(live, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 80);
			let t54 = ix_on(live, t0);
			let t55 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t54, 80);
			let t56 = ic27bb40d7428c150(l, lid0, live, x0, t51, t53, x2, t55);
			let t57 = words2(live);
			for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
			x4 = i2a4fc91557d96312(l, lid0, live, x3.as_mut_ptr() as *const u8, 0u32);
			let mut t58 = live;
			loop {
				let t59 = splat(4294967295u32);
				let t60 = cne_r(x4, t59);
				t58 = t58 & t60;
				if !any(&t58) { break; }
				x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x6 = 0u32;
				let mut t61 = t58;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t62, 80);
					let t64 = splat(x6);
					let t65 = clt_r(t64, t63);
					let t66 = t65 & x5;
					t61 = t61 & t66;
					if !any(&t61) { break; }
					let t67 = splat(x6);
					let t68 = i12dd8b8c50acfd93(l, lid0, t61, (x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t67);
					let t69 = ix_on(t61, t0);
					let t70 = ld_u64(x1b as *const u8, t69, 80);
					let t71: R<4>;
					let t72 = bits(&t61);
					if t72.count_ones() <= 2 {
						let t73 = words4(t70);
						let t74 = words2(x2);
						let mut t75 = [0u32; 16];
						let mut t76 = t72;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x6);
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[8 + j] = (t78 >> 32) as u32;
						}
						t71 = regs4(t75);
					} else {
						let t79 = splat(x6);
						t71 = i1c5ec8f209decd30(l, lid0, t61, t70, x2, t79);
					}
					let t80 = eq64(t68, t71);
					x5 = bsl_r(t61, t80, x5);
					let t81 = t61 & live;
					let t82 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t83 = t58 & x5;
				{
					res = bsl_r(t83, x4, res);
					live = live & !t83;
				}
				let t84 = t58 & live;
				x4 = i2a4fc91557d96312(l, lid0, t84, x3.as_mut_ptr() as *const u8, 0u32);
				t58 = t58 & live;
			}
			if any(&live) {
				let t85 = splat(4294967295u32);
				res = bsl_r(live, t85, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `merge_pscan_inner`.
pub(super) unsafe fn i0b33c9df147100b9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = i7f6576c8cc8f6078(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	ic988f166beb94338(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	ie6dc338a1aad12d7(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `ukl_tg_exclusive_max`.
pub(super) unsafe fn i0b37bc2e7fa0b135(l: &Launch, lid0: u32, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), x7, x8);
		let t0 = cgt_r(x9, x7);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3 = cge_r(t1, t2);
		let t4 = t3 & t0;
		{
			x7 = bsl_r(t4, x9, x7);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z2;
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			x10 = bsl_r(t8, t6, x10);
		}
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(7u32);
		let t11 = ceq_r(t9, t10);
		let t12 = live & t11;
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x7)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (arg8.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17 = cgt_r(t16, x10);
	let mut t18 = Z2;
	let t19 = !t17;
	{
		let t20 = splat(x11);
		t18 = bsl_r(t17, t20, t18);
	}
	{
		t18 = bsl_r(t19, x10, t18);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 8];
	let t22 = words2(x15_0);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `member_kill`.
pub(super) unsafe fn i0b54d4e2083db2d7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3 = [[0u8; 200]; 8];
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = i155e2e3d3c310fd2(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2 = t1 + x2;
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = iafb2cfadabd7f763(l, lid0, live, t3, t2, t4);
		res = lo(t5);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = ic2cfa652d24348c0(l, lid0, live, t6, x2);
	let t8 = !t7;
	let t9 = live & !t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = regs2(t14);
		} else {
			t11 = i3cb15ad2945a3dbc(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<2> = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(t11[r]), vreinterpretq_s32_u32(t17[r]))));
		t10 = bsl_r(t9, t18, t10);
	}
	let t19 = live & t10;
	{
		let t20 = splat(4294967295u32);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = i2a6c0b66dd61ee36(l, lid0, live, x0, t21, t6, x2, t22);
		let t24 = words2(live);
		for j in 0..8 { if t24[j] != 0 { core::ptr::copy(((t23.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		x4 = ia1e5bde1aff41bb7(l, lid0, live, x3.as_mut_ptr() as *const u8, 0u32);
		let mut t25 = live;
		loop {
			let t26 = splat(4294967295u32);
			let t27 = cne_r(x4, t26);
			t25 = t25 & t27;
			if !any(&t25) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t28 = t25;
			loop {
				let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[r])));
				t28 = t28 & t29;
				if !any(&t28) { break; }
				let t30 = splat(x6);
				let t31 = id82f446fd66e91d4(l, lid0, t28, (x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t30);
				let t32: R<4>;
				let t33 = bits(&t28);
				if t33.count_ones() <= 2 {
					let t34 = words2(x2);
					let mut t35 = [0u32; 16];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a2, t34[j], x6);
						let t38: u64 = t37 as u64;
						t35[j] = t38 as u32;
						t35[8 + j] = (t38 >> 32) as u32;
					}
					t32 = regs4(t35);
				} else {
					let t39 = splat(x6);
					t32 = i1c5ec8f209decd30(l, lid0, t28, t6, x2, t39);
				}
				let t40 = eq64(t31, t32);
				x5 = bsl_r(t28, t40, x5);
				let t41 = t28 & live;
				let t42 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t43 = t25 & x5;
			{
				res = bsl_r(t43, x4, res);
				live = live & !t43;
			}
			let t44 = t25 & live;
			x4 = ia1e5bde1aff41bb7(l, lid0, t44, x3.as_mut_ptr() as *const u8, 0u32);
			t25 = t25 & live;
		}
		if any(&live) {
			let t45 = splat(4294967295u32);
			res = bsl_r(live, t45, res);
			live = live & !live;
		}
	}
	res
}

/// `shape_ix_key`.
pub(super) unsafe fn i0b6ba7e4077188ea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	x4 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = 0u32;
	loop {
		if !(x5 < x4) { break; }
		(x2.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x3.wrapping_add(8u32).wrapping_add(x5) as u64) as usize) as *const u8).read_unaligned() as u32);
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `merge_place_items_inner`.
pub(super) unsafe fn i0b8e81350868cbe1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = idf08c8b3e2370b07(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idf08c8b3e2370b07(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `probe_cmp`.
pub(super) unsafe fn i0bf7bf38402a93be(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>, x3: R<2>) -> R<2> {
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
		x5 = iafd14c18336caf38(l, lid0, t0, x1, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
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

/// `src_get`.
pub(super) unsafe fn i0c1fd9096edc2bc7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 48);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = i95a32f2c034f0aac(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 48);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 48);
			let t24 = i78e6e122052598cd(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = i28cd41d04e698da9(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `layer_of`.
pub(super) unsafe fn i0c25d7190dd22c24(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, x0, x1);
	let t0 = id5db5c6602de181a(l, lid0, live, x0);
	let t1 = splat64(t0 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = idd17666eae9f8eed(l, lid0, live, x2);
	if t4 {
		let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t6 = words2(t2);
		stj_u8(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t6[j] as usize * 80));
		let t7 = splat64(x2 as usize as u64);
		let t8 = words2(t2);
		stj_u64(live, t7, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = splat64(x2 as usize as u64);
		let t10 = words2(t2);
		stj_u64(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = splat64(x2 as usize as u64);
		let t12 = words2(t2);
		stj_u64(live, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t12[j] as usize * 80));
		let t13 = ia1d39e564367d042(l, lid0, live, x2);
		let t14 = splat(t13);
		let t15 = words2(t2);
		stj_u32(live, t14, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t15[j] as usize * 80));
		let t16 = ix_on(live, t2);
		let t17 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		let t18 = splat64(x0 as usize as u64);
		let t19 = i3d5d051c10ac71b9(l, lid0, live, t18, t17);
		let t20 = words2(t2);
		stj_u32(live, t19, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t20[j] as usize * 80));
		let t21 = ix_on(live, t2);
		let t22 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 80);
		let t23 = ib982d6185cf64269(l, lid0, live, x2);
		let t24 = splat(t23);
		let t25 = t22 + t24;
		let t26 = words2(t2);
		stj_u32(live, t25, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = splat((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		let t28 = words2(t2);
		stj_u32(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t28[j] as usize * 80));
		let t29 = splat((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		let t30 = words2(t2);
		stj_u32(live, t29, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t30[j] as usize * 80));
		let t31 = splat64(x2.wrapping_add(344usize).wrapping_add(48usize) as usize as u64);
		let t32 = words2(t2);
		stj_u64(live, t31, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t32[j] as usize * 80));
		let t33 = splat64(0u64);
		let t34 = words2(t2);
		stj_u64(live, t33, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t34[j] as usize * 80));
		let t35 = Z2;
		let t36 = words2(t2);
		stj_u32(live, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t37 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t38 = words2(t2);
	stj_u8(live, t37, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 80));
	let t39 = splat64(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t40 = words2(t2);
	stj_u64(live, t39, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t40[j] as usize * 80));
	let t41 = splat64(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t42 = words2(t2);
	stj_u64(live, t41, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t42[j] as usize * 80));
	let t43 = splat64(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t44 = words2(t2);
	stj_u64(live, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t44[j] as usize * 80));
	let t45 = ix_on(live, t2);
	let t46 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t45, 80);
	let t47 = ied1a1717c6a5b3c8(l, lid0, live, t46);
	let t48 = words2(t2);
	stj_u32(live, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t48[j] as usize * 80));
	let t49 = splat((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let t50 = words2(t2);
	stj_u32(live, t49, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t50[j] as usize * 80));
	let t51 = ix_on(live, t2);
	let t52 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t51, 80);
	let t53 = Z2;
	let t54 = cne_r(t52, t53);
	let t55 = live & t54;
	let mut t56: R<2> = t54;
	if any(&t55) {
		let t57 = splat(if (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64 { u32::MAX } else { 0 });
		t56 = bsl_r(t55, t57, t56);
	}
	let mut t58 = Z4;
	let t59 = live & t56;
	let t60 = live & !t56;
	{
		let t61 = splat64(x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize) as usize as u64);
		t58 = bsl_w(t59, t61, t58);
	}
	{
		let t62 = splat64(0u64);
		t58 = bsl_w(t60, t62, t58);
	}
	let t63 = words2(t2);
	stj_u64(live, t58, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t63[j] as usize * 80));
	let t64 = i6660b36bab760404(l, lid0, live, x2);
	let t65 = splat(t64);
	let t66 = words2(t2);
	stj_u32(live, t65, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t66[j] as usize * 80));
	let t67 = ix_on(live, t2);
	let t68 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t67, 80);
	let t69 = t68 + splat64(4u64);
	let t70 = lda_u32(t69, live);
	let t71 = splat(64u32);
	let t72 = t70 & t71;
	let t73 = cne_r(t72, t53);
	let mut t74 = Z2;
	let t75 = live & t73;
	let t76 = live & !t73;
	if any(&t75) {
		let t77 = ix_on(t75, t2);
		let t78 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t77, 80);
		let t79 = t78 + splat64(208u64);
		let t80 = lda_u32(t79, t75);
		t74 = bsl_r(t75, t80, t74);
	}
	{
		let t81 = splat(4294967295u32);
		t74 = bsl_r(t76, t81, t74);
	}
	let t82 = words2(t2);
	stj_u32(live, t74, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t82[j] as usize * 80));
	let t83 = splat((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	let t84 = words2(t2);
	stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t84[j] as usize * 80));
	let t85 = splat((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	let t86 = words2(t2);
	stj_u32(live, t85, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t86[j] as usize * 80));
	let t87 = splat64(x2.wrapping_add(432usize).wrapping_add(48usize) as usize as u64);
	let t88 = words2(t2);
	stj_u64(live, t87, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t88[j] as usize * 80));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `wv_px_chains`.
#[inline]
pub(super) unsafe fn i0c3917fae9733cd8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(528usize) as *const u32).read_unaligned());
	return res;
}

/// `wv_val`.
pub(super) unsafe fn i0c51d6f7f200e446(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if (((x0.wrapping_add(((x5) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
		t0 = iddd97c2c74956251(l, lid0, live, x0, x1, x2, x3, x4, (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t1 = i9c44fd97a340ad79(l, lid0, live, x0, x5);
		t0 = splat64(t1 as u64);
	}
	res = t0;
	return res;
}

/// `enc_choice`.
#[inline]
pub(super) unsafe fn i0c792eab0a3eda2b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = iedf2deec86078285(l, lid0, live, x0, x1);
	let t1 = ib4940f469f105292(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i3e465b6921b1ab87(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `probe_open_below`.
pub(super) unsafe fn i0c8756c0c13c6db5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x11: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z2; 15];
	let [mut x13, mut x16] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t7, 200);
		let t8 = Z2;
		x3 = t8;
		let mut t9 = live;
		loop {
			let t10 = clt_r(x3, x2);
			let t11 = t9 & t10;
			let mut t12: R<2> = t10;
			if any(&t11) {
				let t13 = iota(x1i);
				let t14 = ix_on(t11, t13);
				let t15 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t14, 80);
				let t16 = clt_r(x3, t15);
				t12 = bsl_r(t11, t16, t12);
			}
			let t17 = t9 & t12;
			let mut t18: R<2> = t12;
			if any(&t17) {
				let t19 = iota(x1i);
				let t20 = ix_on(t17, t19);
				let t21 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t20, 80);
				let t22: R<2> = lo(x3);
				let t23 = t21 + cat_w(t22, Z2);
				let t24 = lda_u8(t23, t17);
				let t25: R<2>;
				let t26 = bits(&t17);
				if t26.count_ones() <= 2 {
					let t27 = words2(x3);
					let mut t28 = [0u32; 8];
					let mut t29 = t26;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t27[j]);
						t28[j] = t30;
					}
					t25 = regs2(t28);
				} else {
					let t31: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
					let t32: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
					let t33 = cat_w(lo(t31), lo(t32));
					let t34 = splat64(x0b as usize as u64) + t33;
					let t35 = cat_w(lo(t34), hi(t34));
					t25 = icf0024cbfeca44f8(l, lid0, t17, t35, x3);
				}
				let t36 = ceq_r(t24, t25);
				t18 = bsl_r(t17, t36, t18);
			}
			t9 = t9 & t18;
			if !any(&t9) { break; }
			let t37 = x3;
			x3 = x3 - t9;
		}
		let t38 = ceq_r(x3, x2);
		let t39 = live & t38;
		let mut t40: R<2> = t38;
		if any(&t39) {
			let t41 = iota(x1i);
			let t42 = ix_on(t39, t41);
			let t43 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t42, 80);
			let t44 = clt_r(x2, t43);
			t40 = bsl_r(t39, t44, t40);
		}
		let t45 = live & t40;
		let mut t46: R<2> = t40;
		if any(&t45) {
			let t47 = iota(x1i);
			let t48 = ix_on(t45, t47);
			let t49 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t48, 80);
			let t50: R<2> = lo(x2);
			let t51 = t49 + cat_w(t50, Z2);
			let t52 = lda_u8(t51, t45);
			let t53 = ix_on(t45, t0);
			let t54 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t53, 200);
			let t55 = ceq_r(t52, t54);
			t46 = bsl_r(t45, t55, t46);
		}
		let t56 = live & t46;
		if any(&t56) {
			let t57 = iota(x1i);
			let t58 = ix_on(t56, t57);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
			let t59 = ix_on(t56, t57);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t59, 80);
			let mut t60 = t56;
			loop {
				let t61 = clt_r(x4, x5);
				t60 = t60 & t61;
				if !any(&t60) { break; }
				let t62 = x4 + x5;
				x6 = R(core::array::from_fn(|r| vshlq_u32(t62[r], vdupq_n_s32(-1))));
				let t63: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t64: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t65 = cat_w(lo(t63), lo(t64));
				let t66 = splat64(x0b as usize as u64) + t65;
				let t67 = cat_w(lo(t66), hi(t66));
				let t68 = ifc126db09d5a6d0f(l, lid0, t60, t67, x1b, x1i, x6, x2);
				let t69 = splat(0i32 as u32);
				let t70: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t68[r]), vreinterpretq_s32_u32(t69[r]))));
				let t71 = t60 & t70;
				{
					let t72 = splat(1u32);
					let t73 = x6 + t72;
					x4 = bsl_r(t71, t73, x4);
				}
				let t74 = t60 & !t70;
				{
					x5 = bsl_r(t74, x6, x5);
				}
			}
			x7 = x4;
			let t75 = ix_on(t56, t57);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t75, 80);
			let mut t76 = t56;
			loop {
				let t77 = clt_r(x4, x5);
				t76 = t76 & t77;
				if !any(&t76) { break; }
				let t78 = x4 + x5;
				x8 = R(core::array::from_fn(|r| vshlq_u32(t78[r], vdupq_n_s32(-1))));
				let t79: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t80: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t81 = cat_w(lo(t79), lo(t80));
				let t82 = splat64(x0b as usize as u64) + t81;
				let t83 = cat_w(lo(t82), hi(t82));
				let t84 = ifc126db09d5a6d0f(l, lid0, t76, t83, x1b, x1i, x8, x2);
				let t85 = splat(0i32 as u32);
				let t86: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t84[r]), vreinterpretq_s32_u32(t85[r]))));
				let t87 = t76 & t86;
				{
					let t88 = splat(1u32);
					let t89 = x8 + t88;
					x4 = bsl_r(t87, t89, x4);
				}
				let t90 = t76 & !t86;
				{
					x5 = bsl_r(t90, x8, x5);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t91 = t56;
			loop {
				let t92 = clt_r(x4, x5);
				t91 = t91 & t92;
				if !any(&t91) { break; }
				let t93 = x4 + x5;
				x10 = R(core::array::from_fn(|r| vshlq_u32(t93[r], vdupq_n_s32(-1))));
				let t94 = ix_on(t91, t0);
				let t95 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t94, 200);
				let t96 = i28cd41d04e698da9(l, lid0, t91, x1b, x1i, x10, t95);
				let t97 = ix_on(t91, t0);
				let t98 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t97, 200);
				let t99 = lt64s(t96, t98);
				let t100 = t91 & t99;
				{
					let t101 = splat(1u32);
					let t102 = x10 + t101;
					x4 = bsl_r(t100, t102, x4);
				}
				let t103 = t91 & !t99;
				{
					x5 = bsl_r(t103, x10, x5);
				}
			}
			let t104 = words2(t0);
			stj_u32(t56, t8, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t104[j] as usize * 200));
			let t105 = words2(t0);
			stj_u32(t56, x2, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t105[j] as usize * 200));
			let t106 = words2(t0);
			stj_u32(t56, x7, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t106[j] as usize * 200));
			let t107 = words2(t0);
			stj_u32(t56, x4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t107[j] as usize * 200));
			let t108 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t56, t108, res);
			live = live & !t56;
		}
		if any(&live) {
			x11 = 0u32;
			let t109: R<2>;
			let t110 = bits(&live);
			if t110.count_ones() <= 2 {
				let mut t111 = [0u32; 8];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t111[j] = t113;
				}
				t109 = regs2(t111);
			} else {
				t109 = if0d8b5b59f0be40f(l, lid0, live, x1b, x1i);
			}
			x12 = t109;
			let mut t114 = live;
			loop {
				let t115 = splat(x11);
				let t116 = clt_r(t115, x12);
				t114 = t114 & t116;
				if !any(&t114) { break; }
				let mut t117 = Z2;
				let t118: R<4>;
				let t119 = bits(&t114);
				if t119.count_ones() <= 2 {
					let mut t120 = [0u32; 16];
					let mut t121 = t119;
					while t121 != 0 {
						let j = t121.trailing_zeros() as usize;
						t121 &= t121 - 1;
						let t122 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x11);
						let t123: u64 = t122 as usize as u64;
						t120[j] = t123 as u32;
						t120[8 + j] = (t123 >> 32) as u32;
					}
					t118 = regs4(t120);
				} else {
					t118 = ia40b53429d39a233(l, lid0, t114, x1b, x1i, x11);
				}
				x13 = t118;
				let t124 = addrs_w(x13, t114);
				let t125 = x13 + splat64(4u64);
				let t126: [usize; 8] = core::array::from_fn(|j| t124[j].wrapping_add(4u64 as u64 as usize));
				let t127 = ldj_u32(|j| (t126[j] as *const u8) as *const u8);
				let t128 = splat(2u32);
				let t129 = ceq_r(t127, t128);
				let t130 = t114 & t129;
				let mut t131: R<2> = t129;
				if any(&t130) {
					let t132 = x13 + splat64(0u64);
					let t133: [usize; 8] = core::array::from_fn(|j| t124[j].wrapping_add(0u64 as u64 as usize));
					let t134 = ldj_u32(|j| (t133[j] as *const u8) as *const u8);
					let t135 = cgt_r(t134, x2);
					t131 = bsl_r(t130, t135, t131);
				}
				let t136 = t114 & t131;
				let mut t137: R<2> = t131;
				if any(&t136) {
					let t138: R<2>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = words4(x13);
						let t141 = words2(x2);
						let mut t142 = [0u32; 8];
						let mut t143 = t139;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t140[8 + j] as u64) << 32 | t140[j] as u64) as usize as *const u8, t141[j]);
							t142[j] = t144;
						}
						t138 = regs2(t142);
					} else {
						t138 = ifb0d6a70d95b3f3a(l, lid0, t136, x13, x2);
					}
					let t145 = ix_on(t136, t0);
					let t146 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t145, 200);
					let t147 = ceq_r(t138, t146);
					t137 = bsl_r(t136, t147, t137);
				}
				x14 = t137;
				x15 = 0u32;
				let mut t148 = t114;
				loop {
					let t149 = splat(x15);
					let t150 = clt_r(t149, x2);
					let t151 = t150 & x14;
					t148 = t148 & t151;
					if !any(&t148) { break; }
					let t152: R<2>;
					let t153 = bits(&t148);
					if t153.count_ones() <= 2 {
						let t154 = words4(x13);
						let mut t155 = [0u32; 8];
						let mut t156 = t153;
						while t156 != 0 {
							let j = t156.trailing_zeros() as usize;
							t156 &= t156 - 1;
							let t157 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t154[8 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, x15);
							t155[j] = t157;
						}
						t152 = regs2(t155);
					} else {
						let t158 = splat(x15);
						t152 = ifb0d6a70d95b3f3a(l, lid0, t148, x13, t158);
					}
					let t159: R<2>;
					let t160 = bits(&t148);
					if t160.count_ones() <= 2 {
						let mut t161 = [0u32; 8];
						let mut t162 = t160;
						while t162 != 0 {
							let j = t162.trailing_zeros() as usize;
							t162 &= t162 - 1;
							let t163 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
							t161[j] = t163;
						}
						t159 = regs2(t161);
					} else {
						let t164: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
						let t165: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64(x0b as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						let t169 = splat(x15);
						t159 = icf0024cbfeca44f8(l, lid0, t148, t168, t169);
					}
					let t170 = ceq_r(t152, t159);
					x14 = bsl_r(t148, t170, x14);
					let t171 = t148 & live;
					let t172 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t173 = !x14;
				let t174 = t114 & t173;
				if any(&t174) {
					t117 = t117 | t174;
				}
				let t175: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t114[r], live[r]), t117[r])));
				if any(&t175) {
					let t176 = splat(4u32);
					let t177 = words2(t0);
					stj_u32(t175, t176, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t177[j] as usize * 200));
					let t178 = cne_r(x2, t8);
					let t179 = t175 & t178;
					{
						let t180: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
						let t181: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						ie09c36ff4b818843(l, lid0, t179, t184, x13);
					}
					let t185 = t175 & !t178;
					if any(&t185) {
						let t186 = iota(x1i);
						let t187 = ix_on(t185, t186);
						x16 = ld_u64(x1b as *const u8, t187, 80);
						let t188 = addrs_w(x16, t185);
						let t189 = x13 - x16;
						let t190: u64 = 1i64 as u64;
						let t191 = splat(t190 as u32);
						let t192 = splat((t190 >> 32) as u32);
						let (mut t193xl, mut t193xh, mut t193yl, mut t193yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t193xl.as_mut_ptr().add(0), t189[0]); vst1q_u32(t193xh.as_mut_ptr().add(0), t189[2]); vst1q_u32(t193yl.as_mut_ptr().add(0), t191[0]); vst1q_u32(t193yh.as_mut_ptr().add(0), t192[0]);
						vst1q_u32(t193xl.as_mut_ptr().add(4), t189[1]); vst1q_u32(t193xh.as_mut_ptr().add(4), t189[3]); vst1q_u32(t193yl.as_mut_ptr().add(4), t191[1]); vst1q_u32(t193yh.as_mut_ptr().add(4), t192[1]);
						for j in 0..8 { let q = (((t193xh[j] as u64) << 32 | t193xl[j] as u64) as i64).checked_div(((t193yh[j] as u64) << 32 | t193yl[j] as u64) as i64).unwrap_or(0) as u64; t193xl[j] = q as u32; t193xh[j] = (q >> 32) as u32; }
						let t194: R<2> = R([vld1q_u32(t193xl.as_ptr().add(0)), vld1q_u32(t193xl.as_ptr().add(4))]);
						let t195: R<2> = R([vld1q_u32(t193xh.as_ptr().add(0)), vld1q_u32(t193xh.as_ptr().add(4))]);
						let t196 = cat_w(t194, t195);
						x17 = lo(t196);
						let t197 = splat(40u32);
						let t198 = x17 + t197;
						let t199: R<2>;
						let t200 = bits(&t185);
						if t200.count_ones() <= 2 {
							let t201 = words4(x16);
							let t202 = words2(t198);
							let mut t203 = [0u32; 8];
							let mut t204 = t200;
							while t204 != 0 {
								let j = t204.trailing_zeros() as usize;
								t204 &= t204 - 1;
								let t205 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t201[8 + j] as u64) << 32 | t201[j] as u64) as usize as *const u8, t202[j], 4u32);
								t203[j] = t205;
							}
							t199 = regs2(t203);
						} else {
							t199 = i1c43e472eaa43ec5(l, lid0, t185, x16, t198, 4u32);
						}
						let t206 = words2(t0);
						stj_u32(t185, t199, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t206[j] as usize * 200));
						let t207 = words2(t0);
						stj_u32(t185, t8, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t207[j] as usize * 200));
						let t208 = x17 + t197;
						let t209: R<2>;
						let t210 = bits(&t185);
						if t210.count_ones() <= 2 {
							let t211 = words4(x16);
							let t212 = words2(t208);
							let mut t213 = [0u32; 8];
							let mut t214 = t210;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = i73dce52077d13813(l, lid0, splat(u32::MAX), ((t211[8 + j] as u64) << 32 | t211[j] as u64) as usize as *const u8, t212[j]);
								t213[j] = t215;
							}
							t209 = regs2(t213);
						} else {
							t209 = ie9d32d32f2cbad6b(l, lid0, t185, x16, t208);
						}
						let t216 = words2(t0);
						stj_u32(t185, t209, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t216[j] as usize * 200));
					}
					let t217 = ix_on(t175, t0);
					x18 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t217, 200);
					let t218 = ix_on(t175, t0);
					x19 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t218, 200);
					let mut t219 = t175;
					loop {
						let t220 = clt_r(x18, x19);
						t219 = t219 & t220;
						if !any(&t219) { break; }
						let t221 = x18 + x19;
						x20 = R(core::array::from_fn(|r| vshlq_u32(t221[r], vdupq_n_s32(-1))));
						let t222: R<2>;
						let t223 = bits(&t219);
						if t223.count_ones() <= 2 {
							let t224 = words2(x20);
							let mut t225 = [0u32; 8];
							let mut t226 = t223;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t224[j]);
								t225[j] = t227;
							}
							t222 = regs2(t225);
						} else {
							let t228: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
							let t229: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
							let t230 = cat_w(lo(t228), lo(t229));
							let t231 = splat64(x0b as usize as u64) + t230;
							let t232 = cat_w(lo(t231), hi(t231));
							t222 = if3e458982472362b(l, lid0, t219, t232, x20);
						}
						let t233 = ix_on(t219, t0);
						let t234 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t233, 200);
						let t235 = i28cd41d04e698da9(l, lid0, t219, x1b, x1i, t222, t234);
						let t236 = ix_on(t219, t0);
						let t237 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t236, 200);
						let t238 = lt64s(t235, t237);
						let t239 = t219 & t238;
						{
							let t240 = splat(1u32);
							let t241 = x20 + t240;
							x18 = bsl_r(t239, t241, x18);
						}
						let t242 = t219 & !t238;
						{
							x19 = bsl_r(t242, x20, x19);
						}
					}
					let t243 = words2(t0);
					stj_u32(t175, x18, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t243[j] as usize * 200));
					let t244 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t175, t244, res);
					live = live & !t175;
				}
				let t245 = t114 & live;
				let t246 = x11;
				x11 = x11.wrapping_add(1u32);
				t114 = t114 & live;
			}
			if any(&live) {
				let t247 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t247, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `house_word`.
#[inline]
pub(super) unsafe fn i0c88de8a5efaa496(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(40u32.wrapping_mul(x1)).wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `i128_of`.
pub(super) unsafe fn i0caa3a6fe68377b0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let [mut x1_0, mut x1_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = x0;
	x1_8 = sar64(x0, 63i64 as u32);
	let mut t0 = [[0u8; 16]; 8];
	let t1 = words4(x1_0);
	let t2 = words4(x1_8);
	for j in 0..8 { (t0[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t1[8 + j] as u64) << 32 | t1[j] as u64); (t0[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_compare`.
pub(super) unsafe fn i0cb4574049686a9f(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if ((x0) == (0u32)) {
		res = x1 == x2;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1 != x2;
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 < x2;
		return res;
	}
	if ((x0) == (3u32)) {
		res = x1 <= x2;
		return res;
	}
	if ((x0) == (4u32)) {
		res = x1 > x2;
		return res;
	}
	res = x1 >= x2;
	return res;
}

/// `k0_start`.
pub(super) unsafe fn i0cd99ce751f6e9a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<2>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1 = ceq_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i70452d9e111f4238(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = i70452d9e111f4238(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(9u32);
		let t13 = t12 * x3;
		let t14 = splat(x4);
		let t15 = t13 + t14;
		let t16 = splat(4u32);
		let t17 = t16 * t15;
		let t18 = t6 + t17;
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = bsl_r(t4, t20, t2);
	}
	res = t2;
	return res;
}

/// `ch_fn_word`.
pub(super) unsafe fn i0cdd3a9a31abbbbb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = t0 * x1;
	let t2 = splat(1200u32);
	let t3 = t2 + t1;
	let t4 = splat(4u32);
	let t5 = t4 * x2;
	let t6 = t3 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	res = lda_u32(t8, live);
	return res;
}

/// `ukl_clz64`.
#[inline]
pub(super) unsafe fn i0cfeab65699c236e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[r + 2]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[r + 2]))));
	return res;
}

/// `house_probe_items_n`.
#[inline]
pub(super) unsafe fn i0cff7413b5063a74(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}


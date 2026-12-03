//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_segments_items_n`.
pub(super) unsafe fn i20c8aff179f6479c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
	res = x6_36;
	return res;
}

/// `layer_kills_n`.
pub(super) unsafe fn i20da1b892bfed53a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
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
		let t9 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t8, 80);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i75e0822080ef6781(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			t10 = iab637e69ae2fad5d(l, lid0, t6, t9);
		}
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 80);
		let t18: R<2>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = words4(t17);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			t18 = ied1a1717c6a5b3c8(l, lid0, t6, t17);
		}
		let t24 = t10 - t18;
		t4 = bsl_r(t6, t24, t4);
	}
	res = t4;
	return res;
}

/// `wave_semi_write_inner`.
pub(super) unsafe fn i20e8653ca7ef3434(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let [mut x13, mut x15] = [Z2; 2];
	let mut x17 = Z4;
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
		let t16 = cne_r(t15, t12);
		let t17 = live & t16;
		{
			live = live & !t17;
		}
		if any(&live) {
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i62e3989e199e2d24(l, lid0, live, x11, t18, x12, x10, x14, 3u32);
			let t19 = splat(4294967295u32);
			let t20 = ceq_r(x15, t19);
			let t21 = live & t20;
			{
				live = live & !t21;
			}
			if any(&live) {
				let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i3155d5f1660c1e67(l, lid0, live, arg1, t22, t23, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t25 = i2a08ea803d496044(l, lid0, live, x11, x12, x10, x14);
				let mut t26 = Z4;
				let t27 = live & t25;
				let t28 = live & !t25;
				if any(&t27) {
					let t29: R<4>;
					let t30 = bits(&t27);
					if t30.count_ones() <= 2 {
						let mut t31 = [0u32; 16];
						let mut t32 = t30;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t34: u64 = t33 as usize as u64;
							t31[j] = t34 as u32;
							t31[8 + j] = (t34 >> 32) as u32;
						}
						t29 = regs4(t31);
					} else {
						let t35 = if760e5411abc21d8(l, lid0, t27, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t29 = splat64(t35 as usize as u64);
					}
					t26 = bsl_w(t27, t29, t26);
				}
				if any(&t28) {
					let t36: R<4>;
					let t37 = bits(&t28);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t41: u64 = t40 as usize as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = regs4(t38);
					} else {
						let t42 = if760e5411abc21d8(l, lid0, t28, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t36 = splat64(t42 as usize as u64);
					}
					t26 = bsl_w(t28, t36, t26);
				}
				x17 = t26;
				let t43 = addrs_w(x17, live);
				let t44 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = splat(268435455u32);
				let t49 = x13 & t48;
				let t50 = iae655e6d4eff9724(l, lid0, live, arg0, x11, t44, t45, t46, t47, t24.as_ptr(), x12, x10, x15, 3u32, x17, t49);
			}
		}
	}
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i20f3ba70cbfae214(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i5529e19255337dce(l, lid0, live, x0, x1, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
	return res;
}

/// `src_arity`.
#[inline]
pub(super) unsafe fn i20fd5c7dce12d036(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `drop_parts_header_items_inner`.
pub(super) unsafe fn i21a33eaa91ad6cd5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = i8e80a719c2a1b05b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8e80a719c2a1b05b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_counted`.
pub(super) unsafe fn i221d7c11e4a5eef4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id9880e14d048917a(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = regs2(t8);
		} else {
			t4 = id0fda6ac88ec5cb5(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12 = clt_r(t4, t11);
		t3 = bsl_r(t2, t12, t3);
	}
	res = t3;
	return res;
}

/// `ic_bits`.
pub(super) unsafe fn i2227fffacd1c5c72(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = x1.wrapping_shr(6u64 as u32) as u32;
	x4 = (x1 & 63u64) as u32;
	x5 = (x0.wrapping_add((8u32.wrapping_mul(x3) as u64) as usize) as *const u64).read_unaligned();
	x6 = (x0.wrapping_add((8u32.wrapping_mul(x3).wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	res = (x5.wrapping_shr((x4 as u64) as u32) | x6.wrapping_shl(1u64 as u32).wrapping_shl((63u32.wrapping_sub(x4) as u64) as u32)) & x2;
	return res;
}

/// `wave_head_size_items_n`.
#[inline]
pub(super) unsafe fn i2235be93eb46b82f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `runs_keys`.
#[inline]
pub(super) unsafe fn i225409e879c226f2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(616u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `change_rows_header_inner`.
pub(super) unsafe fn i2288236d5c7d2cae(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t11, t12);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wave_filter_write_items_inner`.
pub(super) unsafe fn i2295d03c199f239f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = i9bad80cd06f410d0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9bad80cd06f410d0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_batch_out_inner`.
pub(super) unsafe fn i22a6f8fe2714bf4e(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
			x4 = 0u32;
			loop {
				if !(x4 < a0) { break; }
				x5 = arg1.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let t4: R<2>;
				let t5 = bits(&live);
				let mut t6 = [0u32; 8];
				let mut t7 = t5;
				while t7 != 0 {
					let j = t7.trailing_zeros() as usize;
					t7 &= t7 - 1;
					let t8 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x5);
					t6[j] = if t8 { u32::MAX } else { 0 };
				}
				t4 = regs2(t6);
				let t9 = splat(if (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
				let t10 = t4 & t9;
				let t11 = t10 & live;
				if any(&t11) {
					let t12: u32;
					if (((x5.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t12 = 1u32;
					} else {
						t12 = 0u32;
					}
					let t13: u32;
					if (((x5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t13 = 2u32;
					} else {
						t13 = 0u32;
					}
					(arg2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((a1.wrapping_shl(2u32 as u32) | t12) | t13);
					(arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x6 = 0u32;
				loop {
					if !(x6 < a2) { break; }
					x7 = (arg2.wrapping_add((a3.wrapping_add(x4.wrapping_mul(a2)).wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x7) != (4294967295u32)) {
						(arg2.wrapping_add((72u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x5.wrapping_add((60u32.wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t14 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t15 = x4;
				x4 = x4.wrapping_add(1u32);
			}
		}
	}
}

/// `enc_first_field`.
pub(super) unsafe fn i22bee5024296f742(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x0[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x0[r])));
	let t2 = cat_w(t0, t1);
	let (mut t3xl, mut t3xh, mut t3yl, mut t3yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t3xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t3xh.as_mut_ptr().add(0), t2[2]); vst1q_u32(t3yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t3yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t3xl.as_mut_ptr().add(4), t2[1]); vst1q_u32(t3xh.as_mut_ptr().add(4), t2[3]); vst1q_u32(t3yl.as_mut_ptr().add(4), x1[1]); vst1q_u32(t3yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t3xh[j] as u64) << 32 | t3xl[j] as u64) as u64).checked_div(((t3yh[j] as u64) << 32 | t3yl[j] as u64) as u64).unwrap_or(0) as u64; t3xl[j] = q as u32; t3xh[j] = (q >> 32) as u32; }
	let t4: R<2> = R([vld1q_u32(t3xl.as_ptr().add(0)), vld1q_u32(t3xl.as_ptr().add(4))]);
	let t5: R<2> = R([vld1q_u32(t3xh.as_ptr().add(0)), vld1q_u32(t3xh.as_ptr().add(4))]);
	let t6 = cat_w(t4, t5);
	res = lo(t6);
	return res;
}

/// `packed_col`.
pub(super) unsafe fn i22ce7e368ed25e52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(32u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(136u32);
	let t5 = x1 * t4;
	let t6: R<2> = lo(t5);
	res = t3 + cat_w(t6, Z2);
	return res;
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn i22cef3328d9f3b3f(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i2f4392dda65280d4(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z2);
	return res;
}

/// `wave_seed_open_inner`.
pub(super) unsafe fn i22fdf5d3cc3d0a7b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			(x11.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(324usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(344usize) as *mut u64).write_unaligned(0u64);
			let t11: u32;
			if (((arg2.wrapping_add(12usize) as *const u32).read_unaligned()) != (0u32)) {
				t11 = 1u32;
			} else {
				t11 = 0u32;
			}
			(x11.wrapping_add(352usize) as *mut u32).write_unaligned(t11);
			(x11.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t12: u32;
			if (((arg2.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
				t12 = 0u32;
			} else {
				t12 = 1u32;
			}
			(x11.wrapping_add(364usize) as *mut u32).write_unaligned(t12);
			(x11.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			x12 = 0u32;
			loop {
				if !(x12 < 16u32) { break; }
				(x11.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned(0u32);
				let t13 = x12;
				x12 = x12.wrapping_add(1u32);
			}
		}
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = id7f42761ee9aeafe(l, lid0, live, x13, t14, x11, t15, x14);
		x16 = i6c8d9ff3a92adc0d(l, lid0, live, x13);
		let t16 = i8e0c80718530827d(l, lid0, live, arg5, 2u32, 384u32.wrapping_add(4u32.wrapping_mul(x16).wrapping_mul(x15)) as u64);
		if !(t16) {
			return;
		}
		let t17 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, 384u64);
		if !(t17) {
			return;
		}
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x17.wrapping_add(320usize) as *mut u32).write_unaligned(x15);
		(x17.wrapping_add(324usize) as *mut u32).write_unaligned(x16);
		(x18.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
		(x18.wrapping_add(324usize) as *mut u32).write_unaligned(x16);
	}
}

/// `text_byte`.
pub(super) unsafe fn i230608452341d22c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(36usize) as *const u32).read_unaligned()) == ((x0.wrapping_add(32usize) as *const u32).read_unaligned())) {
		let t0 = i025a941ee5b8aeb6(l, lid0, live, x0, x0.wrapping_add(24usize), x0.wrapping_add(28usize));
		(x0.wrapping_add(32usize) as *mut u32).write_unaligned(t0);
		(x0.wrapping_add(36usize) as *mut u32).write_unaligned(0u32);
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (0u32)) {
			res = -1i32;
			return res;
		}
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (4294967295u32)) {
			res = -2i32;
			return res;
		}
	}
	let t1 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	(x0.wrapping_add(36usize) as *mut u32).write_unaligned((x0.wrapping_add(36usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_shr(8u32.wrapping_mul(t1) as u32) & 255u32) as i32;
	return res;
}

/// `wave_retract_header_items_inner`.
pub(super) unsafe fn i2314c8f051e44eaa(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = i3420f9cf4ffcaaa4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3420f9cf4ffcaaa4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_refuse`.
#[inline]
pub(super) unsafe fn i2329d7a816eb4e40(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(324u64);
	let t1 = Z2;
	let t2 = splat(x2);
	let t3 = i141511a9b46e88c6(l, lid0, live, t0, t1, t2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `reach`.
pub(super) unsafe fn i232d6db3e563b71e(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = live & t0;
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = Z2;
		let t5 = live & t3;
		let t6 = live & !t3;
		{
			let t7 = splat(4294967295u32);
			t4 = bsl_r(t5, t7, t4);
		}
		{
			let t8: R<2> = lo(x2);
			t4 = bsl_r(t6, t8, t4);
		}
		let t9 = id4dc394187a5c3ac(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `wv_held_before`.
#[inline]
pub(super) unsafe fn i23b2124b338f4344(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<2>, x9: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x4 as usize as u64);
	let t1 = iac98e9ce7091c25a(l, lid0, live, t0, x9, 2u32);
	res = i7fea51267e792e0a(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t1);
	return res;
}

/// `shape_ix_col`.
pub(super) unsafe fn i23cceac276089d8e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = x1 * t0;
	let t2 = splat(64u32);
	let t3 = t2 + t1;
	let t4 = splat(8u32);
	let t5 = t3 + t4;
	let t6 = splat(x2);
	let t7 = t5 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	res = lda_u8(t9, live);
	return res;
}

/// `replace_rows_replace_inner`.
pub(super) unsafe fn i23d2a16989e3dfff(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	iacc02b5a0c558dd3(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `rows_init`.
pub(super) unsafe fn i24194648bf26ce5b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut [R<2>; 16], x4: u32, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2 = (*x3)[t0] & t1;
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4 = x2 + t3;
		let t5 = Z2;
		let t6 = t4 + t5;
		let t7 = words2(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*x3)[t8], t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17 = x2 + t16;
		let t18 = splat(4u32);
		let t19 = t17 + t18;
		let t20 = words2(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = x1 + t22;
	let t24 = words2(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26 = x1 + t25;
	let t27 = splat(x4);
	let t28 = words2(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30 = x1 + t29;
	let t31 = splat(x4);
	i56bee6919b727b41(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `kill_less`.
pub(super) unsafe fn i242d02716d9b09dc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 16);
	let t14 = t5 * x2;
	let t15 = t13 + t14;
	let t16: R<2> = lo(t15);
	let t17 = t11 + cat_w(t16, Z2);
	x4 = lda_u32(t17, live);
	let t18 = cne_r(x3, x4);
	let t19 = live & t18;
	{
		let t20 = clt_r(x3, x4);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 16);
		let t25 = t5 * x1;
		let t26 = t24 + t25;
		let t27: R<2> = lo(t26);
		let t28 = t22 + cat_w(t27, Z2);
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t31, 16);
		let t33 = t5 * x2;
		let t34 = t32 + t33;
		let t35: R<2> = lo(t34);
		let t36 = t30 + cat_w(t35, Z2);
		x6 = lda_u32(t36, live);
		let t37 = cne_r(x5, x6);
		let t38 = live & t37;
		{
			let t39 = clt_r(x5, x6);
			res = bsl_r(t38, t39, res);
			live = live & !t38;
		}
		if any(&live) {
			let t40 = clt_r(x1, x2);
			res = bsl_r(live, t40, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_stats_items_inner`.
pub(super) unsafe fn i245c7463deff3a0b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = ide688ee76ed5a76f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ide688ee76ed5a76f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `change_rows_header_items_n`.
#[inline]
pub(super) unsafe fn i2466e90fdbd8e40f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_head_scan_inner`.
pub(super) unsafe fn i2469674c57a96194(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let mut x44: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x59: u32 = 0;
	let mut x63: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70] = [Z2; 28];
	let [mut x22, mut x29, mut x40, mut x43, mut x53] = [Z4; 5];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = ib088d4c63183690b(l, lid0, live, x15);
		let t11 = Z2;
		x20 = t11;
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i3155d5f1660c1e67(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t15 = i343a98448a0b0659(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t16 = splat(4294967295u32);
			let t17 = cne_r(t15, t16);
			let t18 = live & t17;
			let mut t19: R<2> = t17;
			if any(&t18) {
				let t20: R<2>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 8];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t20 = regs2(t22);
				} else {
					t20 = i55481fb557eee282(l, lid0, t18, x11, x14, x15, x23, x17);
				}
				t19 = bsl_r(t18, t20, t19);
			}
			let t25 = live & t19;
			{
				let t26 = x20;
				x20 = x20 - t25;
			}
			let t27 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t29 = id97af64fc56f8a79(l, lid0, live, t28);
		x24 = splat(t29);
		let t30 = cgt_r(x20, t11);
		let t31 = live & t30;
		let mut t32: R<2> = t30;
		if any(&t31) {
			let t33 = x24 + x20;
			let t34 = splat(32u32);
			let t35 = t34 * t33;
			let t36 = splat(448u32);
			let t37 = t36 + t35;
			let t38 = cat_w(lo(t37), Z2);
			let t39 = i232d6db3e563b71e(l, lid0, t31, arg5, 14u32, t38);
			let t40 = !t39;
			t32 = bsl_r(t31, t40, t32);
		}
		let t41 = live & t32;
		{
			live = live & !t41;
		}
		if any(&live) {
			x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t42: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t42 {
				t42 = (x25.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t42 {
				x26 = t11;
				x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x28 = 0u32;
				loop {
					if !(x28 < 8u32) { break; }
					let mut t43 = Z2;
					let t44 = icc4d9245d95b658a(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t44) {
						t43 = t43 | live;
					}
					let t45: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t43[r])));
					if any(&t45) {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = bsl_r(t45, t46, x27);
						let t47: R<4>;
						let t48 = bits(&t45);
						if t48.count_ones() <= 2 {
							let mut t49 = [0u32; 16];
							let mut t50 = t48;
							while t50 != 0 {
								let j = t50.trailing_zeros() as usize;
								t50 &= t50 - 1;
								let t51: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t52 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t51);
								let t53: u64 = t52 as usize as u64;
								t49[j] = t53 as u32;
								t49[8 + j] = (t53 >> 32) as u32;
							}
							t47 = regs4(t49);
						} else {
							let t54: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t55 = if760e5411abc21d8(l, lid0, t45, arg0, t54);
							t47 = splat64(t55 as usize as u64);
						}
						x29 = t47;
						let t56 = addrs_w(x29, t45);
						let t57: R<2>;
						let t58 = bits(&t45);
						if t58.count_ones() <= 2 {
							let t59 = words4(x29);
							let mut t60 = [0u32; 8];
							let mut t61 = t58;
							while t61 != 0 {
								let j = t61.trailing_zeros() as usize;
								t61 &= t61 - 1;
								let t62 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
								t60[j] = if t62 { u32::MAX } else { 0 };
							}
							t57 = regs2(t60);
						} else {
							t57 = idf1bf0d3e4699a50(l, lid0, t45, x29);
						}
						let t63 = t45 & t57;
						{
							let t64 = x29 + splat64(332u64);
							let t65: [usize; 8] = core::array::from_fn(|j| t56[j].wrapping_add(332u64 as u64 as usize));
							let t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
							let t67 = x26 + t66;
							x26 = bsl_r(t63, t67, x26);
						}
					}
					let t68 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				x30 = 0u32;
				let mut t69 = live;
				loop {
					let t70: R<2>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 8];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x14);
							t72[j] = t74;
						}
						t70 = regs2(t72);
					} else {
						let t75 = i5970ec8cf571d498(l, lid0, t69, x14);
						t70 = splat(t75);
					}
					let t76 = splat(x30);
					let t77 = clt_r(t76, t70);
					t69 = t69 & t77;
					if !any(&t69) { break; }
					let t78: R<2>;
					let t79 = bits(&t69);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 8];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t80[j] = t82;
						}
						t78 = regs2(t80);
					} else {
						let t83 = i4e5e03d51a50f3d7(l, lid0, t69, x14, x30, 4u32);
						t78 = splat(t83);
					}
					x31 = t78;
					let t84 = splat(4294967295u32);
					let t85 = cne_r(x31, t84);
					let t86: R<2> = R(core::array::from_fn(|r| vshlq_u32(x31[r], vdupq_n_s32(-3))));
					let t87 = splat(x18);
					let t88 = ceq_r(t86, t87);
					let t89 = t85 & t88;
					let t90 = t69 & t89;
					let mut t91: R<2> = t89;
					if any(&t90) {
						let t92: R<2>;
						let t93 = bits(&t90);
						if t93.count_ones() <= 2 {
							let t94 = words2(x31);
							let mut t95 = [0u32; 8];
							let mut t96 = t93;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x14, t94[j]);
								t95[j] = if t97 { u32::MAX } else { 0 };
							}
							t92 = regs2(t95);
						} else {
							let t98 = splat64(x14 as usize as u64);
							t92 = i8012ae76150c141c(l, lid0, t90, t98, x31);
						}
						t91 = bsl_r(t90, t92, t91);
					}
					let t99 = t69 & t91;
					if any(&t99) {
						let t100: R<2>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 8];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t102[j] = t104;
							}
							t100 = regs2(t102);
						} else {
							let t105 = i4e5e03d51a50f3d7(l, lid0, t99, x14, x30, 2u32);
							t100 = splat(t105);
						}
						let t106: R<2>;
						let t107 = bits(&t99);
						if t107.count_ones() <= 2 {
							let t108 = words2(t100);
							let mut t109 = [0u32; 8];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, t108[j]);
								t109[j] = t111;
							}
							t106 = regs2(t109);
						} else {
							let t112 = splat64(arg0 as usize as u64);
							t106 = if026991bc18d4f25(l, lid0, t99, t112, t100);
						}
						let t113 = x26 + t106;
						x26 = bsl_r(t99, t113, x26);
					}
					let t114 = t69 & live;
					let t115 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t116 = live & x27;
				if any(&t116) {
					let t117 = splat(16u32);
					x32 = t117;
					let mut t118 = t116;
					loop {
						let t119 = bits(&t118);
						if t119.count_ones() <= 2 {
							let mut t120 = t119;
							while t120 != 0 {
								let j = t120.trailing_zeros() as usize;
								t120 &= t120 - 1;
								let t121 = words2(x26);
								let mut x26_j: u32 = t121[j];
								let t122 = words2(x32);
								let mut x32_j: u32 = t122[j];
								loop {
									if !(x32_j < 2u32.wrapping_mul(x26_j)) { break; }
									x32_j = x32_j.wrapping_mul(2u32);
								}
								let mut t123 = words2(x32);
								t123[j] = x32_j as u32;
								x32 = regs2(t123);
							}
							break;
						}
						let t124 = splat(2u32);
						let t125 = t124 * x26;
						let t126 = clt_r(x32, t125);
						t118 = t118 & t126;
						if !any(&t118) { break; }
						let t127 = x32 * t124;
						x32 = bsl_r(t118, t127, x32);
					}
					x33 = t11;
					let t128: R<2>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = words2(x32);
						let mut t131 = [0u32; 8];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = regs2(t131);
					} else {
						t128 = i74cc5bcae0ac2465(l, lid0, t116, x32);
					}
					let t134 = splat(4u32);
					let t135 = t128 + t134;
					let t136 = splat(160u32);
					x34 = t135 + t136;
					x35 = (x11.wrapping_add(520usize) as *const u32).read_unaligned();
					x36 = 0u32;
					't137: loop {
						if !(x36 < x35) { break; }
						let t138: R<2>;
						let t139 = bits(&t116);
						if t139.count_ones() <= 2 {
							let mut t140 = [0u32; 8];
							let mut t141 = t139;
							while t141 != 0 {
								let j = t141.trailing_zeros() as usize;
								t141 &= t141 - 1;
								let t142 = id0261111f972eda2(l, lid0, splat(u32::MAX), x11, 520u32, x36);
								t140[j] = t142;
							}
							t138 = regs2(t140);
						} else {
							let t143 = id0261111f972eda2(l, lid0, t116, x11, 520u32, x36);
							t138 = splat(t143);
						}
						let t144: R<2>;
						let t145 = bits(&t116);
						if t145.count_ones() <= 2 {
							let t146 = words2(t138);
							let mut t147 = [0u32; 8];
							let mut t148 = t145;
							while t148 != 0 {
								let j = t148.trailing_zeros() as usize;
								t148 &= t148 - 1;
								let t149 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x11, t146[j]);
								t147[j] = t149;
							}
							t144 = regs2(t147);
						} else {
							let t150 = splat64(x11 as usize as u64);
							t144 = i3235ebf0dfd9f4aa(l, lid0, t116, t150, t138);
						}
						let t151 = splat(24u32);
						let t152 = t144 + t151;
						let t153 = ix_on(t116, t152);
						x37 = ld_u32(x11 as *const u8, t153, 1);
						x38 = 1u32;
						let mut t154 = t116;
						loop {
							let t155 = splat(x38);
							let t156 = clt_r(t155, x37);
							t154 = t154 & t156;
							if !any(&t154) { break; }
							let mut t157 = Z2;
							let t158: R<2>;
							let t159 = bits(&t154);
							if t159.count_ones() <= 2 {
								let mut t160 = [0u32; 8];
								let mut t161 = t159;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = ic2b53ac4928f2e10(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t160[j] = vgetq_lane_u32::<0>(t162[0]);
								}
								t158 = regs2(t160);
							} else {
								t158 = ic2b53ac4928f2e10(l, lid0, t154, x11, x14, x18, x36, x38);
							}
							x39 = t158;
							let t163 = ceq_r(x39, t11);
							let t164 = t154 & !t163;
							let mut t165: R<2> = t163;
							if any(&t164) {
								let t166: R<2>;
								let t167 = bits(&t164);
								if t167.count_ones() <= 2 {
									let t168 = words2(x39);
									let mut t169 = [0u32; 8];
									let mut t170 = t167;
									while t170 != 0 {
										let j = t170.trailing_zeros() as usize;
										t170 &= t170 - 1;
										let t171 = ifdcd743e7e9dcd35(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t168[j]);
										t169[j] = vgetq_lane_u32::<0>(t171[0]);
									}
									t166 = regs2(t169);
								} else {
									t166 = i0d6a1372de3724cd(l, lid0, t164, x11, x14, x18, x36, x38, x39);
								}
								let t172 = !t166;
								t165 = bsl_r(t164, t172, t165);
							}
							let t173 = t154 & t165;
							if any(&t173) {
								t157 = t157 | t173;
							}
							let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t154[r], live[r]), t157[r])));
							if any(&t174) {
								let t175 = splat(1u32);
								let t176 = x39 - t175;
								let t177 = splat(255u32);
								let t178 = t176 & t177;
								let t179 = splat(5u32);
								let t180 = t179 + t178;
								let t181 = ix_on(t174, t180);
								let t182 = arg1 as *const u32;
								let mut t183 = Z2;
								let t184 = words2(t181);
								t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
								let t185: R<4>;
								let t186 = bits(&t174);
								if t186.count_ones() <= 2 {
									let t187 = words2(t183);
									let mut t188 = [0u32; 16];
									let mut t189 = t186;
									while t189 != 0 {
										let j = t189.trailing_zeros() as usize;
										t189 &= t189 - 1;
										let t190 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t187[j]);
										let t191: u64 = t190 as usize as u64;
										t188[j] = t191 as u32;
										t188[8 + j] = (t191 >> 32) as u32;
									}
									t185 = regs4(t188);
								} else {
									let t192 = splat64(arg0 as usize as u64);
									t185 = i09ae6b003498f218(l, lid0, t174, t192, t183);
								}
								x40 = t185;
								let t193 = addrs_w(x40, t174);
								let t194: R<2>;
								let t195 = bits(&t174);
								if t195.count_ones() <= 2 {
									let t196 = words4(x40);
									let mut t197 = [0u32; 8];
									let mut t198 = t195;
									while t198 != 0 {
										let j = t198.trailing_zeros() as usize;
										t198 &= t198 - 1;
										let t199 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t196[8 + j] as u64) << 32 | t196[j] as u64) as usize as *const u8);
										t197[j] = if t199 { u32::MAX } else { 0 };
									}
									t194 = regs2(t197);
								} else {
									t194 = idf1bf0d3e4699a50(l, lid0, t174, x40);
								}
								let mut t200 = Z2;
								let t201 = t174 & t194;
								let t202 = t174 & !t194;
								{
									let t203 = x40 + splat64(332u64);
									let t204: [usize; 8] = core::array::from_fn(|j| t193[j].wrapping_add(332u64 as u64 as usize));
									let t205 = ldj_u32(|j| (t204[j] as *const u8) as *const u8);
									t200 = bsl_r(t201, t205, t200);
								}
								{
									t200 = bsl_r(t202, t11, t200);
								}
								x41 = t200;
								x42 = t117;
								let mut t206 = t174;
								loop {
									let t207 = bits(&t206);
									if t207.count_ones() <= 2 {
										let mut t208 = t207;
										while t208 != 0 {
											let j = t208.trailing_zeros() as usize;
											t208 &= t208 - 1;
											let t209 = words2(x41);
											let mut x41_j: u32 = t209[j];
											let t210 = words2(x42);
											let mut x42_j: u32 = t210[j];
											loop {
												if !(x42_j < 2u32.wrapping_mul(x41_j)) { break; }
												x42_j = x42_j.wrapping_mul(2u32);
											}
											let mut t211 = words2(x42);
											t211[j] = x42_j as u32;
											x42 = regs2(t211);
										}
										break;
									}
									let t212 = splat(2u32);
									let t213 = t212 * x41;
									let t214 = clt_r(x42, t213);
									t206 = t206 & t214;
									if !any(&t206) { break; }
									let t215 = x42 * t212;
									x42 = bsl_r(t206, t215, x42);
								}
								let t216 = x33;
								x33 = x33 - t174;
								let t217 = x42 + x41;
								let t218 = t134 * t217;
								let t219 = x34 + t218;
								x34 = bsl_r(t174, t219, x34);
							}
							let t220 = t154 & live;
							let t221 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						let t222 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					let t223 = splat(8u32);
					let t224 = cgt_r(x33, t223);
					let t225 = t116 & t224;
					if any(&t225) {
						ie156a8186161e7b1(l, lid0, t225, x25, arg5, 5u32);
						live = live & !t225;
					}
					let t226 = t116 & live;
					if any(&t226) {
						let t227 = cat_w(lo(x34), Z2);
						let t228 = i232d6db3e563b71e(l, lid0, t226, arg5, 15u32, t227);
						let t229 = !t228;
						let t230 = t226 & t229;
						{
							live = live & !t230;
						}
						let t231 = t226 & live;
						if any(&t231) {
							let t232: R<4>;
							let t233 = bits(&t231);
							if t233.count_ones() <= 2 {
								let mut t234 = [0u32; 16];
								let mut t235 = t233;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t237: u64 = t236 as usize as u64;
									t234[j] = t237 as u32;
									t234[8 + j] = (t237 >> 32) as u32;
								}
								t232 = regs4(t234);
							} else {
								let t238 = if760e5411abc21d8(l, lid0, t231, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t232 = splat64(t238 as usize as u64);
							}
							x43 = t232;
							let t239 = addrs_w(x43, t231);
							x44 = 0u32;
							let mut t240 = t231;
							loop {
								let t241 = splat(x44);
								let t242 = clt_r(t241, x32);
								t240 = t240 & t242;
								if !any(&t240) { break; }
								let t243 = x43 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64);
								let t244: [usize; 8] = core::array::from_fn(|j| t239[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t243, t240, t11);
								let t245 = t240 & live;
								let t246 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t247 = x43 + splat64(320u64);
							let t248: [usize; 8] = core::array::from_fn(|j| t239[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t247, t231, x32);
							let t249: R<2>;
							let t250 = bits(&t231);
							if t250.count_ones() <= 2 {
								let t251 = words2(x32);
								let mut t252 = [0u32; 8];
								let mut t253 = t250;
								while t253 != 0 {
									let j = t253.trailing_zeros() as usize;
									t253 &= t253 - 1;
									let t254 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t251[j]);
									t252[j] = t254;
								}
								t249 = regs2(t252);
							} else {
								t249 = i74cc5bcae0ac2465(l, lid0, t231, x32);
							}
							let t255: R<2> = lo(t249);
							let t256 = x43 + cat_w(t255, Z2);
							sta_u32(t256, t231, x33);
							x45 = t11;
							let t257: R<2>;
							let t258 = bits(&t231);
							if t258.count_ones() <= 2 {
								let t259 = words2(x32);
								let mut t260 = [0u32; 8];
								let mut t261 = t258;
								while t261 != 0 {
									let j = t261.trailing_zeros() as usize;
									t261 &= t261 - 1;
									let t262 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t259[j]);
									t260[j] = t262;
								}
								t257 = regs2(t260);
							} else {
								t257 = i74cc5bcae0ac2465(l, lid0, t231, x32);
							}
							let t263 = t257 + t134;
							x46 = t263 + t136;
							x47 = 0u32;
							't264: loop {
								if !(x47 < x35) { break; }
								let t265: R<2>;
								let t266 = bits(&t231);
								if t266.count_ones() <= 2 {
									let mut t267 = [0u32; 8];
									let mut t268 = t266;
									while t268 != 0 {
										let j = t268.trailing_zeros() as usize;
										t268 &= t268 - 1;
										let t269 = id0261111f972eda2(l, lid0, splat(u32::MAX), x11, 520u32, x47);
										t267[j] = t269;
									}
									t265 = regs2(t267);
								} else {
									let t270 = id0261111f972eda2(l, lid0, t231, x11, 520u32, x47);
									t265 = splat(t270);
								}
								let t271: R<2>;
								let t272 = bits(&t231);
								if t272.count_ones() <= 2 {
									let t273 = words2(t265);
									let mut t274 = [0u32; 8];
									let mut t275 = t272;
									while t275 != 0 {
										let j = t275.trailing_zeros() as usize;
										t275 &= t275 - 1;
										let t276 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x11, t273[j]);
										t274[j] = t276;
									}
									t271 = regs2(t274);
								} else {
									let t277 = splat64(x11 as usize as u64);
									t271 = i3235ebf0dfd9f4aa(l, lid0, t231, t277, t265);
								}
								let t278 = splat(24u32);
								let t279 = t271 + t278;
								let t280 = ix_on(t231, t279);
								x48 = ld_u32(x11 as *const u8, t280, 1);
								x49 = 1u32;
								let mut t281 = t231;
								loop {
									let t282 = splat(x49);
									let t283 = clt_r(t282, x48);
									t281 = t281 & t283;
									if !any(&t281) { break; }
									let mut t284 = Z2;
									let t285: R<2>;
									let t286 = bits(&t281);
									if t286.count_ones() <= 2 {
										let mut t287 = [0u32; 8];
										let mut t288 = t286;
										while t288 != 0 {
											let j = t288.trailing_zeros() as usize;
											t288 &= t288 - 1;
											let t289 = ic2b53ac4928f2e10(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t287[j] = vgetq_lane_u32::<0>(t289[0]);
										}
										t285 = regs2(t287);
									} else {
										t285 = ic2b53ac4928f2e10(l, lid0, t281, x11, x14, x18, x47, x49);
									}
									x50 = t285;
									let t290 = ceq_r(x50, t11);
									let t291 = t281 & !t290;
									let mut t292: R<2> = t290;
									if any(&t291) {
										let t293: R<2>;
										let t294 = bits(&t291);
										if t294.count_ones() <= 2 {
											let t295 = words2(x50);
											let mut t296 = [0u32; 8];
											let mut t297 = t294;
											while t297 != 0 {
												let j = t297.trailing_zeros() as usize;
												t297 &= t297 - 1;
												let t298 = ifdcd743e7e9dcd35(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t295[j]);
												t296[j] = vgetq_lane_u32::<0>(t298[0]);
											}
											t293 = regs2(t296);
										} else {
											t293 = i0d6a1372de3724cd(l, lid0, t291, x11, x14, x18, x47, x49, x50);
										}
										let t299 = !t293;
										t292 = bsl_r(t291, t299, t292);
									}
									let t300 = t281 & t292;
									if any(&t300) {
										t284 = t284 | t300;
									}
									let t301: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t281[r], live[r]), t284[r])));
									if any(&t301) {
										let t302 = splat(1u32);
										let t303 = x50 - t302;
										let t304 = splat(255u32);
										x51 = t303 & t304;
										let t305: R<2>;
										let t306 = bits(&t301);
										if t306.count_ones() <= 2 {
											let t307 = words2(x32);
											let mut t308 = [0u32; 8];
											let mut t309 = t306;
											while t309 != 0 {
												let j = t309.trailing_zeros() as usize;
												t309 &= t309 - 1;
												let t310 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t307[j]);
												t308[j] = t310;
											}
											t305 = regs2(t308);
										} else {
											t305 = i74cc5bcae0ac2465(l, lid0, t301, x32);
										}
										let t311 = t305 + t134;
										let t312 = splat(20u32);
										let t313 = t312 * x45;
										x52 = t311 + t313;
										let t314 = splat(5u32);
										let t315 = t314 + x51;
										let t316 = ix_on(t301, t315);
										let t317 = arg1 as *const u32;
										let mut t318 = Z2;
										let t319 = words2(t316);
										t318 = ldj_u32(|j| t317.add(t319[j] as usize) as *const u8);
										let t320: R<4>;
										let t321 = bits(&t301);
										if t321.count_ones() <= 2 {
											let t322 = words2(t318);
											let mut t323 = [0u32; 16];
											let mut t324 = t321;
											while t324 != 0 {
												let j = t324.trailing_zeros() as usize;
												t324 &= t324 - 1;
												let t325 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t322[j]);
												let t326: u64 = t325 as usize as u64;
												t323[j] = t326 as u32;
												t323[8 + j] = (t326 >> 32) as u32;
											}
											t320 = regs4(t323);
										} else {
											let t327 = splat64(arg0 as usize as u64);
											t320 = i09ae6b003498f218(l, lid0, t301, t327, t318);
										}
										x53 = t320;
										let t328 = addrs_w(x53, t301);
										let t329: R<2>;
										let t330 = bits(&t301);
										if t330.count_ones() <= 2 {
											let t331 = words4(x53);
											let mut t332 = [0u32; 8];
											let mut t333 = t330;
											while t333 != 0 {
												let j = t333.trailing_zeros() as usize;
												t333 &= t333 - 1;
												let t334 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t331[8 + j] as u64) << 32 | t331[j] as u64) as usize as *const u8);
												t332[j] = if t334 { u32::MAX } else { 0 };
											}
											t329 = regs2(t332);
										} else {
											t329 = idf1bf0d3e4699a50(l, lid0, t301, x53);
										}
										let mut t335 = Z2;
										let t336 = t301 & t329;
										let t337 = t301 & !t329;
										{
											let t338 = x53 + splat64(332u64);
											let t339: [usize; 8] = core::array::from_fn(|j| t328[j].wrapping_add(332u64 as u64 as usize));
											let t340 = ldj_u32(|j| (t339[j] as *const u8) as *const u8);
											t335 = bsl_r(t336, t340, t335);
										}
										{
											t335 = bsl_r(t337, t11, t335);
										}
										x54 = t335;
										x55 = t117;
										let mut t341 = t301;
										loop {
											let t342 = bits(&t341);
											if t342.count_ones() <= 2 {
												let mut t343 = t342;
												while t343 != 0 {
													let j = t343.trailing_zeros() as usize;
													t343 &= t343 - 1;
													let t344 = words2(x54);
													let mut x54_j: u32 = t344[j];
													let t345 = words2(x55);
													let mut x55_j: u32 = t345[j];
													loop {
														if !(x55_j < 2u32.wrapping_mul(x54_j)) { break; }
														x55_j = x55_j.wrapping_mul(2u32);
													}
													let mut t346 = words2(x55);
													t346[j] = x55_j as u32;
													x55 = regs2(t346);
												}
												break;
											}
											let t347 = splat(2u32);
											let t348 = t347 * x54;
											let t349 = clt_r(x55, t348);
											t341 = t341 & t349;
											if !any(&t341) { break; }
											let t350 = x55 * t347;
											x55 = bsl_r(t341, t350, x55);
										}
										let t351 = x52 + t11;
										let t352: R<2> = lo(t351);
										let t353 = x43 + cat_w(t352, Z2);
										sta_u32(t353, t301, x51);
										let t354 = x50 - t302;
										let t355: R<2> = R(core::array::from_fn(|r| vshlq_u32(t354[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
										let t356 = x52 + t134;
										let t357: R<2> = lo(t356);
										let t358 = x43 + cat_w(t357, Z2);
										sta_u32(t358, t301, t355);
										let t359 = x52 + t223;
										let t360: R<2> = lo(t359);
										let t361 = x43 + cat_w(t360, Z2);
										sta_u32(t361, t301, x55);
										let t362 = splat(12u32);
										let t363 = x52 + t362;
										let t364: R<2> = lo(t363);
										let t365 = x43 + cat_w(t364, Z2);
										sta_u32(t365, t301, x46);
										let t366 = t134 * x55;
										let t367 = x46 + t366;
										let t368 = x52 + t117;
										let t369: R<2> = lo(t368);
										let t370 = x43 + cat_w(t369, Z2);
										sta_u32(t370, t301, t367);
										x56 = 0u32;
										let mut t371 = t301;
										loop {
											let t372 = splat(x56);
											let t373 = clt_r(t372, x55);
											t371 = t371 & t373;
											if !any(&t371) { break; }
											let t374 = splat(4u32.wrapping_mul(x56));
											let t375 = x46 + t374;
											let t376: R<2> = lo(t375);
											let t377 = x43 + cat_w(t376, Z2);
											sta_u32(t377, t371, t11);
											let t378 = t371 & live;
											let t379 = x56;
											x56 = x56.wrapping_add(1u32);
										}
										let t380 = x55 + x54;
										let t381 = t134 * t380;
										let t382 = x46 + t381;
										x46 = bsl_r(t301, t382, x46);
										let t383 = x45;
										x45 = x45 - t301;
									}
									let t384 = t281 & live;
									let t385 = x49;
									x49 = x49.wrapping_add(1u32);
								}
								let t386 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t387 = bits(&t231);
							if t387 != 0 {
							    let j = 31 - t387.leading_zeros() as usize;
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(words2(x32)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x57 = 0u32;
				let mut t388 = live;
				loop {
					let t389 = splat(if x57 < 8u32 { u32::MAX } else { 0 });
					t388 = t388 & t389;
					if !any(&t388) { break; }
					let mut t390 = Z2;
					x58 = t11;
					x59 = 0u32;
					loop {
						if !(x59 < x19) { break; }
						x60 = i06c52fe2ca68ac93(l, lid0, t388, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x59, x17, x18);
						let t391 = splat(4294967295u32);
						let t392 = cne_r(x60, t391);
						let t393 = t388 & t392;
						let mut t394: R<2> = t392;
						if any(&t393) {
							let t395: R<2>;
							let t396 = bits(&t393);
							if t396.count_ones() <= 2 {
								let mut t397 = [0u32; 8];
								let mut t398 = t396;
								while t398 != 0 {
									let j = t398.trailing_zeros() as usize;
									t398 &= t398 - 1;
									let t399 = i32dd34eb1ed10d30(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t397[j] = vgetq_lane_u32::<0>(t399[0]);
								}
								t395 = regs2(t397);
							} else {
								t395 = i32dd34eb1ed10d30(l, lid0, t393, x11, x14, x15, x59, x17);
							}
							let t400 = splat(x57);
							let t401 = ceq_r(t395, t400);
							t394 = bsl_r(t393, t401, t394);
						}
						let t402 = t388 & t394;
						if any(&t402) {
							let t403: R<2>;
							let t404 = bits(&t402);
							if t404.count_ones() <= 2 {
								let t405 = words2(x60);
								let mut t406 = [0u32; 8];
								let mut t407 = t404;
								while t407 != 0 {
									let j = t407.trailing_zeros() as usize;
									t407 &= t407 - 1;
									let t408 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t405[j]);
									t406[j] = t408;
								}
								t403 = regs2(t406);
							} else {
								t403 = i0fa3f854973ec0ad(l, lid0, t402, x16, x60);
							}
							let t409 = x58 + t403;
							x58 = bsl_r(t402, t409, x58);
						}
						let t410 = x59;
						x59 = x59.wrapping_add(1u32);
					}
					let t411 = ceq_r(x58, t11);
					let t412 = t388 & t411;
					if any(&t412) {
						t390 = t390 | t412;
					}
					let t413: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t388[r], live[r]), t390[r])));
					if any(&t413) {
						let t414: R<4>;
						let t415 = bits(&t413);
						if t415.count_ones() <= 2 {
							let mut t416 = [0u32; 16];
							let mut t417 = t415;
							while t417 != 0 {
								let j = t417.trailing_zeros() as usize;
								t417 &= t417 - 1;
								let t418: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t419 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t418);
								let t420: u64 = t419 as usize as u64;
								t416[j] = t420 as u32;
								t416[8 + j] = (t420 >> 32) as u32;
							}
							t414 = regs4(t416);
						} else {
							let t421: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t422 = if760e5411abc21d8(l, lid0, t413, arg0, t421);
							t414 = splat64(t422 as usize as u64);
						}
						x61 = ifdd8b38b53c3bef1(l, lid0, t413, t414, x58);
						let t423 = splat(4294967295u32);
						let t424 = ceq_r(x61, t423);
						let mut t425 = Z2;
						let t426 = t413 & t424;
						let t427 = t413 & !t424;
						{
							let t428 = splat(268435455u32);
							t425 = bsl_r(t426, t428, t425);
						}
						{
							t425 = bsl_r(t427, x61, t425);
						}
						x62 = t425;
						x63 = 0u32;
						let mut t429 = t413;
						loop {
							let t430 = splat(if x63 < x19 { u32::MAX } else { 0 });
							t429 = t429 & t430;
							if !any(&t429) { break; }
							let mut t431 = Z2;
							x64 = i06c52fe2ca68ac93(l, lid0, t429, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x63, x17, x18);
							let t432 = ceq_r(x64, t423);
							let t433 = t429 & !t432;
							let mut t434: R<2> = t432;
							if any(&t433) {
								let t435: R<2>;
								let t436 = bits(&t433);
								if t436.count_ones() <= 2 {
									let mut t437 = [0u32; 8];
									let mut t438 = t436;
									while t438 != 0 {
										let j = t438.trailing_zeros() as usize;
										t438 &= t438 - 1;
										let t439 = i32dd34eb1ed10d30(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t437[j] = vgetq_lane_u32::<0>(t439[0]);
									}
									t435 = regs2(t437);
								} else {
									t435 = i32dd34eb1ed10d30(l, lid0, t433, x11, x14, x15, x63, x17);
								}
								let t440 = splat(x57);
								let t441 = cne_r(t435, t440);
								t434 = bsl_r(t433, t441, t434);
							}
							let t442 = t429 & !t434;
							let mut t443: R<2> = t434;
							if any(&t442) {
								let t444: R<2>;
								let t445 = bits(&t442);
								if t445.count_ones() <= 2 {
									let t446 = words2(x64);
									let mut t447 = [0u32; 8];
									let mut t448 = t445;
									while t448 != 0 {
										let j = t448.trailing_zeros() as usize;
										t448 &= t448 - 1;
										let t449 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t446[j]);
										t447[j] = t449;
									}
									t444 = regs2(t447);
								} else {
									t444 = i0fa3f854973ec0ad(l, lid0, t442, x16, x64);
								}
								let t450 = ceq_r(t444, t11);
								t443 = bsl_r(t442, t450, t443);
							}
							let t451 = t429 & t443;
							if any(&t451) {
								t431 = t431 | t451;
							}
							let t452: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t429[r], live[r]), t431[r])));
							if any(&t452) {
								let t453 = splat(4u32);
								let t454 = t453 * x64;
								let t455 = splat(3u32);
								let t456 = t454 + t455;
								let t457 = t453 * t456;
								let t458 = splat(384u32);
								let t459 = t458 + t457;
								let t460 = words2(t459);
								stj_u32(t452, x62, |j| (x16 as *mut u8).add(t460[j] as usize * 1));
								let t461 = splat(268435455u32);
								let t462 = cne_r(x62, t461);
								let t463 = t452 & t462;
								if any(&t463) {
									let t464: R<2>;
									let t465 = bits(&t463);
									if t465.count_ones() <= 2 {
										let t466 = words2(x64);
										let mut t467 = [0u32; 8];
										let mut t468 = t465;
										while t468 != 0 {
											let j = t468.trailing_zeros() as usize;
											t468 &= t468 - 1;
											let t469 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t466[j]);
											t467[j] = t469;
										}
										t464 = regs2(t467);
									} else {
										t464 = i0fa3f854973ec0ad(l, lid0, t463, x16, x64);
									}
									let t470 = x62 + t464;
									x62 = bsl_r(t463, t470, x62);
									let t471: R<2>;
									let t472 = bits(&t463);
									if t472.count_ones() <= 2 {
										let t473 = words2(x64);
										let mut t474 = [0u32; 8];
										let mut t475 = t472;
										while t475 != 0 {
											let j = t475.trailing_zeros() as usize;
											t475 &= t475 - 1;
											let t476 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t473[j]);
											t474[j] = t476;
										}
										t471 = regs2(t474);
									} else {
										t471 = i0fa3f854973ec0ad(l, lid0, t463, x16, x64);
									}
									let t477: R<2> = lo(t471);
									let t478 = x22 + cat_w(t477, Z2);
									x22 = bsl_w(t463, t478, x22);
								}
							}
							let t479 = t429 & live;
							let t480 = x63;
							x63 = x63.wrapping_add(1u32);
						}
					}
					let t481 = t388 & live;
					let t482 = x57;
					x57 = x57.wrapping_add(1u32);
				}
				x65 = 0u32;
				let mut t483 = live;
				loop {
					let t484 = splat(if x65 < x19 { u32::MAX } else { 0 });
					t483 = t483 & t484;
					if !any(&t483) { break; }
					let mut t485 = Z2;
					let t486: R<2>;
					let t487 = bits(&t483);
					if t487.count_ones() <= 2 {
						let mut t488 = [0u32; 8];
						let mut t489 = t487;
						while t489 != 0 {
							let j = t489.trailing_zeros() as usize;
							t489 &= t489 - 1;
							let t490 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t488[j] = vgetq_lane_u32::<0>(t490[0]);
						}
						t486 = regs2(t488);
					} else {
						t486 = i343a98448a0b0659(l, lid0, t483, x11, x14, x15, x65, x17, x18);
					}
					let t491 = splat(4294967295u32);
					let t492 = ceq_r(t486, t491);
					let t493 = t483 & !t492;
					let mut t494: R<2> = t492;
					if any(&t493) {
						let t495: R<2>;
						let t496 = bits(&t493);
						if t496.count_ones() <= 2 {
							let mut t497 = [0u32; 8];
							let mut t498 = t496;
							while t498 != 0 {
								let j = t498.trailing_zeros() as usize;
								t498 &= t498 - 1;
								let t499 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t497[j] = vgetq_lane_u32::<0>(t499[0]);
							}
							t495 = regs2(t497);
						} else {
							t495 = i55481fb557eee282(l, lid0, t493, x11, x14, x15, x65, x17);
						}
						let t500 = !t495;
						t494 = bsl_r(t493, t500, t494);
					}
					let t501 = t483 & t494;
					if any(&t501) {
						t485 = t485 | t501;
					}
					let t502: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t483[r], live[r]), t485[r])));
					if any(&t502) {
						let t503 = splat(1610612736u32);
						let t504 = t503 | x24;
						let t505: R<2>;
						let t506 = bits(&t502);
						if t506.count_ones() <= 2 {
							let mut t507 = [0u32; 8];
							let mut t508 = t506;
							while t508 != 0 {
								let j = t508.trailing_zeros() as usize;
								t508 &= t508 - 1;
								let t509 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t507[j] = t509;
							}
							t505 = regs2(t507);
						} else {
							let t510 = i42df9b8a8d868343(l, lid0, t502, x15, x65, 3u32);
							t505 = splat(t510);
						}
						let t511 = words2(t505);
						stj_u32(t502, t504, |j| (x15 as *mut u8).add(t511[j] as usize * 1));
						let t512 = x24;
						x24 = x24 - t502;
					}
					let t513 = t483 & live;
					let t514 = x65;
					x65 = x65.wrapping_add(1u32);
				}
				let t515 = bits(&live);
				if t515 != 0 {
				    let j = 31 - t515.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x24)[j]);
				}
				x66 = 0u32;
				let mut t516 = live;
				loop {
					let t517 = splat(if x66 < 8u32 { u32::MAX } else { 0 });
					t516 = t516 & t517;
					if !any(&t516) { break; }
					let mut t518 = Z2;
					x67 = t11;
					x68 = 0u32;
					loop {
						if !(x68 < x19) { break; }
						let t519: R<2>;
						let t520 = bits(&t516);
						if t520.count_ones() <= 2 {
							let mut t521 = [0u32; 8];
							let mut t522 = t520;
							while t522 != 0 {
								let j = t522.trailing_zeros() as usize;
								t522 &= t522 - 1;
								let t523 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t521[j] = vgetq_lane_u32::<0>(t523[0]);
							}
							t519 = regs2(t521);
						} else {
							t519 = i343a98448a0b0659(l, lid0, t516, x11, x14, x15, x68, x17, x18);
						}
						let t524 = splat(x66);
						let t525 = ceq_r(t519, t524);
						let t526 = t516 & t525;
						let mut t527: R<2> = t525;
						if any(&t526) {
							let t528: R<2>;
							let t529 = bits(&t526);
							if t529.count_ones() <= 2 {
								let mut t530 = [0u32; 8];
								let mut t531 = t529;
								while t531 != 0 {
									let j = t531.trailing_zeros() as usize;
									t531 &= t531 - 1;
									let t532 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t530[j] = vgetq_lane_u32::<0>(t532[0]);
								}
								t528 = regs2(t530);
							} else {
								t528 = i55481fb557eee282(l, lid0, t526, x11, x14, x15, x68, x17);
							}
							let t533 = !t528;
							t527 = bsl_r(t526, t533, t527);
						}
						let t534 = t516 & t527;
						{
							let t535 = x67;
							x67 = x67 - t534;
						}
						let t536 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t537 = ceq_r(x67, t11);
					let t538 = t516 & t537;
					if any(&t538) {
						t518 = t518 | t538;
					}
					let t539: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t516[r], live[r]), t518[r])));
					if any(&t539) {
						let t540: R<4>;
						let t541 = bits(&t539);
						if t541.count_ones() <= 2 {
							let mut t542 = [0u32; 16];
							let mut t543 = t541;
							while t543 != 0 {
								let j = t543.trailing_zeros() as usize;
								t543 &= t543 - 1;
								let t544: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t545 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t544);
								let t546: u64 = t545 as usize as u64;
								t542[j] = t546 as u32;
								t542[8 + j] = (t546 >> 32) as u32;
							}
							t540 = regs4(t542);
						} else {
							let t547: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t548 = if760e5411abc21d8(l, lid0, t539, arg0, t547);
							t540 = splat64(t548 as usize as u64);
						}
						x69 = ifdd8b38b53c3bef1(l, lid0, t539, t540, x67);
						let t549 = splat(4294967295u32);
						let t550 = ceq_r(x69, t549);
						let mut t551 = Z2;
						let t552 = t539 & t550;
						let t553 = t539 & !t550;
						{
							let t554 = splat(268435455u32);
							t551 = bsl_r(t552, t554, t551);
						}
						{
							t551 = bsl_r(t553, x69, t551);
						}
						x70 = t551;
						x71 = 0u32;
						let mut t555 = t539;
						loop {
							let t556 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t555 = t555 & t556;
							if !any(&t555) { break; }
							let mut t557 = Z2;
							let t558: R<2>;
							let t559 = bits(&t555);
							if t559.count_ones() <= 2 {
								let mut t560 = [0u32; 8];
								let mut t561 = t559;
								while t561 != 0 {
									let j = t561.trailing_zeros() as usize;
									t561 &= t561 - 1;
									let t562 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t560[j] = vgetq_lane_u32::<0>(t562[0]);
								}
								t558 = regs2(t560);
							} else {
								t558 = i343a98448a0b0659(l, lid0, t555, x11, x14, x15, x71, x17, x18);
							}
							let t563 = splat(x66);
							let t564 = cne_r(t558, t563);
							let t565 = t555 & !t564;
							let mut t566: R<2> = t564;
							if any(&t565) {
								let t567: R<2>;
								let t568 = bits(&t565);
								if t568.count_ones() <= 2 {
									let mut t569 = [0u32; 8];
									let mut t570 = t568;
									while t570 != 0 {
										let j = t570.trailing_zeros() as usize;
										t570 &= t570 - 1;
										let t571 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t569[j] = vgetq_lane_u32::<0>(t571[0]);
									}
									t567 = regs2(t569);
								} else {
									t567 = i55481fb557eee282(l, lid0, t565, x11, x14, x15, x71, x17);
								}
								t566 = bsl_r(t565, t567, t566);
							}
							let t572 = t555 & t566;
							if any(&t572) {
								t557 = t557 | t572;
							}
							let t573: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t555[r], live[r]), t557[r])));
							if any(&t573) {
								let t574 = splat(1610612736u32);
								let t575 = t574 | x70;
								let t576: R<2>;
								let t577 = bits(&t573);
								if t577.count_ones() <= 2 {
									let mut t578 = [0u32; 8];
									let mut t579 = t577;
									while t579 != 0 {
										let j = t579.trailing_zeros() as usize;
										t579 &= t579 - 1;
										let t580 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t578[j] = t580;
									}
									t576 = regs2(t578);
								} else {
									let t581 = i42df9b8a8d868343(l, lid0, t573, x15, x71, 3u32);
									t576 = splat(t581);
								}
								let t582 = words2(t576);
								stj_u32(t573, t575, |j| (x15 as *mut u8).add(t582[j] as usize * 1));
								let t583 = splat(268435455u32);
								let t584 = cne_r(x70, t583);
								let t585 = t573 & t584;
								{
									let t586 = x70;
									x70 = x70 - t585;
									let t587 = x22 + splat64(1u64);
									let t588 = x22;
									x22 = bsl_w(t585, t587, x22);
								}
							}
							let t589 = t555 & live;
							let t590 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t591 = t516 & live;
					let t592 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t593 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t594 = words4(t593);
				let t595 = bits(&live);
				if t595 != 0 { let j = 31 - t595.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t594[8 + j] as u64) << 32 | t594[j] as u64); }
			}
		}
	}
}

/// `layer_kills`.
pub(super) unsafe fn i2479ca07a84346ca(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i491086509b327e99(l, lid0, live, x0b, x0i, x1);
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
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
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
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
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
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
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
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			i44c231b308580042(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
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
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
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


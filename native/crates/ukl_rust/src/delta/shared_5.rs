//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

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

/// `merge_encplan_items_inner`.
pub(super) unsafe fn i22bc3af01791743d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if40d164d57153888(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if40d164d57153888(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_counts`.
pub(super) unsafe fn i235aa8153873b740(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32) -> R<2> {
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = ia4b7208be9178ef7(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x5, t0);
	let t2 = live & !t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words2(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, t6[j], 0u32);
				t7[j] = t9;
			}
			t4 = regs2(t7);
		} else {
			let t10 = splat64(x2 as usize as u64);
			let t11 = Z2;
			t4 = i3440cf059c1b5924(l, lid0, t2, t10, x3, t11);
		}
		let t12 = ix_on(t2, t4);
		let t13 = ld_u32(x2 as *const u8, t12, 1);
		let t14: R<2>;
		let t15 = bits(&t2);
		if t15.count_ones() <= 2 {
			let t16 = words2(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x0, t16[j], x4);
				t17[j] = t19;
			}
			t14 = regs2(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t14 = i6ce1f8fa7d5fa41e(l, lid0, t2, t20, t13, x4);
		}
		let t21: R<2>;
		let t22 = bits(&t2);
		if t22.count_ones() <= 2 {
			let t23 = words2(t14);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = regs2(t24);
		} else {
			t21 = i01cb0cf8bccffc5e(l, lid0, t2, x0, t14);
		}
		let t27 = !t21;
		t3 = bsl_r(t2, t27, t3);
	}
	let t28 = live & t3;
	{
		res = bsl_r(t28, t0, res);
		live = live & !t28;
	}
	if any(&live) {
		let t29: R<2>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = words2(x5);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t31[j], 7u32);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			t29 = iac98e9ce7091c25a(l, lid0, live, t35, x5, 7u32);
		}
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `wv_seeds`.
pub(super) unsafe fn i238d28ca1331080b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3 != 3u32;
	if t0 {
		t0 = (x2.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t1 {
		res = 0u32;
		return res;
	}
	if ((x3) == (0u32)) {
		let t2 = i6416d751ff0676a5(l, lid0, live, x1);
		res = (x0.wrapping_add(500usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x3) == (1u32)) {
		res = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
		return res;
	}
	if ((x3) == (2u32)) {
		res = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
		return res;
	}
	let t3 = id97af64fc56f8a79(l, lid0, live, x2);
	res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul(t3);
	return res;
}

/// `wv_count_before`.
pub(super) unsafe fn i239683dbb68a2beb(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<2>, x9: R<2>) -> R<4> {
	let [mut x10, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x4 as usize as u64);
	x10 = iac98e9ce7091c25a(l, lid0, live, t0, x9, 2u32);
	x11 = ib88254ded336d9b3(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x10);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x11, t1);
	let mut t3 = Z4;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat64(0i64 as u64);
		t3 = bsl_w(t4, t6, t3);
	}
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words2(x8);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			let t13 = splat64(x1 as usize as u64);
			t7 = icbe997ebadc373c4(l, lid0, t5, t13, x8);
		}
		let t14 = splat64(arg0 as usize as u64);
		let t15 = ib22974c45b223b2c(l, lid0, t5, t14, x10, x11, t7);
		t3 = bsl_w(t5, t15, t3);
	}
	res = t3;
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

/// `merge_open_items_inner`.
pub(super) unsafe fn i23eb4d87cbae7042(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4c4ae921d2e5a9dc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4c4ae921d2e5a9dc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `change_rows_header_items_n`.
#[inline]
pub(super) unsafe fn i2466e90fdbd8e40f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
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

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i24871e9c6b1eb006(l: &Launch, lid0: u32, x0: u32, mut x1: R<4>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x5 = x2 & 7u32;
	x6 = x2 >> 3;
	x7 = x3.checked_div(8u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		let t0 = i019acc75ad7e3ec8(l, lid0, x1, x8);
		x1 = i0e61047c43d6bf21(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 7))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let t5: R<2> = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<2> = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t8)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x9 = ((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		x9 = if46d1f2ab5c86547(l, lid0, x0, x9, t10);
		let t11 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	res = splat64(x9);
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn i24d851fed0fb3c4f(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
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
		let t6 = i22cef3328d9f3b3f(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = live & !live;
	}
	res
}

/// `ukl_sg_inclusive_sum_total`.
pub(super) unsafe fn i24f139d26e4ebc99(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: &mut R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i6febb20068fdc779(l, lid0, live, x0, x1);
	let t0 = splat(7u32);
	let t1 = id32fa7f0a36c2bff(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
	res = x3;
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
pub(super) unsafe fn i24f7515e5b43807d(l: &Launch, lid0: u32, x0: R<4>, x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = i149db4536e109112(l, lid0, x7, x8);
		if ((x4) as u64 + 7) < ((x8) as u64) {
		} else if (((x4) as u64 + 7) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = live & t2;
			{
				let t4 = x7 + x9;
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(7u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<2> = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<2> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t12)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 8];
	let t18 = words4(x14_0);
	for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[8 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..8 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_level`.
pub(super) unsafe fn i250d549641f36876(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> R<4> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let [mut x9, mut x15, mut x16] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i3235ebf0dfd9f4aa(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8 = t6 + t7;
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = i535f24e69181ae74(l, lid0, live, arg0, x1, x2, x4, t1, x3);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t11 = live;
	let mut t12 = Z2;
	loop {
		let t13 = splat(x10);
		let t14 = clt_r(t13, x7);
		t11 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t11[r], t12[r]), t14[r])));
		if !any(&t11) { break; }
		let mut t15 = Z2;
		let t16: R<2>;
		let t17 = bits(&t11);
		if t17.count_ones() <= 2 {
			let t18 = words2(x6);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t18[j], x10);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			let t22 = splat64(x1 as usize as u64);
			t16 = i6ce1f8fa7d5fa41e(l, lid0, t11, t22, x6, x10);
		}
		x11 = t16;
		let t23: R<2>;
		let t24 = bits(&t11);
		if t24.count_ones() <= 2 {
			let t25 = words2(x11);
			let mut t26 = [0u32; 8];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t25[j]);
				t26[j] = t28;
			}
			t23 = regs2(t26);
		} else {
			let t29 = splat64(x1 as usize as u64);
			t23 = i57573a10148c7564(l, lid0, t11, t29, x11);
		}
		let t30: R<2>;
		let t31 = bits(&t11);
		if t31.count_ones() <= 2 {
			let t32 = words2(t23);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i3abc32d4dd4c7f9e(l, lid0, splat(u32::MAX), t32[j]);
				t33[j] = if t35 { u32::MAX } else { 0 };
			}
			t30 = regs2(t33);
		} else {
			t30 = i9bf1d2051ef4eca5(l, lid0, t11, t23);
		}
		let t36 = t11 & t30;
		if any(&t36) {
			t12 = t12 | t36;
		}
		let t37: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t15[r])));
		if any(&t37) {
			let t38: R<2>;
			let t39 = bits(&t37);
			if t39.count_ones() <= 2 {
				let t40 = words2(x11);
				let mut t41 = [0u32; 8];
				let mut t42 = t39;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t40[j]);
					t41[j] = t43;
				}
				t38 = regs2(t41);
			} else {
				let t44 = splat64(x1 as usize as u64);
				t38 = ic0feac778f5355a9(l, lid0, t37, t44, x11);
			}
			let t45 = splat(4294967295u32);
			let t46 = ceq_r(t38, t45);
			let t47 = t37 & !t46;
			let mut t48: R<2> = t46;
			if any(&t47) {
				let t49: R<2>;
				let t50 = bits(&t47);
				if t50.count_ones() <= 2 {
					let t51 = words2(x11);
					let mut t52 = [0u32; 8];
					let mut t53 = t50;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x1, t51[j]);
						t52[j] = t54;
					}
					t49 = regs2(t52);
				} else {
					let t55 = splat64(x1 as usize as u64);
					t49 = i64766a7a4af7cd88(l, lid0, t47, t55, x11);
				}
				let t56 = splat(255u32);
				let t57 = cne_r(t49, t56);
				t48 = bsl_r(t47, t57, t48);
			}
			let t58 = t37 & t48;
			if any(&t58) {
				t15 = t15 | t58;
			}
			let t59: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t37[r], live[r]), t12[r]), t15[r])));
			if any(&t59) {
				let t60: R<2>;
				let t61 = bits(&t59);
				if t61.count_ones() <= 2 {
					let t62 = words2(x11);
					let mut t63 = [0u32; 8];
					let mut t64 = t61;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x1, t62[j]);
						t63[j] = t65;
					}
					t60 = regs2(t63);
				} else {
					let t66 = splat64(x1 as usize as u64);
					t60 = id903ea0259d66032(l, lid0, t59, t66, x11);
				}
				let t67: R<2>;
				let t68 = bits(&t59);
				if t68.count_ones() <= 2 {
					let t69 = words2(t60);
					let mut t70 = [0u32; 8];
					let mut t71 = t68;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x2, t69[j]);
						t70[j] = vgetq_lane_u32::<0>(t72[0]);
					}
					t67 = regs2(t70);
				} else {
					let t73 = splat64(x2 as usize as u64);
					t67 = i1a46d011370c78c3(l, lid0, t59, t73, t60);
				}
				x12 = t67;
				let t74 = ceq_r(x12, t45);
				let t75 = t59 & !t74;
				let mut t76: R<2> = t74;
				if any(&t75) {
					let t77: R<2>;
					let t78 = bits(&t75);
					if t78.count_ones() <= 2 {
						let t79 = words2(x12);
						let mut t80 = [0u32; 8];
						let mut t81 = t78;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t79[j], 4u32);
							t80[j] = t82;
						}
						t77 = regs2(t80);
					} else {
						let t83 = splat64(x2 as usize as u64);
						t77 = iac98e9ce7091c25a(l, lid0, t75, t83, x12, 4u32);
					}
					let t84 = ceq_r(t77, t45);
					t76 = bsl_r(t75, t84, t76);
				}
				let t85 = t59 & !t76;
				let mut t86: R<2> = t76;
				if any(&t85) {
					let t87: R<2>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = words2(x12);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t89[j], 4u32);
							t90[j] = t92;
						}
						t87 = regs2(t90);
					} else {
						let t93 = splat64(x2 as usize as u64);
						t87 = iac98e9ce7091c25a(l, lid0, t85, t93, x12, 4u32);
					}
					let t94: R<2>;
					let t95 = bits(&t85);
					if t95.count_ones() <= 2 {
						let t96 = words2(t87);
						let mut t97 = [0u32; 8];
						let mut t98 = t95;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x2, t96[j]);
							t97[j] = if t99 { u32::MAX } else { 0 };
						}
						t94 = regs2(t97);
					} else {
						let t100 = splat64(x2 as usize as u64);
						t94 = i8012ae76150c141c(l, lid0, t85, t100, t87);
					}
					let t101 = !t94;
					t86 = bsl_r(t85, t101, t86);
				}
				let t102 = t59 & t86;
				if any(&t102) {
					t15 = t15 | t102;
				}
				let t103: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t59[r], live[r]), t12[r]), t15[r])));
				if any(&t103) {
					let t104: R<2>;
					let t105 = bits(&t103);
					if t105.count_ones() <= 2 {
						let t106 = words2(x11);
						let mut t107 = [0u32; 8];
						let mut t108 = t105;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t106[j]);
							t107[j] = t109;
						}
						t104 = regs2(t107);
					} else {
						let t110 = splat64(x1 as usize as u64);
						t104 = ic0feac778f5355a9(l, lid0, t103, t110, x11);
					}
					let t111 = splat(4u32);
					let t112 = t111 + t104;
					let t113: R<2>;
					let t114 = bits(&t103);
					if t114.count_ones() <= 2 {
						let t115 = words2(t112);
						let mut t116 = [0u32; 8];
						let mut t117 = t114;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t115[j]);
							t116[j] = t118;
						}
						t113 = regs2(t116);
					} else {
						let t119 = splat64(x4 as usize as u64);
						t113 = i3440cf059c1b5924(l, lid0, t103, t119, t1, t112);
					}
					let t120 = ix_on(t103, t113);
					x13 = ld_u32(x4 as *const u8, t120, 1);
					let t121: R<2>;
					let t122 = bits(&t103);
					if t122.count_ones() <= 2 {
						let t123 = words2(x11);
						let mut t124 = [0u32; 8];
						let mut t125 = t122;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t123[j]);
							t124[j] = t126;
						}
						t121 = regs2(t124);
					} else {
						let t127 = splat64(x1 as usize as u64);
						t121 = i781c451ddbdf025e(l, lid0, t103, t127, x11);
					}
					let t128 = splat(2u32);
					let t129 = ceq_r(t121, t128);
					let mut t130 = Z2;
					let t131 = t103 & t129;
					let t132 = t103 & !t129;
					if any(&t131) {
						let t133: R<2>;
						let t134 = bits(&t131);
						if t134.count_ones() <= 2 {
							let t135 = words2(x12);
							let mut t136 = [0u32; 8];
							let mut t137 = t134;
							while t137 != 0 {
								let j = t137.trailing_zeros() as usize;
								t137 &= t137 - 1;
								let t138 = i3d9dd9d1b0982efb(l, lid0, splat(u32::MAX), x2, x3, t135[j]);
								t136[j] = t138;
							}
							t133 = regs2(t136);
						} else {
							let t139 = splat64(x2 as usize as u64);
							t133 = i538fd3036b818fa4(l, lid0, t131, t139, x3, x12);
						}
						t130 = bsl_r(t131, t133, t130);
					}
					{
						t130 = bsl_r(t132, t45, t130);
					}
					x14 = t130;
					let t140 = cne_r(x14, t45);
					let t141 = t103 & t140;
					if any(&t141) {
						let t142: R<4>;
						let t143 = bits(&t141);
						if t143.count_ones() <= 2 {
							let t144 = words2(x14);
							let mut t145 = [0u32; 16];
							let mut t146 = t143;
							while t146 != 0 {
								let j = t146.trailing_zeros() as usize;
								t146 &= t146 - 1;
								let t147 = if9003fe8a505004c(l, lid0, splat(u32::MAX), arg0, x3, t144[j]);
								let t148: u64 = t147 as usize as u64;
								t145[j] = t148 as u32;
								t145[8 + j] = (t148 >> 32) as u32;
							}
							t142 = regs4(t145);
						} else {
							let t149 = splat64(arg0 as usize as u64);
							t142 = i7081fcdaf892b539(l, lid0, t141, t149, x3, x14);
						}
						x16 = t142;
						let t150 = addrs_w(x16, t141);
						let t151: R<2>;
						let t152 = bits(&t141);
						if t152.count_ones() <= 2 {
							let t153 = words4(x16);
							let mut t154 = [0u32; 8];
							let mut t155 = t152;
							while t155 != 0 {
								let j = t155.trailing_zeros() as usize;
								t155 &= t155 - 1;
								let t156 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8);
								t154[j] = t156;
							}
							t151 = regs2(t154);
						} else {
							t151 = i61236e0dd72aa90f(l, lid0, t141, x16);
						}
						let t157 = splat(1u32);
						let t158 = t151 - t157;
						let t159: R<4>;
						let t160 = bits(&t141);
						if t160.count_ones() <= 2 {
							let t161 = words4(x16);
							let t162 = words2(x13);
							let t163 = words2(t158);
							let mut t164 = [0u32; 16];
							let mut t165 = t160;
							while t165 != 0 {
								let j = t165.trailing_zeros() as usize;
								t165 &= t165 - 1;
								let t166 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t161[8 + j] as u64) << 32 | t161[j] as u64) as usize as *const u8, t162[j], t163[j]);
								let t167: u64 = t166 as u64;
								t164[j] = t167 as u32;
								t164[8 + j] = (t167 >> 32) as u32;
							}
							t159 = regs4(t164);
						} else {
							t159 = i1c5ec8f209decd30(l, lid0, t141, x16, x13, t158);
						}
						x15 = bsl_w(t141, t159, x15);
					}
					let t168 = t103 & !t140;
					if any(&t168) {
						let t169: R<2>;
						let t170 = bits(&t168);
						if t170.count_ones() <= 2 {
							let t171 = words2(x11);
							let mut t172 = [0u32; 8];
							let mut t173 = t170;
							while t173 != 0 {
								let j = t173.trailing_zeros() as usize;
								t173 &= t173 - 1;
								let t174 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t171[j]);
								t172[j] = t174;
							}
							t169 = regs2(t172);
						} else {
							let t175 = splat64(x1 as usize as u64);
							t169 = i781c451ddbdf025e(l, lid0, t168, t175, x11);
						}
						let t176: R<2>;
						let t177 = bits(&t168);
						if t177.count_ones() <= 2 {
							let mut t178 = [0u32; 8];
							let mut t179 = t177;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
								t178[j] = t180;
							}
							t176 = regs2(t178);
						} else {
							let t181 = splat64(x4 as usize as u64);
							t176 = i3440cf059c1b5924(l, lid0, t168, t181, t1, t128);
						}
						let t182 = ix_on(t168, t176);
						let t183 = ld_u32(x4 as *const u8, t182, 1);
						let t184: R<2>;
						let t185 = bits(&t168);
						if t185.count_ones() <= 2 {
							let t186 = words2(x12);
							let t187 = words2(t169);
							let t188 = words2(t183);
							let mut t189 = [0u32; 8];
							let mut t190 = t185;
							while t190 != 0 {
								let j = t190.trailing_zeros() as usize;
								t190 &= t190 - 1;
								let t191: *const u8 = ((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(72));
								let t192 = i0b619cb4641d8c1f(l, lid0, splat(u32::MAX), t191, t186[j], t187[j], t188[j] as i32);
								t189[j] = t192;
							}
							t184 = regs2(t189);
						} else {
							t184 = i86ae98130cb60044(l, lid0, t168, t10.as_ptr() as *const u8, 0u32, x12, t169, t183);
						}
						let t193: R<2>;
						let t194 = bits(&t168);
						if t194.count_ones() <= 2 {
							let t195 = words2(x12);
							let mut t196 = [0u32; 8];
							let mut t197 = t194;
							while t197 != 0 {
								let j = t197.trailing_zeros() as usize;
								t197 &= t197 - 1;
								let t198 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t195[j], 1u32);
								t196[j] = t198;
							}
							t193 = regs2(t196);
						} else {
							let t199 = splat64(x2 as usize as u64);
							t193 = iac98e9ce7091c25a(l, lid0, t168, t199, x12, 1u32);
						}
						let t200 = splat(1u32);
						let t201 = t193 - t200;
						let t202 = splat64(arg0 as usize as u64);
						let t203 = ib22974c45b223b2c(l, lid0, t168, t202, t184, x13, t201);
						x15 = bsl_w(t168, t203, x15);
					}
					let t204 = lt64s(x9, x15);
					let t205 = t103 & t204;
					{
						x9 = bsl_w(t205, x15, x9);
					}
				}
			}
		}
		let t206: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t11[r], live[r]), t12[r])));
		let t207 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `same_key`.
pub(super) unsafe fn i2583e14661db0e6b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x2);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = shr64(x1, (4u32.wrapping_mul(x5) as u64) as u32);
		let t4: R<2> = lo(t3);
		let t5 = splat(15u32);
		x6 = t4 & t5;
		let t6 = i6f98b472af8295ac(l, lid0, t0, x0b, x0i, x3, x6);
		let t7 = i6f98b472af8295ac(l, lid0, t0, x0b, x0i, x4, x6);
		let t8 = ne64(t6, t7);
		let t9 = t0 & t8;
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t0 & live;
		let t12 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = live & !live;
	}
	res
}

/// `k0_own`.
pub(super) unsafe fn i25a178ab43344164(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i9555d3234c65c3ee(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x2, t0);
	let t2 = splat(24u32);
	let t3 = x2 + t2;
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0 as *const u8, t4, 1);
	let t6 = splat(8u32);
	let t7 = ceq_r(t5, t6);
	let t8 = t1 & t7;
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		t9 = bsl_r(t10, x2, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	res = t9;
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i25de595641eb1ce0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>) -> R<4> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z2; 16];
	let [mut x4, mut x21, mut x22, mut x23, mut x24] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	x3 = 0u32;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	let t0 = shr64(x4, 32u64 as u32);
	x6 = lo(t0);
	x7 = x6;
	let t1 = splat(18446744072069020081u64 as u32);
	x8 = x7 * t1;
	x9 = x5 ^ x8;
	x10 = R(core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x11 = x9 ^ x10;
	let t2 = splat(18446744071661406827u64 as u32);
	x12 = x11 * t2;
	x13 = R(core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))));
	x14 = x12 ^ x13;
	let t3 = splat(18446744072681074229u64 as u32);
	x15 = x14 * t3;
	x16 = R(core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x17 = x15 ^ x16;
	let t4 = splat(668265263u32);
	x18 = x17 * t4;
	x19 = R(core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	x20 = x18 ^ x19;
	x21 = cat_w(lo(x17), Z2);
	x22 = cat_w(lo(x20), Z2);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `probe_of`.
pub(super) unsafe fn i25ef6d01590825b0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [u8; 184] {
	let mut x4 = [0u8; 184];
	let mut live = k;
	let mut res: [u8; 184] = [0u8; 184];
	if !any(&live) { return res; }
	let t0 = i8bfc50d39f56486c(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 184); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(1u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(x2 as u64);
	let t1 = words4(x3);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x4.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(((t1[8 + j] as u64) << 32 | t1[j] as u64) as i64); }
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 184]).read_unaligned();
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
pub(super) unsafe fn i260430ce61f49ef4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	res = i6416d751ff0676a5(l, lid0, live, t0);
	return res;
}

/// `wave_source_write_items_inner`.
pub(super) unsafe fn i26363b6f28a8463a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = icc63a99b1defb171(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icc63a99b1defb171(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_kind`.
#[inline]
pub(super) unsafe fn i26389103b56b3f6b(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ie6b064f2456bffec(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `st_neg`.
pub(super) unsafe fn i263e13c2604cb973(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	let t6 = splat(1u32);
	let t7 = t5 & t6;
	let t8 = Z2;
	res = cne_r(t7, t8);
	return res;
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i26baeda43a1752b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `wv_outputs`.
pub(super) unsafe fn i26d07d84917cc082(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32, x11: R<4>, x12: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z2; 10];
	let [mut x15, mut x18, mut x23] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t2 = i9bf1d2051ef4eca5(l, lid0, live, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5 = t4 & t3;
		if any(&t5) {
			let t6 = bits(&t3);
			if t6.count_ones() <= 2 {
				let t7 = words4(x11);
				let t8 = words2(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z2;
				i3256699002eb6545(l, lid0, t3, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = bsl_r(t3, t15, res);
		live = live & !t3;
	}
	if any(&live) {
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = regs2(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z2;
			t16 = i3440cf059c1b5924(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words2(t25);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = regs2(t29);
		} else {
			t26 = i5ea6efd146c1e7fe(l, lid0, live, x1, t25);
		}
		let t32 = Z2;
		let t33 = cne_r(t26, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = iota(x8);
			let t36 = i535f24e69181ae74(l, lid0, t34, arg0, x1, x4, x7, t35, x6);
			let t37 = idc543185971f18f7(l, lid0, t34, t36.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = bsl_r(t34, t37, res);
			live = live & !t34;
		}
		if any(&live) {
			let t38: R<2>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 8];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t40[j] = t42;
				}
				t38 = regs2(t40);
			} else {
				let t43 = splat64(x7 as usize as u64);
				let t44 = iota(x8);
				let t45 = splat(1u32);
				t38 = i3440cf059c1b5924(l, lid0, live, t43, t44, t45);
			}
			let t46 = ix_on(live, t38);
			x13 = ld_u32(x7 as *const u8, t46, 1);
			let t47 = iddf31b00df11b380(l, lid0, live, arg0, x2, x13, x3);
			let t48: R<4>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = words2(x13);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t48 = regs4(t51);
			} else {
				t48 = i0f38248479890c42(l, lid0, live, x2, x13);
			}
			x15 = t48;
			x16 = t32;
			let mut t55: bool = x10 == 1u32;
			if !t55 {
				t55 = x10 == 2u32;
			}
			if t55 {
				let t56: R<2>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let t58 = words2(x9);
					let mut t59 = [0u32; 8];
					let mut t60 = t57;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t58[j]);
						t59[j] = t61;
					}
					t56 = regs2(t59);
				} else {
					let t62 = splat64(x1 as usize as u64);
					t56 = ic0feac778f5355a9(l, lid0, live, t62, x9);
				}
				x17 = t56;
				let t63: R<4>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = words4(x15);
					let t66 = words2(x9);
					let mut t67 = [0u32; 16];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t70 = i1d307324dcf4171d(l, lid0, x1, t69, ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t66[j]);
						t67[j] = vgetq_lane_u32::<0>(t70[0]);
						t67[8 + j] = vgetq_lane_u32::<0>(t70[2]);
					}
					t63 = regs4(t67);
				} else {
					let t71 = iota(0u32);
					let t72: R<2> = R(core::array::from_fn(|r| vmulq_u32(t71[r], vdupq_n_u32(168))));
					let t73: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t71[r], vdupq_n_u32(168))));
					let t74 = cat_w(lo(t72), lo(t73));
					let t75 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t74;
					let t76 = cat_w(lo(t75), hi(t75));
					t63 = i16609a38401722cc(l, lid0, live, x1, t76, x15, x7, x8, x9);
				}
				x18 = t63;
				x19 = lo(x18);
				let t77 = shr64(x18, 32u64 as u32);
				x20 = lo(t77);
				let t78: R<2>;
				let t79 = bits(&live);
				if t79.count_ones() <= 2 {
					let t80 = words2(x20);
					let t81 = words2(x19);
					let mut t82 = [0u32; 8];
					let mut t83 = t79;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t85 = i4f3a1ee378bc4d7b(l, lid0, splat(u32::MAX), t84, t80[j], t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t78 = regs2(t82);
				} else {
					t78 = i5c00c37ae9f5d1f3(l, lid0, live, t47.as_ptr() as *const u8, 0u32, x20, x19);
				}
				x21 = t78;
				let mut t86 = live;
				loop {
					let t87 = splat(4294967295u32);
					let t88 = cne_r(x21, t87);
					t86 = t86 & t88;
					if !any(&t86) { break; }
					let t89: R<2>;
					let t90 = bits(&t86);
					if t90.count_ones() <= 2 {
						let t91 = words4(x15);
						let t92 = words2(x9);
						let t93 = words2(x21);
						let mut t94 = [0u32; 8];
						let mut t95 = t90;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t97 = i3dde444c80859b41(l, lid0, x1, t96, ((t91[8 + j] as u64) << 32 | t91[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t92[j], t93[j]);
							t94[j] = vgetq_lane_u32::<0>(t97[0]);
						}
						t89 = regs2(t94);
					} else {
						let t98 = iota(0u32);
						let t99: R<2> = R(core::array::from_fn(|r| vmulq_u32(t98[r], vdupq_n_u32(168))));
						let t100: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t98[r], vdupq_n_u32(168))));
						let t101 = cat_w(lo(t99), lo(t100));
						let t102 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t101;
						let t103 = cat_w(lo(t102), hi(t102));
						t89 = i0541d077dd72c9bb(l, lid0, t86, x1, t103, x15, x7, x8, x9, x21);
					}
					let t104 = t86 & t89;
					{
						let t105 = ne64(x11, splat64(0u64));
						let t106 = t105 & t104;
						if any(&t106) {
							let t107 = x12 + x16;
							let t108 = bits(&t104);
							if t108.count_ones() <= 2 {
								let t109 = words4(x11);
								let t110 = words2(t107);
								let t111 = words2(x17);
								let t112 = words2(x21);
								let mut t113 = t108;
								while t113 != 0 {
									let j = t113.trailing_zeros() as usize;
									t113 &= t113 - 1;
									i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 1i32, t111[j], t112[j]);
								}
							} else {
								let t114 = splat64(x7 as usize as u64);
								let t115 = iota(x8);
								let t116 = splat(1i32 as u32);
								i3256699002eb6545(l, lid0, t104, t114, t115, x11, t107, t116, x17, x21);
							}
						}
						let t117 = x16;
						x16 = x16 - t104;
					}
					let t118 = t86 & live;
					let t119: R<2>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let t121 = words2(x20);
						let t122 = words2(x19);
						let t123 = words2(x21);
						let mut t124 = [0u32; 8];
						let mut t125 = t120;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t127 = i7ee05278b78f67fe(l, lid0, splat(u32::MAX), t126, t121[j], t122[j], t123[j]);
							t124[j] = vgetq_lane_u32::<0>(t127[0]);
						}
						t119 = regs2(t124);
					} else {
						let t128 = iota(0u32);
						let t129: R<2> = R(core::array::from_fn(|r| vmulq_u32(t128[r], vdupq_n_u32(168))));
						let t130: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t128[r], vdupq_n_u32(168))));
						let t131 = cat_w(lo(t129), lo(t130));
						let t132 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t131;
						let t133 = cat_w(lo(t132), hi(t132));
						t119 = i8ed70644e567f219(l, lid0, t118, t133, x20, x19, x21);
					}
					x21 = t119;
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t134: R<4>;
					let t135 = bits(&live);
					if t135.count_ones() <= 2 {
						let t136 = words4(x15);
						let t137 = words2(x9);
						let mut t138 = [0u32; 16];
						let mut t139 = t135;
						while t139 != 0 {
							let j = t139.trailing_zeros() as usize;
							t139 &= t139 - 1;
							let t140: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t141 = i1d307324dcf4171d(l, lid0, x1, t140, ((t136[8 + j] as u64) << 32 | t136[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t137[j]);
							t138[j] = vgetq_lane_u32::<0>(t141[0]);
							t138[8 + j] = vgetq_lane_u32::<0>(t141[2]);
						}
						t134 = regs4(t138);
					} else {
						let t142 = iota(0u32);
						let t143: R<2> = R(core::array::from_fn(|r| vmulq_u32(t142[r], vdupq_n_u32(168))));
						let t144: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t142[r], vdupq_n_u32(168))));
						let t145 = cat_w(lo(t143), lo(t144));
						let t146 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t145;
						let t147 = cat_w(lo(t146), hi(t146));
						t134 = i16609a38401722cc(l, lid0, live, x1, t147, x15, x7, x8, x9);
					}
					x23 = t134;
					x24 = lo(x23);
					let t148 = shr64(x23, 32u64 as u32);
					x25 = lo(t148);
					let t149: R<2>;
					let t150 = bits(&live);
					if t150.count_ones() <= 2 {
						let t151 = words2(x25);
						let t152 = words2(x24);
						let mut t153 = [0u32; 8];
						let mut t154 = t150;
						while t154 != 0 {
							let j = t154.trailing_zeros() as usize;
							t154 &= t154 - 1;
							let t155: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t156 = i4f3a1ee378bc4d7b(l, lid0, splat(u32::MAX), t155, t151[j], t152[j]);
							t153[j] = vgetq_lane_u32::<0>(t156[0]);
						}
						t149 = regs2(t153);
					} else {
						t149 = i5c00c37ae9f5d1f3(l, lid0, live, t47.as_ptr() as *const u8, 0u32, x25, x24);
					}
					x26 = t149;
					let mut t157 = live;
					let mut t158 = Z2;
					loop {
						let t159 = splat(4294967295u32);
						let t160 = cne_r(x26, t159);
						t157 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t157[r], t158[r]), t160[r])));
						if !any(&t157) { break; }
						let t161: R<2>;
						let t162 = bits(&t157);
						if t162.count_ones() <= 2 {
							let t163 = words4(x15);
							let t164 = words2(x9);
							let t165 = words2(x26);
							let mut t166 = [0u32; 8];
							let mut t167 = t162;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t169 = i3dde444c80859b41(l, lid0, x1, t168, ((t163[8 + j] as u64) << 32 | t163[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t164[j], t165[j]);
								t166[j] = vgetq_lane_u32::<0>(t169[0]);
							}
							t161 = regs2(t166);
						} else {
							let t170 = iota(0u32);
							let t171: R<2> = R(core::array::from_fn(|r| vmulq_u32(t170[r], vdupq_n_u32(168))));
							let t172: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t170[r], vdupq_n_u32(168))));
							let t173 = cat_w(lo(t171), lo(t172));
							let t174 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t173;
							let t175 = cat_w(lo(t174), hi(t174));
							t161 = i0541d077dd72c9bb(l, lid0, t157, x1, t175, x15, x7, x8, x9, x26);
						}
						let t176 = t157 & t161;
						if any(&t176) {
							let t177 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = bsl_r(t176, t177, x22);
							t158 = t158 | t176;
						}
						let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t157[r], live[r]), t158[r])));
						let t179: R<2>;
						let t180 = bits(&t178);
						if t180.count_ones() <= 2 {
							let t181 = words2(x25);
							let t182 = words2(x24);
							let t183 = words2(x26);
							let mut t184 = [0u32; 8];
							let mut t185 = t180;
							while t185 != 0 {
								let j = t185.trailing_zeros() as usize;
								t185 &= t185 - 1;
								let t186: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t187 = i7ee05278b78f67fe(l, lid0, splat(u32::MAX), t186, t181[j], t182[j], t183[j]);
								t184[j] = vgetq_lane_u32::<0>(t187[0]);
							}
							t179 = regs2(t184);
						} else {
							let t188 = iota(0u32);
							let t189: R<2> = R(core::array::from_fn(|r| vmulq_u32(t188[r], vdupq_n_u32(168))));
							let t190: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t188[r], vdupq_n_u32(168))));
							let t191 = cat_w(lo(t189), lo(t190));
							let t192 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t191;
							let t193 = cat_w(lo(t192), hi(t192));
							t179 = i8ed70644e567f219(l, lid0, t178, t193, x25, x24, x26);
						}
						x26 = t179;
					}
					let t194: R<2>;
					let t195 = bits(&live);
					if t195.count_ones() <= 2 {
						let t196 = words2(x9);
						let mut t197 = [0u32; 8];
						let mut t198 = t195;
						while t198 != 0 {
							let j = t198.trailing_zeros() as usize;
							t198 &= t198 - 1;
							let t199 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), x1, t196[j]);
							t197[j] = if t199 { u32::MAX } else { 0 };
						}
						t194 = regs2(t197);
					} else {
						let t200 = splat64(x1 as usize as u64);
						t194 = i263e13c2604cb973(l, lid0, live, t200, x9);
					}
					let t201: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x22[r])));
					let t202: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t194[r])));
					let t203 = cne_r(t201, t202);
					let mut t204 = Z2;
					let t205 = live & t203;
					let t206 = live & !t203;
					{
						let t207 = splat(1u32);
						t204 = bsl_r(t205, t207, t204);
					}
					{
						t204 = bsl_r(t206, t32, t204);
					}
					x16 = t204;
				} else {
					let t208: R<2>;
					let t209 = bits(&live);
					if t209.count_ones() <= 2 {
						let t210 = words4(x15);
						let t211 = words2(x9);
						let mut t212 = [0u32; 8];
						let mut t213 = t209;
						while t213 != 0 {
							let j = t213.trailing_zeros() as usize;
							t213 &= t213 - 1;
							let t214: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t215 = ice771fcb7c81a1e2(l, lid0, x1, t214, ((t210[8 + j] as u64) << 32 | t210[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t211[j]);
							t212[j] = vgetq_lane_u32::<0>(t215[0]);
						}
						t208 = regs2(t212);
					} else {
						let t216 = iota(0u32);
						let t217: R<2> = R(core::array::from_fn(|r| vmulq_u32(t216[r], vdupq_n_u32(168))));
						let t218: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t216[r], vdupq_n_u32(168))));
						let t219 = cat_w(lo(t217), lo(t218));
						let t220 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t219;
						let t221 = cat_w(lo(t220), hi(t220));
						t208 = i6bc203a7915a90af(l, lid0, live, x1, t221, x15, x7, x8, x9);
					}
					let mut t222 = Z2;
					let t223 = live & t208;
					let t224 = live & !t208;
					{
						let t225 = splat(1u32);
						t222 = bsl_r(t223, t225, t222);
					}
					{
						t222 = bsl_r(t224, t32, t222);
					}
					x16 = t222;
				}
				let t226 = splat(1u32);
				let t227 = ceq_r(x16, t226);
				let t228 = ne64(x11, splat64(0u64));
				let t229 = t227 & t228;
				let t230 = live & t229;
				{
					let t231 = bits(&t230);
					if t231.count_ones() <= 2 {
						let t232 = words4(x11);
						let t233 = words2(x12);
						let mut t234 = t231;
						while t234 != 0 {
							let j = t234.trailing_zeros() as usize;
							t234 &= t234 - 1;
							i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t232[8 + j] as u64) << 32 | t232[j] as u64) as usize as *const u8, t233[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t235 = splat64(x7 as usize as u64);
						let t236 = iota(x8);
						let t237 = splat(1i32 as u32);
						let t238 = splat(4294967295u32);
						i3256699002eb6545(l, lid0, t230, t235, t236, x11, x12, t237, t238, t32);
					}
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `src_rank`.
pub(super) unsafe fn i26df34839426d350(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = i09ffbc1ed4fc91da(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t15 = Z2;
		let t16 = t9 & t13;
		let t17 = t9 & !t13;
		{
			let t18 = splat(1u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = Z2;
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = x5 + t15;
		x5 = bsl_r(t9, t20, x5);
		let t21 = t9 & live;
		let t22 = splat(1u32);
		let t23 = x6 + t22;
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `rr_string`.
pub(super) unsafe fn i26fa57b6060b8a23(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8f41fb9dc06e62e3(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = id0fda6ac88ec5cb5(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z2);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<2> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z2);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z2;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = words4(t33);
		let t35 = words2(live);
		for j in 0..8 { if t35[j] != 0 { ((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 8];
		let t43 = words4(x4_0);
		let t44 = words2(x4_8);
		let t45 = words2(x4_12);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<2>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 8];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i3e3c10c3adce7187(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = regs2(t48);
		} else {
			t46 = i51fcfb813d3d8df5(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `delta_net_of`.
pub(super) unsafe fn i2742f359704bf3d7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i225409e879c226f2(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<2> = lo(x3);
	x7 = t28 & x6;
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<2>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = words4(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			t35 = ib6e985dd9d3ad122(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z2;
		let t42 = ceq_r(x8, t41);
		let t43 = t29 & t42;
		{
			let t44 = splat(0i32 as u32);
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		let t45 = t29 & live;
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
				let t50 = splat(x10);
				let t51 = clt_r(t50, t49);
				let t52 = t51 & x9;
				t46 = t46 & t52;
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56 = x8 - t55;
				let t57: R<4>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = words4(t54);
					let t60 = words2(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = regs4(t61);
				} else {
					let t65 = splat(x10);
					t57 = i1c5ec8f209decd30(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = id32b86ce211559fa(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = bsl_r(t46, t68, x9);
				let t69 = t46 & live;
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71 = t45 & x9;
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<2>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = words4(t73);
					let t77 = words2(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = regs2(t78);
				} else {
					t74 = i52b2d9e8950f5c65(l, lid0, t71, t73, x7);
				}
				res = bsl_r(t71, t74, res);
				live = live & !t71;
			}
		}
		let t81 = t29 & live;
		let t82 = splat(1u32);
		let t83 = x7 + t82;
		x7 = t83 & x6;
		t29 = t29 & live;
	}
	res
}

/// `clif_f16_column`.
pub(super) unsafe fn i27659de0b5698625(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = x3 * t0;
	let t2 = i04a02a0bfd8b94c1(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = i04a02a0bfd8b94c1(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `chains_names_inner`.
pub(super) unsafe fn i2774cfa3a7683ead(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x16, mut x18] = [Z2; 2];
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ifcad5b58eb78c146(l, lid0, live, t11);
		x14 = 0u32;
		loop {
			if !(x14 < 24u32) { break; }
			let t13 = i5f254c85d9d175fc(l, lid0, live, x12);
			let t14 = ib316ba7b47acd3cf(l, lid0, live, x12, t13.wrapping_sub(24u32).wrapping_add(x14));
			let t15 = i783b7f0ee032e565(l, lid0, live, t14.as_ptr());
			x16 = ie69e4b38b9e0f029(l, lid0, live, t12.as_ptr(), t14.as_ptr(), t15);
			let t16 = splat(4294967295u32);
			let t17 = ceq_r(x16, t16);
			let mut t18 = Z2;
			let t19 = live & t17;
			let t20 = live & !t17;
			{
				let t21 = Z2;
				t18 = bsl_r(t19, t21, t18);
			}
			{
				t18 = bsl_r(t20, x16, t18);
			}
			let t22 = bits(&live);
			if t22 != 0 {
			    let j = 31 - t22.leading_zeros() as usize;
			    (x11.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned(words2(t18)[j]);
			}
			let t23 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		x17 = 0u32;
		loop {
			if !(x17 < 156u32) { break; }
			let t24 = splat(4294967295u32);
			x18 = t24;
			let mut t25: bool = x17 != 0u32;
			if t25 {
				t25 = x17 != 111u32;
			}
			if t25 {
				let t26: u32;
				if ((x17) < (111u32)) {
					t26 = x17.wrapping_sub(1u32);
				} else {
					t26 = x17.wrapping_sub(2u32);
				}
				let t27 = ib316ba7b47acd3cf(l, lid0, live, x12, t26);
				let t28 = i783b7f0ee032e565(l, lid0, live, t27.as_ptr());
				x18 = ie69e4b38b9e0f029(l, lid0, live, t12.as_ptr(), t27.as_ptr(), t28);
			}
			let t29 = ceq_r(x18, t24);
			let mut t30 = Z2;
			let t31 = live & t29;
			let t32 = live & !t29;
			{
				let t33 = Z2;
				t30 = bsl_r(t31, t33, t30);
			}
			{
				t30 = bsl_r(t32, x18, t30);
			}
			let t34 = bits(&live);
			if t34 != 0 {
			    let j = 31 - t34.leading_zeros() as usize;
			    (x11.wrapping_add((576u32.wrapping_add(4u32.wrapping_mul(x17)) as u64) as usize) as *mut u32).write_unaligned(words2(t30)[j]);
			}
			let t35 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		(x11.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(472usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(476usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(480usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(496usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(500usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(508usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(512usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(520usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(528usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `merge_digests_items_inner`.
pub(super) unsafe fn i2775965609d06e3d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i86b8e403b5c03004(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i86b8e403b5c03004(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_semi_scan_items_inner`.
pub(super) unsafe fn i27ad6b4219063be3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i96726926152eab0b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i96726926152eab0b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_min`.
#[inline]
pub(super) unsafe fn i27dadecff22edf84(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `cache_grows`.
#[inline]
pub(super) unsafe fn i27e58c64bb71e7c3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = if6cfa2182ee8fe25(l, lid0, live, x0);
	res = 2u32.wrapping_mul(((x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) > t0;
	return res;
}

/// `k0_args`.
pub(super) unsafe fn i27fe98e5e9352763(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x7, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let mut t3 = Z2;
		let t4 = i8e84bd9ea86c3364(l, lid0, t0, &mut (*x0), x7);
		let t5 = !t4;
		let t6 = t0 & t5;
		if any(&t6) {
			t3 = t3 | t6;
		}
		let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r])));
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = x6 - t7;
			let t10 = sx64(t9);
			let t11 = cat_w(lo(x2), Z2);
			let t12 = cat_w(lo(x7), Z2);
			i571f21e067fb231a(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t11, t8, (-1i32) as i64, t10, t12);
			let mut t13 = t7;
			loop {
				x8 = ie518b4dd7f5e11ce(l, lid0, t13, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t14 = cne_r(x8, t1);
				let t15 = t13 & t14;
				{
					res = bsl_r(t15, x8, res);
					live = live & !t15;
				}
				t13 = t13 & live;
				if any(&t13) {
					let t16 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t13 = t13 & t16;
				}
				if !any(&t13) { break; }
			}
		}
		let t17 = t0 & live;
		let t18 = i6626f76e0bd068db(l, lid0, t17, &mut (*x0), x4, x7);
		x7 = bsl_r(t17, t18, x7);
		t0 = t0 & live;
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = bsl_r(live, t19, res);
		live = live & !live;
	}
	res
}


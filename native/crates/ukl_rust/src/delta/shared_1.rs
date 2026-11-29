//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_vlen`.
pub(super) unsafe fn i005315b70f6ef787(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>) -> u32 {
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

/// `consolidate_digests_items_inner`.
pub(super) unsafe fn i00fb6b1926861496(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					let t11 = iebbc6b3d5dcc47c5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_atom`.
pub(super) unsafe fn i013d0a26c247b8ac(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let mut x9 = [[0u8; 48]; 8];
	let [mut x8, mut x10] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = ic2764825a4ac1ca0(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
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
		loop {
			let t5 = words2(live);
			for j in 0..8 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(0u32);
			let t7 = words2(t6);
			stj_u64(live, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t7[j] as usize * 48));
			let t8 = cat_w(lo(x2), Z2);
			let t9 = words2(t6);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t9[j] as usize * 48));
			let t10 = words2(t6);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t10[j] as usize * 48));
			let t11 = splat64(((-1i32) as i64) as u64);
			let t12 = words2(t6);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words2(t6);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t13[j] as usize * 48));
			let t14 = words2(t6);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t14[j] as usize * 48));
			let t15 = bits(&live);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17: *const u8 = ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t18 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
					let t19 = splat64(t17 as usize as u64);
					i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t18, 1u32, t19);
				}
			} else {
				let t20 = iota(x1i);
				let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(136))));
				let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(136))));
				let t23 = cat_w(lo(t21), lo(t22));
				let t24 = splat64(x1b as usize as u64) + t23;
				let t25 = cat_w(lo(t24), hi(t24));
				let t26: R<2> = R(core::array::from_fn(|r| vmulq_u32(t6[r], vdupq_n_u32(48))));
				let t27: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t6[r], vdupq_n_u32(48))));
				let t28 = cat_w(lo(t26), lo(t27));
				let t29 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t28;
				let t30 = cat_w(lo(t29), hi(t29));
				i6876e7e4e970b30c(l, lid0, live, t25, 1u32, t30);
			}
			if !(0i32 != 0) { break; }
		}
		x10 = i07c9ed3a63b62322(l, lid0, live, &mut (*x0), x5, 30u32);
		let t31 = splat(4294967295u32);
		let t32 = ceq_r(x10, t31);
		let mut t33 = Z2;
		let t34 = live & t32;
		let t35 = live & !t32;
		{
			t33 = bsl_r(t34, t31, t33);
		}
		if any(&t35) {
			let t36 = i3f5adaadc600b6c8(l, lid0, t35, &mut (*x0), x1b, x1i, x2, x3, x10, &mut (*x6));
			t33 = bsl_r(t35, t36, t33);
		}
		res = bsl_r(live, t33, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i016fb6241c03f9e2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i8f38d93e072e3152(l, lid0, live, x0, &mut (*x1), x2);
	res = ibd647075d33c4e84(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
pub(super) unsafe fn i019acc75ad7e3ec8(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = i02ddb411f03190c7(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = i02ddb411f03190c7(l, lid0, t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `merge_xpasses_again_inner`.
pub(super) unsafe fn i0207e84ba0a935b3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = ia64281cdbdba3f28(l, lid0, live, x9);
					}
					if t6 {
						i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i3d9d672e933e7d64(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z2;
					let t12 = live & x10;
					let t13 = live & !x10;
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z2;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<2>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 8];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i56ee55f2c5f6de05(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs2(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i56ee55f2c5f6de05(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn i0248fe9db859430f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = splat64(arg0 as usize as u64);
		let t26 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t27 = ia3e80698c8502d14(l, lid0, live, t25, t26);
		let t28 = ix_on(live, t18);
		let t29 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t28, 40);
		let t30 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t18);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 184);
		let t33 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t34 = t32 * t33;
		let t35 = iabc79fb61febd41e(l, lid0, live, t27, t29, t34);
		let t36 = ix_on(live, t18);
		let t37 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t36, 64);
		let t38 = i64061235876550ca(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t39 = splat(24u32);
		x14 = i027129817c8647d9(l, lid0, live, t37, t39, t38);
		let t40 = clt_r(x9, x14);
		let t41 = live & t40;
		if any(&t41) {
			let t42 = i4b04de308366e025(l, lid0, t41, t21.as_ptr() as *const u8, 0u32);
			let t43 = ix_on(t41, t18);
			let t44 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t43, 64);
			let t45 = ix_on(t41, t18);
			let t46 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t45, 64);
			let t47 = ix_on(t41, t18);
			let t48 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t47, 64);
			let t49 = ix_on(t41, t18);
			let t50 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t49, 64);
			let t51: R<2>;
			let t52 = bits(&t41);
			if t52.count_ones() <= 2 {
				let mut t53 = [0u32; 8];
				let mut t54 = t52;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55: *const u8 = ((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t56 = i09079509f58307b1(l, lid0, splat(u32::MAX), t55);
					t53[j] = t56;
				}
				t51 = regs2(t53);
			} else {
				t51 = i64061235876550ca(l, lid0, t41, t21.as_ptr() as *const u8, 0u32);
			}
			let t57 = bits(&t41);
			if t57.count_ones() <= 2 {
				let t58 = words4(t44);
				let t59 = words4(t46);
				let t60 = words2(t48);
				let t61 = words2(t50);
				let t62 = words2(t51);
				let t63 = words2(x9);
				let mut t64 = t57;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t66 = splat64((((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8) as usize as u64);
					let t67 = splat64((((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8) as usize as u64);
					let t68 = splat(t60[j]);
					let t69 = splat(t61[j]);
					let t70 = splat(t62[j]);
					let t71 = splat(t63[j]);
					i231ef193f122d217(l, lid0, splat(u32::MAX), t65, t66, 24u32, t67, t68, t69, t70, t71);
				}
			} else {
				i609fe9a618d58a8c(l, lid0, t41, t42.as_ptr() as *const u8, 0u32, t44, 24u32, t46, t48, t50, t51, x9);
			}
		}
		let t72 = live & !t40;
		if any(&t72) {
			let t73 = i0281f153c182b400(l, lid0, t72, t14.as_ptr() as *const u8, 0u32, x12);
			let t74 = ibceab667c14e2703(l, lid0, t72, t35.as_ptr() as *const u8, 0u32, t73.as_ptr() as *const u8, 0u32);
			let t75 = ix_on(t72, t18);
			let t76 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t75, 64);
			let t77 = ix_on(t72, t18);
			let t78 = ld_u64((t35.as_ptr() as *const u8) as *const u8, t77, 40);
			let t79 = ix_on(t72, t18);
			let t80 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t79, 40);
			let t81 = ix_on(t72, t18);
			let t82 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t81, 40);
			let t83 = i803995b7480c73df(l, lid0, t72, t14.as_ptr() as *const u8, 0u32);
			let t84 = ix_on(t72, t18);
			let t85 = ld_u32((t83.as_ptr() as *const u8) as *const u8, t84, 184);
			let t86: R<2>;
			let t87 = bits(&t72);
			if t87.count_ones() <= 2 {
				let mut t88 = [0u32; 8];
				let mut t89 = t87;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = ((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t91 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t90);
					t88[j] = t91;
				}
				t86 = regs2(t88);
			} else {
				t86 = i85c279888c4e1613(l, lid0, t72, t21.as_ptr() as *const u8, 0u32);
			}
			let t92 = t85 * t86;
			let t93 = x9 - x14;
			let t94 = bits(&t72);
			if t94.count_ones() <= 2 {
				let t95 = words4(t76);
				let t96 = words4(t78);
				let t97 = words2(t80);
				let t98 = words2(t82);
				let t99 = words2(t92);
				let t100 = words2(t93);
				let mut t101 = t94;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102: *const u8 = ((t74.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t103 = splat64((((t95[8 + j] as u64) << 32 | t95[j] as u64) as usize as *const u8) as usize as u64);
					let t104 = splat64((((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8) as usize as u64);
					let t105 = splat(t97[j]);
					let t106 = splat(t98[j]);
					let t107 = splat(t99[j]);
					let t108 = splat(t100[j]);
					i4439ea0327d26e43(l, lid0, splat(u32::MAX), t102, t103, 32u32, t104, t105, t106, t107, t108);
				}
			} else {
				id5e5f6fffe613e3f(l, lid0, t72, t74.as_ptr() as *const u8, 0u32, t76, 32u32, t78, t80, t82, t92, t93);
			}
		}
	}
}

/// `merge_sketch_items_inner`.
pub(super) unsafe fn i025d534ce3922c60(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					let t11 = i7e343eb2609bfc35(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_sort_items`.
pub(super) unsafe fn i027129817c8647d9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	let t2 = lda_u32(t1, live);
	let t3 = clt_r(t2, x2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x2, t4);
	}
	{
		let t7 = Z2;
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `ix_of`.
pub(super) unsafe fn i0281f153c182b400(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> [[u8; 200]; 8] {
	let mut x2 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i803995b7480c73df(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i7e9ddf756fd72bc6(l, lid0, live, x1);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on(live, t3);
	let t6 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = if7097fcf22841b78(l, lid0, live, x1, t6);
	let t8 = words2(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on(live, t3);
	let t10 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat(8u32);
	let t12 = t10 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x1 + cat_w(t13, Z2);
	let t15 = lda_u32(t14, live);
	let t16 = words2(t3);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words2(t3);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t3);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t20, 200);
		let t22 = ix_on(t19, t3);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t22, 200);
		let t24 = clt_r(t21, t23);
		t19 = t19 & t24;
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t3);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28 = t26 * t27;
		let t29 = words2(t3);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline]
pub(super) unsafe fn i02ddb411f03190c7(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = words2(x0);
	let t1 = splat(x1 & 7u32);
	let t2 = words2(t1);
	let mut t3 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some((j ^ t2[j] as usize) & 7) { Some(s) if (255u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs2(t3);
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i030a943bcd05b64a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = 1u32.wrapping_add(x2);
	x5 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = t3 * x4;
	let t5 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = t5 & x6;
	let t6 = eq64(x7, x6);
	let mut t7 = Z4;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = x2.wrapping_add(1u32);
		let t11 = i42df04e4aa0347fb(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i034182bf913c0109(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i391f10ed26b99b27(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `merge_seal_inner`.
pub(super) unsafe fn i037b5349994fd26d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = ie237a1a96c1a4737(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t26 = !t25;
		let t27 = live & t26;
		if any(&t27) {
			let t28 = bits(&t27);
			if t28.count_ones() <= 2 {
				let t29 = words4(x12);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t32 = splat64((((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8) as usize as u64);
					if12323391a6840a2(l, lid0, splat(u32::MAX), t31, t32);
				}
			} else {
				i442771ac1d4c7d5b(l, lid0, t27, t14.as_ptr() as *const u8, 0u32, x12);
			}
		}
		let t33 = splat64(0u64);
		i3099b3cd6604a283(l, lid0, live, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, x12, t33);
	}
}

/// `live_row`.
pub(super) unsafe fn i039e7fb5753b0f34(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 40);
		let t6 = i4f33b62979af996e(l, lid0, t0, t5, x3);
		x5 = i46eb0ab2f15af629(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = t0 & t7;
		let mut t9: R<2> = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 40);
			let t12 = i80154c83341df328(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = t0 & t9;
		{
			res = bsl_r(t13, x5, res);
			live = live & !t13;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t16, 64);
		}
		let t17 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i045bb557640c7e01(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i557daf38e73c8728(l, lid0, live, x0, x1, x2);
	let t1 = i863d58e2cddbc513(l, lid0, live, x0, t0);
	res = ia8d4ec6981617ebc(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i04a02a0bfd8b94c1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `rel_open`.
pub(super) unsafe fn i04cd73b29180e8f9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>, x5: bool) -> R<2> {
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x13] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x3 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x6 = lda_u32(t3, live);
	let t4 = splat(1u32);
	let t5 = cgt_r(x6, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		t6 = bsl_r(t7, x6, t6);
	}
	{
		t6 = bsl_r(t8, t4, t6);
	}
	x7 = t6;
	let t9 = splat(16u32);
	let t10 = cgt_r(x4, t9);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		t11 = bsl_r(t12, x4, t11);
	}
	{
		t11 = bsl_r(t13, t9, t11);
	}
	x8 = t11;
	let t14 = t9 * x7;
	let t15 = splat(8u32);
	x9 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t14, t15);
	let t16 = splat(120u32);
	let t17 = t16 * x8;
	x10 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t17, t15);
	let t18 = splat(4294967295u32);
	let t19 = ceq_r(x9, t18);
	let t20 = ceq_r(x10, t18);
	let t21 = t19 | t20;
	let t22 = live & t21;
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = live & !t22;
	}
	if any(&live) {
		x11 = 0u32;
		let mut t24 = live;
		loop {
			let t25 = splat(x11);
			let t26 = clt_r(t25, x6);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			let t27 = splat(16u32.wrapping_mul(x11));
			let t28 = x9 + t27;
			let t29: R<2> = lo(t28);
			let t30 = x0 + cat_w(t29, Z2);
			let t31 = splat64(9223372036854775807i64 as u64);
			sta_u64(t30, t24, t31);
			let t32 = splat(16u32.wrapping_mul(x11));
			let t33 = x9 + t32;
			let t34 = t33 + t15;
			let t35: R<2> = lo(t34);
			let t36 = x0 + cat_w(t35, Z2);
			let t37 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			sta_u64(t36, t24, t37);
			let t38 = t24 & live;
			let t39 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			let t40 = t16 * x8;
			let t41 = splat(x12);
			let t42 = clt_r(t41, t40);
			let t43 = t42 & live;
			if !any(&t43) { break; }
			let t44 = splat(x12);
			let t45 = x10 + t44;
			let t46: R<2> = lo(t45);
			let t47 = x0 + cat_w(t46, Z2);
			let t48 = splat64(0u64);
			sta_u64(t47, live, t48);
			x12 = x12.wrapping_add(8u32);
		}
		let t49 = x3 + t16;
		let t50 = bits(&live);
		if t50.count_ones() <= 2 {
			let t51 = words4(x0);
			let t52 = words2(t49);
			let t53 = words2(x9);
			let t54 = words2(x6);
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = splat64((((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8) as usize as u64);
				let t57 = splat(t52[j]);
				let t58 = splat(t53[j]);
				let t59 = splat(t54[j]);
				i50b1cfffbbf9ec63(l, lid0, splat(u32::MAX), t56, t57, t58, t59, 8u32);
			}
		} else {
			i50b1cfffbbf9ec63(l, lid0, live, x0, t49, x9, x6, 8u32);
		}
		let t60 = splat(112u32);
		let t61 = x3 + t60;
		let t62 = bits(&live);
		if t62.count_ones() <= 2 {
			let t63 = words4(x0);
			let t64 = words2(t61);
			let t65 = words2(x10);
			let t66 = words2(x8);
			let mut t67 = t62;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				let t68 = splat64((((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8) as usize as u64);
				let t69 = splat(t64[j]);
				let t70 = splat(t65[j]);
				let t71 = splat(t66[j]);
				i50b1cfffbbf9ec63(l, lid0, splat(u32::MAX), t68, t69, t70, t71, 8u32);
			}
		} else {
			i50b1cfffbbf9ec63(l, lid0, live, x0, t61, x10, x8, 8u32);
		}
		if x5 {
			let t72 = t15 * x7;
			x13 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t72, t15);
			let t73 = ceq_r(x13, t18);
			let t74 = live & t73;
			{
				let t75 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t74, t75, res);
				live = live & !t74;
			}
			if any(&live) {
				x14 = 0u32;
				let mut t76 = live;
				loop {
					let t77 = splat(x14);
					let t78 = clt_r(t77, x7);
					t76 = t76 & t78;
					if !any(&t76) { break; }
					let t79 = splat(8u32.wrapping_mul(x14));
					let t80 = x13 + t79;
					let t81: R<2> = lo(t80);
					let t82 = x0 + cat_w(t81, Z2);
					let t83 = splat64(0u64);
					sta_u64(t82, t76, t83);
					let t84 = t76 & live;
					let t85 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t86 = splat(216u32);
				let t87 = x3 + t86;
				let t88 = t15 * x6;
				let t89 = bits(&live);
				if t89.count_ones() <= 2 {
					let t90 = words4(x0);
					let t91 = words2(t87);
					let t92 = words2(x13);
					let t93 = words2(t88);
					let mut t94 = t89;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = splat64((((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8) as usize as u64);
						let t96 = splat(t91[j]);
						let t97 = splat(t92[j]);
						let t98 = splat(t93[j]);
						i50b1cfffbbf9ec63(l, lid0, splat(u32::MAX), t95, t96, t97, t98, 1u32);
					}
				} else {
					i50b1cfffbbf9ec63(l, lid0, live, x0, t87, x13, t88, 1u32);
				}
			}
		}
		if any(&live) {
			let t99 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t99, res);
			live = live & !live;
		}
	}
	res
}

/// `atom_hash`.
pub(super) unsafe fn i04ec4068530168dd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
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
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 24);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i8d0de21a9f7d6018(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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
						let t33 = splat64((t29[8 + j] as u64) << 32 | t29[j] as u64);
						let t34 = splat64((t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t35 = i0a4e63736ece0b4f(l, lid0, splat(u32::MAX), t33, t34);
						t31[j] = vgetq_lane_u32::<0>(t35[0]);
						t31[8 + j] = vgetq_lane_u32::<0>(t35[2]);
					}
					t27 = regs4(t31);
				} else {
					t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				}
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t36 = t10 & live;
			let t37 = x7;
			x7 = x7.wrapping_add(1u32);
			let t38 = x6;
			x6 = x6 - t36;
		}
	}
	let t39: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t40 = cne_r(t39, t3);
	let t41 = live & t40;
	{
		let t42: R<4>;
		let t43 = bits(&t41);
		if t43.count_ones() <= 2 {
			let t44 = words4(x1);
			let t45 = words4(x2);
			let mut t46 = [0u32; 16];
			let mut t47 = t43;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = splat64((t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t49 = splat64((t45[8 + j] as u64) << 32 | t45[j] as u64);
				let t50 = i0a4e63736ece0b4f(l, lid0, splat(u32::MAX), t48, t49);
				t46[j] = vgetq_lane_u32::<0>(t50[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t50[2]);
			}
			t42 = regs4(t46);
		} else {
			t42 = i0a4e63736ece0b4f(l, lid0, t41, x1, x2);
		}
		x1 = bsl_w(t41, t42, x1);
	}
	let t51 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t51);
	return res;
}

/// `merge_place_items_n`.
pub(super) unsafe fn i0517150ac4f97e9d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = ie237a1a96c1a4737(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i056be3fb65013fa6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 56);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 56);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 56);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 56);
		let t47: R<2>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = words4(t44);
			let t50 = words2(x2);
			let t51 = words2(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = splat64((((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8) as usize as u64);
				let t55 = splat(t50[j]);
				let t56 = splat(t51[j]);
				let t57 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t54, t55, t56, 4u32);
				t52[j] = vgetq_lane_u32::<0>(t57[0]);
			}
			t47 = regs2(t52);
		} else {
			t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t58 = splat(4294967295u32);
		let t59 = ceq_r(x4, t58);
		let t60 = t42 & t59;
		{
			res = bsl_r(t60, t58, res);
			live = live & !t60;
		}
	}
	if any(&live) {
		let t61 = ix_on(live, t0);
		let t62 = ld_u64(x0b as *const u8, t61, 56);
		let t63: R<2>;
		let t64 = bits(&live);
		if t64.count_ones() <= 2 {
			let t65 = words4(t62);
			let t66 = words2(x3);
			let t67 = words2(x4);
			let mut t68 = [0u32; 8];
			let mut t69 = t64;
			while t69 != 0 {
				let j = t69.trailing_zeros() as usize;
				t69 &= t69 - 1;
				let t70 = splat64((((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8) as usize as u64);
				let t71 = splat(t66[j]);
				let t72 = splat(t67[j]);
				let t73 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t70, t71, t72);
				t68[j] = vgetq_lane_u32::<0>(t73[0]);
			}
			t63 = regs2(t68);
		} else {
			t63 = i3e28a35b8784092f(l, lid0, live, t62, x3, x4);
		}
		x6 = t63;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t74 = splat(4294967295u32);
		let t75 = ceq_r(x6, t74);
		let t76 = live & t75;
		{
			res = bsl_r(t76, t74, res);
			live = live & !t76;
		}
		if any(&live) {
			let t77 = splat(55296u32);
			let t78 = cge_r(x6, t77);
			let t79 = splat(56320u32);
			let t80 = clt_r(x6, t79);
			let t81 = t78 & t80;
			let t82 = splat(1u32);
			let t83 = x5 + t82;
			let t84 = ix_on(live, t0);
			let t85 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t84, 56);
			let t86 = clt_r(t83, t85);
			let t87 = t81 & t86;
			let t88 = ix_on(live, t0);
			let t89 = ld_u64(x0b as *const u8, t88, 56);
			let t90: R<2> = lo(x5);
			let t91 = t89 + cat_w(t90, Z2);
			let t92 = lda_u8(t91, live);
			let t93 = splat(92i32 as u32);
			let t94 = ceq_r(t92, t93);
			let t95 = t87 & t94;
			let t96 = ix_on(live, t0);
			let t97 = ld_u64(x0b as *const u8, t96, 56);
			let t98 = x5 + t82;
			let t99: R<2> = lo(t98);
			let t100 = t97 + cat_w(t99, Z2);
			let t101 = lda_u8(t100, live);
			let t102 = splat(117i32 as u32);
			let t103 = ceq_r(t101, t102);
			let t104 = t95 & t103;
			let t105 = live & t104;
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 56);
				let t108 = splat(2u32);
				let t109 = x5 + t108;
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 56);
				let t112: R<2>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = words4(t107);
					let t115 = words2(t109);
					let t116 = words2(t111);
					let mut t117 = [0u32; 8];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = splat64((((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8) as usize as u64);
						let t120 = splat(t115[j]);
						let t121 = splat(t116[j]);
						let t122 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t119, t120, t121, 4u32);
						t117[j] = vgetq_lane_u32::<0>(t122[0]);
					}
					t112 = regs2(t117);
				} else {
					t112 = ia06205cb649db67e(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t123 = ceq_r(x7, t74);
				let mut t124 = Z2;
				let t125 = t105 & t123;
				let t126 = t105 & !t123;
				{
					t124 = bsl_r(t125, t74, t124);
				}
				if any(&t126) {
					let t127 = ix_on(t126, t0);
					let t128 = ld_u64(x0b as *const u8, t127, 56);
					let t129 = x5 + t108;
					let t130: R<2>;
					let t131 = bits(&t126);
					if t131.count_ones() <= 2 {
						let t132 = words4(t128);
						let t133 = words2(t129);
						let t134 = words2(x7);
						let mut t135 = [0u32; 8];
						let mut t136 = t131;
						while t136 != 0 {
							let j = t136.trailing_zeros() as usize;
							t136 &= t136 - 1;
							let t137 = splat64((((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8) as usize as u64);
							let t138 = splat(t133[j]);
							let t139 = splat(t134[j]);
							let t140 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t137, t138, t139);
							t135[j] = vgetq_lane_u32::<0>(t140[0]);
						}
						t130 = regs2(t135);
					} else {
						t130 = i3e28a35b8784092f(l, lid0, t126, t128, t129, x7);
					}
					t124 = bsl_r(t126, t130, t124);
				}
				x8 = t124;
				let t141 = cge_r(x8, t79);
				let t142 = splat(57344u32);
				let t143 = clt_r(x8, t142);
				let t144 = t141 & t143;
				let t145 = t105 & t144;
				if any(&t145) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t145, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t146 = x6 - t77;
					let t147: R<2> = R(core::array::from_fn(|r| vshlq_u32(t146[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t148 = splat(65536u32);
					let t149 = t148 + t147;
					let t150 = x8 - t79;
					let t151 = t149 + t150;
					res = bsl_r(t145, t151, res);
					live = live & !t145;
				}
			}
			if any(&live) {
				let t152: R<2>;
				let t153 = bits(&live);
				if t153.count_ones() <= 2 {
					let t154 = words2(x6);
					let mut t155 = [0u32; 8];
					let mut t156 = t153;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157 = splat(t154[j]);
						let t158 = i39de85c81bc55f60(l, lid0, splat(u32::MAX), t157);
						t155[j] = vgetq_lane_u32::<0>(t158[0]);
					}
					t152 = regs2(t155);
				} else {
					t152 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t159 = Z2;
				let t160 = live & t152;
				let t161 = live & !t152;
				{
					t159 = bsl_r(t160, x6, t159);
				}
				{
					t159 = bsl_r(t161, t74, t159);
				}
				res = bsl_r(live, t159, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `layer_kills_n`.
#[inline]
pub(super) unsafe fn i06218dd8127fbf70(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = i4a899bcd0288cc4e(l, lid0, live, t0);
	let t2 = ied1a1717c6a5b3c8(l, lid0, live, t0);
	res = t1 - t2;
	return res;
}

/// `k_arity`.
pub(super) unsafe fn i0688f9e0db7e786f(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> R<2> {
	let mut x1 = [[0u8; 32]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
	let t1 = splat(3u32);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 32));
	let t4 = splat(6u32);
	let t5 = words2(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 32));
	let t6 = words2(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t6[j] as usize * 32));
	let t7 = words2(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t7[j] as usize * 32));
	let t8 = words2(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t8[j] as usize * 32));
	let t9 = words2(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t9[j] as usize * 32));
	let t10 = splat(2u32);
	let t11 = words2(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t11[j] as usize * 32));
	let t12 = words2(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t12[j] as usize * 32));
	let t13 = ix_on(live, t2);
	res = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u8, t13, 32);
	return res;
}

/// `clif_rel_key_mix`.
pub(super) unsafe fn i06d6c318889a1118(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<4>, x3: R<4>) -> R<4> {
	let mut x4: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z4; 6];
	let mut live = k;
	let mut res = Z4;
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64(11400714819323198485u64);
	x9 = shr64(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn i07563fa947a53de0(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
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

/// `rr_child`.
pub(super) unsafe fn i07c9ed3a63b62322(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i5cc56717bc2e52cd(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i95888dc5adfb760e(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = i34e6a310e51cb9a3(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `k0_walk`.
pub(super) unsafe fn i0895fc0fdae5dd26(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x10 = [[0u8; 24]; 8];
	let mut x21 = [[0u8; 48]; 8];
	let mut x24 = [[0u8; 48]; 8];
	let mut x4: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [Z2; 15];
	let [mut x8, mut x14] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia49a949f22bb0a3f(l, lid0, live, &mut (*x0), x2);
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
		x7 = i5cc56717bc2e52cd(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = t9 & t10;
			if !any(&t9) { break; }
			let t11 = i95888dc5adfb760e(l, lid0, t9, &mut (*x0), x7);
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
			x7 = i34e6a310e51cb9a3(l, lid0, t20, &mut (*x0), x2, x7);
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
			let t27 = i07c9ed3a63b62322(l, lid0, live, &mut (*x0), x5, 29u32);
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
				let t33 = i07c9ed3a63b62322(l, lid0, live, &mut (*x0), x2, 28u32);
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
						x9 = ic2764825a4ac1ca0(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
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
							let t43 = words2(live);
							for j in 0..8 { if t43[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t44 = iota(0u32);
							let t45 = words2(t44);
							stj_u64(live, (*x0)[21], |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 24));
							let t46 = cat_w(lo(x2), Z2);
							let t47 = words2(t44);
							stj_u64(live, t46, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t47[j] as usize * 24));
							let t48 = words2(t44);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t48[j] as usize * 24));
							let t49 = bits(&live);
							if t49.count_ones() <= 2 {
								let mut t50 = t49;
								while t50 != 0 {
									let j = t50.trailing_zeros() as usize;
									t50 &= t50 - 1;
									let t51: *const u8 = ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t52 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
									let t53 = splat64(t51 as usize as u64);
									i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t52, 0u32, t53);
								}
							} else {
								let t54 = iota(x1i);
								let t55: R<2> = R(core::array::from_fn(|r| vmulq_u32(t54[r], vdupq_n_u32(136))));
								let t56: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t54[r], vdupq_n_u32(136))));
								let t57 = cat_w(lo(t55), lo(t56));
								let t58 = splat64(x1b as usize as u64) + t57;
								let t59 = cat_w(lo(t58), hi(t58));
								let t60: R<2> = R(core::array::from_fn(|r| vmulq_u32(t44[r], vdupq_n_u32(24))));
								let t61: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t44[r], vdupq_n_u32(24))));
								let t62 = cat_w(lo(t60), lo(t61));
								let t63 = splat64((x10.as_mut_ptr() as *const u8) as usize as u64) + t62;
								let t64 = cat_w(lo(t63), hi(t63));
								i6876e7e4e970b30c(l, lid0, live, t59, 0u32, t64);
							}
							if !(0i32 != 0) { break; }
						}
						x11 = i07c9ed3a63b62322(l, lid0, live, &mut (*x0), x5, 30u32);
						let t65 = cne_r(x11, t7);
						let t66 = live & t65;
						if any(&t66) {
							let mut t67 = t66;
							loop {
								let t68 = splat64(((-1i32) as i64) as u64);
								x12 = i3f5adaadc600b6c8(l, lid0, t67, &mut (*x0), x1b, x1i, x2, t68, x11, &mut (*x3));
								let t69 = cne_r(x12, t7);
								let t70 = t67 & t69;
								{
									res = bsl_r(t70, x12, res);
									live = live & !t70;
								}
								t67 = t67 & live;
								if any(&t67) {
									let t71 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t67 = t67 & t71;
								}
								if !any(&t67) { break; }
							}
						}
						if any(&live) {
							x13 = i07c9ed3a63b62322(l, lid0, live, &mut (*x0), x2, 27u32);
							let t72 = ceq_r(x13, t7);
							let t73 = live & t72;
							{
								res = bsl_r(t73, t7, res);
								live = live & !t73;
							}
							if any(&live) {
								let t74 = ia49a949f22bb0a3f(l, lid0, live, &mut (*x0), x13);
								let t75 = splat(23u32);
								let t76 = cne_r(t74, t75);
								let t77 = live & t76;
								if any(&t77) {
									let mut t78 = t77;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t78, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t79 = splat(8u32);
										res = bsl_r(t78, t79, res);
										live = live & !t78;
										t78 = t78 & live;
										if any(&t78) {
											let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t78 = t78 & t80;
										}
										if !any(&t78) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									x15 = i5cc56717bc2e52cd(l, lid0, live, &mut (*x0), x13);
									let mut t81 = live;
									loop {
										let t82 = cne_r(x15, t7);
										t81 = t81 & t82;
										if !any(&t81) { break; }
										let mut t83 = Z2;
										let t84 = ic5ed237f336de9ae(l, lid0, t81, &mut (*x0), x15);
										let t85 = !t84;
										let t86 = t81 & t85;
										if any(&t86) {
											t83 = t83 | t86;
										}
										let t87: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t81[r], live[r]), t83[r])));
										if any(&t87) {
											x16 = ia49a949f22bb0a3f(l, lid0, t87, &mut (*x0), x15);
											let t88 = splat(25u32);
											let t89 = ceq_r(x16, t88);
											let t90 = t87 & t89;
											if any(&t90) {
												let mut t91 = t90;
												loop {
													let t92 = (*x0)[22];
													x17 = i013d0a26c247b8ac(l, lid0, t91, &mut (*x0), x1b, x1i, x2, x14, t92, x15, &mut (*x3));
													let t93 = cne_r(x17, t7);
													let t94 = t91 & t93;
													{
														res = bsl_r(t94, x17, res);
														live = live & !t94;
													}
													t91 = t91 & live;
													if any(&t91) {
														let t95 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t91 = t91 & t95;
													}
													if !any(&t91) { break; }
												}
											}
											let t96 = t87 & !t89;
											if any(&t96) {
												let t97 = splat(26u32);
												let t98 = ceq_r(x16, t97);
												let t99 = t96 & t98;
												if any(&t99) {
													x18 = i07c9ed3a63b62322(l, lid0, t99, &mut (*x0), x15, 33u32);
													let t100 = ceq_r(x18, t7);
													let t101 = t99 & t100;
													if any(&t101) {
														let mut t102 = t101;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t102, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t103 = splat(9u32);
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
													let t105: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t99[r], live[r]), t83[r])));
													if any(&t105) {
														let t106 = ia49a949f22bb0a3f(l, lid0, t105, &mut (*x0), x18);
														let t107 = cne_r(t106, t88);
														let t108 = t105 & t107;
														if any(&t108) {
															let mut t109 = t108;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t109, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t110 = splat(10u32);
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
														let t112: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t105[r], live[r]), t83[r])));
														if any(&t112) {
															let mut t113 = t112;
															loop {
																let t114 = (*x0)[23];
																x19 = i013d0a26c247b8ac(l, lid0, t113, &mut (*x0), x1b, x1i, x2, x14, t114, x18, &mut (*x3));
																let t115 = cne_r(x19, t7);
																let t116 = t113 & t115;
																{
																	res = bsl_r(t116, x19, res);
																	live = live & !t116;
																}
																t113 = t113 & live;
																if any(&t113) {
																	let t117 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t113 = t113 & t117;
																}
																if !any(&t113) { break; }
															}
														}
													}
												}
												let t118 = t96 & !t98;
												if any(&t118) {
													let t119 = splat(27u32);
													let t120 = ceq_r(x16, t119);
													let t121 = t118 & t120;
													if any(&t121) {
														x20 = i07c9ed3a63b62322(l, lid0, t121, &mut (*x0), x15, 35u32);
														let t122 = ceq_r(x20, t7);
														let t123 = t121 & t122;
														if any(&t123) {
															let mut t124 = t123;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t124, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t125 = splat(11u32);
																res = bsl_r(t124, t125, res);
																live = live & !t124;
																t124 = t124 & live;
																if any(&t124) {
																	let t126 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t124 = t124 & t126;
																}
																if !any(&t124) { break; }
															}
														}
														let t127: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t121[r], live[r]), t83[r])));
														if any(&t127) {
															loop {
																let t128 = words2(t127);
																for j in 0..8 { if t128[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t129 = iota(0u32);
																let t130 = words2(t129);
																stj_u64(t127, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t130[j] as usize * 48));
																let t131 = cat_w(lo(x2), Z2);
																let t132 = words2(t129);
																stj_u64(t127, t131, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t132[j] as usize * 48));
																let t133 = words2(t129);
																stj_u64(t127, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t133[j] as usize * 48));
																let t134 = splat64(((-1i32) as i64) as u64);
																let t135 = words2(t129);
																stj_u64(t127, t134, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t135[j] as usize * 48));
																let t136 = words2(t129);
																stj_u64(t127, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t136[j] as usize * 48));
																let t137 = i232802f0db455027(l, lid0, t127, &mut (*x0), x20);
																let t138 = words2(t129);
																stj_u64(t127, t137, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t138[j] as usize * 48));
																let t139 = bits(&t127);
																if t139.count_ones() <= 2 {
																	let mut t140 = t139;
																	while t140 != 0 {
																		let j = t140.trailing_zeros() as usize;
																		t140 &= t140 - 1;
																		let t141: *const u8 = ((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
																		let t142 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
																		let t143 = splat64(t141 as usize as u64);
																		i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t142, 1u32, t143);
																	}
																} else {
																	let t144 = iota(x1i);
																	let t145: R<2> = R(core::array::from_fn(|r| vmulq_u32(t144[r], vdupq_n_u32(136))));
																	let t146: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t144[r], vdupq_n_u32(136))));
																	let t147 = cat_w(lo(t145), lo(t146));
																	let t148 = splat64(x1b as usize as u64) + t147;
																	let t149 = cat_w(lo(t148), hi(t148));
																	let t150: R<2> = R(core::array::from_fn(|r| vmulq_u32(t129[r], vdupq_n_u32(48))));
																	let t151: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t129[r], vdupq_n_u32(48))));
																	let t152 = cat_w(lo(t150), lo(t151));
																	let t153 = splat64((x21.as_mut_ptr() as *const u8) as usize as u64) + t152;
																	let t154 = cat_w(lo(t153), hi(t153));
																	i6876e7e4e970b30c(l, lid0, t127, t149, 1u32, t154);
																}
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t155 = t127;
															loop {
																let t156 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t155 = t155 & t156;
																if !any(&t155) { break; }
																let t157: u32;
																if ((x22) == (0u32)) {
																	t157 = 34u32;
																} else {
																	t157 = 36u32;
																}
																x23 = i07c9ed3a63b62322(l, lid0, t155, &mut (*x0), x15, t157);
																let t158 = ceq_r(x23, t7);
																let t159 = t155 & t158;
																if any(&t159) {
																	let mut t160 = t159;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t160, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t161 = splat(12u32);
																		res = bsl_r(t160, t161, res);
																		live = live & !t160;
																		t160 = t160 & live;
																		if any(&t160) {
																			let t162 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t160 = t160 & t162;
																		}
																		if !any(&t160) { break; }
																	}
																}
																let t163 = t155 & live;
																if any(&t163) {
																	loop {
																		let t164 = words2(t163);
																		for j in 0..8 { if t164[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t165 = iota(0u32);
																		let t166 = words2(t165);
																		stj_u64(t163, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t166[j] as usize * 48));
																		let t167 = cat_w(lo(x2), Z2);
																		let t168 = words2(t165);
																		stj_u64(t163, t167, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t168[j] as usize * 48));
																		let t169 = words2(t165);
																		stj_u64(t163, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t169[j] as usize * 48));
																		let t170 = splat64(((-1i32) as i64) as u64);
																		let t171 = words2(t165);
																		stj_u64(t163, t170, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t171[j] as usize * 48));
																		let t172 = splat64((x22 as i64) as u64);
																		let t173 = words2(t165);
																		stj_u64(t163, t172, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t173[j] as usize * 48));
																		let t174 = cat_w(lo(x23), Z2);
																		let t175 = words2(t165);
																		stj_u64(t163, t174, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t175[j] as usize * 48));
																		let t176 = bits(&t163);
																		if t176.count_ones() <= 2 {
																			let mut t177 = t176;
																			while t177 != 0 {
																				let j = t177.trailing_zeros() as usize;
																				t177 &= t177 - 1;
																				let t178: *const u8 = ((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
																				let t179 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
																				let t180 = splat64(t178 as usize as u64);
																				i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t179, 2u32, t180);
																			}
																		} else {
																			let t181 = iota(x1i);
																			let t182: R<2> = R(core::array::from_fn(|r| vmulq_u32(t181[r], vdupq_n_u32(136))));
																			let t183: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t181[r], vdupq_n_u32(136))));
																			let t184 = cat_w(lo(t182), lo(t183));
																			let t185 = splat64(x1b as usize as u64) + t184;
																			let t186 = cat_w(lo(t185), hi(t185));
																			let t187: R<2> = R(core::array::from_fn(|r| vmulq_u32(t165[r], vdupq_n_u32(48))));
																			let t188: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t165[r], vdupq_n_u32(48))));
																			let t189 = cat_w(lo(t187), lo(t188));
																			let t190 = splat64((x24.as_mut_ptr() as *const u8) as usize as u64) + t189;
																			let t191 = cat_w(lo(t190), hi(t190));
																			i6876e7e4e970b30c(l, lid0, t163, t186, 2u32, t191);
																		}
																		if !(0i32 != 0) { break; }
																	}
																	let mut t192 = t163;
																	loop {
																		x25 = i71749e031f5422a0(l, lid0, t192, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		let t193 = cne_r(x25, t7);
																		let t194 = t192 & t193;
																		{
																			res = bsl_r(t194, x25, res);
																			live = live & !t194;
																		}
																		t192 = t192 & live;
																		if any(&t192) {
																			let t195 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t192 = t192 & t195;
																		}
																		if !any(&t192) { break; }
																	}
																}
																let t196 = t155 & live;
																let t197 = x22;
																x22 = x22.wrapping_add(1u32);
																t155 = t155 & live;
															}
														}
													}
													let t198 = t118 & !t120;
													if any(&t198) {
														let mut t199 = t198;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t199, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t200 = splat(13u32);
															res = bsl_r(t199, t200, res);
															live = live & !t199;
															t199 = t199 & live;
															if any(&t199) {
																let t201 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t199 = t199 & t201;
															}
															if !any(&t199) { break; }
														}
													}
												}
											}
											let t202: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t87[r], live[r]), t83[r])));
											if any(&t202) {
												let t203 = x14 + splat64(1i64 as u64);
												let t204 = x14;
												x14 = bsl_w(t202, t203, x14);
											}
										}
										let t205 = t81 & live;
										let t206 = i34e6a310e51cb9a3(l, lid0, t205, &mut (*x0), x13, x15);
										x15 = bsl_r(t205, t206, x15);
										t81 = t81 & live;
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

/// `ord_place_pass`.
pub(super) unsafe fn i08d0a12215078da2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i7b686d80dd133358(l, lid0, live, x1, x2, x4, x5);
	x9 = i7da03fe01ac64df7(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = t0 * x7;
	let t2 = x8 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x3 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6: R<2> = lo(x2);
	let t7 = x1 + cat_w(t6, Z2);
	let t8 = lda_u32(t7, live);
	let t9 = ieceb231d0c2fe3b9(l, lid0, live, x0b, x0i, x3, x8, x6, t8, x7);
	let t10 = t0 * t9;
	let t11 = x9 + t10;
	let t12: R<2> = lo(t11);
	let t13 = x3 + cat_w(t12, Z2);
	sta_u32(t13, live, t5);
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

/// `sk_count`.
pub(super) unsafe fn i09af2ee84df78b3d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ice2ec0769c6f4f4a(l, lid0, live, x1);
	let t0 = x0 + splat64(336u64);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t2: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	let t5 = lda_u32(t4, live);
	let t6 = i9d70ab63abee4082(l, lid0, live, x1);
	let t7: R<2> = lo(x2);
	let t8 = t6 * t7;
	let t9 = t5 + t8;
	let t10 = x0 + splat64(336u64);
	let t11: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t13 = cat_w(t11, t12);
	let t14 = t10 + t13;
	sta_u32(t14, live, t9);
}

/// `order_fences_items_n`.
pub(super) unsafe fn i0a3588a4a5728778(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let [mut x6_96, mut x6_120] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1038529298b061fd(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i85bc70d2d1fc67db(l, lid0, live, t5, t6);
	let t7 = addrs_w(x7, live);
	let mut t8 = Z2;
	let t9 = live & x6_120;
	let t10 = live & !x6_120;
	{
		let t11 = Z2;
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, x6_96, t8);
	}
	res = t8;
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

/// `semi_row`.
pub(super) unsafe fn i0a5120203f8a5629(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<2>, x4: &mut R<2>) -> R<2> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z2; 4];
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i53473e6930dfeb65(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = ie0aca342e0e9e438(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = if04e8aa8cb479311(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = if04e8aa8cb479311(l, lid0, live, t4, t5, x3);
	let t6 = !x9;
	let t7 = x8 & t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t8, t9, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = i244df549aa371225(l, lid0, t8, t11, t12, x3, t13);
			let t15 = i1b441c23ee03a414(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r])));
			let t17 = splat((x7 as i32) as u32);
			t10 = cne_r(t16, t17);
		}
		let mut t18 = Z2;
		let t19 = t8 & t10;
		let t20 = t8 & !t10;
		{
			let t21 = splat((-1i32) as u32);
			t18 = bsl_r(t19, t21, t18);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = bsl_r(t20, t22, t18);
		}
		res = bsl_r(t8, t18, res);
		live = live & !t8;
	}
	if any(&live) {
		let t23 = !x8;
		let t24 = x9 & t23;
		let t25 = live & t24;
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t25, t26, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = i244df549aa371225(l, lid0, t25, t28, t29, x3, t30);
				let t32 = i1b441c23ee03a414(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
				let t34 = splat((x7 as i32) as u32);
				t27 = cne_r(t33, t34);
			}
			let mut t35 = Z2;
			let t36 = t25 & t27;
			let t37 = t25 & !t27;
			{
				let t38 = splat(1i32 as u32);
				t35 = bsl_r(t36, t38, t35);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = bsl_r(t37, t39, t35);
			}
			res = bsl_r(t25, t35, res);
			live = live & !t25;
		}
		if any(&live) {
			let t40 = !x8;
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42 = t40 | t41;
			let t43 = live & t42;
			{
				let t44 = splat(0i32 as u32);
				res = bsl_r(t43, t44, res);
				live = live & !t43;
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = i244df549aa371225(l, lid0, live, t46, t47, x3, t48);
				x11 = i1b441c23ee03a414(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = i1b441c23ee03a414(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
				let t50: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r])));
				let t51 = ceq_r(t49, t50);
				let t52 = live & t51;
				{
					let t53 = splat(0i32 as u32);
					res = bsl_r(t52, t53, res);
					live = live & !t52;
				}
				if any(&live) {
					let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
					let t55 = splat((x7 as i32) as u32);
					let t56 = cne_r(t54, t55);
					let mut t57 = Z2;
					let t58 = live & t56;
					let t59 = live & !t56;
					{
						let t60 = splat(1i32 as u32);
						t57 = bsl_r(t58, t60, t57);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = bsl_r(t59, t61, t57);
					}
					res = bsl_r(live, t57, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `layer_part_of`.
pub(super) unsafe fn i0a9ab2e131ad0601(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat64(0i64 as u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = x0 + splat64(48u64);
		let t9 = lda_u32(t8, t6);
		let t10 = i7e4f73617b964587(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn i0b3293532b113252(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	res = lda_u32(t0, live);
	return res;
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

/// `shape_ix_key`.
pub(super) unsafe fn i0b5d542d32e8c481(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x4);
		let t3 = t2 & live;
		if !any(&t3) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, live);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, live, t5);
		let t7 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `consolidate_sort_items_inner`.
pub(super) unsafe fn i0c05ef286200bf5e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					let t11 = i2705c99455e725b8(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_passes_inner`.
pub(super) unsafe fn i0c62f1deb357c9b3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [Z2; 4];
	let [mut x12, mut x11_0] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = ix_on(live, t18);
		x11_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t22, 64);
		let t23 = addrs_w(x11_0, live);
		let t24 = ix_on(live, t18);
		x11_16 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(16) as *const u8, t24, 64);
		let t25 = ix_on(live, t18);
		x11_20 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(20) as *const u8, t25, 64);
		let t26 = splat64(arg0 as usize as u64);
		let t27 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t26, t27);
		let t28 = addrs_w(x12, live);
		let t29 = ix_on(live, t18);
		let t30 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t29, 40);
		ida6a0cf25c1313bc(l, lid0, live, t14.as_ptr() as *const u8, 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t30, x9);
	}
}

/// `atoms_find`.
pub(super) unsafe fn i0c9df1e9f611f822(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x10 = Z2;
	let [mut x7, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = id2dae77b81836d5d(l, lid0, live, x0, 0u32);
	let t0 = id2dae77b81836d5d(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = id2dae77b81836d5d(l, lid0, live, x0, 48u32);
	x6 = i7cfc61b6699ca9a1(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2 & splat64(18446744069414584320u64);
	x8 = x2 & splat64(x5);
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		let t3 = splat64(8u64) * x8;
		let t4 = splat64(x6) + t3;
		let t5 = cat_w(t1, t1);
		let t6 = t4 & t5;
		let t7 = splat64(a0 as usize as u64) + t6;
		x9 = lda_u64(t7, t1);
		let t8 = eq64(x9, splat64(0u64));
		let t9 = t1 & t8;
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t1 & live;
		if any(&t11) {
			let t12: R<2> = lo(x9);
			let t13 = splat(1u32);
			x10 = t12 - t13;
			let t14 = x9 & splat64(18446744069414584320u64);
			let t15 = eq64(t14, x7);
			let t16: R<2> = lo(x10);
			let t17 = ge64(cat_w(t16, Z2), splat64(x3));
			let t18 = t15 & t17;
			let t19: R<2> = lo(x10);
			let t20 = lt64(cat_w(t19, Z2), splat64(x4));
			let t21 = t18 & t20;
			let t22 = t11 & t21;
			let mut t23: R<2> = t21;
			if any(&t22) {
				let t24: R<2> = lo(x10);
				let t25 = cat_w(t24, Z2) - splat64(x3);
				let t26: R<2>;
				let t27 = bits(&t22);
				if t27.count_ones() <= 2 {
					let t28 = words4(t25);
					let mut t29 = [0u32; 8];
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = splat64((t28[8 + j] as u64) << 32 | t28[j] as u64);
						let t32 = i22ac91309745e595(l, lid0, splat(u32::MAX), x0, t31, x1);
						t29[j] = vgetq_lane_u32::<0>(t32[0]);
					}
					t26 = regs2(t29);
				} else {
					t26 = i22ac91309745e595(l, lid0, t22, x0, t25, x1);
				}
				t23 = bsl_r(t22, t26, t23);
			}
			let t33 = t11 & t23;
			{
				res = bsl_r(t33, x10, res);
				live = live & !t33;
			}
		}
		let t34 = t1 & live;
		let t35 = x8 + splat64(1u64);
		x8 = t35 & splat64(x5);
		t1 = t1 & live;
	}
	res
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn i0cfbf23dbc87b2ca(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(352u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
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

/// `phase_ixmarks`.
pub(super) unsafe fn i0d2cbff254c05351(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	x7 = i6055575a4875edd9(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i3693d2357ac36d4b(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = live & t7;
	{
		live = live & !t8;
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = t12 * x4;
		let t14 = x3 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t11 + cat_w(t15, Z2);
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t9);
		let t18 = ld_u64(x1b as *const u8, t17, 40);
		let t19 = ix_on(live, t9);
		let t20 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t19, 40);
		let t21 = splat(8u32);
		let t22 = t21 * x8;
		let t23 = t20 + t22;
		let t24: R<2> = lo(t23);
		let t25 = t18 + cat_w(t24, Z2);
		x9 = lda_u64(t25, live);
		let t26 = splat(32u32);
		let t27 = x7 + t26;
		let t28 = i1c43e472eaa43ec5(l, lid0, live, x0, t27, 4u32);
		let t29: R<2> = lo(x9);
		let t30 = ix_on(live, t0);
		let t31 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t30, 200);
		let t32 = splat(1u32);
		let t33 = t31 - t32;
		let t34 = t29 & t33;
		let t35 = t12 * t34;
		let t36 = t28 + t35;
		let t37: R<2> = lo(t36);
		let t38 = x0 + cat_w(t37, Z2);
		x10 = lda_u32(t38, live);
		let t39 = shr64(x9, 32u64 as u32);
		let t40: R<2> = lo(t39);
		let t41 = splat(!1u32);
		x11 = t40 & t41;
		x12 = x6;
		let mut t42 = live;
		let mut t43 = Z2;
		loop {
			let t44 = cgt_r(x12, x10);
			let t45 = x12 + t21;
			let t46 = cgt_r(t45, x6);
			let t47 = t44 & t46;
			t42 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t42[r], t43[r]), t47[r])));
			if !any(&t42) { break; }
			let mut t48 = Z2;
			let t49 = ix_on(t42, t9);
			let t50 = ld_u64(x1b as *const u8, t49, 40);
			let t51 = ix_on(t42, t0);
			let t52 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t51, 200);
			let t53 = x5 * t52;
			let t54 = t53 + x12;
			let t55 = t54 - t32;
			let t56 = t12 * t55;
			let t57 = x3 + t56;
			let t58: R<2> = lo(t57);
			let t59 = t50 + cat_w(t58, Z2);
			x13 = lda_u32(t59, t42);
			let t60 = ix_on(t42, t9);
			let t61 = ld_u64(x1b as *const u8, t60, 40);
			let t62 = ix_on(t42, t9);
			let t63 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t62, 40);
			let t64 = t21 * x13;
			let t65 = t63 + t64;
			let t66: R<2> = lo(t65);
			let t67 = t61 + cat_w(t66, Z2);
			let t68 = lda_u64(t67, t42);
			let t69 = shr64(t68, 32u64 as u32);
			let t70: R<2> = lo(t69);
			let t71 = splat(!1u32);
			let t72 = t70 & t71;
			let t73 = cne_r(t72, x11);
			let t74 = t42 & t73;
			if any(&t74) {
				t48 = t48 | t74;
			}
			let t75: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]), t48[r])));
			if any(&t75) {
				let t76 = ix_on(t75, t0);
				let t77 = ld_u32(x2b.wrapping_add(184u64 as usize) as *const u8, t76, 200);
				let t78 = ix_on(t75, t0);
				let t79 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t78, 200);
				let mut t80x = [0u32; 8];
				let mut t80y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t80x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t80y.as_mut_ptr().add(4 * r), t79[r]); }
				for j in 0..8 { t80x[j] = (t80x[j] as u32).checked_rem(t80y[j] as u32).unwrap_or(0) as u32; }
				let t81: R<2> = R([vld1q_u32(t80x.as_ptr().add(0)), vld1q_u32(t80x.as_ptr().add(4))]);
				let t82 = ix_on(t75, t0);
				let t83 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t82, 200);
				let mut t84x = [0u32; 8];
				let mut t84y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t84x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t84y.as_mut_ptr().add(4 * r), t83[r]); }
				for j in 0..8 { t84x[j] = (t84x[j] as u32).checked_rem(t84y[j] as u32).unwrap_or(0) as u32; }
				let t85: R<2> = R([vld1q_u32(t84x.as_ptr().add(0)), vld1q_u32(t84x.as_ptr().add(4))]);
				let t86: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t87: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t88 = cat_w(lo(t86), lo(t87));
				let t89 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t88;
				let t90 = cat_w(lo(t89), hi(t89));
				let t91: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
				let t92: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
				let t93 = cat_w(t91, t92);
				let t94 = t90 + t93;
				let t95: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t96: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t97 = cat_w(lo(t95), lo(t96));
				let t98 = splat64(x2b.wrapping_add(4u64 as usize) as usize as u64) + t97;
				let t99 = cat_w(lo(t98), hi(t98));
				let t100: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
				let t101: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
				let t102 = cat_w(t100, t101);
				let t103 = t99 + t102;
				let t104 = lda_u32(t103, t75);
				let t105: R<2>;
				let t106 = bits(&t75);
				if t106.count_ones() <= 2 {
					let t107 = words4(x0);
					let t108 = words2(t77);
					let t109 = words2(t81);
					let t110 = words2(t85);
					let t111 = words4(t94);
					let t112 = words2(t104);
					let mut t113 = [0u32; 8];
					let mut t114 = t106;
					while t114 != 0 {
						let j = t114.trailing_zeros() as usize;
						t114 &= t114 - 1;
						let t115 = splat64((((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8) as usize as u64);
						let t116 = splat(t108[j]);
						let t117 = splat(t109[j]);
						let t118 = splat(t110[j]);
						let t119 = splat64((t111[8 + j] as u64) << 32 | t111[j] as u64);
						let t120 = splat(t112[j]);
						let t121 = i8a8d797b27a6d8b4(l, lid0, splat(u32::MAX), t115, t116, t117, t118, t119, t120);
						t113[j] = vgetq_lane_u32::<0>(t121[0]);
					}
					t105 = regs2(t113);
				} else {
					t105 = i8a8d797b27a6d8b4(l, lid0, t75, x0, t77, t81, t85, t94, t104);
				}
				let t122 = t75 & t105;
				{
					let t123 = splat(48u32);
					let t124 = x7 + t123;
					let t125: R<2>;
					let t126 = bits(&t122);
					if t126.count_ones() <= 2 {
						let t127 = words4(x0);
						let t128 = words2(t124);
						let mut t129 = [0u32; 8];
						let mut t130 = t126;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = splat64((((t127[8 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8) as usize as u64);
							let t132 = splat(t128[j]);
							let t133 = i1c43e472eaa43ec5(l, lid0, splat(u32::MAX), t131, t132, 4u32);
							t129[j] = vgetq_lane_u32::<0>(t133[0]);
						}
						t125 = regs2(t129);
					} else {
						t125 = i1c43e472eaa43ec5(l, lid0, t122, x0, t124, 4u32);
					}
					let t134 = t12 * x6;
					let t135 = t125 + t134;
					let t136: R<2> = lo(t135);
					let t137 = x0 + cat_w(t136, Z2);
					let t138 = lda_u32(t137, t122);
					let t139 = t138 | t32;
					sta_u32(t137, t122, t139);
				}
				t43 = t43 | t75;
			}
			let t140: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t43[r])));
			let t141 = x12;
			x12 = x12 + t140;
		}
	}
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i0dea0a9cf780e39b(l: &Launch, lid0: u32, x0: u32, mut x1: R<4>, x2: u32, x3: u32, arg8: *const u8) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = Z4;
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
			    (arg8.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<2> = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t8)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = id57c30c4e10b62dc(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `sort_items`.
pub(super) unsafe fn i0e4a0d14d7354857(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i40a1ef9af2ddec20(l, lid0, live, x0b, x0i);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = Z2;
		return res;
	}
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = t5 + splat64(8u64);
	let t7 = Z2;
	sta_u32(t6, live, t7);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b as *const u8, t8, 64);
	let t10 = splat(12u32);
	iaf4556555507fd86(l, lid0, live, t9, t10);
	let t11 = ix_on(live, t3);
	let t12 = ld_u64(x1b as *const u8, t11, 64);
	let t13 = splat(24u32);
	iaf4556555507fd86(l, lid0, live, t12, t13);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = splat(32u32);
	iaf4556555507fd86(l, lid0, live, t15, t16);
	let t17 = iota(x0i);
	let t18 = ix_on(live, t17);
	res = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t18, 40);
	return res;
}

/// `ukl_reduce64`.
pub(super) unsafe fn i0e61047c43d6bf21(l: &Launch, lid0: u32, x0: u32, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<4>;
	if ((x0) == (1u32)) {
		let mut t1 = Z4;
		let t2 = !x3;
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		t0 = t1;
	} else {
		let mut t3 = Z4;
		let t4 = !x3;
		{
			t3 = bsl_w(x3, x2, t3);
		}
		{
			t3 = bsl_w(t4, x1, t3);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `order_passes_inner`.
pub(super) unsafe fn i2c9b8bc0435b882b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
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
		let t14 = ic7c3c4386fa88b48(l, lid0, live, arg0, arg1, arg2);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t17 = addrs_w(x11, live);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t19, 128);
		let t21 = id76e30b9d388995e(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t22 = i6f3daec9ceb0a251(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(live, t18);
		let t24 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t23, 128);
		i08d0a12215078da2(l, lid0, live, t14.as_ptr() as *const u8, 0u32, x11, t20, x11, t21, t22, t24, x9);
	}
}

/// `merge_passes_more`.
pub(super) unsafe fn i2ca0e1315c88f938(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6_36 = Z2;
	let [mut x8, mut x7_0] = [Z4; 2];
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
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = iec7ee5e1367fbc14(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i2cfe18fb6c8f90c3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = ice2d56291c481414(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `due_to_merge`.
pub(super) unsafe fn i2d8fa08a0326c2f1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<4> {
	let mut x5 = Z2;
	let [mut x3, mut x4, mut x6, mut x7] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = splat64(1u64);
	x5 = x1;
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x5, t2);
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r])));
		if !any(&t0) { break; }
		let t4: R<4>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words2(x5);
			let mut t8 = [0u32; 16];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = splat64((((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8) as usize as u64);
				let t11 = splat(t7[j]);
				let t12 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t10, t11);
				t8[j] = vgetq_lane_u32::<0>(t12[0]);
				t8[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t4 = regs4(t8);
		} else {
			t4 = ia3e80698c8502d14(l, lid0, t0, x0, x5);
		}
		x6 = t4;
		let t13 = addrs_w(x6, t0);
		let t14 = x6 + splat64(360u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(360u64 as u64 as usize));
		let t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
		let t17 = x6 + splat64(364u64);
		let t18: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(364u64 as u64 as usize));
		let t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
		let t20: R<2> = lo(t16);
		let t21: R<2> = lo(t19);
		x7 = cat_w(t20, Z2) + cat_w(t21, Z2);
		let t22 = splat64(2u64) * x3;
		let t23 = ge64(x7, t22);
		let t24 = t0 & t23;
		if any(&t24) {
			t1 = t1 | t24;
		}
		let t25: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t25) {
			x3 = x3 + x7;
			let t26 = x4 + splat64(1u64);
			let t27 = x4;
			x4 = bsl_w(t25, t26, x4);
			let t28 = i4f33b62979af996e(l, lid0, t25, x0, x5);
			let t29 = iota(0u32);
			let t30 = ix_on(t25, t29);
			x5 = ld_u32((t28.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t30, 64);
		}
		let t31: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
	}
	res = x4;
	return res;
}

/// `consolidate_pscan_items_n`.
pub(super) unsafe fn i2df4afed10f533e9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `rr_first`.
pub(super) unsafe fn i2df5d215e65dad85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	res = i730610c82ac927a9(l, lid0, live, t1, t2, x1);
	return res;
}

/// `merge_rowsout_items_n`.
pub(super) unsafe fn i2ef00de7d42a44c9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16: R<2>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t21 = i09079509f58307b1(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs2(t18);
		} else {
			t16 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t22 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25: R<2>;
		let t26 = bits(&t14);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 8];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t30 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t29);
				t27[j] = t30;
			}
			t25 = regs2(t27);
		} else {
			t25 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t31 = t24 * t25;
		let t32: R<2>;
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words2(t16);
			let t35 = words2(t31);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs2(t36);
		} else {
			t32 = i82ac3939e193989a(l, lid0, t14, t16, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn i2f5f39f1efc582e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t6 & t9;
	let mut t11 = Z4;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `consolidate_segments_inner`.
pub(super) unsafe fn i2fb504e1d25b7adb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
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
		i74b7fc625a63b70f(l, lid0, live, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, x9);
	}
}

/// `clif_f16_number`.
pub(super) unsafe fn i2fe63b8f6b242721(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = i42df04e4aa0347fb(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = x3 - x4;
		let t9 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = t8 * t9;
		let t11 = x4 + t10;
		let t12 = t11 + x5;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `phase_seal`.
pub(super) unsafe fn i3099b3cd6604a283(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<4>) {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let t9 = words4(x2);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = i7e9ddf756fd72bc6(l, lid0, splat(u32::MAX), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs2(t10);
		} else {
			t7 = i7e9ddf756fd72bc6(l, lid0, t6, x2);
		}
		let t14: R<2>;
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = words4(x2);
			let t17 = words2(t7);
			let mut t18 = [0u32; 8];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = splat64((((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8) as usize as u64);
				let t21 = splat(t17[j]);
				let t22 = if7097fcf22841b78(l, lid0, splat(u32::MAX), t20, t21);
				t18[j] = vgetq_lane_u32::<0>(t22[0]);
			}
			t14 = regs2(t18);
		} else {
			t14 = if7097fcf22841b78(l, lid0, t6, x2, t7);
		}
		x5 = bsl_r(t6, t14, x5);
		let t23: R<2>;
		let t24 = bits(&t6);
		if t24.count_ones() <= 2 {
			let t25 = words4(x2);
			let mut t26 = [0u32; 8];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat64((((t25[8 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8) as usize as u64);
				let t29 = i0cfbf23dbc87b2ca(l, lid0, splat(u32::MAX), t28);
				t26[j] = vgetq_lane_u32::<0>(t29[0]);
			}
			t23 = regs2(t26);
		} else {
			t23 = i0cfbf23dbc87b2ca(l, lid0, t6, x2);
		}
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = words4(x2);
			let t33 = words2(t23);
			let mut t34 = [0u32; 8];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = splat64((((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8) as usize as u64);
				let t37 = splat(t33[j]);
				let t38 = if7097fcf22841b78(l, lid0, splat(u32::MAX), t36, t37);
				t34[j] = vgetq_lane_u32::<0>(t38[0]);
			}
			t30 = regs2(t34);
		} else {
			t30 = if7097fcf22841b78(l, lid0, t6, x2, t23);
		}
		x6 = bsl_r(t6, t30, x6);
		let t39 = x2 + splat64(360u64);
		sta_u32(t39, t6, x5);
		let t40 = x2 + splat64(364u64);
		sta_u32(t40, t6, x6);
		let t41: R<2>;
		let t42 = bits(&t6);
		if t42.count_ones() <= 2 {
			let t43 = words4(x2);
			let mut t44 = [0u32; 8];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = splat64((((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8) as usize as u64);
				let t47 = ib5943c7806a6750c(l, lid0, splat(u32::MAX), t46);
				t44[j] = vgetq_lane_u32::<0>(t47[0]);
			}
			t41 = regs2(t44);
		} else {
			t41 = ib5943c7806a6750c(l, lid0, t6, x2);
		}
		let t48: R<2>;
		let t49 = bits(&t6);
		if t49.count_ones() <= 2 {
			let t50 = words4(x2);
			let t51 = words2(t41);
			let mut t52 = [0u32; 8];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = splat64((((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
				let t55 = splat(t51[j]);
				let t56 = if7097fcf22841b78(l, lid0, splat(u32::MAX), t54, t55);
				t52[j] = vgetq_lane_u32::<0>(t56[0]);
			}
			t48 = regs2(t52);
		} else {
			t48 = if7097fcf22841b78(l, lid0, t6, x2, t41);
		}
		let t57 = x2 + splat64(368u64);
		sta_u32(t57, t6, t48);
		let t58 = ix_on(t6, t0);
		let t59 = ld_u64(x1b as *const u8, t58, 64);
		let t60 = t59 + splat64(40u64);
		let t61 = lda_u64(t60, t6);
		let t62 = x2 + splat64(376u64);
		sta_u64(t62, t6, t61);
		let t63 = x2 + splat64(332u64);
		let t64 = splat(2u32);
		sta_u32(t63, t6, t64);
	}
	let t65 = eq64(x3, splat64(0u64));
	let t66 = t65 & live;
	if any(&t66) {
		return;
	}
	let t67 = x3 + splat64(320u64);
	let t68 = splat64(48u64);
	sta_u64(t67, live, t68);
	let t69 = x3 + splat64(328u64);
	let t70 = cat_w(lo(x4), Z2);
	sta_u64(t69, live, t70);
	let t71 = i64061235876550ca(l, lid0, live, x1b, x1i);
	let t72 = x3 + splat64(336u64);
	let t73 = cat_w(lo(t71), Z2);
	sta_u64(t72, live, t73);
	let t74 = x3 + splat64(344u64);
	let t75 = cat_w(lo(x5), Z2);
	sta_u64(t74, live, t75);
	let t76 = x3 + splat64(352u64);
	let t77 = cat_w(lo(x6), Z2);
	sta_u64(t76, live, t77);
	let t78 = ceq_r(x4, t4);
	let mut t79 = Z4;
	let t80 = live & t78;
	let t81 = live & !t78;
	if any(&t80) {
		let t82 = iota(x0i);
		let t83 = ix_on(t80, t82);
		let t84 = ld_u64(x0b as *const u8, t83, 40);
		let t85 = ix_on(t80, t82);
		let t86 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t85, 40);
		let t87: R<2> = lo(x5);
		let t88: R<2> = lo(x6);
		let t89 = cat_w(t87, Z2) + cat_w(t88, Z2);
		let t90: R<4>;
		let t91 = bits(&t80);
		if t91.count_ones() <= 2 {
			let t92 = words4(t84);
			let t93 = words2(t86);
			let t94 = words4(t89);
			let mut t95 = [0u32; 16];
			let mut t96 = t91;
			while t96 != 0 {
				let j = t96.trailing_zeros() as usize;
				t96 &= t96 - 1;
				let t97 = splat64((((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8) as usize as u64);
				let t98 = splat(t93[j]);
				let t99 = splat64((t94[8 + j] as u64) << 32 | t94[j] as u64);
				let t100 = i2d8fa08a0326c2f1(l, lid0, splat(u32::MAX), t97, t98, t99);
				t95[j] = vgetq_lane_u32::<0>(t100[0]);
				t95[8 + j] = vgetq_lane_u32::<0>(t100[2]);
			}
			t90 = regs4(t95);
		} else {
			t90 = i2d8fa08a0326c2f1(l, lid0, t80, t84, t86, t89);
		}
		t79 = bsl_w(t80, t90, t79);
	}
	{
		let t101 = splat64(0u64);
		t79 = bsl_w(t81, t101, t79);
	}
	let t102 = x3 + splat64(360u64);
	sta_u64(t102, live, t79);
}

/// `sk_clear_form`.
pub(super) unsafe fn i31aa27c69e576bf8(l: &Launch, lid0: u32, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32, x5: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x6 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = x3 - x2;
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = Z2;
	let t4 = !t2;
	{
		let t5 = splat(1u32);
		let t6 = x2 + t5;
		let t7: R<2> = lo(t6);
		let t8 = x1 + cat_w(t7, Z2);
		let t9 = lda_u8(t8, t2);
		t3 = bsl_r(t2, t9, t3);
	}
	{
		let t10 = splat(4294967295u32);
		t3 = bsl_r(t4, t10, t3);
	}
	x6 = t3;
	let t11 = splat(1u32);
	let t12 = ceq_r(x6, t11);
	if any(&t12) {
		x7 = x4;
		loop {
			let t13 = iota(x7);
			let t14 = splat(4096u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = x0 + splat64(2384u64);
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r])));
			let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r])));
			let t19 = cat_w(t17, t18);
			let t20 = t16 + t19;
			let t21 = Z2;
			staf_u32(t20, t21);
			x7 = x7.wrapping_add(x5);
		}
		let mut t22 = live;
		loop {
			let t23 = iota(x7);
			let t24 = splat(4096u32);
			let t25 = clt_r(t23, t24);
			t22 = t22 & t25;
			if !any(&t22) { break; }
			let t26 = x0 + splat64(2384u64);
			let t27: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t23[r])));
			let t28: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t23[r])));
			let t29 = cat_w(t27, t28);
			let t30 = t26 + t29;
			let t31 = Z2;
			sta_u32(t30, t22, t31);
			let t32 = t22 & live;
			x7 = x7.wrapping_add(x5);
		}
	}
	let t33 = splat(3u32);
	let t34 = ceq_r(x6, t33);
	if any(&t34) {
		x8 = x4;
		loop {
			let t35 = iota(x8);
			let t36 = splat(8192u32);
			let t37 = clt_r(t35, t36);
			if !all(&t37) { break; }
			let t38 = x0 + splat64(51536u64);
			let t39: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t35[r])));
			let t40: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t35[r])));
			let t41 = cat_w(t39, t40);
			let t42 = t38 + t41;
			let t43 = Z2;
			staf_u32(t42, t43);
			x8 = x8.wrapping_add(x5);
		}
		let mut t44 = live;
		loop {
			let t45 = iota(x8);
			let t46 = splat(8192u32);
			let t47 = clt_r(t45, t46);
			t44 = t44 & t47;
			if !any(&t44) { break; }
			let t48 = x0 + splat64(51536u64);
			let t49: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r])));
			let t50: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r])));
			let t51 = cat_w(t49, t50);
			let t52 = t48 + t51;
			let t53 = Z2;
			sta_u32(t52, t44, t53);
			let t54 = t44 & live;
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `desc_row`.
pub(super) unsafe fn i31b4fd6c92cb5acf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words2(x1);
				let mut x1_j: u32 = t8[j];
				let t9 = words4(x3);
				let mut x3_j: *const u8 = ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8;
				let t10 = words4(x4);
				let mut x4_j: u64 = (t10[8 + j] as u64) << 32 | t10[j] as u64;
				let t11 = words4(x5);
				let mut x5_j: u64 = (t11[8 + j] as u64) << 32 | t11[j] as u64;
				let t12 = words4(x6);
				let mut x6_j: u64 = (t12[8 + j] as u64) << 32 | t12[j] as u64;
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u64).unwrap_or(0);
					if (((x3_j.wrapping_add((x6_j).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u64);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t13 = words4(x4);
				t13[j] = x4_j as u32;
				t13[8 + j] = (x4_j as u64 >> 32) as u32;
				x4 = regs4(t13);
				let mut t14 = words4(x5);
				t14[j] = x5_j as u32;
				t14[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t14);
				let mut t15 = words4(x6);
				t15[j] = x6_j as u32;
				t15[8 + j] = (x6_j as u64 >> 32) as u32;
				x6 = regs4(t15);
			}
			break;
		}
		let t16 = lt64(x4, x5);
		t5 = t5 & t16;
		if !any(&t5) { break; }
		let t17 = x4 + x5;
		let t18 = splat(2u32);
		let (mut t19xl, mut t19xh, mut t19yl, mut t19yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t19xl.as_mut_ptr().add(0), t17[0]); vst1q_u32(t19xh.as_mut_ptr().add(0), t17[2]); vst1q_u32(t19yl.as_mut_ptr().add(0), t18[0]); vst1q_u32(t19yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(4), t17[1]); vst1q_u32(t19xh.as_mut_ptr().add(4), t17[3]); vst1q_u32(t19yl.as_mut_ptr().add(4), t18[1]); vst1q_u32(t19yh.as_mut_ptr().add(4), Z);
		for j in 0..8 { let q = (((t19xh[j] as u64) << 32 | t19xl[j] as u64) as u64).checked_div(((t19yh[j] as u64) << 32 | t19yl[j] as u64) as u64).unwrap_or(0) as u64; t19xl[j] = q as u32; t19xh[j] = (q >> 32) as u32; }
		let t20: R<2> = R([vld1q_u32(t19xl.as_ptr().add(0)), vld1q_u32(t19xl.as_ptr().add(4))]);
		let t21: R<2> = R([vld1q_u32(t19xh.as_ptr().add(0)), vld1q_u32(t19xh.as_ptr().add(4))]);
		x6 = cat_w(t20, t21);
		let t22 = x6 * splat64(32u64);
		let t23 = x3 + t22;
		let t24 = lda_u32(t23, t5);
		let t25 = clt_r(t24, x1);
		let t26 = t5 & t25;
		{
			let t27 = x6 + splat64(1u64);
			x4 = bsl_w(t26, t27, x4);
		}
		let t28 = t5 & !t25;
		{
			x5 = bsl_w(t28, x6, x5);
		}
	}
	let t29 = lt64(x4, x2);
	let t30 = x4 * splat64(32u64);
	let t31 = x3 + t30;
	let t32 = lda_u32(t31, live);
	let t33 = ceq_r(t32, x1);
	let t34 = t29 & t33;
	let mut t35 = Z4;
	let t36 = live & t34;
	let t37 = live & !t34;
	{
		let t38 = x4 * splat64(32u64);
		let t39 = x3 + t38;
		t35 = bsl_w(t36, t39, t35);
	}
	{
		t35 = bsl_w(t37, t4, t35);
	}
	res = t35;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i31ce074503fc427c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>) -> R<2> {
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
				let t36 = splat64(a1 as usize as u64);
				let t37 = splat(t33[j]);
				let t38 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t36, t37, t0, 4u32);
				t34[j] = vgetq_lane_u32::<0>(t38[0]);
			}
			t31 = regs2(t34);
		} else {
			let t39 = splat64(a1 as usize as u64);
			t31 = ia06205cb649db67e(l, lid0, t30, t39, x2, t0, 4u32);
		}
		x5 = bsl_r(t30, t31, x5);
		x4 = bsl_r(t30, t31, x4);
		let t40 = splat(4294967295u32);
		let t41 = ceq_r(x4, t40);
		let t42 = t30 & t41;
		{
			res = bsl_r(t42, t40, res);
			live = live & !t42;
		}
	}
	if any(&live) {
		let t43: R<2>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words2(x3);
			let t46 = words2(x4);
			let mut t47 = [0u32; 8];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = splat64(a1 as usize as u64);
				let t50 = splat(t45[j]);
				let t51 = splat(t46[j]);
				let t52 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t49, t50, t51);
				t47[j] = vgetq_lane_u32::<0>(t52[0]);
			}
			t43 = regs2(t47);
		} else {
			let t53 = splat64(a1 as usize as u64);
			t43 = i3e28a35b8784092f(l, lid0, live, t53, x3, x4);
		}
		x6 = t43;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t54 = splat(4294967295u32);
		let t55 = ceq_r(x6, t54);
		let t56 = live & t55;
		{
			res = bsl_r(t56, t54, res);
			live = live & !t56;
		}
		if any(&live) {
			let t57 = splat(55296u32);
			let t58 = cge_r(x6, t57);
			let t59 = splat(56320u32);
			let t60 = clt_r(x6, t59);
			let t61 = t58 & t60;
			let t62 = splat(1u32);
			let t63 = x5 + t62;
			let t64 = clt_r(t63, t0);
			let t65 = t61 & t64;
			let t66 = ix_on(live, x5);
			let t67 = ld_u8(a1 as *const u8, t66, 1);
			let t68 = splat(92i32 as u32);
			let t69 = ceq_r(t67, t68);
			let t70 = t65 & t69;
			let t71 = x5 + t62;
			let t72 = ix_on(live, t71);
			let t73 = ld_u8(a1 as *const u8, t72, 1);
			let t74 = splat(117i32 as u32);
			let t75 = ceq_r(t73, t74);
			let t76 = t70 & t75;
			let t77 = live & t76;
			if any(&t77) {
				let t78 = splat(2u32);
				let t79 = x5 + t78;
				let t80: R<2>;
				let t81 = bits(&t77);
				if t81.count_ones() <= 2 {
					let t82 = words2(t79);
					let mut t83 = [0u32; 8];
					let mut t84 = t81;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85 = splat64(a1 as usize as u64);
						let t86 = splat(t82[j]);
						let t87 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t85, t86, t0, 4u32);
						t83[j] = vgetq_lane_u32::<0>(t87[0]);
					}
					t80 = regs2(t83);
				} else {
					let t88 = splat64(a1 as usize as u64);
					t80 = ia06205cb649db67e(l, lid0, t77, t88, t79, t0, 4u32);
				}
				x7 = t80;
				let t89 = ceq_r(x7, t54);
				let mut t90 = Z2;
				let t91 = t77 & t89;
				let t92 = t77 & !t89;
				{
					t90 = bsl_r(t91, t54, t90);
				}
				if any(&t92) {
					let t93 = x5 + t78;
					let t94: R<2>;
					let t95 = bits(&t92);
					if t95.count_ones() <= 2 {
						let t96 = words2(t93);
						let t97 = words2(x7);
						let mut t98 = [0u32; 8];
						let mut t99 = t95;
						while t99 != 0 {
							let j = t99.trailing_zeros() as usize;
							t99 &= t99 - 1;
							let t100 = splat64(a1 as usize as u64);
							let t101 = splat(t96[j]);
							let t102 = splat(t97[j]);
							let t103 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t100, t101, t102);
							t98[j] = vgetq_lane_u32::<0>(t103[0]);
						}
						t94 = regs2(t98);
					} else {
						let t104 = splat64(a1 as usize as u64);
						t94 = i3e28a35b8784092f(l, lid0, t92, t104, t93, x7);
					}
					t90 = bsl_r(t92, t94, t90);
				}
				x8 = t90;
				let t105 = cge_r(x8, t59);
				let t106 = splat(57344u32);
				let t107 = clt_r(x8, t106);
				let t108 = t105 & t107;
				let t109 = t77 & t108;
				if any(&t109) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t109, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t110 = x6 - t57;
					let t111: R<2> = R(core::array::from_fn(|r| vshlq_u32(t110[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t112 = splat(65536u32);
					let t113 = t112 + t111;
					let t114 = x8 - t59;
					let t115 = t113 + t114;
					res = bsl_r(t109, t115, res);
					live = live & !t109;
				}
			}
			if any(&live) {
				let t116: R<2>;
				let t117 = bits(&live);
				if t117.count_ones() <= 2 {
					let t118 = words2(x6);
					let mut t119 = [0u32; 8];
					let mut t120 = t117;
					while t120 != 0 {
						let j = t120.trailing_zeros() as usize;
						t120 &= t120 - 1;
						let t121 = splat(t118[j]);
						let t122 = i39de85c81bc55f60(l, lid0, splat(u32::MAX), t121);
						t119[j] = vgetq_lane_u32::<0>(t122[0]);
					}
					t116 = regs2(t119);
				} else {
					t116 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t123 = Z2;
				let t124 = live & t116;
				let t125 = live & !t116;
				{
					t123 = bsl_r(t124, x6, t123);
				}
				{
					t123 = bsl_r(t125, t54, t123);
				}
				res = bsl_r(live, t123, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `text_next`.
pub(super) unsafe fn i322123045216bc8b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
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
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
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
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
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
						let t91 = ic9d0a485eccd261a(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `rows_init`.
pub(super) unsafe fn i33771dd37f40ea7f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut [R<2>; 16], x4: R<2>, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat(255u32);
		let t5 = (*x3)[t3] & t4;
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = x2 + t6;
		let t8 = Z2;
		let t9 = t7 + t8;
		let t10: R<2> = lo(t9);
		let t11 = x0 + cat_w(t10, Z2);
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*x3)[t12], t13);
		let mut t15 = Z2;
		let t16 = live & t14;
		let t17 = live & !t14;
		{
			let t18 = splat((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat(x6.wrapping_mul(776u32));
		let t21 = x2 + t20;
		let t22 = splat(4u32);
		let t23 = t21 + t22;
		let t24: R<2> = lo(t23);
		let t25 = x0 + cat_w(t24, Z2);
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = x1 + t27;
	let t29: R<2> = lo(t28);
	let t30 = x0 + cat_w(t29, Z2);
	sta_u32(t30, live, x5);
	let t31 = splat(20u32);
	let t32 = x1 + t31;
	let t33: R<2> = lo(t32);
	let t34 = x0 + cat_w(t33, Z2);
	sta_u32(t34, live, x4);
	let t35 = splat(24u32);
	let t36 = x1 + t35;
	i50b1cfffbbf9ec63(l, lid0, live, x0, t36, x2, x4, 8u32);
}

/// `text_ok`.
pub(super) unsafe fn i338a975a2a01dc52(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let mut t0 = live;
	loop {
		let t1 = ibd3aaf17f8c667e3(l, lid0, t0, x0, &mut x1, &mut x2);
		x3 = t1;
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x3, t4);
		let t6 = t0 & t5;
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t6, t7, res);
			live = live & !t6;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `ukl_tg_barrier_device`.
#[inline]
pub(super) unsafe fn i33c4e8cd5e2c45f5(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `ukl_atomic_add_at`.
#[inline]
pub(super) unsafe fn i340994e394c209c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i810dc434f69899c9(l, lid0, live, x0, x1);
	let t1 = splat(x2);
	res = i1e5b5188ef48fa5e(l, lid0, live, t0, t1);
	return res;
}

/// `ukl_mask64`.
#[inline]
pub(super) unsafe fn i344bf3fe82f86c8c(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `phase_seal`.
pub(super) unsafe fn i3485be7f6b42a338(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<4>) {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let t9 = words4(x2);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = i7e9ddf756fd72bc6(l, lid0, splat(u32::MAX), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs2(t10);
		} else {
			t7 = i7e9ddf756fd72bc6(l, lid0, t6, x2);
		}
		let t14: R<2>;
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = words4(x2);
			let t17 = words2(t7);
			let mut t18 = [0u32; 8];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = splat64((((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8) as usize as u64);
				let t21 = splat(t17[j]);
				let t22 = if7097fcf22841b78(l, lid0, splat(u32::MAX), t20, t21);
				t18[j] = vgetq_lane_u32::<0>(t22[0]);
			}
			t14 = regs2(t18);
		} else {
			t14 = if7097fcf22841b78(l, lid0, t6, x2, t7);
		}
		x5 = bsl_r(t6, t14, x5);
		let t23: R<2>;
		let t24 = bits(&t6);
		if t24.count_ones() <= 2 {
			let t25 = words4(x2);
			let mut t26 = [0u32; 8];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat64((((t25[8 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8) as usize as u64);
				let t29 = i0cfbf23dbc87b2ca(l, lid0, splat(u32::MAX), t28);
				t26[j] = vgetq_lane_u32::<0>(t29[0]);
			}
			t23 = regs2(t26);
		} else {
			t23 = i0cfbf23dbc87b2ca(l, lid0, t6, x2);
		}
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = words4(x2);
			let t33 = words2(t23);
			let mut t34 = [0u32; 8];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = splat64((((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8) as usize as u64);
				let t37 = splat(t33[j]);
				let t38 = if7097fcf22841b78(l, lid0, splat(u32::MAX), t36, t37);
				t34[j] = vgetq_lane_u32::<0>(t38[0]);
			}
			t30 = regs2(t34);
		} else {
			t30 = if7097fcf22841b78(l, lid0, t6, x2, t23);
		}
		x6 = bsl_r(t6, t30, x6);
		let t39 = x2 + splat64(360u64);
		sta_u32(t39, t6, x5);
		let t40 = x2 + splat64(364u64);
		sta_u32(t40, t6, x6);
		let t41: R<2>;
		let t42 = bits(&t6);
		if t42.count_ones() <= 2 {
			let t43 = words4(x2);
			let mut t44 = [0u32; 8];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = splat64((((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8) as usize as u64);
				let t47 = ib5943c7806a6750c(l, lid0, splat(u32::MAX), t46);
				t44[j] = vgetq_lane_u32::<0>(t47[0]);
			}
			t41 = regs2(t44);
		} else {
			t41 = ib5943c7806a6750c(l, lid0, t6, x2);
		}
		let t48: R<2>;
		let t49 = bits(&t6);
		if t49.count_ones() <= 2 {
			let t50 = words4(x2);
			let t51 = words2(t41);
			let mut t52 = [0u32; 8];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = splat64((((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
				let t55 = splat(t51[j]);
				let t56 = if7097fcf22841b78(l, lid0, splat(u32::MAX), t54, t55);
				t52[j] = vgetq_lane_u32::<0>(t56[0]);
			}
			t48 = regs2(t52);
		} else {
			t48 = if7097fcf22841b78(l, lid0, t6, x2, t41);
		}
		let t57 = x2 + splat64(368u64);
		sta_u32(t57, t6, t48);
		let t58 = ix_on(t6, t0);
		let t59 = ld_u64(x1b as *const u8, t58, 64);
		let t60 = t59 + splat64(40u64);
		let t61 = lda_u64(t60, t6);
		let t62 = x2 + splat64(376u64);
		sta_u64(t62, t6, t61);
		let t63 = x2 + splat64(332u64);
		let t64 = splat(2u32);
		sta_u32(t63, t6, t64);
	}
	let t65 = eq64(x3, splat64(0u64));
	let t66 = live & t65;
	{
		live = live & !t66;
	}
	if any(&live) {
		let t67 = x3 + splat64(320u64);
		let t68 = splat64(48u64);
		sta_u64(t67, live, t68);
		let t69 = x3 + splat64(328u64);
		let t70 = cat_w(lo(x4), Z2);
		sta_u64(t69, live, t70);
		let t71 = i64061235876550ca(l, lid0, live, x1b, x1i);
		let t72 = x3 + splat64(336u64);
		let t73 = cat_w(lo(t71), Z2);
		sta_u64(t72, live, t73);
		let t74 = x3 + splat64(344u64);
		let t75 = cat_w(lo(x5), Z2);
		sta_u64(t74, live, t75);
		let t76 = x3 + splat64(352u64);
		let t77 = cat_w(lo(x6), Z2);
		sta_u64(t76, live, t77);
		let t78 = ceq_r(x4, t4);
		let mut t79 = Z4;
		let t80 = live & t78;
		let t81 = live & !t78;
		if any(&t80) {
			let t82 = iota(x0i);
			let t83 = ix_on(t80, t82);
			let t84 = ld_u64(x0b as *const u8, t83, 40);
			let t85 = ix_on(t80, t82);
			let t86 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t85, 40);
			let t87: R<2> = lo(x5);
			let t88: R<2> = lo(x6);
			let t89 = cat_w(t87, Z2) + cat_w(t88, Z2);
			let t90: R<4>;
			let t91 = bits(&t80);
			if t91.count_ones() <= 2 {
				let t92 = words4(t84);
				let t93 = words2(t86);
				let t94 = words4(t89);
				let mut t95 = [0u32; 16];
				let mut t96 = t91;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = splat64((((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8) as usize as u64);
					let t98 = splat(t93[j]);
					let t99 = splat64((t94[8 + j] as u64) << 32 | t94[j] as u64);
					let t100 = i2d8fa08a0326c2f1(l, lid0, splat(u32::MAX), t97, t98, t99);
					t95[j] = vgetq_lane_u32::<0>(t100[0]);
					t95[8 + j] = vgetq_lane_u32::<0>(t100[2]);
				}
				t90 = regs4(t95);
			} else {
				t90 = i2d8fa08a0326c2f1(l, lid0, t80, t84, t86, t89);
			}
			t79 = bsl_w(t80, t90, t79);
		}
		{
			let t101 = splat64(0u64);
			t79 = bsl_w(t81, t101, t79);
		}
		let t102 = x3 + splat64(360u64);
		sta_u64(t102, live, t79);
	}
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i34c2528f203ceb3f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn i34e6a310e51cb9a3(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = i016fb6241c03f9e2(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = i016fb6241c03f9e2(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t3 = clt_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x3, t4);
	}
	{
		let t7 = splat(4294967295u32);
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `docs_seal`.
pub(super) unsafe fn i3500d2cc56df605c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(64u32);
	let t1 = t0 * x1;
	let t2 = splat(32u32);
	let t3 = t2 + t1;
	let t4 = x0 + splat64(320u64);
	let t5 = cat_w(lo(t3), Z2);
	sta_u64(t4, live, t5);
	let t6 = x0 + splat64(328u64);
	let t7 = cat_w(lo(x1), Z2);
	sta_u64(t6, live, t7);
}

/// `rr_sym_at`.
pub(super) unsafe fn i353a211a8494d5a8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = t1 + splat64(344u64);
	let t3 = lda_u32(t2, live);
	let t4 = x0 + splat64(16u64);
	let t5 = lda_u64(t4, live);
	let t6 = t5 + splat64(348u64);
	let t7 = lda_u32(t6, live);
	let t8 = t3 + t7;
	let t9 = splat(7u32);
	let t10 = t8 + t9;
	let t11 = splat(!7u32);
	let t12 = t10 & t11;
	let t13 = splat(488u32);
	let t14 = t13 + t12;
	let t15 = splat(8u32);
	let t16 = t15 * x1;
	let t17 = t14 + t16;
	res = cat_w(lo(t17), Z2);
	return res;
}

/// `merge_stats_items_n`.
pub(super) unsafe fn i36456cb6006046ca(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16: R<2>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs2(t18);
		} else {
			t16 = i44320737b8ba6a8a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		let t22 = ic98630a5463dc2aa(l, lid0, t14, x8, t16);
		let t23: R<2>;
		let t24 = bits(&t14);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t28 = i3985493897ff55d0(l, lid0, splat(u32::MAX), t27);
				t25[j] = t28;
			}
			t23 = regs2(t25);
		} else {
			t23 = i2536748b5c1d2bee(l, lid0, t14, t22.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t23, t12);
	}
	res = t12;
	return res;
}

/// `ix_ordered`.
pub(super) unsafe fn i3693d2357ac36d4b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i6055575a4875edd9(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = t0 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = Z2;
	res = cne_r(t5, t6);
	return res;
}

/// `cache_open_open_items_n`.
#[inline]
pub(super) unsafe fn i36c058eb18e83913(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_next`.
pub(super) unsafe fn i375e0d51641a6f66(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = x0 + splat64(104u64);
			let t5 = lda_u32(t4, t3);
			let t6 = x0 + splat64(108u64);
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = t3 & t8;
			if !any(&t3) { break; }
			let mut t9 = Z2;
			let t10 = x0 + splat64(96u64);
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = Z2;
			let t15 = t3 & t13;
			let t16 = t3 & !t13;
			if any(&t15) {
				let t17 = x0 + splat64(8u64);
				let t18 = lda_u64(t17, t15);
				let t19 = x0 + splat64(100u64);
				let t20 = lda_u32(t19, t15);
				let t21 = x0 + splat64(104u64);
				let t22 = lda_u32(t21, t15);
				let t23: R<2>;
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words4(t18);
					let t26 = words2(t20);
					let t27 = words2(t22);
					let mut t28 = [0u32; 8];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((t25[8 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8) as usize as u64);
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = i404005bbc0bf0ff4(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs2(t28);
				} else {
					t23 = i404005bbc0bf0ff4(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = x0 + splat64(104u64);
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = x0 + splat64(104u64);
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = t37 + t12;
			sta_u32(t36, t3, t39);
			let t40 = x0 + splat64(8u64);
			let t41 = t40 + splat64(32u64);
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = x0 + splat64(8u64);
			let t45 = t44 + splat64(36u64);
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = t43 | t47;
			let t49 = t3 & t48;
			if any(&t49) {
				t9 = t9 | t49;
			}
			let t50: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r])));
			if any(&t50) {
				let t51 = x0 + splat64(8u64);
				let t52 = x0 + splat64(92u64);
				let t53 = lda_u32(t52, t50);
				let t54 = icaf2e28603a1602e(l, lid0, t50, t51, x1, t53);
				let t55 = x0 + splat64(72u64);
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = t50 & t57;
				if any(&t58) {
					let t59 = x0 + splat64(96u64);
					let t60 = lda_u32(t59, t58);
					let t61 = Z2;
					let t62 = ceq_r(t60, t61);
					let t63 = t58 & t62;
					{
						let t64 = x0 + splat64(108u64);
						let t65 = lda_u32(t64, t63);
						let t66 = x0 + splat64(104u64);
						sta_u32(t66, t63, t65);
					}
					t9 = t9 | t58;
				}
				let t67: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r])));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = x0 + splat64(80u64);
					let t71: [usize; 8] = core::array::from_fn(|j| t68[j].wrapping_add(80u64 as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = x0 + splat64(84u64);
					let t74: [usize; 8] = core::array::from_fn(|j| t68[j].wrapping_add(84u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = x0 + splat64(8u64);
					let t77: [usize; 8] = core::array::from_fn(|j| t68[j].wrapping_add(8u64 as u64 as usize));
					let t78 = idee90a11470583dd(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = t67 & t78;
					{
						res = bsl_r(t79, x1, res);
						live = live & !t79;
					}
				}
			}
			t3 = t3 & live;
		}
		let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t80) {
			let t81 = x0 + splat64(88u64);
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = t80 & t84;
			{
				res = bsl_r(t85, t83, res);
				live = live & !t85;
			}
			let t86: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r])));
			if any(&t86) {
				let t87 = x0 + splat64(88u64);
				let t88 = lda_u32(t87, t86);
				ie7bfbd792eea0d6e(l, lid0, t86, x0, t88);
			}
		}
		let t89 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `cache_hash`.
pub(super) unsafe fn i37a6938286dd50dd(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		let t0 = splat(x4);
		let t1 = clt_r(t0, x1);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = x2 + splat64((x4 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, live);
		let t5: R<2> = lo(t4);
		let t6 = shl64(cat_w(t5, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t6;
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t8: R<2> = lo(x1);
	let t9 = shl64(cat_w(t8, Z2), 40u64 as u32);
	let t10: R<2> = lo(x0);
	let t11 = cat_w(t10, Z2) ^ t9;
	x5 = t11 * splat64(11400714819323198485u64);
	let t12 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t12;
	let t13 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t13;
	let t14 = shr64(x5, 32u64 as u32);
	res = lo(t14);
	return res;
}

/// `clif_rel_group`.
pub(super) unsafe fn i37c083f6b0f441a1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<4>) -> R<4> {
	let mut x4: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x9, mut x17, mut x19, mut x24, mut x32, mut x33, mut x34] = [Z2; 8];
	let [mut x6, mut x7, mut x8, mut x10, mut x13, mut x14, mut x15, mut x16, mut x18, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 23];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u64;
	x5 = Z2;
	let t0 = splat64(0u64);
	x6 = t0;
	x7 = t0;
	x8 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u64));
	x9 = lda_u32(t1, live);
	x10 = sx64(x9);
	x11 = x4.wrapping_add(112u64);
	x12 = x11 & 18446744073709551608u64;
	x13 = x10 * splat64(8u64);
	x14 = splat64(x12) + x13;
	x15 = cat_w(lo(x5), Z2);
	x16 = x15 * splat64(120u64);
	x7 = x14 + x16;
	let t2 = x7 + splat64(36u64);
	let t3 = x0 + t2;
	x17 = lda_u32(t3, live);
	x18 = cat_w(lo(x17), Z2);
	let t4 = eq64(x18, splat64(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r])));
	let t5 = splat(0i32 as u32);
	let t6 = cne_r(x19, t5);
	let t7 = live & t6;
	{
		x20 = 0u64;
		x21 = x20;
		let t8 = splat64(x21);
		x8 = bsl_w(t7, t8, x8);
	}
	let t9 = live & !t6;
	{
		let t10 = x7 + splat64(24u64);
		let t11 = x0 + t10;
		x22 = lda_u64(t11, t9);
		x23 = x6 & x22;
		let t12 = x7 + splat64(32u64);
		let t13 = x0 + t12;
		x24 = lda_u32(t13, t9);
		x25 = sx64(x24);
		x26 = x7 + splat64(32u64);
		x27 = x26 & splat64(18446744073709551612u64);
		x28 = x25 * splat64(4u64);
		x29 = x27 + x28;
		x30 = shl64(x23, 2u64 as u32);
		x31 = x29 + x30;
		let t14 = x0 + x31;
		x32 = lda_u32(t14, t9);
		let t15 = x31 + splat64(4u64);
		let t16 = x0 + t15;
		x33 = lda_u32(t16, t9);
		x34 = x33 - x32;
		x35 = cat_w(lo(x32), Z2);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w(t9, x39, x8);
	}
	res = x8;
	return res;
}

/// `room_of_room_of_items_inner`.
pub(super) unsafe fn i3876a2a8443a7e6a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i6043c0ce46caf38a(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn i38bc0e7bb907f6f2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `runs_set`.
pub(super) unsafe fn i38db9bbbc7b2a317(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z2;
	let t4 = cne_r(t2, t3);
	let t5 = t4 & live;
	if any(&t5) {
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8: R<2> = lo(t7);
		let t9 = x4 + cat_w(t8, Z2);
		let t10 = x0 + t9;
		sta_u64(t10, live, x3);
	} else {
		let t11: R<2> = lo(x3);
		let t12 = splat(4u32);
		let t13 = t12 * x1;
		let t14: R<2> = lo(t13);
		let t15 = x4 + cat_w(t14, Z2);
		let t16 = x0 + t15;
		sta_u32(t16, live, t11);
	}
}

/// `atom_hash`.
pub(super) unsafe fn i39052cfa49aa3a92(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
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
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i322123045216bc8b(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i391f10ed26b99b27(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = id5a932b1465afc85(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as usize as u64);
				let t12 = splat64((((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = ibf12e0dfc47d0513(l, lid0, splat(u32::MAX), t11, t12, 1u32);
				t9[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = regs2(t9);
		} else {
			t5 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 1u32);
		}
		let t14 = splat(1u32);
		let t15 = ceq_r(t5, t14);
		let t16 = t15 & live;
		if any(&t16) {
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t18: R<2>;
			let t19 = bits(&live);
			if t19.count_ones() <= 2 {
				let t20 = words4(x0);
				let t21 = words4(x1);
				let t22 = words2(t17);
				let mut t23 = [0u32; 8];
				let mut t24 = t19;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = splat64((((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8) as usize as u64);
					let t26 = splat64((((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8) as usize as u64);
					let t27 = splat(t22[j]);
					let t28 = i8c4b0bf47ab15e17(l, lid0, splat(u32::MAX), t25, t26, 2u32, t27);
					t23[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t18 = regs2(t23);
			} else {
				t18 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 2u32, t17);
			}
			let t29 = splat(1023u32);
			let t30 = x5 & t29;
			let t31: R<4>;
			let t32 = bits(&live);
			if t32.count_ones() <= 2 {
				let t33 = words4(x0);
				let t34 = words4(x1);
				let t35 = words2(t18);
				let t36 = words2(t30);
				let mut t37 = [0u32; 16];
				let mut t38 = t32;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = splat64((((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8) as usize as u64);
					let t40 = splat64((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as usize as u64);
					let t41 = splat(t35[j]);
					let t42 = splat(t36[j]);
					let t43 = ic65a01c882b55ec6(l, lid0, splat(u32::MAX), t39, t40, t41, t42, 8u32);
					t37[j] = vgetq_lane_u32::<0>(t43[0]);
					t37[8 + j] = vgetq_lane_u32::<0>(t43[2]);
				}
				t31 = regs4(t37);
			} else {
				t31 = ic65a01c882b55ec6(l, lid0, live, x0, x1, t18, t30, 8u32);
			}
			x7 = t31;
			let t44 = splat(7u32);
			let t45 = t44 - x6;
			let t46 = t45 * t0;
			let t47: R<2> = lo(t46);
			let t48 = shrv64(splat64(!0u64), t47);
			x8 = t48 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t49 = x9 & splat64(9187201950435737471u64);
			let t50 = t49 + splat64(9187201950435737471u64);
			let t51 = t50 | x9;
			let t52 = !t51;
			x10 = t52 & splat64(9259542123273814144u64);
			let t53 = x10 & x8;
			let t54 = eq64(t53, splat64(0u64));
			let t55 = live & t54;
			if any(&t55) {
				let t56 = x7 & splat64(71777214294589695u64);
				let t57 = shr64(x7, 8u64 as u32);
				let t58 = t57 & splat64(71777214294589695u64);
				let t59 = t56 + t58;
				x7 = bsl_w(t55, t59, x7);
				let t60 = x7 & splat64(281470681808895u64);
				let t61 = shr64(x7, 16u64 as u32);
				let t62 = t61 & splat64(281470681808895u64);
				let t63 = t60 + t62;
				x7 = bsl_w(t55, t63, x7);
				let t64 = splat(4294967295u32);
				let t65 = lo(x7) & t64;
				let t66 = shr64(x7, 32u64 as u32);
				let t67 = cat_w(t65, Z2) + t66;
				x7 = bsl_w(t55, t67, x7);
				let t68 = x4 + x7;
				let t69: R<2> = lo(t68);
				res = bsl_r(t55, t69, res);
				live = live & !t55;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t14;
			let mut t70 = live;
			loop {
				let t71 = cle_r(x12, x2);
				t70 = t70 & t71;
				if !any(&t70) { break; }
				let t72: R<4>;
				let t73 = bits(&t70);
				if t73.count_ones() <= 2 {
					let t74 = words4(x0);
					let t75 = words4(x1);
					let t76 = words2(x12);
					let mut t77 = [0u32; 16];
					let mut t78 = t73;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = splat64((((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8) as usize as u64);
						let t80 = splat64((((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8) as usize as u64);
						let t81 = splat(t76[j]);
						let t82 = ida13d297446fe999(l, lid0, splat(u32::MAX), t79, t80, 1u32, t81);
						t77[j] = vgetq_lane_u32::<0>(t82[0]);
						t77[8 + j] = vgetq_lane_u32::<0>(t82[2]);
					}
					t72 = regs4(t77);
				} else {
					t72 = ida13d297446fe999(l, lid0, t70, x0, x1, 1u32, x12);
				}
				let t83 = x11 + t72;
				x11 = bsl_w(t70, t83, x11);
				let t84 = t70 & live;
				let t85 = x12 + t14;
				let t86 = x12;
				x12 = t85;
			}
			let t87: R<2> = lo(x11);
			res = bsl_r(live, t87, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_ld_window`.
pub(super) unsafe fn i392b7a25dfa273b1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = x0 + x1;
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = x0 + x1;
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), Z2);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = x0 + x1;
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), Z2);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = x0 + x1;
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), Z2);
		return res;
	}
	let t7 = x0 + x1;
	let t8 = x0 + x1;
	let t9 = splat(7u32);
	let t10 = lo(t8) & t9;
	let t11: R<2> = lo(t10);
	x3 = t7 - cat_w(t11, Z2);
	let t12 = addrs_w(x3, live);
	let t13 = x0 + x1;
	let t14 = lo(t13) & t9;
	let t15 = splat(8u32);
	x4 = t14 * t15;
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: R<2> = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = Z2;
	let t19 = cne_r(x4, t18);
	let t20 = splat(x2.wrapping_mul(8u32));
	let t21 = x4 + t20;
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = t19 & t23;
	let mut t25 = Z4;
	let t26 = live & t24;
	let t27 = live & !t24;
	{
		let t28 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t29: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = t22 - x4;
		let t32: R<2> = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = x5 | t33;
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `merge_xpasses_items_inner`.
pub(super) unsafe fn i392f911e58f552d5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i56ee55f2c5f6de05(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `stat_items`.
pub(super) unsafe fn i3985493897ff55d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `ukl_stc_window`.
pub(super) unsafe fn i39c58cca52da2930(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, mut x2: R<4>, x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + x1;
	let t1 = x0 + x1;
	let t2 = splat(7u32);
	let t3 = lo(t1) & t2;
	let t4: R<2> = lo(t3);
	x4 = t0 - cat_w(t4, Z2);
	let t5 = addrs_w(x4, live);
	let t6 = x0 + x1;
	let t7 = lo(t6) & t2;
	let t8 = splat(8u32);
	x5 = t7 * t8;
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & splat64(x6);
	let t9 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t10: R<2> = lo(x5);
	let t11 = shlv64(splat64(x6), t10);
	let t12 = !t11;
	let t13 = t9 & t12;
	let t14: R<2> = lo(x5);
	let t15 = shlv64(x2, t14);
	let t16 = t13 | t15;
	sta_u64(x4, live, t16);
	let t17 = Z2;
	let t18 = cne_r(x5, t17);
	let t19 = splat(x3);
	let t20 = x5 + t19;
	let t21 = splat(64u32);
	let t22 = cgt_r(t20, t21);
	let t23 = t18 & t22;
	let t24 = live & t23;
	{
		x7 = t21 - x5;
		let t25 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t26: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t27 = ldj_u64(|j| (t26[j] as *const u8) as *const u8);
		let t28: R<2> = lo(x7);
		let t29 = shrv64(splat64(x6), t28);
		let t30 = !t29;
		let t31 = t27 & t30;
		let t32: R<2> = lo(x7);
		let t33 = shrv64(x2, t32);
		let t34 = t31 | t33;
		let t35 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t36: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64(t35, t24, t34);
	}
}

/// `text_char`.
pub(super) unsafe fn i39de85c81bc55f60(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(55296u32);
	let t1 = clt_r(x0, t0);
	let t2 = splat(57344u32);
	let t3 = cge_r(x0, t2);
	let t4 = splat(1114111u32);
	let t5 = cle_r(x0, t4);
	let t6 = t3 & t5;
	res = t1 | t6;
	return res;
}

/// `delta_wide_grid`.
pub(super) unsafe fn i39f04e20a4b5c70e(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = ibf161c3f2e7476e8(l, lid0, live, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(107u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_xpasses_again_inner`.
pub(super) unsafe fn i3a615d48b1df12bf(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x10 = ie8e0a1c6127c5a04(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
								let t28 = i67a5c6a15256327f(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs2(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i67a5c6a15256327f(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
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

/// `runs_sign`.
pub(super) unsafe fn i3a9a1e2bf6fa96be(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline]
pub(super) unsafe fn i3acc2bfc51a32756(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i3b79e3feafec6f37(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: &mut [R<4>; 4], x3: &mut [R<2>; 6]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i29449ef87ecca910(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i936ffd945dca802c(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = t8 & t10;
		if !any(&t8) { break; }
		let mut t11 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14 = splat64(arg0 as usize as u64);
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i28a850379607b0aa(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = t12 & live;
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = !x6;
		let t23 = t8 & t22;
		if any(&t23) {
			t11 = t11 | t23;
		}
		let t24: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r])));
		if any(&t24) {
			let t25 = splat64(arg0 as usize as u64);
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i28a850379607b0aa(l, lid0, t24, t25, t26, x5, t27);
			let t29: R<2> = lo(t28);
			(*x3)[0] = bsl_r(t24, t29, (*x3)[0]);
			let t30 = splat64(arg0 as usize as u64);
			let t31 = splat(x1);
			let t32 = splat(5u32);
			let t33 = i28a850379607b0aa(l, lid0, t24, t30, t31, x5, t32);
			(*((*x3).as_mut_ptr().add(2) as *mut R<4>)) = bsl_w(t24, t33, *((*x3).as_mut_ptr().add(2) as *mut R<4>));
			let t34 = splat64(arg0 as usize as u64);
			let t35 = splat(x1);
			let t36 = splat(6u32);
			let t37 = i28a850379607b0aa(l, lid0, t24, t34, t35, x5, t36);
			(*((*x3).as_mut_ptr().add(4) as *mut R<4>)) = bsl_w(t24, t37, *((*x3).as_mut_ptr().add(4) as *mut R<4>));
			let t38 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t38, res);
			live = live & !t24;
		}
		let t39 = t8 & live;
		let t40: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
		let t41: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
		let t42 = cat_w(lo(t40), lo(t41));
		let t43 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t42;
		let t44 = cat_w(lo(t43), hi(t43));
		let t45 = i936ffd945dca802c(l, lid0, t39, t44);
		x5 = bsl_r(t39, t45, x5);
		t8 = t8 & live;
	}
	if any(&live) {
		let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `ix_place`.
pub(super) unsafe fn i3bce37f42057272a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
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
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37: R<2>;
				let t38 = bits(&t29);
				if t38.count_ones() <= 2 {
					let t39 = words2(t36);
					let t40 = words2(x9);
					let mut t41 = [0u32; 8];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = splat(t39[j]);
						let t44 = splat(t40[j]);
						let t45 = i87952a2fbb15fc6b(l, lid0, splat(u32::MAX), x0, t43, t44);
						t41[j] = vgetq_lane_u32::<0>(t45[0]);
					}
					t37 = regs2(t41);
				} else {
					t37 = i87952a2fbb15fc6b(l, lid0, t29, x0, t36, x9);
				}
				let t46 = t29 & t37;
				{
					let t47 = splat(1u32);
					let t48 = x15 + t47;
					x13 = bsl_r(t46, t48, x13);
				}
				let t49 = t29 & !t37;
				{
					x14 = bsl_r(t49, x15, x14);
				}
			}
			let t50 = x13 - x12;
			let t51 = x10 + t50;
			x10 = bsl_r(t22, t51, x10);
		}
		let t52 = t17 & live;
		let t53 = x12 + x4;
		x12 = bsl_r(t52, t53, x12);
	}
	res = x10;
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
pub(super) unsafe fn i3beb80533c0f0d14(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_ranks_items_n`.
pub(super) unsafe fn i3cf328388c194702(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = t17 + splat64(20u64);
		let t19 = lda_u32(t18, t14);
		let t20: R<2>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t25 = i09079509f58307b1(l, lid0, splat(u32::MAX), t24);
				t22[j] = t25;
			}
			t20 = regs2(t22);
		} else {
			t20 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t26: R<2>;
		let t27 = bits(&t14);
		if t27.count_ones() <= 2 {
			let t28 = words2(t19);
			let t29 = words2(t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = splat(t28[j]);
				let t33 = splat(t29[j]);
				let t34 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t32, t33);
				t30[j] = vgetq_lane_u32::<0>(t34[0]);
			}
			t26 = regs2(t30);
		} else {
			t26 = i82ac3939e193989a(l, lid0, t14, t19, t20);
		}
		let t35 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t36 = ix_on(t14, t4);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38: R<2>;
		let t39 = bits(&t14);
		if t39.count_ones() <= 2 {
			let mut t40 = [0u32; 8];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t43 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t42);
				t40[j] = t43;
			}
			t38 = regs2(t40);
		} else {
			t38 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t44 = t37 * t38;
		let t45: R<2>;
		let t46 = bits(&t14);
		if t46.count_ones() <= 2 {
			let t47 = words2(t26);
			let t48 = words2(t44);
			let mut t49 = [0u32; 8];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = splat(t47[j]);
				let t52 = splat(t48[j]);
				let t53 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t51, t52);
				t49[j] = vgetq_lane_u32::<0>(t53[0]);
			}
			t45 = regs2(t49);
		} else {
			t45 = i82ac3939e193989a(l, lid0, t14, t26, t44);
		}
		t12 = bsl_r(t14, t45, t12);
	}
	res = t12;
	return res;
}

/// `ix_less`.
pub(super) unsafe fn i3d1ca75bca57540d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 24);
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
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = splat(8u32);
		let t15 = t14 * x1;
		let t16 = t13 + t15;
		let t17: R<2> = lo(t16);
		let t18 = t11 + cat_w(t17, Z2);
		let t19 = lda_u64(t18, live);
		let t20: R<2> = lo(t19);
		let t21 = ix_on(live, t0);
		let t22 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t21, 24);
		x5 = t20 & t22;
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b as *const u8, t23, 24);
		let t25 = ix_on(live, t0);
		let t26 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 24);
		let t27 = t14 * x2;
		let t28 = t26 + t27;
		let t29: R<2> = lo(t28);
		let t30 = t24 + cat_w(t29, Z2);
		let t31 = lda_u64(t30, live);
		let t32: R<2> = lo(t31);
		let t33 = ix_on(live, t0);
		let t34 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 24);
		x6 = t32 & t34;
		let t35 = cne_r(x5, x6);
		let t36 = live & t35;
		{
			let t37 = clt_r(x5, x6);
			res = bsl_r(t36, t37, res);
			live = live & !t36;
		}
		if any(&live) {
			let t38 = clt_r(x1, x2);
			res = bsl_r(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `rr_sym_at`.
pub(super) unsafe fn i3d1da6b21d3d2044(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = (*x0)[2] + splat64(344u64);
	let t1 = lda_u32(t0, live);
	let t2 = (*x0)[2] + splat64(348u64);
	let t3 = lda_u32(t2, live);
	let t4 = t1 + t3;
	let t5 = splat(7u32);
	let t6 = t4 + t5;
	let t7 = splat(!7u32);
	let t8 = t6 & t7;
	let t9 = splat(488u32);
	let t10 = t9 + t8;
	let t11 = splat(8u32);
	let t12 = t11 * x1;
	let t13 = t10 + t12;
	res = cat_w(lo(t13), Z2);
	return res;
}

/// `merge_xpasses_more`.
pub(super) unsafe fn i3d9d672e933e7d64(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i64061235876550ca(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = iec7ee5e1367fbc14(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = i57cae44a7d4446b8(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = i85c279888c4e1613(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = t21 * t22;
	let t24 = splat(32u32);
	x10 = iec7ee5e1367fbc14(l, lid0, live, t18, t24, t23);
	res = x9 | x10;
	return res;
}

/// `text_len`.
pub(super) unsafe fn i3df5aee45cd31748(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = ibd3aaf17f8c667e3(l, lid0, t1, x0, &mut x1, &mut x2);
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

/// `text_hex`.
pub(super) unsafe fn i3e28a35b8784092f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<2> = lo(x1);
	let t2 = x0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t0 & t5;
	let t7 = live & t6;
	{
		let t8 = x1;
		x1 = x1 - t7;
	}
	let t9 = ceq_r(x1, x2);
	let t10 = live & t9;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13 = clt_r(x1, x2);
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14: R<2> = lo(x1);
			let t15 = x0 + cat_w(t14, Z2);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17 = x4 - t16;
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = Z2;
			let t21 = t12 & t19;
			let t22 = t12 & !t19;
			{
				let t23 = x4 - t16;
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = x4 | t24;
				let t26 = splat(97u32);
				let t27 = t25 - t26;
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = Z2;
				let t31 = t22 & t29;
				let t32 = t22 & !t29;
				{
					let t33 = x4 | t24;
					let t34 = t33 - t26;
					let t35 = t34 + t18;
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = t12 & t38;
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = live & !t39;
			}
			let t41 = t12 & live;
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<2> = lo(x5);
				let t44 = t42 + cat_w(t43, Z2);
				x3 = bsl_w(t41, t44, x3);
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46 = t41 & t45;
				{
					let t47 = splat(4294967295u32);
					res = bsl_r(t46, t47, res);
					live = live & !t46;
				}
			}
			let t48 = t12 & live;
			let t49 = splat(1u32);
			let t50 = x1 + t49;
			let t51 = x1;
			x1 = t50;
			t12 = t12 & live;
		}
		if any(&live) {
			let t52: R<2> = lo(x3);
			res = bsl_r(live, t52, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_stats_items_inner`.
pub(super) unsafe fn i3ed7a2fda8cfcfe1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i36456cb6006046ca(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `merge_pscan_items_n`.
pub(super) unsafe fn i3eea4bb7a336b569(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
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
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `square_map_items_inner`.
pub(super) unsafe fn i3ef2708008197c2a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = id873d26e4f4e2f84(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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


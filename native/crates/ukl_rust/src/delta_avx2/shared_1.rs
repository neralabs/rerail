//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `same_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00310512a2c93573(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: R<1>, x3: *const u8, x4: R<1>, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat64(arg0 as usize as u64);
		let t3 = splat(x1);
		let t4 = splat(x6);
		let t5 = i2b122b601e8332ed(l, lid0, t0, t2, t3, x2, t4);
		let t6: R<2>;
		let t7 = bits(&t0);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x3, t8[j], x6);
				let t12: u64 = t11 as u64;
				t9[j] = t12 as u32;
				t9[8 + j] = (t12 >> 32) as u32;
			}
			t6 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			let t13 = splat64(x3 as usize as u64);
			let t14 = splat(x6);
			t6 = ida10d64194e4ab8c(l, lid0, t0, t13, x4, t14);
		}
		let t15 = ne64(t5, t6);
		let t16: R<1> = R([vandq_u32(t0[0], t15[0])]);
		{
			let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t17[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t18: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t19 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t20 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `change_rows_change_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i003ebc26d24f1cad(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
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
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i70dde5f75feeebf5(l, lid0, arg0, arg2, 0i32 != 0, t15, t16, 0u64 as u64 as usize as *const u8, x9, x10, arg8, arg8_x7);
}

/// `k0_pass_keep_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00917cfcebd31fd7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00d49dbdf03280dc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8ed27d1520d30ab5(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00ebfe2efd1583b5(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<1> = R([vbslq_u32(live[0], x1[0], Z)]);
	let t1 = vmaxvq_u32(t0[0]);
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0109f31bcaeaaed1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<1>; 16], x4: u32, x5: u32, x6: u32) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = ifbf29e6a87ce9f48(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4: R<1> = R([vaddq_u32(x8[0], t3[0])]);
			let t5 = splat64(0u64);
			let t6 = words1(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z1;
		let t8: R<1> = R([vaddq_u32(x8[0], t7[0])]);
		let t9 = splat(x4);
		let t10 = words1(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12: R<1> = R([vaddq_u32(x8[0], t11[0])]);
		let t13 = words1(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words1(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19: R<1> = R([vaddq_u32(x8[0], t18[0])]);
		let t20 = splat(t17);
		let t21 = words1(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
		let t24 = splat(256u32);
		let t25: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i9e8c38cba9212e07(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			let t31 = i9e8c38cba9212e07(l, lid0, live, x6);
			t26 = splat(t31);
		}
		i9c3098a79334c569(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33: R<1> = R([vaddq_u32(x8[0], t32[0])]);
		let t34: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
		let t37 = splat(6u32);
		i6a6172a756aa72c7(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `order_passes_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0164eb24be01000b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_128: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_128 = (t0.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = ia4a1ab86f8177c7b(l, lid0, live, x7, x6_128, x6_108);
	}
	res = t1;
	return res;
}

/// `ix_ordered`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i016c4d1cf2e2fd5e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i48fb66cf124d0b2a(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z1;
	res = R([vcneq_u32(t4[0], t5[0])]);
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i019afd1e0e592dbf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i2db03d963e1b1a89(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 40);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 40);
			let t24 = i10892b80e35f9412(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i908b94819085412c(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01c0be4ab55ad97d(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	let t0 = ifc5701b07e11cba0(l, lid0, x0, x1);
	res = t0 as i64;
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01c8bcdbaa983924(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ib7c24f594b631e17(l, lid0, live, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let mut t4 = splat(if (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64 { u32::MAX } else { 0 });
		if ((((x0.wrapping_add(56usize) as *const u64).read_unaligned()) >= (1024u64))) {
			let t5: R<1>;
			let t6 = bits(&live);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as i64);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				t5 = i6530994c99f3902c(l, lid0, live, x0, x1);
			}
			let t11 = ix_on(live, t5);
			let t12 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t11, 16);
			t4 = eq64(t12, splat64((-1i64) as u64));
		}
		let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t15 = bits(&live);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					ia24cedc4624d8b5a(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				ia24cedc4624d8b5a(l, lid0, live, x0);
			}
			let t17: R<1>;
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t20 = [0u32; 8];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
					t20[j] = t22;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
			} else {
				t17 = i6530994c99f3902c(l, lid0, live, x0, x1);
			}
			x3 = t17;
			let t23 = ix_on(live, x3);
			let t24 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t23, 16);
			let t25 = eq64(t24, splat64((-1i64) as u64));
			let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
			{
				let t27 = words1(x3);
				stj_u64(t26, x1, |j| (x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut u8).add(t27[j] as usize * 16));
				let t28 = splat64(0i64 as u64);
				let t29 = words1(x3);
				stj_u64(t26, t28, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t29[j] as usize * 16));
				let t30 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
				if any(&t26) { (x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
			let t31: R<1> = R([vbicq_u32(live[0], t25[0])]);
			if any(&t31) {
				let t32 = ix_on(t31, x3);
				let t33 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t32, 16);
				let t34 = eq64(t33, splat64(0i64 as u64));
				let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
				{
					let t36 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
					if any(&t35) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
				}
			}
			let t37 = ix_on(live, x3);
			x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t37, 16);
			let t38 = splat64(2u64) * x4;
			let t39 = t38 * splat64(x2);
			let t40 = t39 + splat64(x2.wrapping_mul(x2));
			let t41 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) + t40;
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t41);
			let t43 = bits(&live);
			if t43 != 0 { let j = 31 - t43.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t42[8 + j] as u64) << 32 | t42[j] as u64); }
			let t44 = ix_on(live, x3);
			let t45 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t44, 16);
			let t46 = t45 + splat64((x2 as i64) as u64);
			let t47 = words1(x3);
			stj_u64(live, t46, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t47[j] as usize * 16));
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t48[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_t_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i021962cfc8765814(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vcgeq_u32(x0[0], t0[0])]);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(!0u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6: R<1> = R([vmulq_u32(x0[0], t0[0])]);
		let t7: R<1> = R([t6[0]]);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t9[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `clif_t_ld`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i026e828e67d22b49(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = i814a10425bec4c3e(l, lid0, live, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = iff8cac079a8055fb(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `probe_order`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02abafad3da59e09(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z1; 17];
	let [mut x2, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	for j in 0..8 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<1> = R([vld1q_u32(t6xl.as_ptr().add(0))]);
	let t8: R<1> = R([vld1q_u32(t6xh.as_ptr().add(0))]);
	let t9 = cat_w(t7, t8);
	x3 = R([t9[0]]);
	let t10 = splat(40u32);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x4 = ia794f45399d118eb(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
	x5 = ia794f45399d118eb(l, lid0, live, x2, t13);
	let t14: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	let t15 = i9b1c3f4b861184ea(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(160u64);
	sta_u32(t16, live, t15);
	let t17 = Z1;
	x6 = t17;
	x7 = x4;
	let t18: R<1> = R([vcneq_u32(x5[0], t17[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vaddq_u32(x3[0], t12[0])]);
		let t21: R<1>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t20);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t21 = i9b1c3f4b861184ea(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29: R<1> = R([vcltq_u32(x9[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
			let mut t31: R<1> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x9[0])]);
				let t34: R<1> = R([vaddq_u32(x8[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x2 + cat_w(t35, Z1);
				let t37 = lda_u64(t36, t30);
				let t38: R<2>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t41 = [0u32; 16];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i479000efa22ebcc5(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t38 = core::mem::transmute::<[u32; 16], R<2>>(t41);
				} else {
					t38 = id8c744f60e131b4a(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = R([vbslq_u32(t30[0], t45[0], t31[0])]);
			}
			t28 = R([vandq_u32(t28[0], t31[0])]);
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = R([vsubq_u32(x9[0], t28[0])]);
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48: R<1> = R([vcltq_u32(x10[0], x5[0])]);
			let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52: R<1> = R([vmulq_u32(t51[0], x10[0])]);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				let t54: R<1> = R([t53[0]]);
				let t55 = x2 + cat_w(t54, Z1);
				let t56 = lda_u64(t55, t49);
				let t57: R<2>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = i479000efa22ebcc5(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[8 + j] = (t63 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t60);
				} else {
					t57 = id8c744f60e131b4a(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = R([vbslq_u32(t49[0], t64[0], t50[0])]);
			}
			t47 = R([vandq_u32(t47[0], t50[0])]);
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = R([vsubq_u32(x10[0], t47[0])]);
		}
		let t66: R<1> = R([vcgtq_u32(x9[0], t17[0])]);
		let mut t67 = Z1;
		let t68: R<1> = R([vandq_u32(t19[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t19[0], t66[0])]);
		{
			let t70 = splat(1u32);
			let t71: R<1> = R([vsubq_u32(x9[0], t70[0])]);
			t67 = R([vbslq_u32(t68[0], t71[0], t67[0])]);
		}
		{
			t67 = R([vbslq_u32(t69[0], t17[0], t67[0])]);
		}
		let t72 = splat(64u32);
		let t73: R<1> = R([vmulq_u32(t67[0], t72[0])]);
		x6 = R([vbslq_u32(t19[0], t73[0], x6[0])]);
		let t74: R<1> = R([vmulq_u32(x10[0], t72[0])]);
		let t75: R<1> = R([vcltq_u32(t74[0], x4[0])]);
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t19[0], t75[0])]);
		let t78: R<1> = R([vbicq_u32(t19[0], t75[0])]);
		{
			let t79: R<1> = R([vmulq_u32(x10[0], t72[0])]);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], x4[0], t76[0])]);
		}
		x7 = R([vbslq_u32(t19[0], t76[0], x7[0])]);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82: R<1> = R([vaddq_u32(x3[0], t81[0])]);
	x12 = ia794f45399d118eb(l, lid0, live, x2, t82);
	let t83: R<1> = R([vcneq_u32(x12[0], t17[0])]);
	let t84 = x0 + splat64(124u64);
	let t85 = lda_u32(t84, live);
	let t86: R<1> = R([vcgeq_u32(t85[0], x11[0])]);
	let t87: R<1> = R([vandq_u32(t83[0], t86[0])]);
	let t88: R<1> = R([vandq_u32(live[0], t87[0])]);
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91: R<1> = R([vcltq_u32(t90[0], x11[0])]);
			t89 = R([vandq_u32(t89[0], t91[0])]);
			if !any(&t89) { break; }
			let t92: R<2>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t95 = [0u32; 16];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = i479000efa22ebcc5(l, lid0, splat(u32::MAX), ((t94[8 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t92 = core::mem::transmute::<[u32; 16], R<2>>(t95);
			} else {
				t92 = id8c744f60e131b4a(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t100[r], x13[r])));
			let t101: R<1> = R([vandq_u32(t89[0], live[0])]);
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103: R<1> = R([vaddq_u32(x3[0], t81[0])]);
		let t104: R<1>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t107 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
			let mut t108 = [0u32; 8];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = core::mem::transmute::<[u32; 8], R<1>>(t108);
		} else {
			t104 = i9b1c3f4b861184ea(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = R([t111[0]]);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z1;
		loop {
			let t114: R<1> = R([vcltq_u32(x18[0], x7[0])]);
			t112 = R([vandq_u32(vbicq_u32(t112[0], t113[0]), t114[0])]);
			if !any(&t112) { break; }
			let t115: R<1> = R([vaddq_u32(x15[0], x18[0])]);
			let t116: R<1> = R([t115[0]]);
			let t117 = x2 + cat_w(t116, Z1);
			let t118 = lda_u8(t117, t112);
			let t119: R<1> = R([vceqq_u32(t118[0], x16[0])]);
			let t120: R<1> = R([vandq_u32(t112[0], t119[0])]);
			let mut t121: R<1> = t119;
			if any(&t120) {
				let t122 = ia2e740a6367c8494(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124: R<1> = R([vceqq_u32(t122[0], t123[0])]);
				t121 = R([vbslq_u32(t120[0], t124[0], t121[0])]);
			}
			let t125: R<1> = R([vandq_u32(t112[0], t121[0])]);
			if any(&t125) {
				x17 = R([vbslq_u32(t125[0], x18[0], x17[0])]);
				t113 = R([vorrq_u32(t113[0], t125[0])]);
			}
			let t126: R<1> = R([vbicq_u32(vandq_u32(t112[0], live[0]), t113[0])]);
			let t127 = splat(1u32);
			let t128: R<1> = R([vaddq_u32(x18[0], t127[0])]);
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130: R<1> = R([vcltq_u32(x17[0], x7[0])]);
		let t131: R<1> = R([vandq_u32(t88[0], t130[0])]);
		{
			let t132 = splat(1u32);
			let t133: R<1> = R([vaddq_u32(x17[0], t132[0])]);
			x19 = R([vbslq_u32(t131[0], t133[0], x19[0])]);
			let mut t134 = t131;
			loop {
				let t135 = bits(&t134);
				if t135.count_ones() <= 2 {
					let mut t136 = t135;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
						let mut x2_j: *const u8 = ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let mut x19_j: u32 = t141[j];
						loop {
							let mut t142: bool = x19_j < x7_j;
							if t142 {
								t142 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t142 { break; }
							let t143 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t144 = words1(x19);
						t144[j] = x19_j as u32;
						x19 = regs1(t144);
					}
					break;
				}
				let t145: R<1> = R([vcltq_u32(x19[0], x7[0])]);
				let t146: R<1> = R([vaddq_u32(x15[0], x19[0])]);
				let t147: R<1> = R([t146[0]]);
				let t148 = x2 + cat_w(t147, Z1);
				let t149 = lda_u8(t148, t134);
				let t150: R<1> = R([vceqq_u32(t149[0], x16[0])]);
				let t151: R<1> = R([vandq_u32(t145[0], t150[0])]);
				t134 = R([vandq_u32(t134[0], t151[0])]);
				if !any(&t134) { break; }
				let t152 = x19;
				x19 = R([vsubq_u32(x19[0], t134[0])]);
			}
			let mut t153 = t131;
			loop {
				let t154: R<1> = R([vaddq_u32(x17[0], t132[0])]);
				let t155: R<1> = R([vcgtq_u32(x19[0], t154[0])]);
				let t156: R<1> = R([vandq_u32(t153[0], t155[0])]);
				let mut t157: R<1> = t155;
				if any(&t156) {
					let t158: R<1> = R([vsubq_u32(x19[0], t132[0])]);
					let t159 = ia2e740a6367c8494(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161: R<1> = R([vcneq_u32(t159[0], t160[0])]);
					t157 = R([vbslq_u32(t156[0], t161[0], t157[0])]);
				}
				t153 = R([vandq_u32(t153[0], t157[0])]);
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = R([vaddq_u32(x19[0], t153[0])]);
			}
		}
		let t163 = x0 + splat64(148u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(152u64);
		sta_u32(t164, t88, x19);
		live = R([vbicq_u32(live[0], t88[0])]);
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t165 = R([vandq_u32(t165[0], t166[0])]);
			if !any(&t165) { break; }
			let t167: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x20 = R([vshlq_u32(t167[0], vdupq_n_s32(-1))]);
			let t168 = x0 + splat64(124u64);
			let t169 = lda_u32(t168, t165);
			let t170 = ia2e740a6367c8494(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t170[0]), vreinterpretq_s32_u32(t171[0]))]);
			let t173: R<1> = R([vandq_u32(t165[0], t172[0])]);
			{
				let t174 = splat(1u32);
				let t175: R<1> = R([vaddq_u32(x20[0], t174[0])]);
				x6 = R([vbslq_u32(t173[0], t175[0], x6[0])]);
			}
			let t176: R<1> = R([vbicq_u32(t165[0], t172[0])]);
			{
				x7 = R([vbslq_u32(t176[0], x20[0], x7[0])]);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178: R<1> = R([vcltq_u32(x21[0], x4[0])]);
			let t179: R<1> = R([vandq_u32(t177[0], t178[0])]);
			let mut t180: R<1> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(124u64);
				let t182 = lda_u32(t181, t179);
				let t183 = ia2e740a6367c8494(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185: R<1> = R([vceqq_u32(t183[0], t184[0])]);
				t180 = R([vbslq_u32(t179[0], t185[0], t180[0])]);
			}
			t177 = R([vandq_u32(t177[0], t180[0])]);
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = R([vsubq_u32(x21[0], t177[0])]);
		}
		let t187 = x0 + splat64(148u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(152u64);
		sta_u32(t188, live, x21);
	}
}

/// `sk_cell`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02c133942fbd0384(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x1) < (32u32)) {
		t0 = x1;
	} else {
		t0 = 32u32;
	}
	res = x0.wrapping_mul(32u32).wrapping_add(t0).wrapping_sub(1u32);
	return res;
}

/// `phase_pstarts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03308cd127871d6e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = i52a73cb6ac625859(l, lid0, t3, x0b, x0i, x1b, x1i, t0);
		let t6 = iota(x2.wrapping_sub(1u32));
		let t7 = i52a73cb6ac625859(l, lid0, t3, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t5, t7);
		t4 = R([vbslq_u32(t3[0], t8[0], t4[0])]);
	}
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t15 + cat_w(t20, Z1);
	sta_u32(t21, live, t9);
}

/// `intern_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0359c03582ee1835(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x29: *const u8 = core::ptr::null();
	let mut x30: u32 = 0;
	let mut x31: u64 = 0;
	let mut x38: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let [mut x22, mut x23, mut x32, mut x35, mut x36, mut x37, mut x39, mut x40, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x55, mut x56, mut x33_0, mut x41_0, mut x42_0, mut x33_4, mut x33_8, mut x33_12, mut x33_16, mut x33_20, mut x33_24, mut x33_25, mut x33_26, mut x33_28] = [Z1; 31];
	let mut x34 = Z2;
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
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i3b2b80f21a5d3b8d(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t16);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i45693f05a5128d5e(l, lid0, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	x20 = ic6c76029baab2bd9(l, lid0, t15.as_ptr());
	let t18 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x19.wrapping_sub(1u32));
	let t19 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = i8b9f583bcaa74dcc(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
	let t21 = splat(4294967295u32);
	let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
	let mut t23 = Z1;
	let t24: R<1> = R([vmvnq_u32(t22[0])]);
	{
		let t25 = splat(x19);
		t23 = R([vbslq_u32(t22[0], t25[0], t23[0])]);
	}
	{
		let t26 = Z1;
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	x22 = t23;
	let t27 = splat(2u32);
	let t28: R<1> = R([vaddq_u32(x22[0], t27[0])]);
	let t29 = splat(2u32.wrapping_mul(x20));
	x23 = R([vaddq_u32(t28[0], t29[0])]);
	x24 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x25 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x26 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t30 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x27 = t30.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x28 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x29 = arg8_x7.wrapping_add((3u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x30 = 0u32;
	let mut t31 = live;
	loop {
		let t32 = splat(x30);
		let t33: R<1> = R([vcltq_u32(t32[0], x23[0])]);
		t31 = R([vandq_u32(t31[0], t33[0])]);
		if !any(&t31) { break; }
		x31 = i7cf1c823bd3f8253(l, lid0, t31, t15.as_ptr(), x17, x22, x23, x30, x29, x9, x10, arg8);
		x30 = x31.wrapping_shr(32u64 as u32) as u32;
		let t34 = iota(x9);
		let t35 = splat(x31 as u32);
		let t36: R<1> = R([vcltq_u32(t34[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vandq_u32(t31[0], t36[0])]);
		let t39: R<1> = R([vbicq_u32(t31[0], t36[0])]);
		if any(&t38) {
			let mut t40: R<1>;
			if all(&t38) {
				let t41 = (x29 as *const u32).add(x9 as usize);
				t40 = R([vld1q_u32(t41.add(0))]);
			} else {
				let t42 = ix_on(t38, t34);
				let t43 = x29 as *const u32;
				let mut t44 = Z1;
				let t45 = words1(t42);
				t44 = ldj_u32(|j| t43.add(t45[j] as usize) as *const u8);
				t40 = t44;
			}
			t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
		}
		{
			t37 = R([vbslq_u32(t39[0], t21[0], t37[0])]);
		}
		x32 = t37;
		x33_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_28 = t21;
		let t46: R<1> = R([vcneq_u32(x32[0], t21[0])]);
		let t47: R<1> = R([vandq_u32(t31[0], t46[0])]);
		if any(&t47) {
			let t48 = i3ed4d7c74244f512(l, lid0, t47, t15.as_ptr(), x17, x18, x22, x32);
			let t49 = iota(0u32);
			let t50 = ix_on(t47, t49);
			let t51 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t50, 32);
			x33_0 = R([vbslq_u32(t47[0], t51[0], x33_0[0])]);
			let t52 = ix_on(t47, t49);
			let t53 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t52, 32);
			x33_4 = R([vbslq_u32(t47[0], t53[0], x33_4[0])]);
			let t54 = ix_on(t47, t49);
			let t55 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(8) as *const u8, t54, 32);
			x33_8 = R([vbslq_u32(t47[0], t55[0], x33_8[0])]);
			let t56 = ix_on(t47, t49);
			let t57 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(12) as *const u8, t56, 32);
			x33_12 = R([vbslq_u32(t47[0], t57[0], x33_12[0])]);
			let t58 = ix_on(t47, t49);
			let t59 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(16) as *const u8, t58, 32);
			x33_16 = R([vbslq_u32(t47[0], t59[0], x33_16[0])]);
			let t60 = ix_on(t47, t49);
			let t61 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(20) as *const u8, t60, 32);
			x33_20 = R([vbslq_u32(t47[0], t61[0], x33_20[0])]);
			let t62 = ix_on(t47, t49);
			let t63 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(24) as *const u8, t62, 32);
			let t64: R<1> = R([vtstq_u32(t63[0], t63[0])]);
			x33_24 = R([vbslq_u32(t47[0], t64[0], x33_24[0])]);
			let t65 = ix_on(t47, t49);
			let t66 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(25) as *const u8, t65, 32);
			let t67: R<1> = R([vtstq_u32(t66[0], t66[0])]);
			x33_25 = R([vbslq_u32(t47[0], t67[0], x33_25[0])]);
			let t68 = ix_on(t47, t49);
			let t69 = ld_u16((t48.as_ptr() as *const u8).wrapping_add(26) as *const u8, t68, 32);
			x33_26 = R([vbslq_u32(t47[0], t69[0], x33_26[0])]);
			let t70 = ix_on(t47, t49);
			let t71 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(28) as *const u8, t70, 32);
			x33_28 = R([vbslq_u32(t47[0], t71[0], x33_28[0])]);
		}
		let mut t72 = Z2;
		let t73: R<1> = R([vandq_u32(t31[0], x33_24[0])]);
		let t74: R<1> = R([vbicq_u32(t31[0], x33_24[0])]);
		if any(&t73) {
			let mut t75 = [[0u8; 32]; 8];
			let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
			let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
			let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
			let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
			let t80 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
			let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
			let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
			let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
			let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
			for j in 0..8 { (t75[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t76[j]); (t75[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t77[j]); (t75[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t78[j]); (t75[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t79[j]); (t75[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t80[j]); (t75[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t81[j]); (t75[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t82[j] != 0); (t75[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t83[j] != 0); (t75[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t84[j] as u16); (t75[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t85[j]); }
			let t86: R<2>;
			let t87 = bits(&t73);
			if t87.count_ones() <= 2 {
				let mut t88 = [0u32; 16];
				let mut t89 = t87;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = ((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t91 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t90);
					t88[j] = vgetq_lane_u32::<0>(t91[0]);
					t88[8 + j] = vgetq_lane_u32::<0>(t91[1]);
				}
				t86 = core::mem::transmute::<[u32; 16], R<2>>(t88);
			} else {
				t86 = i1b2a03d73231b1bc(l, lid0, t73, t75.as_ptr() as *const u8, 0u32);
			}
			t72 = R(core::array::from_fn(|r| vbslq_u32(t73[0], t86[r], t72[r])));
		}
		{
			let t92 = splat64(0u64);
			t72 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t92[r], t72[r])));
		}
		x34 = t72;
		let mut t93 = Z1;
		let t94: R<1> = R([vandq_u32(t31[0], x33_24[0])]);
		let t95: R<1> = R([vbicq_u32(t31[0], x33_24[0])]);
		if any(&t94) {
			let mut t96 = [[0u8; 32]; 8];
			let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
			let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
			let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
			let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
			let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
			let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
			let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
			let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
			let t105 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
			let t106 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
			for j in 0..8 { (t96[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t97[j]); (t96[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t98[j]); (t96[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t99[j]); (t96[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t100[j]); (t96[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t101[j]); (t96[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t102[j]); (t96[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t103[j] != 0); (t96[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t104[j] != 0); (t96[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t105[j] as u16); (t96[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t106[j]); }
			let t107: R<1>;
			let t108 = bits(&t94);
			if t108.count_ones() <= 2 {
				let t109 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
				let mut t110 = [0u32; 8];
				let mut t111 = t108;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112: *const u8 = ((t96.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t113 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t17.as_ptr(), t112, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					t110[j] = vgetq_lane_u32::<0>(t113[0]);
				}
				t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
			} else {
				t107 = ib1927813117edc68(l, lid0, t94, t17.as_ptr(), t96.as_ptr() as *const u8, 0u32, x34);
			}
			t93 = R([vbslq_u32(t94[0], t107[0], t93[0])]);
		}
		{
			t93 = R([vbslq_u32(t95[0], t21[0], t93[0])]);
		}
		x35 = t93;
		let t114: R<1> = R([vandq_u32(x33_24[0], x33_25[0])]);
		let t115: R<1> = R([vceqq_u32(x35[0], t21[0])]);
		x36 = R([vandq_u32(t114[0], t115[0])]);
		let mut t116 = Z1;
		let t117: R<1> = R([vandq_u32(t31[0], x36[0])]);
		let t118: R<1> = R([vbicq_u32(t31[0], x36[0])]);
		{
			t116 = R([vbslq_u32(t117[0], x32[0], t116[0])]);
		}
		{
			t116 = R([vbslq_u32(t118[0], t21[0], t116[0])]);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t119 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t120 = 2u32 as usize;
			stj_u32(t31, t116, |j| t119.add(j * t120) as *mut u8);
		} else {
			let t121: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t122 = words1(t121);
			stj_u32(t31, t116, |j| (arg8_x7 as *mut u32).add(t122[j] as usize) as *mut u8);
		}
		let t123: R<1> = R([x34[0]]);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t124 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t125 = 2u32 as usize;
			stj_u32(t31, t123, |j| t124.add(j * t125) as *mut u8);
		} else {
			let t126: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t127 = words1(t126);
			stj_u32(t31, t123, |j| (arg8_x7 as *mut u32).add(t127[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t31);
		x37 = t21;
		x38 = 0u32;
		let mut t128 = t31;
		loop {
			let t129 = splat(x38);
			let t130: R<1> = R([vcgtq_u32(t34[0], t129[0])]);
			let t131: R<1> = R([vandq_u32(x36[0], t130[0])]);
			let t132: R<1> = R([vceqq_u32(x37[0], t21[0])]);
			let t133: R<1> = R([vandq_u32(t131[0], t132[0])]);
			t128 = R([vandq_u32(t128[0], t133[0])]);
			if !any(&t128) { break; }
			let mut t134 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x38)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t135: R<1> = R([x34[0]]);
				let t136 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x38).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t134 = R([vceqq_u32(t136[0], t135[0])]);
			}
			let t137: R<1> = R([vandq_u32(t128[0], t134[0])]);
			let mut t138: R<1> = t134;
			if any(&t137) {
				let t139: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t140 = splat(t139);
				let t141 = i3ed4d7c74244f512(l, lid0, t137, t15.as_ptr(), x17, x18, x22, t140);
				let mut t142 = [[0u8; 32]; 8];
				let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
				let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
				let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
				let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
				let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
				let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
				let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
				let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
				let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
				for j in 0..8 { (t142[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t143[j]); (t142[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t144[j]); (t142[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t145[j]); (t142[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t146[j]); (t142[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t147[j]); (t142[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t148[j]); (t142[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t149[j] != 0); (t142[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t150[j] != 0); (t142[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t151[j] as u16); (t142[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t152[j]); }
				let t153: R<1>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 8];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157: *const u8 = ((t141.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t158: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t159 = id83049e4b6fbd206(l, lid0, splat(u32::MAX), t157, t158);
						t155[j] = if t159 { u32::MAX } else { 0 };
					}
					t153 = core::mem::transmute::<[u32; 8], R<1>>(t155);
				} else {
					t153 = if17d4af2348a5d8c(l, lid0, t137, t141.as_ptr() as *const u8, 0u32, t142.as_ptr() as *const u8, 0u32);
				}
				t138 = R([vbslq_u32(t137[0], t153[0], t138[0])]);
			}
			let t160: R<1> = R([vandq_u32(t128[0], t138[0])]);
			{
				let t161 = splat(x38);
				x37 = R([vbslq_u32(t160[0], t161[0], x37[0])]);
			}
			let t162: R<1> = R([vandq_u32(t128[0], live[0])]);
			let t163 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t164: R<1> = R([vceqq_u32(x37[0], t21[0])]);
		x39 = R([vandq_u32(x36[0], t164[0])]);
		let mut t165 = Z1;
		let t166: R<1> = R([vandq_u32(t31[0], x39[0])]);
		let t167: R<1> = R([vbicq_u32(t31[0], x39[0])]);
		if any(&t166) {
			let mut t168 = [[0u8; 32]; 8];
			let t169 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
			let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
			let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
			let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
			let t173 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
			let t174 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
			let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
			let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
			let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
			let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
			for j in 0..8 { (t168[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t169[j]); (t168[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t170[j]); (t168[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t171[j]); (t168[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t172[j]); (t168[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t173[j]); (t168[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t174[j]); (t168[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t175[j] != 0); (t168[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t176[j] != 0); (t168[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t177[j] as u16); (t168[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t178[j]); }
			let t179: R<1>;
			let t180 = bits(&t166);
			if t180.count_ones() <= 2 {
				let mut t181 = [0u32; 8];
				let mut t182 = t180;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = ((t168.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t184 = i4e49c56be9947465(l, lid0, t183);
					t181[j] = vgetq_lane_u32::<0>(t184[0]);
				}
				t179 = core::mem::transmute::<[u32; 8], R<1>>(t181);
			} else {
				t179 = i9b26401d099d4eb7(l, lid0, t166, t168.as_ptr() as *const u8, 0u32);
			}
			t165 = R([vbslq_u32(t166[0], t179[0], t165[0])]);
		}
		{
			let t185 = Z1;
			t165 = R([vbslq_u32(t167[0], t185[0], t165[0])]);
		}
		x40 = t165;
		let mut t186 = Z1;
		let t187: R<1> = R([vandq_u32(t31[0], x39[0])]);
		let t188: R<1> = R([vbicq_u32(t31[0], x39[0])]);
		{
			let t189 = splat(1u32);
			t186 = R([vbslq_u32(t187[0], t189[0], t186[0])]);
		}
		{
			let t190 = Z1;
			t186 = R([vbslq_u32(t188[0], t190[0], t186[0])]);
		}
		let t191 = ib959f363e7329cc2(l, lid0, t31, t186, x9, x10, arg8);
		let t192 = iota(0u32);
		let t193 = ix_on(t31, t192);
		x41_0 = ld_u32((t191.as_ptr() as *const u8) as *const u8, t193, 8);
		let t194 = ib959f363e7329cc2(l, lid0, t31, x40, x9, x10, arg8);
		let t195 = ix_on(t31, t192);
		x42_0 = ld_u32((t194.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196: R<1>;
		let t197 = bits(&t31);
		if t197.count_ones() <= 2 {
			let mut t198 = [0u32; 8];
			let mut t199 = t197;
			while t199 != 0 {
				let j = t199.trailing_zeros() as usize;
				t199 &= t199 - 1;
				let t200 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t198[j] = t200;
			}
			t196 = core::mem::transmute::<[u32; 8], R<1>>(t198);
		} else {
			let t201 = ib4824771414547f4(l, lid0, t31, t17.as_ptr(), 32u32);
			t196 = splat(t201);
		}
		x43 = t196;
		let t202: R<1>;
		let t203 = bits(&t31);
		if t203.count_ones() <= 2 {
			let mut t204 = [0u32; 8];
			let mut t205 = t203;
			while t205 != 0 {
				let j = t205.trailing_zeros() as usize;
				t205 &= t205 - 1;
				let t206 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t204[j] = t206;
			}
			t202 = core::mem::transmute::<[u32; 8], R<1>>(t204);
		} else {
			let t207 = ib4824771414547f4(l, lid0, t31, t17.as_ptr(), 40u32);
			t202 = splat(t207);
		}
		x44 = t202;
		let t208: R<1>;
		let t209 = bits(&t31);
		if t209.count_ones() <= 2 {
			let mut t210 = [0u32; 8];
			let mut t211 = t209;
			while t211 != 0 {
				let j = t211.trailing_zeros() as usize;
				t211 &= t211 - 1;
				let t212 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t210[j] = t212;
			}
			t208 = core::mem::transmute::<[u32; 8], R<1>>(t210);
		} else {
			let t213 = ib4824771414547f4(l, lid0, t31, t17.as_ptr(), 56u32);
			t208 = splat(t213);
		}
		x45 = t208;
		let t214: R<1> = R([vaddq_u32(x43[0], x41_0[0])]);
		let t215 = splat(x25);
		let t216: R<1> = R([vcltq_u32(t214[0], t215[0])]);
		let t217: R<1> = R([vandq_u32(x39[0], t216[0])]);
		let t218: R<1> = R([vaddq_u32(x44[0], x42_0[0])]);
		let t219: R<1> = R([vaddq_u32(t218[0], x40[0])]);
		let t220 = splat(x26);
		let t221: R<1> = R([vcleq_u32(t219[0], t220[0])]);
		let t222: R<1> = R([vandq_u32(t217[0], t221[0])]);
		let t223: R<1> = R([vaddq_u32(x45[0], x41_0[0])]);
		let t224 = splat(x27);
		let t225: R<1> = R([vcltq_u32(t223[0], t224[0])]);
		x46 = R([vandq_u32(t222[0], t225[0])]);
		x47 = t21;
		let t226: R<1> = R([vandq_u32(t31[0], x46[0])]);
		if any(&t226) {
			let t227: R<1>;
			let t228 = bits(&t226);
			if t228.count_ones() <= 2 {
				let mut t229 = [0u32; 8];
				let mut t230 = t228;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t229[j] = t231;
				}
				t227 = core::mem::transmute::<[u32; 8], R<1>>(t229);
			} else {
				let t232 = if4f8b1f886891105(l, lid0, t226, t17.as_ptr(), 88u32, 1u32);
				t227 = splat(t232);
			}
			let t233: R<1> = R([vaddq_u32(t227[0], x44[0])]);
			x48 = R([vaddq_u32(t233[0], x42_0[0])]);
			x49 = x33_8;
			let mut t234 = t226;
			loop {
				let mut t235 = [[0u8; 32]; 8];
				let t236 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
				let t237 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
				let t238 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
				let t239 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
				let t240 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
				let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
				let t242 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
				let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
				let t244 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
				let t245 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
				for j in 0..8 { (t235[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t236[j]); (t235[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t237[j]); (t235[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t238[j]); (t235[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t239[j]); (t235[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t240[j]); (t235[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t241[j]); (t235[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t242[j] != 0); (t235[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t243[j] != 0); (t235[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t244[j] as u16); (t235[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t245[j]); }
				let t246 = t235.as_ptr() as *const u8;
				let t247 = ib57779e0cfac104c(l, lid0, t234, t246, 0u32, &mut x49, &mut x50);
				x51 = R([vbslq_u32(t234[0], t247[0], x51[0])]);
				let t248 = Z1;
				let t249: R<1> = R([vcneq_u32(t247[0], t248[0])]);
				let t250: R<1> = R([vcneq_u32(x51[0], t21[0])]);
				let t251: R<1> = R([vandq_u32(t249[0], t250[0])]);
				t234 = R([vandq_u32(t234[0], t251[0])]);
				if !any(&t234) { break; }
				x52 = 0u32;
				let mut t252 = t234;
				loop {
					let t253 = splat(x52);
					let t254: R<1> = R([vcltq_u32(t253[0], x51[0])]);
					t252 = R([vandq_u32(t252[0], t254[0])]);
					if !any(&t252) { break; }
					let t255: R<1> = R([vshlq_u32(x50[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x52) & 31) as i32)))]);
					let t256: R<1> = R([vandq_u32(t255[0], vdupq_n_u32(255))]);
					let t257 = x48;
					x48 = R([vsubq_u32(x48[0], t252[0])]);
					let t258 = words1(t257);
					stj_u8(t252, t256, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t258[j] as usize * 1));
					let t259: R<1> = R([vandq_u32(t252[0], live[0])]);
					let t260 = x52;
					x52 = x52.wrapping_add(1u32);
				}
			}
			let t261: R<1> = R([vaddq_u32(x44[0], x42_0[0])]);
			let t262: R<1> = R([vaddq_u32(t261[0], x40[0])]);
			let t263: R<1>;
			let t264 = bits(&t226);
			if t264.count_ones() <= 2 {
				let mut t265 = [0u32; 8];
				let mut t266 = t264;
				while t266 != 0 {
					let j = t266.trailing_zeros() as usize;
					t266 &= t266 - 1;
					let t267 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t265[j] = t267;
				}
				t263 = core::mem::transmute::<[u32; 8], R<1>>(t265);
			} else {
				let t268 = if4f8b1f886891105(l, lid0, t226, t17.as_ptr(), 64u32, 8u32);
				t263 = splat(t268);
			}
			let t269: R<1> = R([vaddq_u32(x43[0], x41_0[0])]);
			let t270 = splat(8u32);
			let t271: R<1> = R([vmulq_u32(t270[0], t269[0])]);
			let t272: R<1> = R([vaddq_u32(t263[0], t271[0])]);
			let t273 = cat_w(lo(t262), Z1);
			let t274 = words1(t272);
			stj_u64(t226, t273, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t274[j] as usize * 1));
			let t275: R<1>;
			let t276 = bits(&t226);
			if t276.count_ones() <= 2 {
				let mut t277 = [0u32; 8];
				let mut t278 = t276;
				while t278 != 0 {
					let j = t278.trailing_zeros() as usize;
					t278 &= t278 - 1;
					let t279 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t277[j] = t279;
				}
				t275 = core::mem::transmute::<[u32; 8], R<1>>(t277);
			} else {
				let t280 = if4f8b1f886891105(l, lid0, t226, t17.as_ptr(), 72u32, 8u32);
				t275 = splat(t280);
			}
			let t281: R<1> = R([vaddq_u32(x43[0], x41_0[0])]);
			let t282: R<1> = R([vmulq_u32(t270[0], t281[0])]);
			let t283: R<1> = R([vaddq_u32(t275[0], t282[0])]);
			let t284 = words1(t283);
			stj_u64(t226, x34, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t284[j] as usize * 1));
			let t285 = splat(x24);
			let t286: R<1> = R([vaddq_u32(t285[0], x43[0])]);
			let t287: R<1> = R([vaddq_u32(t286[0], x41_0[0])]);
			x47 = R([vbslq_u32(t226[0], t287[0], x47[0])]);
		}
		let t288 = (x28 as *mut u32).add(x9 as usize);
		if all(&t31) {
			vst1q_u32(t288.add(0), x47[0]);
		} else {
			stj_u32(t31, x47, |j| t288.add(j) as *mut u8);
		}
		let mut t289 = Z1;
		let t290: R<1> = R([vandq_u32(t31[0], x46[0])]);
		let t291: R<1> = R([vbicq_u32(t31[0], x46[0])]);
		{
			let t292 = splat(1u32);
			t289 = R([vbslq_u32(t290[0], t292[0], t289[0])]);
		}
		{
			let t293 = Z1;
			t289 = R([vbslq_u32(t291[0], t293[0], t289[0])]);
		}
		x53 = i6223205258cc3a4b(l, lid0, t31, t289, x9, x10, arg8);
		let mut t294 = Z1;
		let t295: R<1> = R([vandq_u32(t31[0], x46[0])]);
		let t296: R<1> = R([vbicq_u32(t31[0], x46[0])]);
		{
			t294 = R([vbslq_u32(t295[0], x40[0], t294[0])]);
		}
		{
			let t297 = Z1;
			t294 = R([vbslq_u32(t296[0], t297[0], t294[0])]);
		}
		x54 = i6223205258cc3a4b(l, lid0, t31, t294, x9, x10, arg8);
		i1524a186ede64168(l, lid0, t31);
		let t298 = Z1;
		let t299: R<1> = R([vceqq_u32(t34[0], t298[0])]);
		let t300: R<1> = R([vandq_u32(t31[0], t299[0])]);
		{
			let t301 = bits(&t300);
			let t302 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
			let t303 = core::mem::transmute::<R<1>, [u32; 8]>(x45);
			let t304 = core::mem::transmute::<R<1>, [u32; 8]>(x44);
			let mut t305 = t301;
			while t305 != 0 {
				let j = t305.trailing_zeros() as usize;
				t305 &= t305 - 1;
				i3246a152ca54efa6(l, lid0, t17.as_ptr(), x24, t302[j], x53, t303[j], t304[j], x54);
			}
		}
		i1524a186ede64168(l, lid0, t31);
		let t306: R<1> = R([vcneq_u32(x33_28[0], t21[0])]);
		let t307: R<1> = R([vandq_u32(x33_24[0], t306[0])]);
		let t308: R<1> = R([vandq_u32(t31[0], t307[0])]);
		if any(&t308) {
			x55 = x35;
			let t309: R<1> = R([vmvnq_u32(x33_25[0])]);
			let t310: R<1> = R([vceqq_u32(x35[0], t21[0])]);
			let t311: R<1> = R([vandq_u32(t309[0], t310[0])]);
			let t312: R<1> = R([vandq_u32(t308[0], t311[0])]);
			if any(&t312) {
				let mut t313 = [[0u8; 32]; 8];
				let t314 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
				let t315 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
				let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
				let t317 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
				let t318 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
				let t319 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
				let t320 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
				let t321 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
				let t322 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
				let t323 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
				for j in 0..8 { (t313[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t314[j]); (t313[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t315[j]); (t313[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t316[j]); (t313[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t317[j]); (t313[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t318[j]); (t313[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t319[j]); (t313[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t320[j] != 0); (t313[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t321[j] != 0); (t313[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t322[j] as u16); (t313[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t323[j]); }
				let t324: R<1>;
				let t325 = bits(&t312);
				if t325.count_ones() <= 2 {
					let t326 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
					let mut t327 = [0u32; 8];
					let mut t328 = t325;
					while t328 != 0 {
						let j = t328.trailing_zeros() as usize;
						t328 &= t328 - 1;
						let t329: *const u8 = ((t313.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t330 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t17.as_ptr(), t329, (t326[8 + j] as u64) << 32 | t326[j] as u64);
						t327[j] = vgetq_lane_u32::<0>(t330[0]);
					}
					t324 = core::mem::transmute::<[u32; 8], R<1>>(t327);
				} else {
					t324 = ib1927813117edc68(l, lid0, t312, t17.as_ptr(), t313.as_ptr() as *const u8, 0u32, x34);
				}
				x56 = t324;
				let t331: R<1> = R([vcneq_u32(x56[0], t21[0])]);
				let t332 = splat(x24);
				let t333: R<1> = R([vaddq_u32(t332[0], x43[0])]);
				let t334: R<1> = R([vaddq_u32(t333[0], x41_0[0])]);
				let t335: R<1> = R([vcltq_u32(x56[0], t334[0])]);
				let t336: R<1> = R([vandq_u32(t331[0], t335[0])]);
				let mut t337 = Z1;
				let t338: R<1> = R([vandq_u32(t312[0], t336[0])]);
				let t339: R<1> = R([vbicq_u32(t312[0], t336[0])]);
				{
					t337 = R([vbslq_u32(t338[0], x56[0], t337[0])]);
				}
				{
					t337 = R([vbslq_u32(t339[0], t298[0], t337[0])]);
				}
				x55 = R([vbslq_u32(t312[0], t337[0], x55[0])]);
			}
			let t340: R<1> = R([vbicq_u32(t308[0], t311[0])]);
			if any(&t340) {
				let t341: R<1> = R([vandq_u32(t340[0], x39[0])]);
				{
					x55 = R([vbslq_u32(t341[0], x47[0], x55[0])]);
				}
				let t342: R<1> = R([vbicq_u32(t340[0], x39[0])]);
				if any(&t342) {
					let t343: R<1> = R([vandq_u32(t342[0], x36[0])]);
					if any(&t343) {
						let t344 = ix_on(t343, x37);
						let t345 = x28 as *const u32;
						let mut t346 = Z1;
						let t347 = words1(t344);
						t346 = ldj_u32(|j| t345.add(t347[j] as usize) as *const u8);
						x55 = R([vbslq_u32(t343[0], t346[0], x55[0])]);
					}
				}
			}
			let t348 = words1(x33_28);
			stj_u32(t308, x55, |j| (x17 as *mut u8).add(t348[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t31);
		let t349: R<1> = R([vandq_u32(t31[0], live[0])]);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t350 = iota(x9);
		let t351 = Z1;
		let t352: R<1> = R([vceqq_u32(t350[0], t351[0])]);
		let t353: R<1> = R([vandq_u32(live[0], t352[0])]);
		{
			if any(&t353) { (arg5.wrapping_add(95u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(x20))); }
		}
	}
}

/// `rr_string`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03c13a5012ff3b9c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = i61ac4058412499c8(l, lid0, live, t0, x1);
	let t2 = iota(0u32);
	let t3 = ix_on(live, t2);
	x3_0 = ld_u64((t1.as_ptr() as *const u8) as *const u8, t3, 24);
	let t4 = addrs_w(x3_0, live);
	let t5 = ix_on(live, t2);
	x3_8 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 24);
	let t6 = ix_on(live, t2);
	x3_12 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 24);
	let t7 = splat64(x0 as usize as u64);
	let t8 = i5d05aeab48c00782(l, lid0, live, t7, x1);
	let t9 = splat(46u32);
	let t10: R<1> = R([vcneq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t12 = splat(2u32);
	let t13: R<1> = R([vcltq_u32(t11[0], t12[0])]);
	let t14: R<1> = R([vorrq_u32(t10[0], t13[0])]);
	let t15: R<1> = R([x3_8[0]]);
	let t16 = x3_0 + cat_w(t15, Z1);
	let t17 = lda_u8(t16, live);
	let t18 = splat(34i32 as u32);
	let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vorrq_u32(t14[0], t19[0])]);
	let t21 = splat(1u32);
	let t22: R<1> = R([vsubq_u32(x3_12[0], t21[0])]);
	let t23: R<1> = R([t22[0]]);
	let t24 = x3_0 + cat_w(t23, Z1);
	let t25 = lda_u8(t24, live);
	let t26: R<1> = R([vcneq_u32(t25[0], t18[0])]);
	let t27: R<1> = R([vorrq_u32(t20[0], t26[0])]);
	let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
	{
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t28[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t30 = addrs_w(x4_0, live);
		let t31 = Z1;
		x4_8 = t31;
		x4_12 = t31;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t32 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t21[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t21[0])]);
		x4_16 = 1i32 != 0;
		let t33 = iota(x2i);
		let t34 = words1(t33);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t34[j] as usize * 56));
		let t35 = words1(t33);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t35[j] as usize * 56));
		let t36 = words1(t33);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(if x4_16 { 1 } else { 0 });
		let t38 = words1(t33);
		stj_u8(live, t37, |j| (x2b.wrapping_add(16) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_17 as u32);
		let t40 = words1(t33);
		stj_u8(live, t39, |j| (x2b.wrapping_add(17) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_18 as u32);
		let t42 = words1(t33);
		stj_u16(live, t41, |j| (x2b.wrapping_add(18) as *mut u8).add(t42[j] as usize * 56));
		let t43 = splat(x4_20);
		let t44 = words1(t33);
		stj_u32(live, t43, |j| (x2b.wrapping_add(20) as *mut u8).add(t44[j] as usize * 56));
		let mut t45 = [[0u8; 24]; 8];
		let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
		let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		for j in 0..8 { (t45[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8); (t45[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t47[j]); (t45[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t48[j]); (t45[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t45[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t45[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t45[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t49: R<1>;
		let t50 = bits(&live);
		if t50.count_ones() <= 2 {
			let mut t51 = [0u32; 8];
			let mut t52 = t50;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				let t53: *const u8 = ((t45.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t54 = i98c01bc4a4fca4f2(l, lid0, splat(u32::MAX), t53);
				t51[j] = vgetq_lane_u32::<0>(t54[0]);
			}
			t49 = core::mem::transmute::<[u32; 8], R<1>>(t51);
		} else {
			t49 = i302f6e1bb6f336e2(l, lid0, live, t45.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t49[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03eb1163f8b9ee7c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = if34b04c308e6ac62(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = if34b04c308e6ac62(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `packed_perm`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i041a820f3f3153ad(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	x2 = x0 + cat_w(t2, Z1);
	let t3 = addrs_w(x2, live);
	x3 = 0u32;
	let t4 = x0 + splat64(12u64);
	x4 = lda_u32(t4, live);
	let mut t5 = live;
	loop {
		let t6 = splat(x3);
		let t7: R<1> = R([vcltq_u32(t6[0], x4[0])]);
		t5 = R([vandq_u32(t5[0], t7[0])]);
		if !any(&t5) { break; }
		let t8 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
		let t10 = t8 + splat64(0u64);
		let t11: [usize; 8] = core::array::from_fn(|j| t9[j].wrapping_add(0u64 as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		let t13: R<1> = R([vceqq_u32(t12[0], x1[0])]);
		let t14: R<1> = R([vandq_u32(t5[0], t13[0])]);
		{
			let t15 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
			let t16: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
			res = R(core::array::from_fn(|r| vbslq_u32(t14[0], t15[r], res[r])));
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t17: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t18 = x3;
		x3 = x3.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `room_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04309d290fcbb4ea(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: &mut [R<1>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i5f4830cc04e63d03(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4: R<1> = R([vaddq_u32(x3[0], t3[0])]);
		let t5 = ix_on(live, t4);
		x5 = ld_u32(x0 as *const u8, t5, 1);
		let mut t6 = live;
		loop {
			let t7 = splat(x4);
			let t8: R<1> = R([vcltq_u32(t7[0], x5[0])]);
			let t9 = splat(if x4 < 8u32 { u32::MAX } else { 0 });
			let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
			t6 = R([vandq_u32(t6[0], t10[0])]);
			if !any(&t6) { break; }
			let t11 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = splat(32u32);
			let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
			let t14 = splat(4u32.wrapping_mul(x4));
			let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
			let t16 = ix_on(t6, t15);
			let t17 = ld_u32(x0 as *const u8, t16, 1);
			let t18: R<1> = R([vaddq_u32((*x2)[t11][0], t17[0])]);
			(*x2)[t11] = R([vbslq_u32(t6[0], t18[0], (*x2)[t11][0])]);
			let t19: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `runs_net`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04388703f7e34912(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i115fef5e94801565(l, lid0, live, x0, x1);
	res = icf1759c879d72208(l, lid0, live, x0, t0);
	return res;
}

/// `merge_ranks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04c70271a752f981(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i69fdee24a7623b26(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = ix_on(live, t13);
		let t19 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 40);
		let t20 = i647152ebd7df0d75(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t20.as_ptr() as *const u8) as *const u8, t21, 208);
		let t23 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24: R<1> = R([vmulq_u32(t22[0], t23[0])]);
		let t25 = if16c463968d46e80(l, lid0, live, t17, t19, t24);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
		let t28 = t27 + splat64(20u64);
		let t29 = lda_u32(t28, live);
		let t30: R<1> = R([vcltq_u32(t0[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
		if any(&t31) {
			i603b48125b2a9338(l, lid0, t31, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t32 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t33: R<1> = R([vcltq_u32(t0[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = ix_on(t34, t13);
			let t36 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t35, 64);
			let t37 = ix_on(t34, t13);
			let t38 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t37, 64);
			let t39 = i86bfd904adce98a5(l, lid0, t34, t16.as_ptr() as *const u8, 0u32);
			let t40: R<1>;
			let t41 = bits(&t34);
			if t41.count_ones() <= 2 {
				let mut t42 = [0u32; 8];
				let mut t43 = t41;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t45 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t44);
					t42[j] = t45;
				}
				t40 = core::mem::transmute::<[u32; 8], R<1>>(t42);
			} else {
				t40 = iafa774092d0910a3(l, lid0, t34, t16.as_ptr() as *const u8, 0u32);
			}
			let t46: R<1>;
			let t47 = bits(&t34);
			if t47.count_ones() <= 2 {
				let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t40);
				let mut t49 = [0u32; 8];
				let mut t50 = t47;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t52 = i722995c195125eb2(l, lid0, t51, t48[j], x10.wrapping_add(j as u32));
					t49[j] = t52;
				}
				t46 = core::mem::transmute::<[u32; 8], R<1>>(t49);
			} else {
				t46 = ibaf11408bb982f28(l, lid0, t34, t39.as_ptr() as *const u8, 0u32, t40, x10);
			}
			let t53 = splat(4u32);
			let t54: R<1> = R([vmulq_u32(t53[0], t46[0])]);
			let t55: R<1> = R([vaddq_u32(t38[0], t54[0])]);
			let t56: R<1> = R([t55[0]]);
			let t57 = t36 + cat_w(t56, Z1);
			sta_u32(t57, t34, t0);
		}
		let t58 = i647152ebd7df0d75(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t59 = ix_on(live, t13);
		let t60 = ld_u32((t58.as_ptr() as *const u8) as *const u8, t59, 208);
		let t61 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t62: R<1> = R([vmulq_u32(t60[0], t61[0])]);
		let t63: R<1> = R([vcltq_u32(t0[0], t62[0])]);
		let t64: R<1> = R([vandq_u32(live[0], t63[0])]);
		if any(&t64) {
			let t65 = ix_on(t64, t13);
			let t66 = ld_u64((t25.as_ptr() as *const u8) as *const u8, t65, 40);
			let t67 = ix_on(t64, t13);
			let t68 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t67, 40);
			let t69 = ibb5db86ef5226be8(l, lid0, t64, t11.as_ptr() as *const u8, 0u32, x13);
			let t70 = i61b193a3c14e1a91(l, lid0, t64, t25.as_ptr() as *const u8, 0u32, t69.as_ptr() as *const u8, 0u32, x13);
			let t71 = i647152ebd7df0d75(l, lid0, t64, t11.as_ptr() as *const u8, 0u32);
			let t72 = ix_on(t64, t13);
			let t73 = ld_u32((t71.as_ptr() as *const u8) as *const u8, t72, 208);
			let t74: R<1>;
			let t75 = bits(&t64);
			if t75.count_ones() <= 2 {
				let mut t76 = [0u32; 8];
				let mut t77 = t75;
				while t77 != 0 {
					let j = t77.trailing_zeros() as usize;
					t77 &= t77 - 1;
					let t78: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t79 = ibb398414e703c345(l, lid0, splat(u32::MAX), t78);
					t76[j] = t79;
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t76);
			} else {
				t74 = iea67eccbc5506dda(l, lid0, t64, t16.as_ptr() as *const u8, 0u32);
			}
			let t80: R<1> = R([vmulq_u32(t73[0], t74[0])]);
			let t81: R<1>;
			let t82 = bits(&t64);
			if t82.count_ones() <= 2 {
				let t83 = core::mem::transmute::<R<1>, [u32; 8]>(t80);
				let mut t84 = [0u32; 8];
				let mut t85 = t82;
				while t85 != 0 {
					let j = t85.trailing_zeros() as usize;
					t85 &= t85 - 1;
					let t86: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t87 = i971ef091661064fa(l, lid0, t86, t83[j], x10.wrapping_add(j as u32));
					t84[j] = vgetq_lane_u32::<0>(t87[0]);
				}
				t81 = core::mem::transmute::<[u32; 8], R<1>>(t84);
			} else {
				t81 = if8594c1f9580ade8(l, lid0, t64, t70.as_ptr() as *const u8, 0u32, t80, x10);
			}
			let t88 = splat(4u32);
			let t89: R<1> = R([vmulq_u32(t88[0], t81[0])]);
			let t90: R<1> = R([vaddq_u32(t68[0], t89[0])]);
			let t91: R<1> = R([t90[0]]);
			let t92 = t66 + cat_w(t91, Z1);
			sta_u32(t92, t64, t0);
		}
	}
}

/// `rr_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0532534f0db0db34(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: *const u8) -> [[u8; 168]; 8] {
	let mut x7 = [[0u8; 168]; 8];
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words1(t1);
	stj_u64(live, x5, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = splat64(x6 as usize as u64);
	let t7 = words1(t1);
	stj_u64(live, t6, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 168));
	let t8 = ix_on(live, t1);
	let t9 = ld_u64((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t8, 168);
	i9ff34fe92a98e1b5(l, lid0, live, t9, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
	for j in 0..8 { { res[j] = (((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `chunks_hold`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0574360066bd113d(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.checked_div(4u32).unwrap_or(0);
	let t0 = ib4bfce1b1ede9047(l, lid0, live, x0, x1);
	res = 1u64.wrapping_shl((x2 as u64) as u32).wrapping_sub(1u64).wrapping_shl((x1 as u64) as u32).wrapping_add((x0.checked_rem(4u32).unwrap_or(0) as u64).wrapping_mul(t0));
	return res;
}

/// `square_map_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05c4c0f8f1915e02(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `bloom_words`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05d2dbd38ed457a9(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	x2 = 1u32;
	loop {
		if !(x2 < x1) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i061bd83fd2f3be87(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i063dfadfd87d1465(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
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

/// `order_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06720647b982ac76(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibb116806632ad0f2(l, lid0, live, t11.as_ptr());
		let t13 = i5251d5b53e91f8ab(l, lid0, live, t11.as_ptr());
		i8072cdb83bc03edf(l, lid0, live, t11.as_ptr(), x12, (t11.as_ptr().wrapping_add(128usize) as *const u32).read_unaligned(), x12, t12, t13, (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
	}
}

/// `phase_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06ece3572c77d636(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z1; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = t1 + cat_w(t5, Z1);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = t7 + cat_w(t11, Z1);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t13, 40);
		let t15 = iota(x10);
		let t16: R<1> = R([vcltq_u32(t15[0], t14[0])]);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t19[0], t16[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vmvnq_u32(t20[0])]);
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t24 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, t20);
			t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = R([vbslq_u32(t22[0], t32[0], t21[0])]);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		let mut t35 = Z1;
		let t36: R<1> = R([vmvnq_u32(t34[0])]);
		{
			let t37 = splat(1u32);
			t35 = R([vbslq_u32(t34[0], t37[0], t35[0])]);
		}
		{
			let t38 = Z1;
			t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
		}
		let t39 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
		let mut t42 = Z1;
		let t43: R<1> = R([vmvnq_u32(t41[0])]);
		{
			let t44 = splat(1u32);
			t42 = R([vbslq_u32(t41[0], t44[0], t42[0])]);
		}
		{
			let t45 = Z1;
			t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
		}
		let t46 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		if any(&t47) {
			x14 = R([vaddq_u32(x7[0], x12_0[0])]);
			x15 = R([vaddq_u32(x8[0], x13_0[0])]);
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<1>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(t53);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t55);
				let mut t61 = [0u32; 8];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				t56 = i869658fcd4733343(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t65: R<1> = R([vaddq_u32(t56[0], t64[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = t49 + cat_w(t66, Z1);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t74: R<1> = R([vaddq_u32(t71[0], t73[0])]);
			let t75: R<1> = R([t74[0]]);
			let t76 = t69 + cat_w(t75, Z1);
			sta_u32(t76, t47, x16);
			let t77: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let mut t78 = Z1;
			let t79: R<1> = R([vandq_u32(t47[0], t77[0])]);
			let t80: R<1> = R([vbicq_u32(t47[0], t77[0])]);
			{
				let t81 = splat(1u32);
				t78 = R([vbslq_u32(t79[0], t81[0], t78[0])]);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = R([vbslq_u32(t80[0], t82[0], t78[0])]);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([t88[0]]);
			let t90 = t84 + cat_w(t89, Z1);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
			let t97: R<1> = R([t96[0]]);
			let t98 = t92 + cat_w(t97, Z1);
			sta_u32(t98, t47, x15);
			let t99: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t100: R<1> = R([vandq_u32(t47[0], t99[0])]);
			if any(&t100) {
				x17 = 0u32;
				let t101: R<1>;
				let t102 = bits(&t100);
				if t102.count_ones() <= 2 {
					let mut t103 = [0u32; 8];
					let mut t104 = t102;
					while t104 != 0 {
						let j = t104.trailing_zeros() as usize;
						t104 &= t104 - 1;
						let t105 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t103[j] = t105;
					}
					t101 = core::mem::transmute::<[u32; 8], R<1>>(t103);
				} else {
					t101 = i19ec44f86206fddd(l, lid0, t100, x0b, x0i);
				}
				x18 = t101;
				let mut t106 = t100;
				loop {
					let t107 = splat(x17);
					let t108: R<1> = R([vcltq_u32(t107[0], x18[0])]);
					t106 = R([vandq_u32(t106[0], t108[0])]);
					if !any(&t106) { break; }
					let t109: R<1>;
					let t110 = bits(&t106);
					if t110.count_ones() <= 2 {
						let mut t111 = [0u32; 8];
						let mut t112 = t110;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x2);
							t111[j] = t113;
						}
						t109 = core::mem::transmute::<[u32; 8], R<1>>(t111);
					} else {
						let t114 = i5d1e6755a9f85b05(l, lid0, t106, x2);
						t109 = splat(t114);
					}
					let t115 = splat(x17);
					let t116 = ic99ca5c8e7f9f6c5(l, lid0, t106, x0b, x0i, x16, t115);
					i1e669210fcfff2be(l, lid0, t106, x2, t109, x15, x17, t116);
					let t117: R<1> = R([vandq_u32(t106[0], live[0])]);
					let t118 = x17;
					x17 = x17.wrapping_add(1u32);
				}
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x8 = R([vaddq_u32(x8[0], x13_4[0])]);
		x9 = x9.wrapping_add(x5);
	}
}

/// `state_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0726410a8f1f4dfd(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = iccf92246b536d40a(l, lid0, live, arg0, x1);
		t0 = (t1.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `ukl_fence_device`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072aa7279677628a(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// `rr_tape_u32`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0802e85d949ee57f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u64) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1);
	res = lda_u32(t0, live);
	return res;
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0811a12302195364(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0826f4db77f54f51(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = idf5b6583818d6bfe(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}


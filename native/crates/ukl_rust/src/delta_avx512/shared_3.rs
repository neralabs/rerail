//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_sketch_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26e1ed4dd0cf3515(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i9358ee3d391b3bc3(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i0a914a878539372f(l, lid0, t15.as_ptr(), x17, t18, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i274103d7116e2e85(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i65d377a3920645a7(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	x5 = i35b3d9740ca07707(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x1);
			let t9 = splat(x7);
			let t10 = i7ec9a70329e72b10(l, lid0, t6, arg0, t8, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t6[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t2[0], t15[0])]);
		if any(&t16) {
			t5 = R([vorrq_u32(t5[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t17) {
			let t18 = splat(x1);
			let t19 = splat(4u32);
			let t20 = i7ec9a70329e72b10(l, lid0, t17, arg0, t18, x5, t19);
			let t21: R<1> = R([t20[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t21[0], (*x3)[0][0])]);
			let t22 = splat(x1);
			let t23 = splat(5u32);
			let t24 = i7ec9a70329e72b10(l, lid0, t17, arg0, t22, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t25[0], (*x3)[1][0])]);
			let t26 = splat(x1);
			let t27 = splat(6u32);
			let t28 = i7ec9a70329e72b10(l, lid0, t17, arg0, t26, x5, t27);
			let t29: R<1> = R([t28[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t29[0], (*x3)[2][0])]);
			let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t30[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t31: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t32 = i35b3d9740ca07707(l, lid0, t31, t1.as_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t31[0], t32[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t33[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_sort_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28103d431f630f54(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i1b035fb820fbecc2(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `order_seal_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2814c2c3083f5bf5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x11_100: u32 = 0;
	let mut x11_112: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t11 = ibdf36ec08983625e(l, lid0, live, arg0, arg1, arg2);
		x11_100 = (t11.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
		x11_112 = (t11.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x12.wrapping_add(352usize) as *mut u64).write_unaligned(x11_112.wrapping_sub(384u32) as u64);
		id6889acb74cad66e(l, lid0, live, x12, x11_100);
	}
}

/// `consolidate_passes_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2834e5a2c8a0a279(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ia4a1ab86f8177c7b(l, lid0, live, x7_0, 12u32, x6_36);
	return res;
}

/// `layer_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i283942dd52ea3fda(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i33913ec16f0e851f(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t4[0], vdupq_n_s32(-1))]);
		let t5: R<2>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t8 = [0u32; 32];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[16 + j] = vgetq_lane_u32::<0>(t10[1]);
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z1;
			t5 = ifcc406ae282bdf4e(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14: R<1> = R([vandq_u32(t2[0], t13[0])]);
		{
			let t15 = splat(1u32);
			let t16: R<1> = R([vaddq_u32(x5[0], t15[0])]);
			x2 = R([vbslq_u32(t14[0], t16[0], x2[0])]);
		}
		let t17: R<1> = R([vbicq_u32(t2[0], t13[0])]);
		{
			x3 = R([vbslq_u32(t17[0], x5[0], x3[0])]);
		}
	}
	let t18: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	let mut t20: R<1> = t18;
	if any(&t19) {
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t24 = [0u32; 32];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[16 + j] = vgetq_lane_u32::<0>(t26[1]);
			}
			t21 = core::mem::transmute::<[u32; 32], R<2>>(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z1;
			t21 = ifcc406ae282bdf4e(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = R([vbslq_u32(t19[0], t29[0], t20[0])]);
	}
	let mut t30 = Z1;
	let t31: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t32: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		t30 = R([vbslq_u32(t31[0], x2[0], t30[0])]);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
	}
	res = t30;
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2854445ffed4a333(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `clif_rel_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28ef393274f5b594(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 24];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	let t4 = splat(120u32);
	x16 = R([vmulq_u32(x15[0], t4[0])]);
	x7 = R([vaddq_u32(x14[0], x16[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `ord_a0`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i297b8b8b38ec277c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(104usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(116usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iedb8ce0982f937db(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29f3f2fa4070ca85(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t1 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i95601ddcc9d4661a(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t14 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words1(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words1(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let t19 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words1(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words1(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t24 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t25: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t26 = splat(1u32);
	let t27: R<1> = R([vaddq_u32(t25[0], t26[0])]);
	let t28: R<1> = R([vmulq_u32(t6[0], t27[0])]);
	let t29 = splat(t23.wrapping_add(32u32.wrapping_mul(t24)));
	let t30: R<1> = R([vaddq_u32(t29[0], t28[0])]);
	let t31 = ix_on(live, t30);
	res = ld_u32(x6 as *const u8, t31, 1);
	return res;
}

/// `phase_ixplace`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c0476de7f451f96(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let t3 = iota(x4);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t5, 200);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x7 = icef0c0fa5b07427b(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = i8a6d629d79eb7252(l, lid0, live, x0, x2b, x2i, x5);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = iota(x1i);
		let t11 = ix_on(live, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 40);
		let t13: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t14: R<1> = R([vaddq_u32(x3[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t12 + cat_w(t15, Z1);
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x2b.wrapping_add(192u64 as usize) as *const u8, t17, 200);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t19, 200);
		let mut t21x = [0u32; 16];
		let mut t21y = [0u32; 16];
		for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(16 * r), t20[r]); }
		for j in 0..16 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		let t22: R<1> = R([vld1q_u32(t21x.as_ptr().add(0))]);
		let t23: R<1> = R([vaddq_u32(t18[0], t22[0])]);
		let t24 = splat(40u32);
		let t25: R<1> = R([vaddq_u32(x7[0], t24[0])]);
		let t26 = ife8caae31023a113(l, lid0, live, x0, t25, 4u32);
		let t27 = splat(4u32);
		let t28: R<1> = R([vmulq_u32(t27[0], x6[0])]);
		let t29: R<1> = R([vaddq_u32(t26[0], t28[0])]);
		let t30 = words1(t29);
		stj_u32(live, t23, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
		let t31 = ix_on(live, t10);
		let t32 = ld_u64(x1b as *const u8, t31, 40);
		let t33 = ix_on(live, t10);
		let t34 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t33, 40);
		let t35 = splat(8u32);
		let t36: R<1> = R([vmulq_u32(t35[0], x8[0])]);
		let t37: R<1> = R([vaddq_u32(t34[0], t36[0])]);
		let t38: R<1> = R([t37[0]]);
		let t39 = t32 + cat_w(t38, Z1);
		let t40 = lda_u64(t39, live);
		let t41 = shr64(t40, 32u64 as u32);
		let t42: R<1> = R([t41[0]]);
		let t43 = splat(!1u32);
		let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
		let t45 = splat(48u32);
		let t46: R<1> = R([vaddq_u32(x7[0], t45[0])]);
		let t47 = ife8caae31023a113(l, lid0, live, x0, t46, 4u32);
		let t48: R<1> = R([vmulq_u32(t27[0], x6[0])]);
		let t49: R<1> = R([vaddq_u32(t47[0], t48[0])]);
		let t50 = words1(t49);
		stj_u32(live, t44, |j| (x0 as *mut u8).add(t50[j] as usize * 1));
	}
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c0fff46997e814b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 112);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 112);
		let t11 = ib2b95f0fd7332927(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `kill_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c6b2c14cad040fb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(a1);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	x3 = ld_u32(a0 as *const u8, t4, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(t2[0], t5[0])]);
	let t7 = ix_on(live, t6);
	x4 = ld_u32(a0 as *const u8, t7, 1);
	let t8: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t12 = splat(a2);
		let t13: R<1> = R([vaddq_u32(t12[0], t11[0])]);
		let t14 = ix_on(live, t13);
		x5 = ld_u32(a0 as *const u8, t14, 1);
		let t15: R<1> = R([vmulq_u32(t0[0], x2[0])]);
		let t16: R<1> = R([vaddq_u32(t12[0], t15[0])]);
		let t17 = ix_on(live, t16);
		x6 = ld_u32(a0 as *const u8, t17, 1);
		let t18: R<1> = R([vcneq_u32(x5[0], x6[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			let t20: R<1> = R([vcltq_u32(x5[0], x6[0])]);
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t21: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			res = R([vbslq_u32(live[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `due_to_merge`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d18f17336e42db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = 1u32;
	x5 = x1;
	't0: loop {
		if !(x5 != 4294967295u32) { break; }
		x6 = i23fa898e87babca6(l, lid0, live, x0, x5);
		x7 = (x6.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_add((x6.wrapping_add(364usize) as *const u32).read_unaligned());
		if ((x3) <= ((x7).checked_div(2u32).unwrap_or(0))) {
			break 't0;
		}
		x3 = x3.wrapping_add(x7);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
		let t2 = id4ac1e30dc559dc0(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
	}
	res = x4;
	return res;
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2db123c55d9b7adf(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							i64171258a33c2bed(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i15d1b15cfe64b877(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 16];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i7c1922c852387221(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i7c1922c852387221(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i64171258a33c2bed(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `consolidate_sort_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dbc28090ba3e178(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 16];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 16];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i28103d431f630f54(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i28103d431f630f54(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t29[j]);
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

/// `k0_pass_stmts_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f1f6db9ee0c5b84(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z1; 4];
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	x19 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = i13d2d51d43a9d28e(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(40u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z1;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = R([vaddq_u32(x20[0], t19[0])]);
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = i850d01b020f3be37(l, lid0, arg0, x16, x17, x13);
	x23 = i409b6991aa8f64f3(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let mut t25: R<1> = t24;
		if any(&t24) {
			let t26: R<1>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 16];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i98c9588ea69161fb(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t26 = i32c61d6882d806bd(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = R([vbslq_u32(t24[0], t26[0], t25[0])]);
		}
		x26 = t25;
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(x26[0])]);
		{
			let t33 = splat(1u32);
			t31 = R([vbslq_u32(x26[0], t33[0], t31[0])]);
		}
		{
			t31 = R([vbslq_u32(t32[0], t18[0], t31[0])]);
		}
		let t34 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<1>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 16];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				let t41 = ifaeaa7447b81b56f(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<1>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 16];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t44);
			} else {
				let t47 = i6874341529fc457a(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(32u32);
			let t49: R<1> = R([vmulq_u32(t48[0], t42[0])]);
			let t50: R<1> = R([vaddq_u32(t36[0], t49[0])]);
			let t51: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t52 = splat(2u32);
			let t53: R<1> = R([vmulq_u32(t52[0], t51[0])]);
			let t54: R<1> = R([vaddq_u32(t53[0], t18[0])]);
			let t55 = splat(4u32);
			let t56: R<1> = R([vmulq_u32(t55[0], t54[0])]);
			let t57: R<1> = R([vaddq_u32(t50[0], t56[0])]);
			let t58 = splat(x13);
			let t59 = words1(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<1>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 16];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = core::mem::transmute::<[u32; 16], R<1>>(t62);
			} else {
				let t65 = ifaeaa7447b81b56f(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<1>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 16];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				let t71 = i6874341529fc457a(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72: R<1> = R([vmulq_u32(t48[0], t66[0])]);
			let t73: R<1> = R([vaddq_u32(t60[0], t72[0])]);
			let t74: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t75: R<1> = R([vmulq_u32(t52[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(t75[0], t76[0])]);
			let t78: R<1> = R([vmulq_u32(t55[0], t77[0])]);
			let t79: R<1> = R([vaddq_u32(t73[0], t78[0])]);
			let t80 = words1(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = R([vaddq_u32(x20[0], x27_4[0])]);
		x24 = x24.wrapping_add(x10);
	}
}

/// `sk_decode_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f27decf6a296e40(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
	let mut x5 = [0u8; 24];
	let mut x16 = [0u8; 24];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: i64 = 0;
	let mut x19: u64 = 0;
	let mut x20: i64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x5.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(x2);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(x3);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut bool).write_unaligned(1i32 != 0);
	let t0 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	if ((((t0) as u32)) != (1u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t1 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	x6 = t1 as u32;
	iea1a89895a6ffe6b(l, lid0, x0);
	let t2 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	(x0 as *mut u64).write_unaligned(t2);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t3 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
		(x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t3);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t5 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
		let t6 = i8b094cc3a77ea835(l, lid0, t5);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(t6 as i32);
		let t7 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	if !(((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned()) {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) == (0u32)) {
		if ((x9) > (64u64)) {
			res = 0i32 != 0;
			return res;
		}
		x10 = 0u32;
		loop {
			if !((x10 as u64) < x9) { break; }
			let t8 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t9 = i8b094cc3a77ea835(l, lid0, t8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t9);
			let t10 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t10 as i64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		if ((x6) == (1u32)) {
			let t12 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t13 = i8b094cc3a77ea835(l, lid0, t12);
			(x0.wrapping_add(24usize) as *mut i64).write_unaligned(t13);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t14 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = 0u64;
			x13 = 0u64;
			't15: loop {
				if !(x13 < x9) { break; }
				x14 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				x12 = x12.wrapping_add(x14);
				let mut t16: bool = x13 > 0u64;
				if t16 {
					t16 = x14 == 0u64;
				}
				let mut t17: bool = t16;
				if !t17 {
					t17 = x12 >= 4096u64;
				}
				if t17 {
					res = 0i32 != 0;
					return res;
				}
				x15 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				(x0.wrapping_add(2384usize).wrapping_add(x12.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x15 as u32);
				let t18 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
				(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(x15.wrapping_mul(x15)));
				let t19 = x13;
				x13 = x13.wrapping_add(1u64);
			}
			(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
		} else {
			if ((x6) == (2u32)) {
				if true { core::ptr::copy(x5.as_mut_ptr() as *const u8, (x16.as_mut_ptr() as *const u8) as *mut u8, 24); }
				x17 = 0u64;
				't20: loop {
					if !(x17 < x9) { break; }
					let t21 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					x18 = t21 as i64;
					let t22 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					let t23 = i0811a12302195364(l, lid0, splat(u32::MAX), x18);
					if !(t23) {
						res = 0i32 != 0;
						return res;
					}
					let t24 = x17;
					x17 = x17.wrapping_add(1u64);
				}
				let mut t25: bool = x9 > 1024u64;
				if !t25 {
					t25 = !((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
				}
				if t25 {
					res = 0i32 != 0;
					return res;
				}
				i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				x19 = 0u64;
				loop {
					if !(x19 < x9) { break; }
					let t26 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					x20 = t26 as i64;
					let t27 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, x20, t27);
					let t28 = x19;
					x19 = x19.wrapping_add(1u64);
				}
			} else {
				if ((x6) == (3u32)) {
					if !(x4) {
						i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
					}
					x21 = 0u64;
					x22 = 0u64;
					't29: loop {
						if !(x22 < x9) { break; }
						x23 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						x21 = x21.wrapping_add(x23);
						let mut t30: bool = x22 > 0u64;
						if t30 {
							t30 = x23 == 0u64;
						}
						let mut t31: bool = t30;
						if !t31 {
							t31 = x21 >= 8192u64;
						}
						if t31 {
							res = 0i32 != 0;
							return res;
						}
						let t32 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						(x0.wrapping_add(51536usize).wrapping_add(x21.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t32 as u32);
						let t33 = x22;
						x22 = x22.wrapping_add(1u64);
					}
					(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
					(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
				} else {
					res = 0i32 != 0;
					return res;
				}
			}
		}
	}
	let mut t34: bool = ((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
	if t34 {
		t34 = ((x5.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const u32).read_unaligned() == x3;
	}
	res = t34;
	return res;
}

/// `merge_sketch_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f38dbb641046489(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 16];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 16];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i6bb64fac4becbbd5(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i6bb64fac4becbbd5(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t29[j]);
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

/// `ix_place_pass`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f456f3044f14153(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = i04b18f7fbf08dd5f(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `text_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f52beb2f64fcf7d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(36usize) as *const u32).read_unaligned()) == ((x0.wrapping_add(32usize) as *const u32).read_unaligned())) {
		let t0 = i129d2bda71099435(l, lid0, live, x0, x0.wrapping_add(24usize), x0.wrapping_add(28usize));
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

/// `sk_register`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f6b5b8a9d68cfaf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `parts_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `src_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f939a31383d3b2b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), t1[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t4 = splat(x6);
	x7 = R([vmulq_u32(t3[0], t4[0])]);
	let t5 = splat(x4);
	let mut t6x = [0u32; 16];
	let mut t6y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(16 * r), t5[r]); }
	for j in 0..16 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<1> = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t8 = splat(x4);
	x8 = R([vmulq_u32(t7[0], t8[0])]);
	let t9: R<1>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(16 * r))));
	} else {
		let mut t11 = Z1;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16: R<1> = R([vsubq_u32(t0[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t16[0])]);
	let t17 = splat(x3);
	let t18: R<1> = R([vsubq_u32(t17[0], x7[0])]);
	let t19 = splat(x6);
	let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
	let mut t21 = Z1;
	let t22: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t23: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		let t24 = splat(x3);
		t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
	}
	{
		let t25 = splat(x6);
		let t26: R<1> = R([vaddq_u32(x7[0], t25[0])]);
		t21 = R([vbslq_u32(t23[0], t26[0], t21[0])]);
	}
	x11 = t21;
	x12 = x7;
	let mut t27 = live;
	loop {
		let t28: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t27 = R([vandq_u32(t27[0], t28[0])]);
		if !any(&t27) { break; }
		let mut t29 = Z1;
		let t30: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t31: R<1> = R([vandq_u32(t27[0], t30[0])]);
		if any(&t31) {
			t29 = R([vorrq_u32(t29[0], t31[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t27[0], live[0]), t29[0])]);
		if any(&t32) {
			x13 = x12;
			let t33: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t34 = splat(x4);
			let t35: R<1> = R([vcltq_u32(t33[0], t34[0])]);
			let mut t36 = Z1;
			let t37: R<1> = R([vandq_u32(t32[0], t35[0])]);
			let t38: R<1> = R([vbicq_u32(t32[0], t35[0])]);
			{
				t36 = R([vbslq_u32(t37[0], x11[0], t36[0])]);
			}
			{
				let t39 = splat(x4);
				let t40: R<1> = R([vaddq_u32(x12[0], t39[0])]);
				t36 = R([vbslq_u32(t38[0], t40[0], t36[0])]);
			}
			x14 = t36;
			let mut t41 = t32;
			loop {
				let t42: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t41 = R([vandq_u32(t41[0], t42[0])]);
				if !any(&t41) { break; }
				let t43: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t43[0], vdupq_n_s32(-1))]);
				let t44 = splat(4u32);
				let t45: R<1> = R([vmulq_u32(t44[0], x15[0])]);
				let t46 = splat(x2);
				let t47: R<1> = R([vaddq_u32(t46[0], t45[0])]);
				let t48 = ix_on(t41, t47);
				let t49 = ld_u32(x1 as *const u8, t48, 1);
				let t50 = i591397e64ad779cc(l, lid0, t41, x0, t49, x9);
				let t51: R<1> = R([vandq_u32(t41[0], t50[0])]);
				{
					let t52 = splat(1u32);
					let t53: R<1> = R([vaddq_u32(x15[0], t52[0])]);
					x13 = R([vbslq_u32(t51[0], t53[0], x13[0])]);
				}
				let t54: R<1> = R([vbicq_u32(t41[0], t50[0])]);
				{
					x14 = R([vbslq_u32(t54[0], x15[0], x14[0])]);
				}
			}
			let t55: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t56: R<1> = R([vaddq_u32(x10[0], t55[0])]);
			x10 = R([vbslq_u32(t32[0], t56[0], x10[0])]);
		}
		let t57: R<1> = R([vandq_u32(t27[0], live[0])]);
		let t58 = splat(x4);
		let t59: R<1> = R([vaddq_u32(x12[0], t58[0])]);
		x12 = R([vbslq_u32(t57[0], t59[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ff77367b1c1ed89(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i3634710536d86c54(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `n_out`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31094903b6b44f74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3190d2aeec91e013(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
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

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31c6a96c2a0bae48(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 16];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 16];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = ibd03912201acf7ca(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = ibd03912201acf7ca(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t29[j]);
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

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31d82b423585544f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 64]; 16] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z1; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	x2 = ic267aa2fe6fa075e(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = i802454d4e888592b(l, lid0, live, x3_0);
	x3_36 = i4ea0ba58beddf592(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 16] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
	let t18 = Z1;
	let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
	let mut t20 = Z1;
	let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
	let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 16] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = R([vbslq_u32(t21[0], t25[0], t20[0])]);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = R([vbslq_u32(t22[0], t26[0], t20[0])]);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 16] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i524ceb8a82eb5d04(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 16];
	let t38 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
	let t39 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
	let t40 = core::mem::transmute::<R<2>, [u32; 32]>(x3_16);
	let t41 = core::mem::transmute::<R<2>, [u32; 32]>(x3_24);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x3_32);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x3_36);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x3_40);
	let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x3_44);
	let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x3_48);
	let t47 = core::mem::transmute::<R<2>, [u32; 32]>(x3_56);
	for j in 0..16 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[16 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[16 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..16 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i321ce8c0053d96d6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i44ecaa5fe41c6be1(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t31 = [0u32; 32];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i07a7c6a3bd7b0621(l, lid0, splat(u32::MAX), (t29[16 + j] as u64) << 32 | t29[j] as u64, (t30[16 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[16 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 32], R<2>>(t31);
				} else {
					t27 = i44f63a2f775651de(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t45 = [0u32; 32];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i07a7c6a3bd7b0621(l, lid0, splat(u32::MAX), (t43[16 + j] as u64) << 32 | t43[j] as u64, (t44[16 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[16 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
		} else {
			t41 = i44f63a2f775651de(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i44f63a2f775651de(l, lid0, live, x1, t49);
	return res;
}

/// `intern_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3246a152ca54efa6(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = if4f8b1f886891105(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		i15093de6593da407(l, lid0, x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	ifd980862627f80c9(l, lid0, x0, 56u32, x4.wrapping_add(x3));
	ifd980862627f80c9(l, lid0, x0, 40u32, x5.wrapping_add(x6));
	ifd980862627f80c9(l, lid0, x0, 32u32, x2.wrapping_add(x3));
}

/// `intern_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i328fdebd6dabfeaf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x27: *const u8 = core::ptr::null();
	let mut x28: u32 = 0;
	let mut x29: u64 = 0;
	let mut x36: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let [mut x20, mut x21, mut x30, mut x33, mut x34, mut x35, mut x37, mut x38, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x53, mut x54, mut x31_0, mut x39_0, mut x40_0, mut x31_4, mut x31_8, mut x31_12, mut x31_16, mut x31_20, mut x31_24, mut x31_25, mut x31_26, mut x31_28] = [Z1; 31];
	let mut x32 = Z2;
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
	let t15 = ib2d986b837a96856(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t16);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i45693f05a5128d5e(l, lid0, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	let t18 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x18.wrapping_sub(1u32));
	let t19 = ie2b0f0cf4589d507(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = iacfba33cefde65c7(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
	let t21 = splat(4294967295u32);
	let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
	let mut t23 = Z1;
	let t24: R<1> = R([vmvnq_u32(t22[0])]);
	{
		let t25 = splat(x18);
		t23 = R([vbslq_u32(t22[0], t25[0], t23[0])]);
	}
	{
		let t26 = Z1;
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	x20 = t23;
	let t27 = splat(2u32);
	let t28: R<1> = R([vaddq_u32(x20[0], t27[0])]);
	let t29 = ibcbfef696fbc0c02(l, lid0, splat(u32::MAX), x17);
	let t30 = splat(2u32.wrapping_mul(t29));
	x21 = R([vaddq_u32(t28[0], t30[0])]);
	x22 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x23 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x24 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t31 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x25 = t31.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = arg8_x7.wrapping_add((3u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x28 = 0u32;
	let mut t32 = live;
	loop {
		let t33 = splat(x28);
		let t34: R<1> = R([vcltq_u32(t33[0], x21[0])]);
		t32 = R([vandq_u32(t32[0], t34[0])]);
		if !any(&t32) { break; }
		x29 = ie7426879074e22dd(l, lid0, t32, t15.as_ptr(), x17, x20, x21, x28, x27, x9, x10, arg8);
		x28 = x29.wrapping_shr(32u64 as u32) as u32;
		let t35 = iota(x9);
		let t36 = splat(x29 as u32);
		let t37: R<1> = R([vcltq_u32(t35[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t32[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t32[0], t37[0])]);
		if any(&t39) {
			let mut t41: R<1>;
			if all(&t39) {
				let t42 = (x27 as *const u32).add(x9 as usize);
				t41 = R([vld1q_u32(t42.add(0))]);
			} else {
				let t43 = ix_on(t39, t35);
				let t44 = x27 as *const u32;
				let mut t45 = Z1;
				let t46 = words1(t43);
				t45 = ldj_u32(|j| t44.add(t46[j] as usize) as *const u8);
				t41 = t45;
			}
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], t21[0], t38[0])]);
		}
		x30 = t38;
		x31_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x31_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x31_28 = t21;
		let t47: R<1> = R([vcneq_u32(x30[0], t21[0])]);
		let t48: R<1> = R([vandq_u32(t32[0], t47[0])]);
		if any(&t48) {
			let t49 = ie4aed2f90196823d(l, lid0, t48, t15.as_ptr(), x17, x20, x30);
			let t50 = iota(0u32);
			let t51 = ix_on(t48, t50);
			let t52 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t51, 32);
			x31_0 = R([vbslq_u32(t48[0], t52[0], x31_0[0])]);
			let t53 = ix_on(t48, t50);
			let t54 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t53, 32);
			x31_4 = R([vbslq_u32(t48[0], t54[0], x31_4[0])]);
			let t55 = ix_on(t48, t50);
			let t56 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(8) as *const u8, t55, 32);
			x31_8 = R([vbslq_u32(t48[0], t56[0], x31_8[0])]);
			let t57 = ix_on(t48, t50);
			let t58 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(12) as *const u8, t57, 32);
			x31_12 = R([vbslq_u32(t48[0], t58[0], x31_12[0])]);
			let t59 = ix_on(t48, t50);
			let t60 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(16) as *const u8, t59, 32);
			x31_16 = R([vbslq_u32(t48[0], t60[0], x31_16[0])]);
			let t61 = ix_on(t48, t50);
			let t62 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(20) as *const u8, t61, 32);
			x31_20 = R([vbslq_u32(t48[0], t62[0], x31_20[0])]);
			let t63 = ix_on(t48, t50);
			let t64 = ld_u8((t49.as_ptr() as *const u8).wrapping_add(24) as *const u8, t63, 32);
			let t65: R<1> = R([vtstq_u32(t64[0], t64[0])]);
			x31_24 = R([vbslq_u32(t48[0], t65[0], x31_24[0])]);
			let t66 = ix_on(t48, t50);
			let t67 = ld_u8((t49.as_ptr() as *const u8).wrapping_add(25) as *const u8, t66, 32);
			let t68: R<1> = R([vtstq_u32(t67[0], t67[0])]);
			x31_25 = R([vbslq_u32(t48[0], t68[0], x31_25[0])]);
			let t69 = ix_on(t48, t50);
			let t70 = ld_u16((t49.as_ptr() as *const u8).wrapping_add(26) as *const u8, t69, 32);
			x31_26 = R([vbslq_u32(t48[0], t70[0], x31_26[0])]);
			let t71 = ix_on(t48, t50);
			let t72 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(28) as *const u8, t71, 32);
			x31_28 = R([vbslq_u32(t48[0], t72[0], x31_28[0])]);
		}
		let mut t73 = Z2;
		let t74: R<1> = R([vandq_u32(t32[0], x31_24[0])]);
		let t75: R<1> = R([vbicq_u32(t32[0], x31_24[0])]);
		if any(&t74) {
			let mut t76 = [[0u8; 32]; 16];
			let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x31_0);
			let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x31_4);
			let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x31_8);
			let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x31_12);
			let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x31_16);
			let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x31_20);
			let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x31_24);
			let t84 = core::mem::transmute::<R<1>, [u32; 16]>(x31_25);
			let t85 = core::mem::transmute::<R<1>, [u32; 16]>(x31_26);
			let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x31_28);
			for j in 0..16 { (t76[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t77[j]); (t76[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t78[j]); (t76[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t79[j]); (t76[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t80[j]); (t76[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t81[j]); (t76[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t82[j]); (t76[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t83[j] != 0); (t76[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t84[j] != 0); (t76[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t85[j] as u16); (t76[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t86[j]); }
			let t87: R<2>;
			let t88 = bits(&t74);
			if t88.count_ones() <= 2 {
				let mut t89 = [0u32; 32];
				let mut t90 = t88;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					let t91: *const u8 = ((t76.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t92 = ie2b0f0cf4589d507(l, lid0, splat(u32::MAX), t91);
					t89[j] = vgetq_lane_u32::<0>(t92[0]);
					t89[16 + j] = vgetq_lane_u32::<0>(t92[1]);
				}
				t87 = core::mem::transmute::<[u32; 32], R<2>>(t89);
			} else {
				t87 = id088d8b602678365(l, lid0, t74, t76.as_ptr() as *const u8, 0u32);
			}
			t73 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t87[r], t73[r])));
		}
		{
			let t93 = splat64(0u64);
			t73 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t93[r], t73[r])));
		}
		x32 = t73;
		let mut t94 = Z1;
		let t95: R<1> = R([vandq_u32(t32[0], x31_24[0])]);
		let t96: R<1> = R([vbicq_u32(t32[0], x31_24[0])]);
		if any(&t95) {
			let mut t97 = [[0u8; 32]; 16];
			let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x31_0);
			let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x31_4);
			let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x31_8);
			let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x31_12);
			let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x31_16);
			let t103 = core::mem::transmute::<R<1>, [u32; 16]>(x31_20);
			let t104 = core::mem::transmute::<R<1>, [u32; 16]>(x31_24);
			let t105 = core::mem::transmute::<R<1>, [u32; 16]>(x31_25);
			let t106 = core::mem::transmute::<R<1>, [u32; 16]>(x31_26);
			let t107 = core::mem::transmute::<R<1>, [u32; 16]>(x31_28);
			for j in 0..16 { (t97[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t98[j]); (t97[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t99[j]); (t97[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t100[j]); (t97[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t101[j]); (t97[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t102[j]); (t97[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t103[j]); (t97[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t104[j] != 0); (t97[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t105[j] != 0); (t97[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t106[j] as u16); (t97[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t107[j]); }
			let t108: R<1>;
			let t109 = bits(&t95);
			if t109.count_ones() <= 2 {
				let t110 = core::mem::transmute::<R<2>, [u32; 32]>(x32);
				let mut t111 = [0u32; 16];
				let mut t112 = t109;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113: *const u8 = ((t97.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t114 = ia9179030867096ce(l, lid0, splat(u32::MAX), t17.as_ptr(), t113, (t110[16 + j] as u64) << 32 | t110[j] as u64);
					t111[j] = vgetq_lane_u32::<0>(t114[0]);
				}
				t108 = core::mem::transmute::<[u32; 16], R<1>>(t111);
			} else {
				t108 = iddc71ba9aee9eec9(l, lid0, t95, t17.as_ptr(), t97.as_ptr() as *const u8, 0u32, x32);
			}
			t94 = R([vbslq_u32(t95[0], t108[0], t94[0])]);
		}
		{
			t94 = R([vbslq_u32(t96[0], t21[0], t94[0])]);
		}
		x33 = t94;
		let t115: R<1> = R([vandq_u32(x31_24[0], x31_25[0])]);
		let t116: R<1> = R([vceqq_u32(x33[0], t21[0])]);
		x34 = R([vandq_u32(t115[0], t116[0])]);
		let mut t117 = Z1;
		let t118: R<1> = R([vandq_u32(t32[0], x34[0])]);
		let t119: R<1> = R([vbicq_u32(t32[0], x34[0])]);
		{
			t117 = R([vbslq_u32(t118[0], x30[0], t117[0])]);
		}
		{
			t117 = R([vbslq_u32(t119[0], t21[0], t117[0])]);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 15 * ((2u32) as u64) <= u32::MAX as u64 {
			let t120 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t121 = 2u32 as usize;
			stj_u32(t32, t117, |j| t120.add(j * t121) as *mut u8);
		} else {
			let t122: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t123 = words1(t122);
			stj_u32(t32, t117, |j| (arg8_x7 as *mut u32).add(t123[j] as usize) as *mut u8);
		}
		let t124: R<1> = R([x32[0]]);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 15 * ((2u32) as u64) <= u32::MAX as u64 {
			let t125 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t126 = 2u32 as usize;
			stj_u32(t32, t124, |j| t125.add(j * t126) as *mut u8);
		} else {
			let t127: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t128 = words1(t127);
			stj_u32(t32, t124, |j| (arg8_x7 as *mut u32).add(t128[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t32);
		x35 = t21;
		x36 = 0u32;
		let mut t129 = t32;
		loop {
			let t130 = splat(x36);
			let t131: R<1> = R([vcgtq_u32(t35[0], t130[0])]);
			let t132: R<1> = R([vandq_u32(x34[0], t131[0])]);
			let t133: R<1> = R([vceqq_u32(x35[0], t21[0])]);
			let t134: R<1> = R([vandq_u32(t132[0], t133[0])]);
			t129 = R([vandq_u32(t129[0], t134[0])]);
			if !any(&t129) { break; }
			let mut t135 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x36) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x36)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t136: R<1> = R([x32[0]]);
				let t137 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x36).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t135 = R([vceqq_u32(t137[0], t136[0])]);
			}
			let t138: R<1> = R([vandq_u32(t129[0], t135[0])]);
			let mut t139: R<1> = t135;
			if any(&t138) {
				let t140: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x36) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t141 = splat(t140);
				let t142 = ie4aed2f90196823d(l, lid0, t138, t15.as_ptr(), x17, x20, t141);
				let mut t143 = [[0u8; 32]; 16];
				let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x31_0);
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x31_4);
				let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x31_8);
				let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x31_12);
				let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x31_16);
				let t149 = core::mem::transmute::<R<1>, [u32; 16]>(x31_20);
				let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x31_24);
				let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x31_25);
				let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x31_26);
				let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x31_28);
				for j in 0..16 { (t143[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t144[j]); (t143[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t145[j]); (t143[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t146[j]); (t143[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t147[j]); (t143[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t148[j]); (t143[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t149[j]); (t143[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t150[j] != 0); (t143[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t151[j] != 0); (t143[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t152[j] as u16); (t143[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t153[j]); }
				let t154: R<1>;
				let t155 = bits(&t138);
				if t155.count_ones() <= 2 {
					let mut t156 = [0u32; 16];
					let mut t157 = t155;
					while t157 != 0 {
						let j = t157.trailing_zeros() as usize;
						t157 &= t157 - 1;
						let t158: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t159: *const u8 = ((t143.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t160 = id83049e4b6fbd206(l, lid0, splat(u32::MAX), t158, t159);
						t156[j] = if t160 { u32::MAX } else { 0 };
					}
					t154 = core::mem::transmute::<[u32; 16], R<1>>(t156);
				} else {
					t154 = i36820b1b0a56eeda(l, lid0, t138, t142.as_ptr() as *const u8, 0u32, t143.as_ptr() as *const u8, 0u32);
				}
				t139 = R([vbslq_u32(t138[0], t154[0], t139[0])]);
			}
			let t161: R<1> = R([vandq_u32(t129[0], t139[0])]);
			{
				let t162 = splat(x36);
				x35 = R([vbslq_u32(t161[0], t162[0], x35[0])]);
			}
			let t163: R<1> = R([vandq_u32(t129[0], live[0])]);
			let t164 = x36;
			x36 = x36.wrapping_add(1u32);
		}
		let t165: R<1> = R([vceqq_u32(x35[0], t21[0])]);
		x37 = R([vandq_u32(x34[0], t165[0])]);
		let mut t166 = Z1;
		let t167: R<1> = R([vandq_u32(t32[0], x37[0])]);
		let t168: R<1> = R([vbicq_u32(t32[0], x37[0])]);
		if any(&t167) {
			let mut t169 = [[0u8; 32]; 16];
			let t170 = core::mem::transmute::<R<1>, [u32; 16]>(x31_0);
			let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x31_4);
			let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x31_8);
			let t173 = core::mem::transmute::<R<1>, [u32; 16]>(x31_12);
			let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x31_16);
			let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x31_20);
			let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x31_24);
			let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x31_25);
			let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x31_26);
			let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x31_28);
			for j in 0..16 { (t169[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t170[j]); (t169[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t171[j]); (t169[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t172[j]); (t169[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t173[j]); (t169[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t174[j]); (t169[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t175[j]); (t169[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t176[j] != 0); (t169[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t177[j] != 0); (t169[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t178[j] as u16); (t169[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t179[j]); }
			let t180: R<1>;
			let t181 = bits(&t167);
			if t181.count_ones() <= 2 {
				let mut t182 = [0u32; 16];
				let mut t183 = t181;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = ((t169.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t185 = ib7943f2597629922(l, lid0, t184);
					t182[j] = vgetq_lane_u32::<0>(t185[0]);
				}
				t180 = core::mem::transmute::<[u32; 16], R<1>>(t182);
			} else {
				t180 = id4650edfb250ca89(l, lid0, t167, t169.as_ptr() as *const u8, 0u32);
			}
			t166 = R([vbslq_u32(t167[0], t180[0], t166[0])]);
		}
		{
			let t186 = Z1;
			t166 = R([vbslq_u32(t168[0], t186[0], t166[0])]);
		}
		x38 = t166;
		let mut t187 = Z1;
		let t188: R<1> = R([vandq_u32(t32[0], x37[0])]);
		let t189: R<1> = R([vbicq_u32(t32[0], x37[0])]);
		{
			let t190 = splat(1u32);
			t187 = R([vbslq_u32(t188[0], t190[0], t187[0])]);
		}
		{
			let t191 = Z1;
			t187 = R([vbslq_u32(t189[0], t191[0], t187[0])]);
		}
		let t192 = ic28e8299ae6df8b2(l, lid0, t32, t187, x9, x10, arg8);
		let t193 = iota(0u32);
		let t194 = ix_on(t32, t193);
		x39_0 = ld_u32((t192.as_ptr() as *const u8) as *const u8, t194, 8);
		let t195 = ic28e8299ae6df8b2(l, lid0, t32, x38, x9, x10, arg8);
		let t196 = ix_on(t32, t193);
		x40_0 = ld_u32((t195.as_ptr() as *const u8) as *const u8, t196, 8);
		let t197: R<1>;
		let t198 = bits(&t32);
		if t198.count_ones() <= 2 {
			let mut t199 = [0u32; 16];
			let mut t200 = t198;
			while t200 != 0 {
				let j = t200.trailing_zeros() as usize;
				t200 &= t200 - 1;
				let t201 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t199[j] = t201;
			}
			t197 = core::mem::transmute::<[u32; 16], R<1>>(t199);
		} else {
			let t202 = ib4824771414547f4(l, lid0, t32, t17.as_ptr(), 32u32);
			t197 = splat(t202);
		}
		x41 = t197;
		let t203: R<1>;
		let t204 = bits(&t32);
		if t204.count_ones() <= 2 {
			let mut t205 = [0u32; 16];
			let mut t206 = t204;
			while t206 != 0 {
				let j = t206.trailing_zeros() as usize;
				t206 &= t206 - 1;
				let t207 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t205[j] = t207;
			}
			t203 = core::mem::transmute::<[u32; 16], R<1>>(t205);
		} else {
			let t208 = ib4824771414547f4(l, lid0, t32, t17.as_ptr(), 40u32);
			t203 = splat(t208);
		}
		x42 = t203;
		let t209: R<1>;
		let t210 = bits(&t32);
		if t210.count_ones() <= 2 {
			let mut t211 = [0u32; 16];
			let mut t212 = t210;
			while t212 != 0 {
				let j = t212.trailing_zeros() as usize;
				t212 &= t212 - 1;
				let t213 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t211[j] = t213;
			}
			t209 = core::mem::transmute::<[u32; 16], R<1>>(t211);
		} else {
			let t214 = ib4824771414547f4(l, lid0, t32, t17.as_ptr(), 56u32);
			t209 = splat(t214);
		}
		x43 = t209;
		let t215: R<1> = R([vaddq_u32(x41[0], x39_0[0])]);
		let t216 = splat(x23);
		let t217: R<1> = R([vcltq_u32(t215[0], t216[0])]);
		let t218: R<1> = R([vandq_u32(x37[0], t217[0])]);
		let t219: R<1> = R([vaddq_u32(x42[0], x40_0[0])]);
		let t220: R<1> = R([vaddq_u32(t219[0], x38[0])]);
		let t221 = splat(x24);
		let t222: R<1> = R([vcleq_u32(t220[0], t221[0])]);
		let t223: R<1> = R([vandq_u32(t218[0], t222[0])]);
		let t224: R<1> = R([vaddq_u32(x43[0], x39_0[0])]);
		let t225 = splat(x25);
		let t226: R<1> = R([vcltq_u32(t224[0], t225[0])]);
		x44 = R([vandq_u32(t223[0], t226[0])]);
		x45 = t21;
		let t227: R<1> = R([vandq_u32(t32[0], x44[0])]);
		if any(&t227) {
			let t228: R<1>;
			let t229 = bits(&t227);
			if t229.count_ones() <= 2 {
				let mut t230 = [0u32; 16];
				let mut t231 = t229;
				while t231 != 0 {
					let j = t231.trailing_zeros() as usize;
					t231 &= t231 - 1;
					let t232 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t230[j] = t232;
				}
				t228 = core::mem::transmute::<[u32; 16], R<1>>(t230);
			} else {
				let t233 = if4f8b1f886891105(l, lid0, t227, t17.as_ptr(), 88u32, 1u32);
				t228 = splat(t233);
			}
			let t234: R<1> = R([vaddq_u32(t228[0], x42[0])]);
			x46 = R([vaddq_u32(t234[0], x40_0[0])]);
			x47 = x31_8;
			let mut t235 = t227;
			loop {
				let mut t236 = [[0u8; 32]; 16];
				let t237 = core::mem::transmute::<R<1>, [u32; 16]>(x31_0);
				let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x31_4);
				let t239 = core::mem::transmute::<R<1>, [u32; 16]>(x31_8);
				let t240 = core::mem::transmute::<R<1>, [u32; 16]>(x31_12);
				let t241 = core::mem::transmute::<R<1>, [u32; 16]>(x31_16);
				let t242 = core::mem::transmute::<R<1>, [u32; 16]>(x31_20);
				let t243 = core::mem::transmute::<R<1>, [u32; 16]>(x31_24);
				let t244 = core::mem::transmute::<R<1>, [u32; 16]>(x31_25);
				let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x31_26);
				let t246 = core::mem::transmute::<R<1>, [u32; 16]>(x31_28);
				for j in 0..16 { (t236[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t237[j]); (t236[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t238[j]); (t236[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t239[j]); (t236[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t240[j]); (t236[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t241[j]); (t236[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t242[j]); (t236[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t243[j] != 0); (t236[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t244[j] != 0); (t236[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t245[j] as u16); (t236[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t246[j]); }
				let t247 = t236.as_ptr() as *const u8;
				let t248 = ic32972c4114a8f9b(l, lid0, t235, t247, 0u32, &mut x47, &mut x48);
				x49 = R([vbslq_u32(t235[0], t248[0], x49[0])]);
				let t249 = Z1;
				let t250: R<1> = R([vcneq_u32(t248[0], t249[0])]);
				let t251: R<1> = R([vcneq_u32(x49[0], t21[0])]);
				let t252: R<1> = R([vandq_u32(t250[0], t251[0])]);
				t235 = R([vandq_u32(t235[0], t252[0])]);
				if !any(&t235) { break; }
				x50 = 0u32;
				let mut t253 = t235;
				loop {
					let t254 = splat(x50);
					let t255: R<1> = R([vcltq_u32(t254[0], x49[0])]);
					t253 = R([vandq_u32(t253[0], t255[0])]);
					if !any(&t253) { break; }
					let t256: R<1> = R([vshlq_u32(x48[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x50) & 31) as i32)))]);
					let t257: R<1> = R([vandq_u32(t256[0], vdupq_n_u32(255))]);
					let t258 = x46;
					x46 = R([vsubq_u32(x46[0], t253[0])]);
					let t259 = words1(t258);
					stj_u8(t253, t257, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t259[j] as usize * 1));
					let t260: R<1> = R([vandq_u32(t253[0], live[0])]);
					let t261 = x50;
					x50 = x50.wrapping_add(1u32);
				}
			}
			let t262: R<1> = R([vaddq_u32(x42[0], x40_0[0])]);
			let t263: R<1> = R([vaddq_u32(t262[0], x38[0])]);
			let t264: R<1>;
			let t265 = bits(&t227);
			if t265.count_ones() <= 2 {
				let mut t266 = [0u32; 16];
				let mut t267 = t265;
				while t267 != 0 {
					let j = t267.trailing_zeros() as usize;
					t267 &= t267 - 1;
					let t268 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t266[j] = t268;
				}
				t264 = core::mem::transmute::<[u32; 16], R<1>>(t266);
			} else {
				let t269 = if4f8b1f886891105(l, lid0, t227, t17.as_ptr(), 64u32, 8u32);
				t264 = splat(t269);
			}
			let t270: R<1> = R([vaddq_u32(x41[0], x39_0[0])]);
			let t271 = splat(8u32);
			let t272: R<1> = R([vmulq_u32(t271[0], t270[0])]);
			let t273: R<1> = R([vaddq_u32(t264[0], t272[0])]);
			let t274 = cat_w(lo(t263), Z1);
			let t275 = words1(t273);
			stj_u64(t227, t274, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t275[j] as usize * 1));
			let t276: R<1>;
			let t277 = bits(&t227);
			if t277.count_ones() <= 2 {
				let mut t278 = [0u32; 16];
				let mut t279 = t277;
				while t279 != 0 {
					let j = t279.trailing_zeros() as usize;
					t279 &= t279 - 1;
					let t280 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t278[j] = t280;
				}
				t276 = core::mem::transmute::<[u32; 16], R<1>>(t278);
			} else {
				let t281 = if4f8b1f886891105(l, lid0, t227, t17.as_ptr(), 72u32, 8u32);
				t276 = splat(t281);
			}
			let t282: R<1> = R([vaddq_u32(x41[0], x39_0[0])]);
			let t283: R<1> = R([vmulq_u32(t271[0], t282[0])]);
			let t284: R<1> = R([vaddq_u32(t276[0], t283[0])]);
			let t285 = words1(t284);
			stj_u64(t227, x32, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t285[j] as usize * 1));
			let t286 = splat(x22);
			let t287: R<1> = R([vaddq_u32(t286[0], x41[0])]);
			let t288: R<1> = R([vaddq_u32(t287[0], x39_0[0])]);
			x45 = R([vbslq_u32(t227[0], t288[0], x45[0])]);
		}
		let t289 = (x26 as *mut u32).add(x9 as usize);
		if all(&t32) {
			vst1q_u32(t289.add(0), x45[0]);
		} else {
			stj_u32(t32, x45, |j| t289.add(j) as *mut u8);
		}
		let mut t290 = Z1;
		let t291: R<1> = R([vandq_u32(t32[0], x44[0])]);
		let t292: R<1> = R([vbicq_u32(t32[0], x44[0])]);
		{
			let t293 = splat(1u32);
			t290 = R([vbslq_u32(t291[0], t293[0], t290[0])]);
		}
		{
			let t294 = Z1;
			t290 = R([vbslq_u32(t292[0], t294[0], t290[0])]);
		}
		x51 = i1900aeba042390b3(l, lid0, t32, t290, x9, x10, arg8);
		let mut t295 = Z1;
		let t296: R<1> = R([vandq_u32(t32[0], x44[0])]);
		let t297: R<1> = R([vbicq_u32(t32[0], x44[0])]);
		{
			t295 = R([vbslq_u32(t296[0], x38[0], t295[0])]);
		}
		{
			let t298 = Z1;
			t295 = R([vbslq_u32(t297[0], t298[0], t295[0])]);
		}
		x52 = i1900aeba042390b3(l, lid0, t32, t295, x9, x10, arg8);
		i1524a186ede64168(l, lid0, t32);
		let t299 = Z1;
		let t300: R<1> = R([vceqq_u32(t35[0], t299[0])]);
		let t301: R<1> = R([vandq_u32(t32[0], t300[0])]);
		{
			let t302 = bits(&t301);
			let t303 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
			let t304 = core::mem::transmute::<R<1>, [u32; 16]>(x43);
			let t305 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
			let mut t306 = t302;
			while t306 != 0 {
				let j = t306.trailing_zeros() as usize;
				t306 &= t306 - 1;
				i3246a152ca54efa6(l, lid0, t17.as_ptr(), x22, t303[j], x51, t304[j], t305[j], x52);
			}
		}
		i1524a186ede64168(l, lid0, t32);
		let t307: R<1> = R([vcneq_u32(x31_28[0], t21[0])]);
		let t308: R<1> = R([vandq_u32(x31_24[0], t307[0])]);
		let t309: R<1> = R([vandq_u32(t32[0], t308[0])]);
		if any(&t309) {
			x53 = x33;
			let t310: R<1> = R([vmvnq_u32(x31_25[0])]);
			let t311: R<1> = R([vceqq_u32(x33[0], t21[0])]);
			let t312: R<1> = R([vandq_u32(t310[0], t311[0])]);
			let t313: R<1> = R([vandq_u32(t309[0], t312[0])]);
			if any(&t313) {
				let mut t314 = [[0u8; 32]; 16];
				let t315 = core::mem::transmute::<R<1>, [u32; 16]>(x31_0);
				let t316 = core::mem::transmute::<R<1>, [u32; 16]>(x31_4);
				let t317 = core::mem::transmute::<R<1>, [u32; 16]>(x31_8);
				let t318 = core::mem::transmute::<R<1>, [u32; 16]>(x31_12);
				let t319 = core::mem::transmute::<R<1>, [u32; 16]>(x31_16);
				let t320 = core::mem::transmute::<R<1>, [u32; 16]>(x31_20);
				let t321 = core::mem::transmute::<R<1>, [u32; 16]>(x31_24);
				let t322 = core::mem::transmute::<R<1>, [u32; 16]>(x31_25);
				let t323 = core::mem::transmute::<R<1>, [u32; 16]>(x31_26);
				let t324 = core::mem::transmute::<R<1>, [u32; 16]>(x31_28);
				for j in 0..16 { (t314[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t315[j]); (t314[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t316[j]); (t314[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t317[j]); (t314[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t318[j]); (t314[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t319[j]); (t314[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t320[j]); (t314[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t321[j] != 0); (t314[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t322[j] != 0); (t314[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t323[j] as u16); (t314[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t324[j]); }
				let t325: R<1>;
				let t326 = bits(&t313);
				if t326.count_ones() <= 2 {
					let t327 = core::mem::transmute::<R<2>, [u32; 32]>(x32);
					let mut t328 = [0u32; 16];
					let mut t329 = t326;
					while t329 != 0 {
						let j = t329.trailing_zeros() as usize;
						t329 &= t329 - 1;
						let t330: *const u8 = ((t314.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t331 = ia9179030867096ce(l, lid0, splat(u32::MAX), t17.as_ptr(), t330, (t327[16 + j] as u64) << 32 | t327[j] as u64);
						t328[j] = vgetq_lane_u32::<0>(t331[0]);
					}
					t325 = core::mem::transmute::<[u32; 16], R<1>>(t328);
				} else {
					t325 = iddc71ba9aee9eec9(l, lid0, t313, t17.as_ptr(), t314.as_ptr() as *const u8, 0u32, x32);
				}
				x54 = t325;
				let t332: R<1> = R([vcneq_u32(x54[0], t21[0])]);
				let t333 = splat(x22);
				let t334: R<1> = R([vaddq_u32(t333[0], x41[0])]);
				let t335: R<1> = R([vaddq_u32(t334[0], x39_0[0])]);
				let t336: R<1> = R([vcltq_u32(x54[0], t335[0])]);
				let t337: R<1> = R([vandq_u32(t332[0], t336[0])]);
				let mut t338 = Z1;
				let t339: R<1> = R([vandq_u32(t313[0], t337[0])]);
				let t340: R<1> = R([vbicq_u32(t313[0], t337[0])]);
				{
					t338 = R([vbslq_u32(t339[0], x54[0], t338[0])]);
				}
				{
					t338 = R([vbslq_u32(t340[0], t299[0], t338[0])]);
				}
				x53 = R([vbslq_u32(t313[0], t338[0], x53[0])]);
			}
			let t341: R<1> = R([vbicq_u32(t309[0], t312[0])]);
			if any(&t341) {
				let t342: R<1> = R([vandq_u32(t341[0], x37[0])]);
				{
					x53 = R([vbslq_u32(t342[0], x45[0], x53[0])]);
				}
				let t343: R<1> = R([vbicq_u32(t341[0], x37[0])]);
				if any(&t343) {
					let t344: R<1> = R([vandq_u32(t343[0], x34[0])]);
					if any(&t344) {
						let t345 = ix_on(t344, x35);
						let t346 = x26 as *const u32;
						let mut t347 = Z1;
						let t348 = words1(t345);
						t347 = ldj_u32(|j| t346.add(t348[j] as usize) as *const u8);
						x53 = R([vbslq_u32(t344[0], t347[0], x53[0])]);
					}
				}
			}
			let t349 = words1(x31_28);
			stj_u32(t309, x53, |j| (x17 as *mut u8).add(t349[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t32);
		let t350: R<1> = R([vandq_u32(t32[0], live[0])]);
	}
}


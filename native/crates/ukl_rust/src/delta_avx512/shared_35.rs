//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia780a35eceece37c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = i102e20690374c776(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t13 = splat(255u32);
				let t14: R<1> = R([vandq_u32(t12[0], t13[0])]);
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = R([vcneq_u32(t15[0], t14[0])]);
			}
			let t16: R<1> = R([vandq_u32(t11[0], t8[0])]);
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t18: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x8[0], t21[0])]);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		return res;
	}
	res
}

/// `span_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia794f45399d118eb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `st_neg`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7b8c25dc87fa410(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(16u32 as u32) & 1u32) != 0u32;
	return res;
}

/// `cache_is_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7bea45964fe7d08(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: *const u8) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2: R<1> = R([vcneq_u32(t1[0], x2[0])]);
	let t3 = splat(4u32);
	let t4: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x0 as *const u8, t5, 1);
	let t7 = splat(x3);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(t2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t12 = live;
		loop {
			let t13 = splat(if x5 < x3 { u32::MAX } else { 0 });
			t12 = R([vandq_u32(t12[0], t13[0])]);
			if !any(&t12) { break; }
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t17 = [0u32; 16];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = iedeb92724043aa38(l, lid0, splat(u32::MAX), x0, t16[j], x5);
					t17[j] = t19;
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
			} else {
				t14 = i76a13cc84f2dae8f(l, lid0, t12, x0, x1, x5);
			}
			let t20 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21: R<1> = R([vcneq_u32(t14[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t12[0], t21[0])]);
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t22[0], t23[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t24: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_rowsout_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8287d3bfa20040e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i04413c2151f27d1a(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t7 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(184usize) as *const *const u8).read_unaligned());
		let t12 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t13 = i05d2dbd38ed457a9(l, lid0, live, t12);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia82ec950aa83c3a4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t10: R<1> = R([vaddq_u32(t9[0], t5[0])]);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], t10[0])]);
		let t13 = splat(448u32);
		let t14: R<1> = R([vaddq_u32(t13[0], t12[0])]);
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<1>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t24: R<1> = R([vaddq_u32(t23[0], t2[0])]);
		let t25: R<1> = R([vmulq_u32(t11[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t13[0], t25[0])]);
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30: R<1> = R([vcltq_u32(t29[0], x6[0])]);
			t28 = R([vandq_u32(t28[0], t30[0])]);
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = idb3f071de5c96366(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t34 = ne64(t32, (*x5)[t33]);
			let t35: R<1> = R([vandq_u32(t28[0], t34[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t38 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		let t39: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t39) {
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t39[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
	}
	if any(&live) {
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t44 = [0u32; 32];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), x0, x2, t43[j]);
				let t47: u64 = t46 as usize as u64;
				t44[j] = t47 as u32;
				t44[16 + j] = (t47 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t44);
		} else {
			t41 = i61dbbb1bb7f3ea5f(l, lid0, live, x0, x2, x3);
		}
		x12 = t41;
		let t48 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t49 = live;
		loop {
			let t50 = splat(x13);
			let t51: R<1> = R([vcltq_u32(t50[0], x6[0])]);
			t49 = R([vandq_u32(t49[0], t51[0])]);
			if !any(&t49) { break; }
			let t52: R<2>;
			let t53 = bits(&t49);
			if t53.count_ones() <= 2 {
				let t54 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t56 = [0u32; 32];
				let mut t57 = t53;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t54[16 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], x13);
					let t59: u64 = t58 as u64;
					t56[j] = t59 as u32;
					t56[16 + j] = (t59 >> 32) as u32;
				}
				t52 = core::mem::transmute::<[u32; 32], R<2>>(t56);
			} else {
				let t60 = splat(x13);
				t52 = ida10d64194e4ab8c(l, lid0, t49, x12, x7, t60);
			}
			let t61 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t62 = ne64(t52, (*x5)[t61]);
			let t63: R<1> = R([vandq_u32(t49[0], t62[0])]);
			{
				let t64 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t63[0], t64[0], res[0])]);
				live = R([vbicq_u32(live[0], t63[0])]);
			}
			let t65: R<1> = R([vandq_u32(t49[0], live[0])]);
			let t66 = x13;
			x13 = x13.wrapping_add(1u32);
			t49 = R([vandq_u32(t49[0], live[0])]);
		}
		if any(&live) {
			let t67 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t67[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rl_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia84cdeba6a5c086c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if ((x1) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<1>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 16];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x0);
				t3[j] = t5;
			}
			t1 = core::mem::transmute::<[u32; 16], R<1>>(t3);
		} else {
			let t6 = i0b93bd43c346be7b(l, lid0, t0, x0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8: R<1> = R([vcltq_u32(t7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9: R<1>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i096e30986a79374c(l, lid0, splat(u32::MAX), x0, x2, 0u32);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = i096e30986a79374c(l, lid0, t0, x0, x2, 0u32);
			t9 = splat(t14);
		}
		let t15 = splat(x1);
		let t16: R<1> = R([vceqq_u32(t9[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(t0[0], t16[0])]);
		{
			let t18 = splat(x2);
			res = R([vbslq_u32(t17[0], t18[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t19: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t21 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t21[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia868cdbc9ed06d34(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i91bdfddec1eeb600(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = ia922a1a11a472c52(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i606275970e6b92e0(l, lid0, t4, x0b, x0i, x6);
			let t7 = i450f81a97645f522(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_xval`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8ac419868981169(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 256);
	let t3: R<1> = R([x1[0]]);
	let t4 = t2 + cat_w(t3, Z1);
	let t5 = lda_u32(t4, live);
	let t6 = splat(2u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let mut t8 = Z2;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	if any(&t9) {
		let t11 = ix_on(t9, t0);
		let t12 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t11, 256);
		let t13 = splat(4u32);
		let t14: R<1> = R([vaddq_u32(x1[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t12 + cat_w(t15, Z1);
		let t17 = lda_u32(t16, t9);
		let t18 = i0e0cef495bb0cbd5(l, lid0, t9, x0b, x0i, t17);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t18[r], t8[r])));
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t19, 256);
		let t21: R<2>;
		let t22 = bits(&t10);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t25 = [0u32; 32];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[16 + j] = (t28 >> 32) as u32;
			}
			t21 = core::mem::transmute::<[u32; 32], R<2>>(t25);
		} else {
			t21 = i6b87902b078cd66c(l, lid0, t10, t20, x1);
		}
		t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t21[r], t8[r])));
	}
	res = t8;
	return res;
}

/// `i128_lt`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8b8223819cb748f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> R<1> {
    let a0: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a1: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = lt64s(t2, splat64(a0 as u64));
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = eq64(t5, splat64(a0 as u64));
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b as *const u8, t7, 16);
	let t9 = lt64(t8, splat64(a1));
	let t10: R<1> = R([vandq_u32(t6[0], t9[0])]);
	res = R([vorrq_u32(t3[0], t10[0])]);
	return res;
}

/// `enc_choice`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia90367d3ff682fa3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = ib58a6508ce371302(l, lid0, live, x0, x1);
	let t1 = i5bcde9d91a39d916(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i6a3b36628f030456(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia922a1a11a472c52(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 352);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 352);
		let t11 = ied96a5110da2f867(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `room_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia932ea93d56d8e5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: &mut [R<1>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i19b9ecba5ac7d49b(l, lid0, live, x0, x1);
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

/// `room_of_room_of_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9373224a69fb339(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `xt_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9443ce959cbfac2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<1>, x5b: *const u8, x5i: u32) -> [[u8; 256]; 16] {
	let mut x6 = [[0u8; 256]; 16];
	let mut live = k;
	let mut res: [[u8; 256]; 16] = [[0u8; 256]; 16];
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t0[j] != 0 { core::ptr::copy(x0, ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256)) as *mut u8, 176); } }
	let t1 = splat64(x1 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t3[j] as usize * 256));
	let t4 = splat64(x2 as usize as u64);
	let t5 = words1(t2);
	stj_u64(live, t4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t5[j] as usize * 256));
	let t6 = splat64(x3 as usize as u64);
	let t7 = words1(t2);
	stj_u64(live, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t7[j] as usize * 256));
	let t8 = words1(t2);
	stj_u32(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(200u64 as usize) as *mut u8).add(t8[j] as usize * 256));
	let t9 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t9[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(48)), ((x6.as_mut_ptr() as *const u8).wrapping_add(208u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256)) as *mut u8, 48); } }
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256)) as *const [u8; 256]).read_unaligned(); } }
	return res;
}

/// `docs_module`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia972730bb9d6a055(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(0u32))) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia97cea805cb49fe8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = splat(t0);
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = i6d70ed077075e1f2(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let t11 = splat(x5);
			let t12: R<1> = R([vcgeq_u32(x4[0], t11[0])]);
			let t13 = splat(x3);
			let t14: R<1> = R([vaddq_u32(t13[0], x4[0])]);
			let t15 = ix_on(t8, t14);
			let t16 = ld_u8(a1 as *const u8, t15, 1);
			let t17: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t18 = splat(255u32);
			let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
			let t20: R<1> = R([vcneq_u32(t16[0], t19[0])]);
			let t21: R<1> = R([vorrq_u32(t12[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t8[0], t21[0])]);
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t22[0], t23[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t25 = x9;
			x9 = x9.wrapping_add(1u32);
			let t26 = x4;
			x4 = R([vsubq_u32(x4[0], t24[0])]);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(x8[0], t27[0])]);
		let t29 = splat(x5);
		let t30: R<1> = R([vceqq_u32(x4[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(t28[0], t30[0])]);
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ix_place_pass`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b5fee55907c09b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x7[0])]);
	let t2: R<1> = R([vaddq_u32(x8[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x3 + cat_w(t3, Z1);
	let t5 = lda_u32(t4, live);
	let t6 = x1 + splat64(x2 as u64);
	let t7 = lda_u32(t6, live);
	let t8 = ic8ef80e1f51639ea(l, lid0, live, x0b, x0i, x3, x8, x6, t7, x7);
	let t9: R<1> = R([vmulq_u32(t0[0], t8[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t5);
}

/// `member_kills_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa12a17f2374d4ed(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t7, 80);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(t8[0], t10[0])]);
		t4 = R([vbslq_u32(t5[0], t11[0], t4[0])]);
	}
	if any(&t6) {
		let t12 = ix_on(t6, t0);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 80);
		let t14: R<1>;
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = icb25e345fa35a9d6(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			t14 = i16e9f68971014f6e(l, lid0, t6, t13);
		}
		let t20 = ix_on(t6, t0);
		let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 80);
		let t22: R<1>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t21);
			let mut t25 = [0u32; 16];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
				t25[j] = t27;
			}
			t22 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			t22 = i802454d4e888592b(l, lid0, t6, t21);
		}
		let t28: R<1> = R([vsubq_u32(t14[0], t22[0])]);
		t4 = R([vbslq_u32(t6[0], t28[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `packed_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa3e834229e71de3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x6 = Z1;
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fc027e268e943d9(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = i5e1824d774e8fe7c(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i3fc027e268e943d9(l, lid0, live, x0, t4);
	x4 = i5e1824d774e8fe7c(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = ic2962ed5f06e45c9(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = ic2962ed5f06e45c9(l, lid0, live, t14, x1);
	let t17: R<1> = R([x6[0]]);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<1> = R([x6[0]]);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<1> = R([x6[0]]);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `house_probe_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa4babf2a48cff06(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x37_8: u32 = 0;
	let [mut x42, mut x46, mut x49, mut x51, mut x50_0, mut x50_4] = [Z1; 6];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x38 = ib2a327c842ce48e3(l, lid0, splat(u32::MAX), arg1, t0.as_ptr(), arg2);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x41 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x38);
	let t16 = Z1;
	x42 = t16;
	x43 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x40);
	x44 = x30;
	loop {
		let t17 = iota(x44);
		let t18 = splat(x41);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		if !all(&t19) { break; }
		let t20 = i4bdc0ff177fd1fe5(l, lid0, splat(u32::MAX), t0.as_ptr(), x39, x40, x43, x37_8, x44);
		let mut t21 = Z1;
		let t22: R<1> = R([vmvnq_u32(t20[0])]);
		{
			let t23 = splat(1u32);
			t21 = R([vbslq_u32(t20[0], t23[0], t21[0])]);
		}
		{
			t21 = R([vbslq_u32(t22[0], t16[0], t21[0])]);
		}
		x42 = R([vaddq_u32(x42[0], t21[0])]);
		x44 = x44.wrapping_add(x31);
	}
	let mut t24 = live;
	loop {
		let t25 = iota(x44);
		let t26 = splat(x41);
		let t27: R<1> = R([vcltq_u32(t25[0], t26[0])]);
		t24 = R([vandq_u32(t24[0], t27[0])]);
		if !any(&t24) { break; }
		let t28 = i4bdc0ff177fd1fe5(l, lid0, t24, t0.as_ptr(), x39, x40, x43, x37_8, x44);
		let mut t29 = Z1;
		let t30: R<1> = R([vandq_u32(t24[0], t28[0])]);
		let t31: R<1> = R([vbicq_u32(t24[0], t28[0])]);
		{
			let t32 = splat(1u32);
			t29 = R([vbslq_u32(t30[0], t32[0], t29[0])]);
		}
		{
			t29 = R([vbslq_u32(t31[0], t16[0], t29[0])]);
		}
		let t33: R<1> = R([vaddq_u32(x42[0], t29[0])]);
		x42 = R([vbslq_u32(t24[0], t33[0], x42[0])]);
		let t34: R<1> = R([vandq_u32(t24[0], live[0])]);
		x44 = x44.wrapping_add(x31);
	}
	let t35 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x42, x30, x31, shared);
	x42 = splat(t35);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t36 = iota(x30);
		let t37: R<1> = R([vceqq_u32(t36[0], t16[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			let t39 = splat64(x40 as usize as u64);
			let t40 = i315b9df1566aeb43(l, lid0, t38, t39, x42);
			let t41 = bits(&t38);
			if t41 != 0 {
			    let j = 31 - t41.leading_zeros() as usize;
			    (shared_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t40)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x45 = (shared_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x46 = t16;
	x47 = 0u32;
	loop {
		if !(x47 < x41) { break; }
		x48 = x30.wrapping_add(x47);
		let t42 = iota(x48);
		let t43 = splat(x41);
		let t44: R<1> = R([vcltq_u32(t42[0], t43[0])]);
		let mut t45: R<1> = t44;
		if any(&t44) {
			let t46 = i4bdc0ff177fd1fe5(l, lid0, t44, t0.as_ptr(), x39, x40, x43, x37_8, x48);
			t45 = R([vbslq_u32(t44[0], t46[0], t45[0])]);
		}
		let mut t47 = Z1;
		let t48: R<1> = R([vmvnq_u32(t45[0])]);
		{
			let t49 = splat(1u32);
			t47 = R([vbslq_u32(t45[0], t49[0], t47[0])]);
		}
		{
			t47 = R([vbslq_u32(t48[0], t16[0], t47[0])]);
		}
		x49 = t47;
		let t50 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), x49, x30, x31, shared);
		let t51 = iota(0u32);
		x50_0 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t51, 8);
		x50_4 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t51, 8);
		let t52: R<1> = R([vcneq_u32(x49[0], t16[0])]);
		let t53 = splat(if x45 != 4294967295u32 { u32::MAX } else { 0 });
		let t54: R<1> = R([vandq_u32(t52[0], t53[0])]);
		if any(&t54) {
			let t55 = splat(x45);
			let t56: R<1> = R([vaddq_u32(t55[0], x46[0])]);
			x51 = R([vaddq_u32(t56[0], x50_0[0])]);
			x52 = 0u32;
			loop {
				if !(x52 < 4u32) { break; }
				let t57: R<2>;
				let t58 = bits(&t54);
				if t58.count_ones() <= 2 {
					let mut t59 = [0u32; 32];
					let mut t60 = t58;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x39, x48.wrapping_add(j as u32), x52);
						let t62: u64 = t61 as u64;
						t59[j] = t62 as u32;
						t59[16 + j] = (t62 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t59);
				} else {
					t57 = ibe660331f38e0100(l, lid0, t54, x39, x48, x52);
				}
				let t63 = bits(&t54);
				if t63.count_ones() <= 2 {
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x51);
					let t65 = core::mem::transmute::<R<2>, [u32; 32]>(t57);
					let mut t66 = t63;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x40, t64[j], x52, ((t65[16 + j] as u64) << 32 | t65[j] as u64) as i64);
					}
				} else {
					let t67 = splat64(x40 as usize as u64);
					let t68 = splat(x52);
					ieada0311f9031904(l, lid0, t54, t67, x51, t68, t57);
				}
				let t69 = x52;
				x52 = x52.wrapping_add(1u32);
			}
			x53 = 0u32;
			loop {
				if !(x53 < 3u32) { break; }
				let t70: R<2>;
				let t71 = bits(&t54);
				if t71.count_ones() <= 2 {
					let mut t72 = [0u32; 32];
					let mut t73 = t71;
					while t73 != 0 {
						let j = t73.trailing_zeros() as usize;
						t73 &= t73 - 1;
						let t74 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x38, x48.wrapping_add(j as u32), x53);
						let t75: u64 = t74 as u64;
						t72[j] = t75 as u32;
						t72[16 + j] = (t75 >> 32) as u32;
					}
					t70 = core::mem::transmute::<[u32; 32], R<2>>(t72);
				} else {
					let t76 = splat64(x38 as usize as u64);
					let t77 = splat(x53);
					t70 = ida10d64194e4ab8c(l, lid0, t54, t76, t42, t77);
				}
				let t78 = bits(&t54);
				if t78.count_ones() <= 2 {
					let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x51);
					let t80 = core::mem::transmute::<R<2>, [u32; 32]>(t70);
					let mut t81 = t78;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x40, t79[j], 4u32.wrapping_add(x53), ((t80[16 + j] as u64) << 32 | t80[j] as u64) as i64);
					}
				} else {
					let t82 = splat64(x40 as usize as u64);
					let t83 = splat(4u32.wrapping_add(x53));
					ieada0311f9031904(l, lid0, t54, t82, x51, t83, t70);
				}
				let t84 = x53;
				x53 = x53.wrapping_add(1u32);
			}
			let t85 = splat64(x40 as usize as u64);
			let t86 = splat(1i32 as u32);
			id2571815c1bf4e84(l, lid0, t54, t85, x51, t86);
		}
		if (((x48) as u64 + 15) <= u32::MAX as u64 && ((x48) as u64) >= ((x41) as u64)) {
		} else if ((x48) as u64 + 15) < ((x41) as u64) {
			let t87: R<1> = R([vcneq_u32(x49[0], t16[0])]);
			let t88 = splat(if x45 != 4294967295u32 { u32::MAX } else { 0 });
			let t89: R<1> = R([vandq_u32(t87[0], t88[0])]);
			let mut t90 = Z1;
			let t91: R<1> = R([vmvnq_u32(t89[0])]);
			{
				let t92 = splat(1u32);
				t90 = R([vbslq_u32(t89[0], t92[0], t90[0])]);
			}
			{
				t90 = R([vbslq_u32(t91[0], t16[0], t90[0])]);
			}
			let t93: R<1> = R([vmlaq_u32(vdupq_n_u32(x48.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t94 = words1(t93);
			stjf_u32(t90, |j| (x39 as *mut u8).add(t94[j] as usize * 1));
		} else {
			let t95 = splat(x41);
			let t96: R<1> = R([vcltq_u32(t42[0], t95[0])]);
			let t97: R<1> = R([vandq_u32(live[0], t96[0])]);
			{
				let t98: R<1> = R([vcneq_u32(x49[0], t16[0])]);
				let t99 = splat(if x45 != 4294967295u32 { u32::MAX } else { 0 });
				let t100: R<1> = R([vandq_u32(t98[0], t99[0])]);
				let mut t101 = Z1;
				let t102: R<1> = R([vandq_u32(t97[0], t100[0])]);
				let t103: R<1> = R([vbicq_u32(t97[0], t100[0])]);
				{
					let t104 = splat(1u32);
					t101 = R([vbslq_u32(t102[0], t104[0], t101[0])]);
				}
				{
					t101 = R([vbslq_u32(t103[0], t16[0], t101[0])]);
				}
				let t105: R<1> = R([vmlaq_u32(vdupq_n_u32(x48.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t106 = words1(t105);
				stj_u32(t97, t101, |j| (x39 as *mut u8).add(t106[j] as usize * 1));
			}
		}
		x46 = R([vaddq_u32(x46[0], x50_4[0])]);
		x47 = x47.wrapping_add(x31);
	}
}

/// `wv_terms_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa542842cbbedec1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x1.wrapping_add(352usize) as *const u32).read_unaligned()) == (1u32)) {
		t0 = (x0.wrapping_add(536usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `fx_capped`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa91abd5026983eb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 4u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	res = t0;
	return res;
}

/// `wv_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaa4440d23282648(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = R([vandq_u32(x5[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	x7 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x8 = R([vandq_u32(t2[0], t0[0])]);
	let t3: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], x2[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t5 = splat(6u32);
		let t6: R<1> = R([vceqq_u32(x7[0], t5[0])]);
		let t7: R<1> = R([vceqq_u32(x6[0], t0[0])]);
		let t8: R<1> = R([vorrq_u32(t6[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			let t12 = Z1;
			t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
		}
		if any(&t11) {
			let t13 = splat(4u32);
			let t14: R<1> = R([vaddq_u32(t13[0], x6[0])]);
			let t15: R<1>;
			let t16 = bits(&t11);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t19 = [0u32; 16];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x3, t17[j], t18[j]);
					t19[j] = t21;
				}
				t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
			} else {
				let t22 = splat64(x3 as usize as u64);
				t15 = i5eb6b67aede8ef98(l, lid0, t11, t22, x4, t14);
			}
			let t23 = ix_on(t11, t15);
			let t24 = ld_u32(x3 as *const u8, t23, 1);
			t9 = R([vbslq_u32(t11[0], t24[0], t9[0])]);
		}
		x9 = t9;
		let t25: R<2>;
		let t26 = bits(&live);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t32 = [0u32; 32];
			let mut t33 = t26;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i149883c9def63ffe(l, lid0, splat(u32::MAX), x0, ((t27[16 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, ((t28[16 + j] as u64) << 32 | t28[j] as u64) as i64, t29[j], t30[j], t31[j]);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[16 + j] = vgetq_lane_u32::<0>(t34[1]);
			}
			t25 = core::mem::transmute::<[u32; 32], R<2>>(t32);
		} else {
			t25 = i8a103a7365b5d980(l, lid0, live, x0, x1, x2, x7, x9, x8);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `kept_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab001e5a4ec87cbf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = i98612c1abeff0a00(l, lid0, live, x0, t0, x2, x4);
	x12 = Z1;
	x13 = ic4212d2e419de5ad(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x13[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		let t6 = i1bbd359dffdee173(l, lid0, t2, x0, x1, x13);
		let t7: R<1> = R([vmvnq_u32(t6[0])]);
		let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
		if any(&t8) {
			t5 = R([vorrq_u32(t5[0], t8[0])]);
		}
		let t9: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t9) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t10: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t11 = splat(x14);
					let t12 = iaf3a50785aea83a3(l, lid0, t9, x0, t0, x13, t11);
					let t13 = bits(&t9);
					if t13.count_ones() <= 2 {
						let t14 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
						let t15 = core::mem::transmute::<R<2>, [u32; 32]>(t12);
						let mut t16 = t13;
						while t16 != 0 {
							let j = t16.trailing_zeros() as usize;
							t16 &= t16 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t14[j], x14, ((t15[16 + j] as u64) << 32 | t15[j] as u64) as i64);
						}
					} else {
						let t17 = splat64(x6 as usize as u64);
						let t18 = splat(x14);
						ib268247b768f5e80(l, lid0, t9, t17, t10, t18, t12);
					}
					let t19 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t20: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t21 = splat64(x6 as usize as u64);
				i9d28e33bbbfe1100(l, lid0, t9, t21, t20, x5);
			}
			let t22 = splat(x10);
			let t23: R<1> = R([vceqq_u32(x5[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t23[0])]);
			let t25: R<1> = R([vandq_u32(t9[0], t24[0])]);
			{
				let t26: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t27 = bits(&t25);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
					let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t28[j], ((t29[16 + j] as u64) << 32 | t29[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t25, x8, t26, x4);
				}
			}
			let t31 = x12;
			x12 = R([vsubq_u32(x12[0], t9[0])]);
		}
		let t32: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t33 = ic4212d2e419de5ad(l, lid0, t32, t1.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t32[0], t33[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `wv_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab1a5f6a815e1d60(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = ib2368cf0b08a1b61(l, lid0, live, t5, t4, t6);
	let t7 = idffe0e454e53168f(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8: R<1> = R([vceqq_u32(t7[0], x9[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = i6b371e870e33c626(l, lid0, t9, t17, x13);
		}
		let t18: R<1>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = i6b371e870e33c626(l, lid0, t9, t24, x8);
		}
		let t25: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		t10 = R([vbslq_u32(t9[0], t25[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<1>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = i6b371e870e33c626(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35: R<1> = R([vcltq_u32(t34[0], t27[0])]);
		let t36: R<1> = R([vandq_u32(t35[0], x14[0])]);
		t26 = R([vandq_u32(t26[0], t36[0])]);
		if !any(&t26) { break; }
		let t37 = i5ea6cebc646d4a18(l, lid0, t26, x0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i5ea6cebc646d4a18(l, lid0, t26, x0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = R([vbslq_u32(t26[0], t39[0], x14[0])]);
		let t40: R<1> = R([vandq_u32(t26[0], live[0])]);
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `kept_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab21c42485a7c386(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = i98612c1abeff0a00(l, lid0, live, x0, t0, x2, x4);
	x12 = Z1;
	x13 = ic4212d2e419de5ad(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x13[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		let t6 = i1bbd359dffdee173(l, lid0, t2, x0, x1, x13);
		let t7: R<1> = R([vmvnq_u32(t6[0])]);
		let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
		if any(&t8) {
			t5 = R([vorrq_u32(t5[0], t8[0])]);
		}
		let t9: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t9) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t10: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t11 = splat(x14);
					let t12 = iaf3a50785aea83a3(l, lid0, t9, x0, t0, x13, t11);
					let t13 = bits(&t9);
					if t13.count_ones() <= 2 {
						let t14 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
						let t15 = core::mem::transmute::<R<2>, [u32; 32]>(t12);
						let mut t16 = t13;
						while t16 != 0 {
							let j = t16.trailing_zeros() as usize;
							t16 &= t16 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t14[j], x14, ((t15[16 + j] as u64) << 32 | t15[j] as u64) as i64);
						}
					} else {
						let t17 = splat64(x6 as usize as u64);
						let t18 = splat(x14);
						ib268247b768f5e80(l, lid0, t9, t17, t10, t18, t12);
					}
					let t19 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t20: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t21 = splat64(x6 as usize as u64);
				i9d28e33bbbfe1100(l, lid0, t9, t21, t20, x5);
			}
			let t22 = splat(x10);
			let t23: R<1> = R([vceqq_u32(x5[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t23[0])]);
			let t25: R<1> = R([vandq_u32(t24[0], t9[0])]);
			if any(&t25) {
				let t26: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t27 = bits(&t9);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
					let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t28[j], ((t29[16 + j] as u64) << 32 | t29[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t9, x8, t26, x4);
				}
			}
			let t31 = x12;
			x12 = R([vsubq_u32(x12[0], t9[0])]);
		}
		let t32: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t33 = ic4212d2e419de5ad(l, lid0, t32, t1.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t32[0], t33[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `st_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab2b78b9b400bc01(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `chains_place_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab34b4ab0a29e1f8(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let [mut x35, mut x36, mut x37, mut x40] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i83ecb9c5bea80814(l, lid0, live, t0.as_ptr(), arg2);
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t13 = ix_on(live, x35);
		x36 = ld_u32(x34 as *const u8, t13, 1);
		let t14 = splat(4u32);
		let t15: R<1> = R([vaddq_u32(x35[0], t14[0])]);
		let t16 = ix_on(live, t15);
		x37 = ld_u32(x34 as *const u8, t16, 1);
		x38 = (x34.wrapping_add(488usize) as *const u32).read_unaligned();
		x39 = 0u32;
		let mut t17 = live;
		loop {
			let t18 = splat(x39);
			let t19: R<1> = R([vcltq_u32(t18[0], x37[0])]);
			t17 = R([vandq_u32(t17[0], t19[0])]);
			if !any(&t17) { break; }
			let t20 = splat(x39);
			let t21: R<1> = R([vaddq_u32(x36[0], t20[0])]);
			let t22: R<1> = R([vmulq_u32(t14[0], t21[0])]);
			let t23 = splat(x38);
			let t24: R<1> = R([vaddq_u32(t23[0], t22[0])]);
			let t25 = ix_on(t17, t24);
			let t26 = ld_u32(x34 as *const u8, t25, 1);
			x40 = i0d0bd31cf51ae47c(l, lid0, t17, t12.as_ptr(), x34, x32, x39, t26);
			let t27 = Z1;
			let t28: R<1> = R([vcneq_u32(x40[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(t17[0], t28[0])]);
			if any(&t29) {
				let t30 = splat(12u32);
				let t31: R<1> = R([vaddq_u32(x35[0], t30[0])]);
				let t32 = words1(t31);
				stj_u32(t29, x40, |j| (x34 as *mut u8).add(t32[j] as usize * 1));
				live = R([vbicq_u32(live[0], t29[0])]);
			}
			let t33: R<1> = R([vandq_u32(t17[0], live[0])]);
			let t34 = x39;
			x39 = x39.wrapping_add(1u32);
			t17 = R([vandq_u32(t17[0], live[0])]);
		}
	}
}

/// `delta_runs_shape_like`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab393d33c61eec29(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `runs_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5652673da976d8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i8d28ee327ec75d1e(l, lid0, live, x0, x1);
	::rerail_ukl_lanes::lib_ukl::ukl_share_fence(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)));
	x4 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<1> = R([x3[0]]);
	x6 = R([vandq_u32(t2[0], x5[0])]);
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		x8 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t3)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t10)))));
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x8[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t3[0], t12[0])]);
		if any(&t13) {
			let t14: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t15: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t16 = cat_w(t14, t15);
			let t17 = x4 + t16;
			let t18 = splat(1u32);
			let t19: R<1> = R([vaddq_u32(x1[0], t18[0])]);
			let t20 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t13)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t17)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t19)))));
			x8 = R([vbslq_u32(t13[0], t20[0], x8[0])]);
			let t21: R<1> = R([vceqq_u32(x8[0], t11[0])]);
			let t22: R<1> = R([vandq_u32(t13[0], t21[0])]);
			if any(&t22) {
				let t23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t22[0], t23[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t22[0])]);
			}
			let t24: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t13[0], live[0]), t4[0]), t6[0])]);
			if any(&t24) {
				let t25 = splat(4294967295u32);
				let t26: R<1> = R([vceqq_u32(x8[0], t25[0])]);
				let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
				if any(&t27) {
					t6 = R([vorrq_u32(t6[0], t27[0])]);
				}
			}
		}
		let t28: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t28) {
			::rerail_ukl_lanes::lib_ukl::ukl_share_fence(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t28)));
			let t29 = splat(1u32);
			let t30: R<1> = R([vsubq_u32(x8[0], t29[0])]);
			let t31: R<1>;
			let t32 = bits(&t28);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t34 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
				let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t36 = [0u32; 16];
				let mut t37 = t32;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j]);
					t36[j] = if t38 { u32::MAX } else { 0 };
				}
				t31 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				t31 = i7fa74f03bba4ffd6(l, lid0, t28, x0, t30, x1);
			}
			let t39: R<1> = R([vandq_u32(t28[0], t31[0])]);
			if any(&t39) {
				t4 = R([vorrq_u32(t4[0], t39[0])]);
			}
			let t40: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t28[0], live[0]), t4[0]), t6[0])]);
			if any(&t40) {
				let t41: R<1> = R([vaddq_u32(x6[0], t29[0])]);
				let t42: R<1> = R([vandq_u32(t41[0], x5[0])]);
				x6 = R([vbslq_u32(t40[0], t42[0], x6[0])]);
			}
		}
		let t43: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t44 = x0 + splat64(608u64);
	let t45 = lda_u64(t44, live);
	let t46 = splat(4u32);
	let t47: R<1> = R([vmulq_u32(t46[0], x1[0])]);
	let t48: R<1> = R([t47[0]]);
	let t49 = t45 + cat_w(t48, Z1);
	let t50 = x0 + t49;
	sta_u32(t50, live, x6);
	let t51: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t51) {
		x9 = 0u32;
		let t52: R<1>;
		let t53 = bits(&t51);
		if t53.count_ones() <= 2 {
			let t54 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t55 = [0u32; 16];
			let mut t56 = t53;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t54[16 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8);
				t55[j] = t57;
			}
			t52 = core::mem::transmute::<[u32; 16], R<1>>(t55);
		} else {
			t52 = i6cd760f636978dbc(l, lid0, t51, x0);
		}
		x10 = t52;
		loop {
			let t58 = splat(x9);
			let t59: R<1> = R([vcltq_u32(t58[0], x10[0])]);
			let t60: R<1> = R([vandq_u32(t59[0], t51[0])]);
			if !any(&t60) { break; }
			let mut t61 = Z1;
			let t62 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t62, t51);
			let t63 = eq64(x11, splat64(0u64));
			let t64: R<1> = R([vandq_u32(t63[0], t51[0])]);
			if any(&t64) {
				t61 = R([vorrq_u32(t61[0], t51[0])]);
			}
			let t65: R<1> = R([vbicq_u32(vandq_u32(t51[0], live[0]), t61[0])]);
			if any(&t65) {
				let t66 = x0 + x11;
				let t67: R<2>;
				let t68 = bits(&t65);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t71 = [0u32; 32];
					let mut t72 = t68;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t69[16 + j] as u64) << 32 | t69[j] as u64) as usize as *const u8, t70[j], x9);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[16 + j] = (t74 >> 32) as u32;
					}
					t67 = core::mem::transmute::<[u32; 32], R<2>>(t71);
				} else {
					let t75 = splat(x9);
					t67 = ida10d64194e4ab8c(l, lid0, t65, x0, x1, t75);
				}
				let t76: R<1>;
				let t77 = bits(&t65);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t67);
					let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t80 = [0u32; 16];
					let mut t81 = t77;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as i64, t79[j]);
						t80[j] = t82;
					}
					t76 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					t76 = i3e5aa0d5c66006d2(l, lid0, t65, t67, x5);
				}
				let t83: R<1> = R([vshlq_n_u32::<2>(t76[0])]);
				let t84: R<1> = R([vshrq_n_u32::<30>(t76[0])]);
				let t85 = cat_w(t83, t84);
				let t86 = t66 + t85;
				let t87 = splat(1u32);
				let t88: R<1> = R([vaddq_u32(x1[0], t87[0])]);
				x12 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_exchange(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t65)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t86)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t88)))));
				let t89: R<2>;
				let t90 = bits(&t65);
				if t90.count_ones() <= 2 {
					let t91 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
					let t92 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t93 = [0u32; 32];
					let mut t94 = t90;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t91[16 + j] as u64) << 32 | t91[j] as u64, t92[j]);
						let t96: u64 = t95;
						t93[j] = t96 as u32;
						t93[16 + j] = (t96 >> 32) as u32;
					}
					t89 = core::mem::transmute::<[u32; 32], R<2>>(t93);
				} else {
					t89 = ib078bf246a262a09(l, lid0, t65, x11, x5);
				}
				let t97: R<1> = R([vmulq_u32(t46[0], x1[0])]);
				let t98: R<1> = R([t97[0]]);
				let t99 = t89 + cat_w(t98, Z1);
				let t100 = x0 + t99;
				sta_u32(t100, t65, x12);
			}
			let t101 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t102 = splat(0i32 as u32);
	let t103: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t102[0]))]);
	let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
	{
		x13 = 0u32;
		let t105: R<1>;
		let t106 = bits(&t104);
		if t106.count_ones() <= 2 {
			let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t108 = [0u32; 16];
			let mut t109 = t106;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8);
				t108[j] = t110;
			}
			t105 = core::mem::transmute::<[u32; 16], R<1>>(t108);
		} else {
			t105 = i6cd760f636978dbc(l, lid0, t104, x0);
		}
		x14 = t105;
		loop {
			let t111 = splat(x13);
			let t112: R<1> = R([vcltq_u32(t111[0], x14[0])]);
			let t113: R<1> = R([vandq_u32(t112[0], t104[0])]);
			if !any(&t113) { break; }
			let t114: R<2>;
			let t115 = bits(&t104);
			if t115.count_ones() <= 2 {
				let t116 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t118 = [0u32; 32];
				let mut t119 = t115;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t116[16 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t117[j], x13);
					let t121: u64 = t120 as u64;
					t118[j] = t121 as u32;
					t118[16 + j] = (t121 >> 32) as u32;
				}
				t114 = core::mem::transmute::<[u32; 32], R<2>>(t118);
			} else {
				let t122 = splat(x13);
				t114 = ida10d64194e4ab8c(l, lid0, t104, x0, x1, t122);
			}
			x15 = t114;
			let t123 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t124 = lda_u8(t123, t104);
			let t125 = splat(1u32);
			x16 = R([vceqq_u32(t124[0], t125[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t126 = Z1;
			let t127: R<1> = R([vandq_u32(t104[0], x16[0])]);
			let t128: R<1> = R([vbicq_u32(t104[0], x16[0])]);
			{
				let t129: R<1> = R([x17[0]]);
				t126 = R([vbslq_u32(t127[0], t129[0], t126[0])]);
			}
			{
				let t130: R<1> = R([x15[0]]);
				let t131 = splat(2147483648u32);
				let t132: R<1> = R([veorq_u32(t130[0], t131[0])]);
				t126 = R([vbslq_u32(t128[0], t132[0], t126[0])]);
			}
			x18 = t126;
			let mut t133 = Z1;
			let t134: R<1> = R([vandq_u32(t104[0], x16[0])]);
			let t135: R<1> = R([vbicq_u32(t104[0], x16[0])]);
			{
				let t136 = shr64(x17, 32u64 as u32);
				let t137: R<1> = R([t136[0]]);
				t133 = R([vbslq_u32(t134[0], t137[0], t133[0])]);
			}
			{
				let t138 = Z1;
				t133 = R([vbslq_u32(t135[0], t138[0], t133[0])]);
			}
			x19 = t133;
			let t139 = x0 + splat64(776u64);
			x20 = t139 + splat64(16u32.wrapping_mul(x13) as u64);
			let t140 = addrs_w(x20, t104);
			let t141 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t104)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x20)))));
			let t142: R<1> = R([vcltq_u32(x18[0], t141[0])]);
			let t143: R<1> = R([vandq_u32(t104[0], t142[0])]);
			{
				let t144 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_min(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t143)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x20)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x18)))));
			}
			let t145 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t146: [usize; 16] = core::array::from_fn(|j| t140[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t147 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t104)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t145)))));
			let t148: R<1> = R([vcgtq_u32(x18[0], t147[0])]);
			let t149: R<1> = R([vandq_u32(t104[0], t148[0])]);
			{
				let t150 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t151: [usize; 16] = core::array::from_fn(|j| t140[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t152 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t149)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t150)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x18)))));
			}
			let t153 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t154: [usize; 16] = core::array::from_fn(|j| t140[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t155 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t104)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t153)))));
			let t156: R<1> = R([vcltq_u32(x19[0], t155[0])]);
			let t157: R<1> = R([vandq_u32(t104[0], t156[0])]);
			{
				let t158 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t159: [usize; 16] = core::array::from_fn(|j| t140[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t160 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_min(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t157)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t158)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x19)))));
			}
			let t161 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t162: [usize; 16] = core::array::from_fn(|j| t140[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t163 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t104)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t161)))));
			let t164: R<1> = R([vcgtq_u32(x19[0], t163[0])]);
			let t165: R<1> = R([vandq_u32(t104[0], t164[0])]);
			{
				let t166 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t167: [usize; 16] = core::array::from_fn(|j| t140[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t168 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t165)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t166)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x19)))));
			}
			let t169 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t170 = if3dd915c981a8c52(l, lid0, live, x0);
	let t171: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t172: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t173 = cat_w(t171, t172);
	let t174 = t170 + t173;
	x21 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t174)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x2)))));
	let t175: R<1> = R([vceqq_u32(x21[0], t102[0])]);
	let t176: R<1> = R([vcneq_u32(x2[0], t102[0])]);
	let t177: R<1> = R([vandq_u32(t175[0], t176[0])]);
	let mut t178 = Z1;
	let t179: R<1> = R([vandq_u32(live[0], t177[0])]);
	let t180: R<1> = R([vbicq_u32(live[0], t177[0])]);
	{
		let t181 = splat(1i32 as u32);
		t178 = R([vbslq_u32(t179[0], t181[0], t178[0])]);
	}
	{
		t178 = R([vbslq_u32(t180[0], t102[0], t178[0])]);
	}
	let t182: R<1> = R([vcneq_u32(x21[0], t102[0])]);
	let t183: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t184: R<1> = R([vceqq_u32(t183[0], t102[0])]);
	let t185: R<1> = R([vandq_u32(t182[0], t184[0])]);
	let mut t186 = Z1;
	let t187: R<1> = R([vandq_u32(live[0], t185[0])]);
	let t188: R<1> = R([vbicq_u32(live[0], t185[0])]);
	{
		let t189 = splat(1i32 as u32);
		t186 = R([vbslq_u32(t187[0], t189[0], t186[0])]);
	}
	{
		t186 = R([vbslq_u32(t188[0], t102[0], t186[0])]);
	}
	x22 = R([vsubq_u32(t178[0], t186[0])]);
	let t190: R<1> = R([vcneq_u32(x22[0], t102[0])]);
	let t191: R<1> = R([vandq_u32(live[0], t190[0])]);
	{
		let t192 = x0 + splat64(644u64);
		let t193 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t191)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t192)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x22)))));
	}
	let t194 = sx64(x2);
	x23 = x3 * t194;
	let t195 = x0 + splat64(636u64);
	let t196: R<1> = R([x23[0]]);
	x24 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t195)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t196)))));
	let t197: R<1> = R([x23[0]]);
	let t198: R<1> = R([vaddq_u32(x24[0], t197[0])]);
	let t199: R<1> = R([vcltq_u32(t198[0], x24[0])]);
	let mut t200 = Z1;
	let t201: R<1> = R([vandq_u32(live[0], t199[0])]);
	let t202: R<1> = R([vbicq_u32(live[0], t199[0])]);
	{
		let t203 = splat(1u32);
		t200 = R([vbslq_u32(t201[0], t203[0], t200[0])]);
	}
	{
		let t204 = Z1;
		t200 = R([vbslq_u32(t202[0], t204[0], t200[0])]);
	}
	x25 = t200;
	let t205 = x0 + splat64(640u64);
	let t206 = shr64(x23, 32u64 as u32);
	let t207: R<1> = R([t206[0]]);
	let t208: R<1> = R([vaddq_u32(t207[0], x25[0])]);
	let t209 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t205)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t208)))));
}

/// `sk_decode_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabc73413a0e093b6(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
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
					ib430426d20beebc5(l, lid0, splat(u32::MAX), x0, x20, t27);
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

/// `order_open_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabf12a52d071dd72(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x33 = [0u8; 144];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i804d1348a968a2bf(l, lid0, live, t0.as_ptr(), arg1, arg2);
		if any(&live) { core::ptr::copy(t12.as_ptr(), (x33.as_mut_ptr() as *const u8) as *mut u8, 144); }
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i09bfa32b7b3a4511(l, lid0, live, x34);
		let t14: u64 = ((x33.as_mut_ptr() as *const u8).wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x33.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned())).wrapping_add(t13) as u64;
		let t15 = i9aee94724eddf553(l, lid0, live, arg5, 1u32, t14);
		if !(t15) {
			return;
		}
		i82f4f665ae52fb72(l, lid0, live, x34);
		let t16 = i804d1348a968a2bf(l, lid0, live, t0.as_ptr(), arg1, arg2);
		if any(&live) { core::ptr::copy(t16.as_ptr(), (x33.as_mut_ptr() as *const u8) as *mut u8, 144); }
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(104usize) as *const u32).read_unaligned());
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		x35 = 0u32;
		loop {
			if !(x35 < 4u32) { break; }
			(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x35) as u64) as usize) as *mut u16).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x35 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t17 = x35;
			x35 = x35.wrapping_add(1u32);
		}
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned());
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
		i15b47feaab53df79(l, lid0, live, x34, ((x33.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned());
	}
}

/// `fx_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac484e3e92c7f526(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = splat(4u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `ch_loc_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacc2235152d60125(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(16u32 as u32) & 255u32;
	return res;
}

/// `rel_own`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacd2cfeffb139967(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	res = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rows_get(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t1)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x2)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x3)))));
	return res;
}

/// `docs_module`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad27f547e8f12d89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	res = ld_u64(x0 as *const u8, t7, 1);
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad3fe64665bb886a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t10: R<1> = R([vaddq_u32(t9[0], t5[0])]);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], t10[0])]);
		let t13 = splat(448u32);
		let t14: R<1> = R([vaddq_u32(t13[0], t12[0])]);
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<1>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t24: R<1> = R([vaddq_u32(t23[0], t2[0])]);
		let t25: R<1> = R([vmulq_u32(t11[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t13[0], t25[0])]);
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30: R<1> = R([vcltq_u32(t29[0], x6[0])]);
			t28 = R([vandq_u32(t28[0], t30[0])]);
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = idb3f071de5c96366(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = iota(x5i);
			let t34 = ix_on(t28, t33);
			let t35 = ld_u64(x5b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *const u8, t34, 128);
			let t36 = ne64(t32, t35);
			let t37: R<1> = R([vandq_u32(t28[0], t36[0])]);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t37[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t37[0])]);
			}
			let t39: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		let t41: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t41) {
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t41[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t41[0])]);
		}
	}
	if any(&live) {
		let t43: R<2>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t46 = [0u32; 32];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), x0, x2, t45[j]);
				let t49: u64 = t48 as usize as u64;
				t46[j] = t49 as u32;
				t46[16 + j] = (t49 >> 32) as u32;
			}
			t43 = core::mem::transmute::<[u32; 32], R<2>>(t46);
		} else {
			t43 = i61dbbb1bb7f3ea5f(l, lid0, live, x0, x2, x3);
		}
		x12 = t43;
		let t50 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t51 = live;
		loop {
			let t52 = splat(x13);
			let t53: R<1> = R([vcltq_u32(t52[0], x6[0])]);
			t51 = R([vandq_u32(t51[0], t53[0])]);
			if !any(&t51) { break; }
			let t54: R<2>;
			let t55 = bits(&t51);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t58 = [0u32; 32];
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t56[16 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], x13);
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[16 + j] = (t61 >> 32) as u32;
				}
				t54 = core::mem::transmute::<[u32; 32], R<2>>(t58);
			} else {
				let t62 = splat(x13);
				t54 = ida10d64194e4ab8c(l, lid0, t51, x12, x7, t62);
			}
			let t63 = iota(x5i);
			let t64 = ix_on(t51, t63);
			let t65 = ld_u64(x5b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t64, 128);
			let t66 = ne64(t54, t65);
			let t67: R<1> = R([vandq_u32(t51[0], t66[0])]);
			{
				let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t67[0], t68[0], res[0])]);
				live = R([vbicq_u32(live[0], t67[0])]);
			}
			let t69: R<1> = R([vandq_u32(t51[0], live[0])]);
			let t70 = x13;
			x13 = x13.wrapping_add(1u32);
			t51 = R([vandq_u32(t51[0], live[0])]);
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `st_adds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5df55d7c5124bd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_view_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5eb08a509cbcdc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 7u32) { break; }
		let t1 = i33c18fc931fb820f(l, lid0, live, x0, x3);
		let mut t2: bool = t1 != 0i64;
		if t2 {
			let t3 = i33c18fc931fb820f(l, lid0, live, x0, x3);
			t2 = t3 == x1;
		}
		let mut t4: bool = t2;
		if t4 {
			let t5 = ic77ae4622f2e0427(l, lid0, live, x3);
			t4 = t5 == x2;
		}
		if t4 {
			res = x3;
			return res;
		}
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `delta_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae1500f9b5df5562(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t6 = [0u32; 32];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[16 + j] = (t9 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 32], R<2>>(t6);
		} else {
			t3 = iede743ebd9b24640(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t10 = addrs_w(x4, t0);
		let t11: R<1>;
		let t12 = bits(&t0);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t17: R<1> = R([vmvnq_u32(t11[0])]);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		if any(&t18) {
			let t19: R<1>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i5d1a84841b8001f0(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				t19 = i4bc8ee0a7dc30743(l, lid0, t18, x4);
			}
			let t25: R<1> = R([vaddq_u32(x2[0], t19[0])]);
			res = R([vbslq_u32(t18[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t26) {
			let t27: R<1>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t30 = [0u32; 16];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				t27 = ifffd04008e69d207(l, lid0, t26, x4);
			}
			let t33: R<1> = R([vaddq_u32(x2[0], t27[0])]);
			x2 = R([vbslq_u32(t26[0], t33[0], x2[0])]);
			let t34: R<1>;
			let t35 = bits(&t26);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t37 = [0u32; 16];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				t34 = i096028717b329210(l, lid0, t26, x4);
			}
			x3 = t34;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rel_own_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae1f517d99912b43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(40u32).wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae288bec66756869(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
		x3 = R([vbslq_u32(t7[0], t9[0], x3[0])]);
		x4 = R([vbslq_u32(t7[0], x3[0], x4[0])]);
		let mut t10 = t7;
		loop {
			let t11: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t12 = ix_on(t10, x4);
			let t13 = ld_u8(a1 as *const u8, t12, 1);
			let t14 = splat(125i32 as u32);
			let t15: R<1> = R([vcneq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t11[0], t15[0])]);
			t10 = R([vandq_u32(t10[0], t16[0])]);
			if !any(&t10) { break; }
			let t17 = bits(&t10);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < a0;
						if t20 {
							t20 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words1(x4);
					t22[j] = x4_j as u32;
					x4 = regs1(t22);
				}
				break;
			}
			let t23: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t24 = x4;
			x4 = R([vsubq_u32(x4[0], t23[0])]);
		}
		let t25: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vandq_u32(t7[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(t7[0], t25[0])]);
		{
			let t29: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t26 = R([vbslq_u32(t27[0], t29[0], t26[0])]);
		}
		{
			t26 = R([vbslq_u32(t28[0], x4[0], t26[0])]);
		}
		x5 = R([vbslq_u32(t7[0], t26[0], x5[0])]);
	}
	let t30: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t30) {
		x3 = R([vbslq_u32(t30[0], x2[0], x3[0])]);
		let t31: R<1>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t34 = [0u32; 16];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = id2a7b4256d30e8f4(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = i40dcc31e22e74493(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = R([vbslq_u32(t30[0], t31[0], x5[0])]);
		x4 = R([vbslq_u32(t30[0], t31[0], x4[0])]);
		let t38 = splat(4294967295u32);
		let t39: R<1> = R([vceqq_u32(x4[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
		{
			res = R([vbslq_u32(t40[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t40[0])]);
		}
	}
	if any(&live) {
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 16], R<1>>(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i44b6451f94dd9343(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t49 = splat(4294967295u32);
		let t50: R<1> = R([vceqq_u32(x6[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			res = R([vbslq_u32(t51[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t51[0])]);
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53: R<1> = R([vcgeq_u32(x6[0], t52[0])]);
			let t54 = splat(56320u32);
			let t55: R<1> = R([vcltq_u32(x6[0], t54[0])]);
			let t56: R<1> = R([vandq_u32(t53[0], t55[0])]);
			let t57 = splat(1u32);
			let t58: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t59: R<1> = R([vcltq_u32(t58[0], t0[0])]);
			let t60: R<1> = R([vandq_u32(t56[0], t59[0])]);
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64: R<1> = R([vceqq_u32(t62[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(t60[0], t64[0])]);
			let t66: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
			let t71: R<1> = R([vandq_u32(t65[0], t70[0])]);
			let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
			if any(&t72) {
				let t73 = splat(2u32);
				let t74: R<1> = R([vaddq_u32(x5[0], t73[0])]);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(t74);
					let mut t78 = [0u32; 16];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = id2a7b4256d30e8f4(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = i40dcc31e22e74493(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82: R<1> = R([vceqq_u32(x7[0], t49[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t72[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t72[0], t82[0])]);
				{
					t83 = R([vbslq_u32(t84[0], t49[0], t83[0])]);
				}
				if any(&t85) {
					let t86: R<1> = R([vaddq_u32(x5[0], t73[0])]);
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(t86);
						let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t91 = [0u32; 16];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i44b6451f94dd9343(l, lid0, t85, t94, t86, x7);
					}
					t83 = R([vbslq_u32(t85[0], t87[0], t83[0])]);
				}
				x8 = t83;
				let t95: R<1> = R([vcgeq_u32(x8[0], t54[0])]);
				let t96 = splat(57344u32);
				let t97: R<1> = R([vcltq_u32(x8[0], t96[0])]);
				let t98: R<1> = R([vandq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t72[0], t98[0])]);
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t100: R<1> = R([vsubq_u32(x6[0], t52[0])]);
					let t101: R<1> = R([vshlq_u32(t100[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t102 = splat(65536u32);
					let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
					let t104: R<1> = R([vsubq_u32(x8[0], t54[0])]);
					let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
					res = R([vbslq_u32(t99[0], t105[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
			}
			if any(&live) {
				let t106: R<1>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t109 = [0u32; 16];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 16], R<1>>(t109);
				} else {
					t106 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(live[0], t106[0])]);
				let t114: R<1> = R([vbicq_u32(live[0], t106[0])]);
				{
					t112 = R([vbslq_u32(t113[0], x6[0], t112[0])]);
				}
				{
					t112 = R([vbslq_u32(t114[0], t49[0], t112[0])]);
				}
				res = R([vbslq_u32(live[0], t112[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_below`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab1fccd90e13eae9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t9 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), t8);
				t6[j] = if t9 { u32::MAX } else { 0 };
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = i08dcee911c38a728(l, lid0, t2, x0b.wrapping_add(40u64 as usize), x0i);
		}
		t3 = R([vbslq_u32(t2[0], t4[0], t3[0])]);
	}
	let t10: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t10) {
		let t11 = iota(x0i);
		let t12 = ix_on(t10, t11);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 112);
		let t14: R<1>;
		let t15 = bits(&t10);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t18 = [0u32; 16];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], 1u32);
				t18[j] = t20;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			t14 = i5fc9e3d704c246fd(l, lid0, t10, t13, x2, 1u32);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(t14[0], t21[0])]);
		let t23 = ix_on(t10, t11);
		let t24 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(40u64 as usize) as *const u8, t23, 112);
		let t25: R<1> = R([t24[0]]);
		let t26 = cat_w(t25, Z1) + splat64(1i64 as u64);
		let t27 = bits(&t10);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				ic9eeecf195fa2d54(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], ((t30[16 + j] as u64) << 32 | t30[j] as u64) as i64);
			}
		} else {
			i9b0579a3244d8e7c(l, lid0, t10, x1, t22, t26);
		}
	}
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

/// `wave_retract_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5889ed5bddec01(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `item_digest`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaba90d04af78173e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = ib63875a79549801d(l, lid0, t0, x0b, x0i, x1, t3);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(t4);
			let mut t9 = [0u32; 32];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t7[16 + j] as u64) << 32 | t7[j] as u64, (t8[16 + j] as u64) << 32 | t8[j] as u64);
				let t12: u64 = t11;
				t9[j] = t12 as u32;
				t9[16 + j] = (t12 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			let t13 = splat64(0u64);
			t5 = i9746db4fcee249a6(l, lid0, t0, t13, 0u32, x2, t4);
		}
		x2 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t5[r], x2[r])));
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t15 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t16 = splat64(0u64);
	let t17 = splat64(24301u64);
	res = i9746db4fcee249a6(l, lid0, live, t16, 0u32, x2, t17);
	return res;
}

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabe5fa23cb6817f6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70] = [Z1; 29];
	let [mut x22, mut x29, mut x40, mut x43, mut x53] = [Z2; 5];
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
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = i6c8e98bfafafbb28(l, lid0, live, x15);
		let t11 = Z1;
		x20 = t11;
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i556270d6317fc0ac(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t15 = i5e0933b11dac0683(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t16 = splat(4294967295u32);
			let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
			let mut t19: R<1> = t17;
			if any(&t18) {
				let t20: R<1>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 16];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = i024f2b6bfc85a9a8(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
				} else {
					t20 = i024f2b6bfc85a9a8(l, lid0, t18, x11, x14, x15, x23, x17);
				}
				t19 = R([vbslq_u32(t18[0], t20[0], t19[0])]);
			}
			let t25: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t26 = x20;
				x20 = R([vsubq_u32(x20[0], t25[0])]);
			}
			let t27 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t29 = i95883d5f5c3defea(l, lid0, live, t28);
		x24 = splat(t29);
		let t30: R<1> = R([vcgtq_u32(x20[0], t11[0])]);
		let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
		let mut t32: R<1> = t30;
		if any(&t31) {
			let t33: R<1> = R([vaddq_u32(x24[0], x20[0])]);
			let t34 = splat(32u32);
			let t35: R<1> = R([vmulq_u32(t34[0], t33[0])]);
			let t36 = splat(480u32);
			let t37: R<1> = R([vaddq_u32(t36[0], t35[0])]);
			let t38 = cat_w(lo(t37), Z1);
			let t39 = i33e515bd44c9eac0(l, lid0, t31, arg5, 14u32, t38);
			let t40: R<1> = R([vmvnq_u32(t39[0])]);
			t32 = R([vbslq_u32(t31[0], t40[0], t32[0])]);
		}
		let t41: R<1> = R([vandq_u32(live[0], t32[0])]);
		{
			live = R([vbicq_u32(live[0], t41[0])]);
		}
		if any(&live) {
			x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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
					let mut t43 = Z1;
					let t44 = i793a484afe7d18bd(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t44) {
						t43 = R([vorrq_u32(t43[0], live[0])]);
					}
					let t45: R<1> = R([vbicq_u32(vandq_u32(live[0], live[0]), t43[0])]);
					if any(&t45) {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = R([vbslq_u32(t45[0], t46[0], x27[0])]);
						let t47: R<2>;
						let t48 = bits(&t45);
						if t48.count_ones() <= 2 {
							let mut t49 = [0u32; 32];
							let mut t50 = t48;
							while t50 != 0 {
								let j = t50.trailing_zeros() as usize;
								t50 &= t50 - 1;
								let t51: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t52 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t51);
								let t53: u64 = t52 as usize as u64;
								t49[j] = t53 as u32;
								t49[16 + j] = (t53 >> 32) as u32;
							}
							t47 = core::mem::transmute::<[u32; 32], R<2>>(t49);
						} else {
							let t54: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t55 = i23fa898e87babca6(l, lid0, t45, arg0, t54);
							t47 = splat64(t55 as usize as u64);
						}
						x29 = t47;
						let t56 = addrs_w(x29, t45);
						let t57: R<1>;
						let t58 = bits(&t45);
						if t58.count_ones() <= 2 {
							let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
							let mut t60 = [0u32; 16];
							let mut t61 = t58;
							while t61 != 0 {
								let j = t61.trailing_zeros() as usize;
								t61 &= t61 - 1;
								let t62 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
								t60[j] = if t62 { u32::MAX } else { 0 };
							}
							t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
						} else {
							t57 = i4b7806d9e7fd4f05(l, lid0, t45, x29);
						}
						let t63: R<1> = R([vandq_u32(t45[0], t57[0])]);
						{
							let t64 = x29 + splat64(332u64);
							let t65: [usize; 16] = core::array::from_fn(|j| t56[j].wrapping_add(332u64 as u64 as usize));
							let t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
							let t67: R<1> = R([vaddq_u32(x26[0], t66[0])]);
							x26 = R([vbslq_u32(t63[0], t67[0], x26[0])]);
						}
					}
					let t68 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				x30 = 0u32;
				let mut t69 = live;
				loop {
					let t70: R<1>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 16];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x14);
							t72[j] = t74;
						}
						t70 = core::mem::transmute::<[u32; 16], R<1>>(t72);
					} else {
						let t75 = i0b93bd43c346be7b(l, lid0, t69, x14);
						t70 = splat(t75);
					}
					let t76 = splat(x30);
					let t77: R<1> = R([vcltq_u32(t76[0], t70[0])]);
					t69 = R([vandq_u32(t69[0], t77[0])]);
					if !any(&t69) { break; }
					let t78: R<1>;
					let t79 = bits(&t69);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 16];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t80[j] = t82;
						}
						t78 = core::mem::transmute::<[u32; 16], R<1>>(t80);
					} else {
						let t83 = i096e30986a79374c(l, lid0, t69, x14, x30, 4u32);
						t78 = splat(t83);
					}
					x31 = t78;
					let t84 = splat(4294967295u32);
					let t85: R<1> = R([vcneq_u32(x31[0], t84[0])]);
					let t86: R<1> = R([vshlq_u32(x31[0], vdupq_n_s32(-3))]);
					let t87 = splat(x18);
					let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
					let t89: R<1> = R([vandq_u32(t85[0], t88[0])]);
					let t90: R<1> = R([vandq_u32(t69[0], t89[0])]);
					let mut t91: R<1> = t89;
					if any(&t90) {
						let t92: R<1>;
						let t93 = bits(&t90);
						if t93.count_ones() <= 2 {
							let t94 = core::mem::transmute::<R<1>, [u32; 16]>(x31);
							let mut t95 = [0u32; 16];
							let mut t96 = t93;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t94[j]);
								t95[j] = if t97 { u32::MAX } else { 0 };
							}
							t92 = core::mem::transmute::<[u32; 16], R<1>>(t95);
						} else {
							let t98 = splat64(x14 as usize as u64);
							t92 = i34384edc517d1117(l, lid0, t90, t98, x31);
						}
						t91 = R([vbslq_u32(t90[0], t92[0], t91[0])]);
					}
					let t99: R<1> = R([vandq_u32(t69[0], t91[0])]);
					if any(&t99) {
						let t100: R<1>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 16];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t102[j] = t104;
							}
							t100 = core::mem::transmute::<[u32; 16], R<1>>(t102);
						} else {
							let t105 = i096e30986a79374c(l, lid0, t99, x14, x30, 2u32);
							t100 = splat(t105);
						}
						let t106: R<1>;
						let t107 = bits(&t99);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<1>, [u32; 16]>(t100);
							let mut t109 = [0u32; 16];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, t108[j]);
								t109[j] = t111;
							}
							t106 = core::mem::transmute::<[u32; 16], R<1>>(t109);
						} else {
							let t112 = splat64(arg0 as usize as u64);
							t106 = i36cda4196f0d0a2c(l, lid0, t99, t112, t100);
						}
						let t113: R<1> = R([vaddq_u32(x26[0], t106[0])]);
						x26 = R([vbslq_u32(t99[0], t113[0], x26[0])]);
					}
					let t114: R<1> = R([vandq_u32(t69[0], live[0])]);
					let t115 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t116: R<1> = R([vandq_u32(live[0], x27[0])]);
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
								let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
								let mut x26_j: u32 = t121[j];
								let t122 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut x32_j: u32 = t122[j];
								loop {
									if !(x32_j < 2u32.wrapping_mul(x26_j)) { break; }
									x32_j = x32_j.wrapping_mul(2u32);
								}
								let mut t123 = words1(x32);
								t123[j] = x32_j as u32;
								x32 = regs1(t123);
							}
							break;
						}
						let t124 = splat(2u32);
						let t125: R<1> = R([vmulq_u32(t124[0], x26[0])]);
						let t126: R<1> = R([vcltq_u32(x32[0], t125[0])]);
						t118 = R([vandq_u32(t118[0], t126[0])]);
						if !any(&t118) { break; }
						let t127: R<1> = R([vmulq_u32(x32[0], t124[0])]);
						x32 = R([vbslq_u32(t118[0], t127[0], x32[0])]);
					}
					x33 = t11;
					let t128: R<1>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
						let mut t131 = [0u32; 16];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = core::mem::transmute::<[u32; 16], R<1>>(t131);
					} else {
						t128 = i6014be497089977a(l, lid0, t116, x32);
					}
					let t134 = splat(4u32);
					let t135: R<1> = R([vaddq_u32(t128[0], t134[0])]);
					let t136 = splat(160u32);
					x34 = R([vaddq_u32(t135[0], t136[0])]);
					let t137: R<1>;
					let t138 = bits(&t116);
					if t138.count_ones() <= 2 {
						let mut t139 = [0u32; 16];
						let mut t140 = t138;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = iac64aaa9ba7b8741(l, lid0, splat(u32::MAX), x11);
							t139[j] = t141;
						}
						t137 = core::mem::transmute::<[u32; 16], R<1>>(t139);
					} else {
						let t142 = iac64aaa9ba7b8741(l, lid0, t116, x11);
						t137 = splat(t142);
					}
					x35 = t137;
					x36 = 0u32;
					let mut t143 = t116;
					loop {
						let t144 = splat(x36);
						let t145: R<1> = R([vcltq_u32(t144[0], x35[0])]);
						t143 = R([vandq_u32(t143[0], t145[0])]);
						if !any(&t143) { break; }
						let mut t146 = Z1;
						let t147: R<1>;
						let t148 = bits(&t143);
						if t148.count_ones() <= 2 {
							let mut t149 = [0u32; 16];
							let mut t150 = t148;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = i15fcd1a59d87bbe6(l, lid0, splat(u32::MAX), x11, x36);
								t149[j] = t151;
							}
							t147 = core::mem::transmute::<[u32; 16], R<1>>(t149);
						} else {
							let t152 = i15fcd1a59d87bbe6(l, lid0, t143, x11, x36);
							t147 = splat(t152);
						}
						let t153: R<1>;
						let t154 = bits(&t143);
						if t154.count_ones() <= 2 {
							let t155 = core::mem::transmute::<R<1>, [u32; 16]>(t147);
							let mut t156 = [0u32; 16];
							let mut t157 = t154;
							while t157 != 0 {
								let j = t157.trailing_zeros() as usize;
								t157 &= t157 - 1;
								let t158 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t155[j]);
								t156[j] = t158;
							}
							t153 = core::mem::transmute::<[u32; 16], R<1>>(t156);
						} else {
							let t159 = splat64(x11 as usize as u64);
							t153 = i8b008846a4031683(l, lid0, t143, t159, t147);
						}
						let t160 = splat(24u32);
						let t161: R<1> = R([vaddq_u32(t153[0], t160[0])]);
						let t162 = ix_on(t143, t161);
						x37 = ld_u32(x11 as *const u8, t162, 1);
						x38 = 1u32;
						let mut t163 = t143;
						loop {
							let t164 = splat(x38);
							let t165: R<1> = R([vcltq_u32(t164[0], x37[0])]);
							t163 = R([vandq_u32(t163[0], t165[0])]);
							if !any(&t163) { break; }
							let mut t166 = Z1;
							let t167: R<1>;
							let t168 = bits(&t163);
							if t168.count_ones() <= 2 {
								let mut t169 = [0u32; 16];
								let mut t170 = t168;
								while t170 != 0 {
									let j = t170.trailing_zeros() as usize;
									t170 &= t170 - 1;
									let t171 = iba86900cb11503f5(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t169[j] = vgetq_lane_u32::<0>(t171[0]);
								}
								t167 = core::mem::transmute::<[u32; 16], R<1>>(t169);
							} else {
								t167 = iba86900cb11503f5(l, lid0, t163, x11, x14, x18, x36, x38);
							}
							x39 = t167;
							let t172: R<1> = R([vceqq_u32(x39[0], t11[0])]);
							let t173: R<1> = R([vbicq_u32(t163[0], t172[0])]);
							let mut t174: R<1> = t172;
							if any(&t173) {
								let t175: R<1>;
								let t176 = bits(&t173);
								if t176.count_ones() <= 2 {
									let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
									let mut t178 = [0u32; 16];
									let mut t179 = t176;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										let t180 = id9fcdefd018c5856(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t177[j]);
										t178[j] = vgetq_lane_u32::<0>(t180[0]);
									}
									t175 = core::mem::transmute::<[u32; 16], R<1>>(t178);
								} else {
									t175 = i5025d749b0ea9f8f(l, lid0, t173, x11, x14, x18, x36, x38, x39);
								}
								let t181: R<1> = R([vmvnq_u32(t175[0])]);
								t174 = R([vbslq_u32(t173[0], t181[0], t174[0])]);
							}
							let t182: R<1> = R([vandq_u32(t163[0], t174[0])]);
							if any(&t182) {
								t166 = R([vorrq_u32(t166[0], t182[0])]);
							}
							let t183: R<1> = R([vbicq_u32(vandq_u32(t163[0], live[0]), t166[0])]);
							if any(&t183) {
								let t184 = splat(1u32);
								let t185: R<1> = R([vsubq_u32(x39[0], t184[0])]);
								let t186 = splat(255u32);
								let t187: R<1> = R([vandq_u32(t185[0], t186[0])]);
								let t188 = splat(5u32);
								let t189: R<1> = R([vaddq_u32(t188[0], t187[0])]);
								let t190 = ix_on(t183, t189);
								let t191 = arg1 as *const u32;
								let mut t192 = Z1;
								let t193 = words1(t190);
								t192 = ldj_u32(|j| t191.add(t193[j] as usize) as *const u8);
								let t194: R<2>;
								let t195 = bits(&t183);
								if t195.count_ones() <= 2 {
									let t196 = core::mem::transmute::<R<1>, [u32; 16]>(t192);
									let mut t197 = [0u32; 32];
									let mut t198 = t195;
									while t198 != 0 {
										let j = t198.trailing_zeros() as usize;
										t198 &= t198 - 1;
										let t199 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t196[j]);
										let t200: u64 = t199 as usize as u64;
										t197[j] = t200 as u32;
										t197[16 + j] = (t200 >> 32) as u32;
									}
									t194 = core::mem::transmute::<[u32; 32], R<2>>(t197);
								} else {
									let t201 = splat64(arg0 as usize as u64);
									t194 = i24e21c856eda1733(l, lid0, t183, t201, t192);
								}
								x40 = t194;
								let t202 = addrs_w(x40, t183);
								let t203: R<1>;
								let t204 = bits(&t183);
								if t204.count_ones() <= 2 {
									let t205 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
									let mut t206 = [0u32; 16];
									let mut t207 = t204;
									while t207 != 0 {
										let j = t207.trailing_zeros() as usize;
										t207 &= t207 - 1;
										let t208 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t205[16 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8);
										t206[j] = if t208 { u32::MAX } else { 0 };
									}
									t203 = core::mem::transmute::<[u32; 16], R<1>>(t206);
								} else {
									t203 = i4b7806d9e7fd4f05(l, lid0, t183, x40);
								}
								let mut t209 = Z1;
								let t210: R<1> = R([vandq_u32(t183[0], t203[0])]);
								let t211: R<1> = R([vbicq_u32(t183[0], t203[0])]);
								{
									let t212 = x40 + splat64(332u64);
									let t213: [usize; 16] = core::array::from_fn(|j| t202[j].wrapping_add(332u64 as u64 as usize));
									let t214 = ldj_u32(|j| (t213[j] as *const u8) as *const u8);
									t209 = R([vbslq_u32(t210[0], t214[0], t209[0])]);
								}
								{
									t209 = R([vbslq_u32(t211[0], t11[0], t209[0])]);
								}
								x41 = t209;
								x42 = t117;
								let mut t215 = t183;
								loop {
									let t216 = bits(&t215);
									if t216.count_ones() <= 2 {
										let mut t217 = t216;
										while t217 != 0 {
											let j = t217.trailing_zeros() as usize;
											t217 &= t217 - 1;
											let t218 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
											let mut x41_j: u32 = t218[j];
											let t219 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
											let mut x42_j: u32 = t219[j];
											loop {
												if !(x42_j < 2u32.wrapping_mul(x41_j)) { break; }
												x42_j = x42_j.wrapping_mul(2u32);
											}
											let mut t220 = words1(x42);
											t220[j] = x42_j as u32;
											x42 = regs1(t220);
										}
										break;
									}
									let t221 = splat(2u32);
									let t222: R<1> = R([vmulq_u32(t221[0], x41[0])]);
									let t223: R<1> = R([vcltq_u32(x42[0], t222[0])]);
									t215 = R([vandq_u32(t215[0], t223[0])]);
									if !any(&t215) { break; }
									let t224: R<1> = R([vmulq_u32(x42[0], t221[0])]);
									x42 = R([vbslq_u32(t215[0], t224[0], x42[0])]);
								}
								let t225 = x33;
								x33 = R([vsubq_u32(x33[0], t183[0])]);
								let t226: R<1> = R([vaddq_u32(x42[0], x41[0])]);
								let t227: R<1> = R([vmulq_u32(t134[0], t226[0])]);
								let t228: R<1> = R([vaddq_u32(x34[0], t227[0])]);
								x34 = R([vbslq_u32(t183[0], t228[0], x34[0])]);
							}
							let t229: R<1> = R([vandq_u32(t163[0], live[0])]);
							let t230 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						let t231: R<1> = R([vandq_u32(t143[0], live[0])]);
						let t232 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					let t233 = splat(8u32);
					let t234: R<1> = R([vcgtq_u32(x33[0], t233[0])]);
					let t235: R<1> = R([vandq_u32(t116[0], t234[0])]);
					if any(&t235) {
						i8dc886d8eb193ee0(l, lid0, t235, x25, arg5, 5u32);
						live = R([vbicq_u32(live[0], t235[0])]);
					}
					let t236: R<1> = R([vandq_u32(t116[0], live[0])]);
					if any(&t236) {
						let t237 = cat_w(lo(x34), Z1);
						let t238 = i33e515bd44c9eac0(l, lid0, t236, arg5, 15u32, t237);
						let t239: R<1> = R([vmvnq_u32(t238[0])]);
						let t240: R<1> = R([vandq_u32(t236[0], t239[0])]);
						{
							live = R([vbicq_u32(live[0], t240[0])]);
						}
						let t241: R<1> = R([vandq_u32(t236[0], live[0])]);
						if any(&t241) {
							let t242: R<2>;
							let t243 = bits(&t241);
							if t243.count_ones() <= 2 {
								let mut t244 = [0u32; 32];
								let mut t245 = t243;
								while t245 != 0 {
									let j = t245.trailing_zeros() as usize;
									t245 &= t245 - 1;
									let t246 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t247: u64 = t246 as usize as u64;
									t244[j] = t247 as u32;
									t244[16 + j] = (t247 >> 32) as u32;
								}
								t242 = core::mem::transmute::<[u32; 32], R<2>>(t244);
							} else {
								let t248 = i23fa898e87babca6(l, lid0, t241, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t242 = splat64(t248 as usize as u64);
							}
							x43 = t242;
							let t249 = addrs_w(x43, t241);
							x44 = 0u32;
							let mut t250 = t241;
							loop {
								let t251 = splat(x44);
								let t252: R<1> = R([vcltq_u32(t251[0], x32[0])]);
								t250 = R([vandq_u32(t250[0], t252[0])]);
								if !any(&t250) { break; }
								let t253 = x43 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64);
								let t254: [usize; 16] = core::array::from_fn(|j| t249[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t253, t250, t11);
								let t255: R<1> = R([vandq_u32(t250[0], live[0])]);
								let t256 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t257 = x43 + splat64(320u64);
							let t258: [usize; 16] = core::array::from_fn(|j| t249[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t257, t241, x32);
							let t259: R<1>;
							let t260 = bits(&t241);
							if t260.count_ones() <= 2 {
								let t261 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut t262 = [0u32; 16];
								let mut t263 = t260;
								while t263 != 0 {
									let j = t263.trailing_zeros() as usize;
									t263 &= t263 - 1;
									let t264 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t261[j]);
									t262[j] = t264;
								}
								t259 = core::mem::transmute::<[u32; 16], R<1>>(t262);
							} else {
								t259 = i6014be497089977a(l, lid0, t241, x32);
							}
							let t265: R<1> = R([t259[0]]);
							let t266 = x43 + cat_w(t265, Z1);
							sta_u32(t266, t241, x33);
							x45 = t11;
							let t267: R<1>;
							let t268 = bits(&t241);
							if t268.count_ones() <= 2 {
								let t269 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut t270 = [0u32; 16];
								let mut t271 = t268;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t269[j]);
									t270[j] = t272;
								}
								t267 = core::mem::transmute::<[u32; 16], R<1>>(t270);
							} else {
								t267 = i6014be497089977a(l, lid0, t241, x32);
							}
							let t273: R<1> = R([vaddq_u32(t267[0], t134[0])]);
							x46 = R([vaddq_u32(t273[0], t136[0])]);
							x47 = 0u32;
							let mut t274 = t241;
							loop {
								let t275 = splat(x47);
								let t276: R<1> = R([vcltq_u32(t275[0], x35[0])]);
								t274 = R([vandq_u32(t274[0], t276[0])]);
								if !any(&t274) { break; }
								let mut t277 = Z1;
								let t278: R<1>;
								let t279 = bits(&t274);
								if t279.count_ones() <= 2 {
									let mut t280 = [0u32; 16];
									let mut t281 = t279;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = i15fcd1a59d87bbe6(l, lid0, splat(u32::MAX), x11, x47);
										t280[j] = t282;
									}
									t278 = core::mem::transmute::<[u32; 16], R<1>>(t280);
								} else {
									let t283 = i15fcd1a59d87bbe6(l, lid0, t274, x11, x47);
									t278 = splat(t283);
								}
								let t284: R<1>;
								let t285 = bits(&t274);
								if t285.count_ones() <= 2 {
									let t286 = core::mem::transmute::<R<1>, [u32; 16]>(t278);
									let mut t287 = [0u32; 16];
									let mut t288 = t285;
									while t288 != 0 {
										let j = t288.trailing_zeros() as usize;
										t288 &= t288 - 1;
										let t289 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t286[j]);
										t287[j] = t289;
									}
									t284 = core::mem::transmute::<[u32; 16], R<1>>(t287);
								} else {
									let t290 = splat64(x11 as usize as u64);
									t284 = i8b008846a4031683(l, lid0, t274, t290, t278);
								}
								let t291 = splat(24u32);
								let t292: R<1> = R([vaddq_u32(t284[0], t291[0])]);
								let t293 = ix_on(t274, t292);
								x48 = ld_u32(x11 as *const u8, t293, 1);
								x49 = 1u32;
								let mut t294 = t274;
								loop {
									let t295 = splat(x49);
									let t296: R<1> = R([vcltq_u32(t295[0], x48[0])]);
									t294 = R([vandq_u32(t294[0], t296[0])]);
									if !any(&t294) { break; }
									let mut t297 = Z1;
									let t298: R<1>;
									let t299 = bits(&t294);
									if t299.count_ones() <= 2 {
										let mut t300 = [0u32; 16];
										let mut t301 = t299;
										while t301 != 0 {
											let j = t301.trailing_zeros() as usize;
											t301 &= t301 - 1;
											let t302 = iba86900cb11503f5(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t300[j] = vgetq_lane_u32::<0>(t302[0]);
										}
										t298 = core::mem::transmute::<[u32; 16], R<1>>(t300);
									} else {
										t298 = iba86900cb11503f5(l, lid0, t294, x11, x14, x18, x47, x49);
									}
									x50 = t298;
									let t303: R<1> = R([vceqq_u32(x50[0], t11[0])]);
									let t304: R<1> = R([vbicq_u32(t294[0], t303[0])]);
									let mut t305: R<1> = t303;
									if any(&t304) {
										let t306: R<1>;
										let t307 = bits(&t304);
										if t307.count_ones() <= 2 {
											let t308 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
											let mut t309 = [0u32; 16];
											let mut t310 = t307;
											while t310 != 0 {
												let j = t310.trailing_zeros() as usize;
												t310 &= t310 - 1;
												let t311 = id9fcdefd018c5856(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t308[j]);
												t309[j] = vgetq_lane_u32::<0>(t311[0]);
											}
											t306 = core::mem::transmute::<[u32; 16], R<1>>(t309);
										} else {
											t306 = i5025d749b0ea9f8f(l, lid0, t304, x11, x14, x18, x47, x49, x50);
										}
										let t312: R<1> = R([vmvnq_u32(t306[0])]);
										t305 = R([vbslq_u32(t304[0], t312[0], t305[0])]);
									}
									let t313: R<1> = R([vandq_u32(t294[0], t305[0])]);
									if any(&t313) {
										t297 = R([vorrq_u32(t297[0], t313[0])]);
									}
									let t314: R<1> = R([vbicq_u32(vandq_u32(t294[0], live[0]), t297[0])]);
									if any(&t314) {
										let t315 = splat(1u32);
										let t316: R<1> = R([vsubq_u32(x50[0], t315[0])]);
										let t317 = splat(255u32);
										x51 = R([vandq_u32(t316[0], t317[0])]);
										let t318: R<1>;
										let t319 = bits(&t314);
										if t319.count_ones() <= 2 {
											let t320 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
											let mut t321 = [0u32; 16];
											let mut t322 = t319;
											while t322 != 0 {
												let j = t322.trailing_zeros() as usize;
												t322 &= t322 - 1;
												let t323 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t320[j]);
												t321[j] = t323;
											}
											t318 = core::mem::transmute::<[u32; 16], R<1>>(t321);
										} else {
											t318 = i6014be497089977a(l, lid0, t314, x32);
										}
										let t324: R<1> = R([vaddq_u32(t318[0], t134[0])]);
										let t325 = splat(20u32);
										let t326: R<1> = R([vmulq_u32(t325[0], x45[0])]);
										x52 = R([vaddq_u32(t324[0], t326[0])]);
										let t327 = splat(5u32);
										let t328: R<1> = R([vaddq_u32(t327[0], x51[0])]);
										let t329 = ix_on(t314, t328);
										let t330 = arg1 as *const u32;
										let mut t331 = Z1;
										let t332 = words1(t329);
										t331 = ldj_u32(|j| t330.add(t332[j] as usize) as *const u8);
										let t333: R<2>;
										let t334 = bits(&t314);
										if t334.count_ones() <= 2 {
											let t335 = core::mem::transmute::<R<1>, [u32; 16]>(t331);
											let mut t336 = [0u32; 32];
											let mut t337 = t334;
											while t337 != 0 {
												let j = t337.trailing_zeros() as usize;
												t337 &= t337 - 1;
												let t338 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t335[j]);
												let t339: u64 = t338 as usize as u64;
												t336[j] = t339 as u32;
												t336[16 + j] = (t339 >> 32) as u32;
											}
											t333 = core::mem::transmute::<[u32; 32], R<2>>(t336);
										} else {
											let t340 = splat64(arg0 as usize as u64);
											t333 = i24e21c856eda1733(l, lid0, t314, t340, t331);
										}
										x53 = t333;
										let t341 = addrs_w(x53, t314);
										let t342: R<1>;
										let t343 = bits(&t314);
										if t343.count_ones() <= 2 {
											let t344 = core::mem::transmute::<R<2>, [u32; 32]>(x53);
											let mut t345 = [0u32; 16];
											let mut t346 = t343;
											while t346 != 0 {
												let j = t346.trailing_zeros() as usize;
												t346 &= t346 - 1;
												let t347 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t344[16 + j] as u64) << 32 | t344[j] as u64) as usize as *const u8);
												t345[j] = if t347 { u32::MAX } else { 0 };
											}
											t342 = core::mem::transmute::<[u32; 16], R<1>>(t345);
										} else {
											t342 = i4b7806d9e7fd4f05(l, lid0, t314, x53);
										}
										let mut t348 = Z1;
										let t349: R<1> = R([vandq_u32(t314[0], t342[0])]);
										let t350: R<1> = R([vbicq_u32(t314[0], t342[0])]);
										{
											let t351 = x53 + splat64(332u64);
											let t352: [usize; 16] = core::array::from_fn(|j| t341[j].wrapping_add(332u64 as u64 as usize));
											let t353 = ldj_u32(|j| (t352[j] as *const u8) as *const u8);
											t348 = R([vbslq_u32(t349[0], t353[0], t348[0])]);
										}
										{
											t348 = R([vbslq_u32(t350[0], t11[0], t348[0])]);
										}
										x54 = t348;
										x55 = t117;
										let mut t354 = t314;
										loop {
											let t355 = bits(&t354);
											if t355.count_ones() <= 2 {
												let mut t356 = t355;
												while t356 != 0 {
													let j = t356.trailing_zeros() as usize;
													t356 &= t356 - 1;
													let t357 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
													let mut x54_j: u32 = t357[j];
													let t358 = core::mem::transmute::<R<1>, [u32; 16]>(x55);
													let mut x55_j: u32 = t358[j];
													loop {
														if !(x55_j < 2u32.wrapping_mul(x54_j)) { break; }
														x55_j = x55_j.wrapping_mul(2u32);
													}
													let mut t359 = words1(x55);
													t359[j] = x55_j as u32;
													x55 = regs1(t359);
												}
												break;
											}
											let t360 = splat(2u32);
											let t361: R<1> = R([vmulq_u32(t360[0], x54[0])]);
											let t362: R<1> = R([vcltq_u32(x55[0], t361[0])]);
											t354 = R([vandq_u32(t354[0], t362[0])]);
											if !any(&t354) { break; }
											let t363: R<1> = R([vmulq_u32(x55[0], t360[0])]);
											x55 = R([vbslq_u32(t354[0], t363[0], x55[0])]);
										}
										let t364: R<1> = R([vaddq_u32(x52[0], t11[0])]);
										let t365: R<1> = R([t364[0]]);
										let t366 = x43 + cat_w(t365, Z1);
										sta_u32(t366, t314, x51);
										let t367: R<1> = R([vsubq_u32(x50[0], t315[0])]);
										let t368: R<1> = R([vshlq_u32(t367[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
										let t369: R<1> = R([vaddq_u32(x52[0], t134[0])]);
										let t370: R<1> = R([t369[0]]);
										let t371 = x43 + cat_w(t370, Z1);
										sta_u32(t371, t314, t368);
										let t372: R<1> = R([vaddq_u32(x52[0], t233[0])]);
										let t373: R<1> = R([t372[0]]);
										let t374 = x43 + cat_w(t373, Z1);
										sta_u32(t374, t314, x55);
										let t375 = splat(12u32);
										let t376: R<1> = R([vaddq_u32(x52[0], t375[0])]);
										let t377: R<1> = R([t376[0]]);
										let t378 = x43 + cat_w(t377, Z1);
										sta_u32(t378, t314, x46);
										let t379: R<1> = R([vmulq_u32(t134[0], x55[0])]);
										let t380: R<1> = R([vaddq_u32(x46[0], t379[0])]);
										let t381: R<1> = R([vaddq_u32(x52[0], t117[0])]);
										let t382: R<1> = R([t381[0]]);
										let t383 = x43 + cat_w(t382, Z1);
										sta_u32(t383, t314, t380);
										x56 = 0u32;
										let mut t384 = t314;
										loop {
											let t385 = splat(x56);
											let t386: R<1> = R([vcltq_u32(t385[0], x55[0])]);
											t384 = R([vandq_u32(t384[0], t386[0])]);
											if !any(&t384) { break; }
											let t387 = splat(4u32.wrapping_mul(x56));
											let t388: R<1> = R([vaddq_u32(x46[0], t387[0])]);
											let t389: R<1> = R([t388[0]]);
											let t390 = x43 + cat_w(t389, Z1);
											sta_u32(t390, t384, t11);
											let t391: R<1> = R([vandq_u32(t384[0], live[0])]);
											let t392 = x56;
											x56 = x56.wrapping_add(1u32);
										}
										let t393: R<1> = R([vaddq_u32(x55[0], x54[0])]);
										let t394: R<1> = R([vmulq_u32(t134[0], t393[0])]);
										let t395: R<1> = R([vaddq_u32(x46[0], t394[0])]);
										x46 = R([vbslq_u32(t314[0], t395[0], x46[0])]);
										let t396 = x45;
										x45 = R([vsubq_u32(x45[0], t314[0])]);
									}
									let t397: R<1> = R([vandq_u32(t294[0], live[0])]);
									let t398 = x49;
									x49 = x49.wrapping_add(1u32);
								}
								let t399: R<1> = R([vandq_u32(t274[0], live[0])]);
								let t400 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t401 = bits(&t241);
							if t401 != 0 {
							    let j = 31 - t401.leading_zeros() as usize;
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x32)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x57 = 0u32;
				let mut t402 = live;
				loop {
					let t403 = splat(if x57 < 8u32 { u32::MAX } else { 0 });
					t402 = R([vandq_u32(t402[0], t403[0])]);
					if !any(&t402) { break; }
					let mut t404 = Z1;
					x58 = t11;
					x59 = 0u32;
					loop {
						if !(x59 < x19) { break; }
						x60 = i012acfd27c0ceb59(l, lid0, t402, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x59, x17, x18);
						let t405 = splat(4294967295u32);
						let t406: R<1> = R([vcneq_u32(x60[0], t405[0])]);
						let t407: R<1> = R([vandq_u32(t402[0], t406[0])]);
						let mut t408: R<1> = t406;
						if any(&t407) {
							let t409: R<1>;
							let t410 = bits(&t407);
							if t410.count_ones() <= 2 {
								let mut t411 = [0u32; 16];
								let mut t412 = t410;
								while t412 != 0 {
									let j = t412.trailing_zeros() as usize;
									t412 &= t412 - 1;
									let t413 = i0af45443a29043b6(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t411[j] = vgetq_lane_u32::<0>(t413[0]);
								}
								t409 = core::mem::transmute::<[u32; 16], R<1>>(t411);
							} else {
								t409 = i0af45443a29043b6(l, lid0, t407, x11, x14, x15, x59, x17);
							}
							let t414 = splat(x57);
							let t415: R<1> = R([vceqq_u32(t409[0], t414[0])]);
							t408 = R([vbslq_u32(t407[0], t415[0], t408[0])]);
						}
						let t416: R<1> = R([vandq_u32(t402[0], t408[0])]);
						if any(&t416) {
							let t417: R<1>;
							let t418 = bits(&t416);
							if t418.count_ones() <= 2 {
								let t419 = core::mem::transmute::<R<1>, [u32; 16]>(x60);
								let mut t420 = [0u32; 16];
								let mut t421 = t418;
								while t421 != 0 {
									let j = t421.trailing_zeros() as usize;
									t421 &= t421 - 1;
									let t422 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t419[j]);
									t420[j] = t422;
								}
								t417 = core::mem::transmute::<[u32; 16], R<1>>(t420);
							} else {
								t417 = i13a2fef9f00fbee4(l, lid0, t416, x16, x60);
							}
							let t423: R<1> = R([vaddq_u32(x58[0], t417[0])]);
							x58 = R([vbslq_u32(t416[0], t423[0], x58[0])]);
						}
						let t424 = x59;
						x59 = x59.wrapping_add(1u32);
					}
					let t425: R<1> = R([vceqq_u32(x58[0], t11[0])]);
					let t426: R<1> = R([vandq_u32(t402[0], t425[0])]);
					if any(&t426) {
						t404 = R([vorrq_u32(t404[0], t426[0])]);
					}
					let t427: R<1> = R([vbicq_u32(vandq_u32(t402[0], live[0]), t404[0])]);
					if any(&t427) {
						let t428: R<2>;
						let t429 = bits(&t427);
						if t429.count_ones() <= 2 {
							let mut t430 = [0u32; 32];
							let mut t431 = t429;
							while t431 != 0 {
								let j = t431.trailing_zeros() as usize;
								t431 &= t431 - 1;
								let t432: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t433 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t432);
								let t434: u64 = t433 as usize as u64;
								t430[j] = t434 as u32;
								t430[16 + j] = (t434 >> 32) as u32;
							}
							t428 = core::mem::transmute::<[u32; 32], R<2>>(t430);
						} else {
							let t435: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t436 = i23fa898e87babca6(l, lid0, t427, arg0, t435);
							t428 = splat64(t436 as usize as u64);
						}
						x61 = i5867f467bf142651(l, lid0, t427, t428, x58);
						let t437 = splat(4294967295u32);
						let t438: R<1> = R([vceqq_u32(x61[0], t437[0])]);
						let mut t439 = Z1;
						let t440: R<1> = R([vandq_u32(t427[0], t438[0])]);
						let t441: R<1> = R([vbicq_u32(t427[0], t438[0])]);
						{
							let t442 = splat(268435455u32);
							t439 = R([vbslq_u32(t440[0], t442[0], t439[0])]);
						}
						{
							t439 = R([vbslq_u32(t441[0], x61[0], t439[0])]);
						}
						x62 = t439;
						x63 = 0u32;
						let mut t443 = t427;
						loop {
							let t444 = splat(if x63 < x19 { u32::MAX } else { 0 });
							t443 = R([vandq_u32(t443[0], t444[0])]);
							if !any(&t443) { break; }
							let mut t445 = Z1;
							x64 = i012acfd27c0ceb59(l, lid0, t443, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x63, x17, x18);
							let t446: R<1> = R([vceqq_u32(x64[0], t437[0])]);
							let t447: R<1> = R([vbicq_u32(t443[0], t446[0])]);
							let mut t448: R<1> = t446;
							if any(&t447) {
								let t449: R<1>;
								let t450 = bits(&t447);
								if t450.count_ones() <= 2 {
									let mut t451 = [0u32; 16];
									let mut t452 = t450;
									while t452 != 0 {
										let j = t452.trailing_zeros() as usize;
										t452 &= t452 - 1;
										let t453 = i0af45443a29043b6(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t451[j] = vgetq_lane_u32::<0>(t453[0]);
									}
									t449 = core::mem::transmute::<[u32; 16], R<1>>(t451);
								} else {
									t449 = i0af45443a29043b6(l, lid0, t447, x11, x14, x15, x63, x17);
								}
								let t454 = splat(x57);
								let t455: R<1> = R([vcneq_u32(t449[0], t454[0])]);
								t448 = R([vbslq_u32(t447[0], t455[0], t448[0])]);
							}
							let t456: R<1> = R([vbicq_u32(t443[0], t448[0])]);
							let mut t457: R<1> = t448;
							if any(&t456) {
								let t458: R<1>;
								let t459 = bits(&t456);
								if t459.count_ones() <= 2 {
									let t460 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
									let mut t461 = [0u32; 16];
									let mut t462 = t459;
									while t462 != 0 {
										let j = t462.trailing_zeros() as usize;
										t462 &= t462 - 1;
										let t463 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t460[j]);
										t461[j] = t463;
									}
									t458 = core::mem::transmute::<[u32; 16], R<1>>(t461);
								} else {
									t458 = i13a2fef9f00fbee4(l, lid0, t456, x16, x64);
								}
								let t464: R<1> = R([vceqq_u32(t458[0], t11[0])]);
								t457 = R([vbslq_u32(t456[0], t464[0], t457[0])]);
							}
							let t465: R<1> = R([vandq_u32(t443[0], t457[0])]);
							if any(&t465) {
								t445 = R([vorrq_u32(t445[0], t465[0])]);
							}
							let t466: R<1> = R([vbicq_u32(vandq_u32(t443[0], live[0]), t445[0])]);
							if any(&t466) {
								let t467 = splat(4u32);
								let t468: R<1> = R([vmulq_u32(t467[0], x64[0])]);
								let t469 = splat(3u32);
								let t470: R<1> = R([vaddq_u32(t468[0], t469[0])]);
								let t471: R<1> = R([vmulq_u32(t467[0], t470[0])]);
								let t472 = splat(384u32);
								let t473: R<1> = R([vaddq_u32(t472[0], t471[0])]);
								let t474 = words1(t473);
								stj_u32(t466, x62, |j| (x16 as *mut u8).add(t474[j] as usize * 1));
								let t475 = splat(268435455u32);
								let t476: R<1> = R([vcneq_u32(x62[0], t475[0])]);
								let t477: R<1> = R([vandq_u32(t466[0], t476[0])]);
								if any(&t477) {
									let t478: R<1>;
									let t479 = bits(&t477);
									if t479.count_ones() <= 2 {
										let t480 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
										let mut t481 = [0u32; 16];
										let mut t482 = t479;
										while t482 != 0 {
											let j = t482.trailing_zeros() as usize;
											t482 &= t482 - 1;
											let t483 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t480[j]);
											t481[j] = t483;
										}
										t478 = core::mem::transmute::<[u32; 16], R<1>>(t481);
									} else {
										t478 = i13a2fef9f00fbee4(l, lid0, t477, x16, x64);
									}
									let t484: R<1> = R([vaddq_u32(x62[0], t478[0])]);
									x62 = R([vbslq_u32(t477[0], t484[0], x62[0])]);
									let t485: R<1>;
									let t486 = bits(&t477);
									if t486.count_ones() <= 2 {
										let t487 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
										let mut t488 = [0u32; 16];
										let mut t489 = t486;
										while t489 != 0 {
											let j = t489.trailing_zeros() as usize;
											t489 &= t489 - 1;
											let t490 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t487[j]);
											t488[j] = t490;
										}
										t485 = core::mem::transmute::<[u32; 16], R<1>>(t488);
									} else {
										t485 = i13a2fef9f00fbee4(l, lid0, t477, x16, x64);
									}
									let t491: R<1> = R([t485[0]]);
									let t492 = x22 + cat_w(t491, Z1);
									x22 = R(core::array::from_fn(|r| vbslq_u32(t477[0], t492[r], x22[r])));
								}
							}
							let t493: R<1> = R([vandq_u32(t443[0], live[0])]);
							let t494 = x63;
							x63 = x63.wrapping_add(1u32);
						}
					}
					let t495: R<1> = R([vandq_u32(t402[0], live[0])]);
					let t496 = x57;
					x57 = x57.wrapping_add(1u32);
				}
				x65 = 0u32;
				let mut t497 = live;
				loop {
					let t498 = splat(if x65 < x19 { u32::MAX } else { 0 });
					t497 = R([vandq_u32(t497[0], t498[0])]);
					if !any(&t497) { break; }
					let mut t499 = Z1;
					let t500: R<1>;
					let t501 = bits(&t497);
					if t501.count_ones() <= 2 {
						let mut t502 = [0u32; 16];
						let mut t503 = t501;
						while t503 != 0 {
							let j = t503.trailing_zeros() as usize;
							t503 &= t503 - 1;
							let t504 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t502[j] = vgetq_lane_u32::<0>(t504[0]);
						}
						t500 = core::mem::transmute::<[u32; 16], R<1>>(t502);
					} else {
						t500 = i5e0933b11dac0683(l, lid0, t497, x11, x14, x15, x65, x17, x18);
					}
					let t505 = splat(4294967295u32);
					let t506: R<1> = R([vceqq_u32(t500[0], t505[0])]);
					let t507: R<1> = R([vbicq_u32(t497[0], t506[0])]);
					let mut t508: R<1> = t506;
					if any(&t507) {
						let t509: R<1>;
						let t510 = bits(&t507);
						if t510.count_ones() <= 2 {
							let mut t511 = [0u32; 16];
							let mut t512 = t510;
							while t512 != 0 {
								let j = t512.trailing_zeros() as usize;
								t512 &= t512 - 1;
								let t513 = i024f2b6bfc85a9a8(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t511[j] = vgetq_lane_u32::<0>(t513[0]);
							}
							t509 = core::mem::transmute::<[u32; 16], R<1>>(t511);
						} else {
							t509 = i024f2b6bfc85a9a8(l, lid0, t507, x11, x14, x15, x65, x17);
						}
						let t514: R<1> = R([vmvnq_u32(t509[0])]);
						t508 = R([vbslq_u32(t507[0], t514[0], t508[0])]);
					}
					let t515: R<1> = R([vandq_u32(t497[0], t508[0])]);
					if any(&t515) {
						t499 = R([vorrq_u32(t499[0], t515[0])]);
					}
					let t516: R<1> = R([vbicq_u32(vandq_u32(t497[0], live[0]), t499[0])]);
					if any(&t516) {
						let t517 = splat(1610612736u32);
						let t518: R<1> = R([vorrq_u32(t517[0], x24[0])]);
						let t519: R<1>;
						let t520 = bits(&t516);
						if t520.count_ones() <= 2 {
							let mut t521 = [0u32; 16];
							let mut t522 = t520;
							while t522 != 0 {
								let j = t522.trailing_zeros() as usize;
								t522 &= t522 - 1;
								let t523 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t521[j] = t523;
							}
							t519 = core::mem::transmute::<[u32; 16], R<1>>(t521);
						} else {
							let t524 = ida1ddee9d697f8f3(l, lid0, t516, x15, x65, 3u32);
							t519 = splat(t524);
						}
						let t525 = words1(t519);
						stj_u32(t516, t518, |j| (x15 as *mut u8).add(t525[j] as usize * 1));
						let t526 = x24;
						x24 = R([vsubq_u32(x24[0], t516[0])]);
					}
					let t527: R<1> = R([vandq_u32(t497[0], live[0])]);
					let t528 = x65;
					x65 = x65.wrapping_add(1u32);
				}
				let t529 = bits(&live);
				if t529 != 0 {
				    let j = 31 - t529.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x24)[j]);
				}
				x66 = 0u32;
				let mut t530 = live;
				loop {
					let t531 = splat(if x66 < 8u32 { u32::MAX } else { 0 });
					t530 = R([vandq_u32(t530[0], t531[0])]);
					if !any(&t530) { break; }
					let mut t532 = Z1;
					x67 = t11;
					x68 = 0u32;
					loop {
						if !(x68 < x19) { break; }
						let t533: R<1>;
						let t534 = bits(&t530);
						if t534.count_ones() <= 2 {
							let mut t535 = [0u32; 16];
							let mut t536 = t534;
							while t536 != 0 {
								let j = t536.trailing_zeros() as usize;
								t536 &= t536 - 1;
								let t537 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t535[j] = vgetq_lane_u32::<0>(t537[0]);
							}
							t533 = core::mem::transmute::<[u32; 16], R<1>>(t535);
						} else {
							t533 = i5e0933b11dac0683(l, lid0, t530, x11, x14, x15, x68, x17, x18);
						}
						let t538 = splat(x66);
						let t539: R<1> = R([vceqq_u32(t533[0], t538[0])]);
						let t540: R<1> = R([vandq_u32(t530[0], t539[0])]);
						let mut t541: R<1> = t539;
						if any(&t540) {
							let t542: R<1>;
							let t543 = bits(&t540);
							if t543.count_ones() <= 2 {
								let mut t544 = [0u32; 16];
								let mut t545 = t543;
								while t545 != 0 {
									let j = t545.trailing_zeros() as usize;
									t545 &= t545 - 1;
									let t546 = i024f2b6bfc85a9a8(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t544[j] = vgetq_lane_u32::<0>(t546[0]);
								}
								t542 = core::mem::transmute::<[u32; 16], R<1>>(t544);
							} else {
								t542 = i024f2b6bfc85a9a8(l, lid0, t540, x11, x14, x15, x68, x17);
							}
							let t547: R<1> = R([vmvnq_u32(t542[0])]);
							t541 = R([vbslq_u32(t540[0], t547[0], t541[0])]);
						}
						let t548: R<1> = R([vandq_u32(t530[0], t541[0])]);
						{
							let t549 = x67;
							x67 = R([vsubq_u32(x67[0], t548[0])]);
						}
						let t550 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t551: R<1> = R([vceqq_u32(x67[0], t11[0])]);
					let t552: R<1> = R([vandq_u32(t530[0], t551[0])]);
					if any(&t552) {
						t532 = R([vorrq_u32(t532[0], t552[0])]);
					}
					let t553: R<1> = R([vbicq_u32(vandq_u32(t530[0], live[0]), t532[0])]);
					if any(&t553) {
						let t554: R<2>;
						let t555 = bits(&t553);
						if t555.count_ones() <= 2 {
							let mut t556 = [0u32; 32];
							let mut t557 = t555;
							while t557 != 0 {
								let j = t557.trailing_zeros() as usize;
								t557 &= t557 - 1;
								let t558: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t559 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t558);
								let t560: u64 = t559 as usize as u64;
								t556[j] = t560 as u32;
								t556[16 + j] = (t560 >> 32) as u32;
							}
							t554 = core::mem::transmute::<[u32; 32], R<2>>(t556);
						} else {
							let t561: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t562 = i23fa898e87babca6(l, lid0, t553, arg0, t561);
							t554 = splat64(t562 as usize as u64);
						}
						x69 = i5867f467bf142651(l, lid0, t553, t554, x67);
						let t563 = splat(4294967295u32);
						let t564: R<1> = R([vceqq_u32(x69[0], t563[0])]);
						let mut t565 = Z1;
						let t566: R<1> = R([vandq_u32(t553[0], t564[0])]);
						let t567: R<1> = R([vbicq_u32(t553[0], t564[0])]);
						{
							let t568 = splat(268435455u32);
							t565 = R([vbslq_u32(t566[0], t568[0], t565[0])]);
						}
						{
							t565 = R([vbslq_u32(t567[0], x69[0], t565[0])]);
						}
						x70 = t565;
						x71 = 0u32;
						let mut t569 = t553;
						loop {
							let t570 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t569 = R([vandq_u32(t569[0], t570[0])]);
							if !any(&t569) { break; }
							let mut t571 = Z1;
							let t572: R<1>;
							let t573 = bits(&t569);
							if t573.count_ones() <= 2 {
								let mut t574 = [0u32; 16];
								let mut t575 = t573;
								while t575 != 0 {
									let j = t575.trailing_zeros() as usize;
									t575 &= t575 - 1;
									let t576 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t574[j] = vgetq_lane_u32::<0>(t576[0]);
								}
								t572 = core::mem::transmute::<[u32; 16], R<1>>(t574);
							} else {
								t572 = i5e0933b11dac0683(l, lid0, t569, x11, x14, x15, x71, x17, x18);
							}
							let t577 = splat(x66);
							let t578: R<1> = R([vcneq_u32(t572[0], t577[0])]);
							let t579: R<1> = R([vbicq_u32(t569[0], t578[0])]);
							let mut t580: R<1> = t578;
							if any(&t579) {
								let t581: R<1>;
								let t582 = bits(&t579);
								if t582.count_ones() <= 2 {
									let mut t583 = [0u32; 16];
									let mut t584 = t582;
									while t584 != 0 {
										let j = t584.trailing_zeros() as usize;
										t584 &= t584 - 1;
										let t585 = i024f2b6bfc85a9a8(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t583[j] = vgetq_lane_u32::<0>(t585[0]);
									}
									t581 = core::mem::transmute::<[u32; 16], R<1>>(t583);
								} else {
									t581 = i024f2b6bfc85a9a8(l, lid0, t579, x11, x14, x15, x71, x17);
								}
								t580 = R([vbslq_u32(t579[0], t581[0], t580[0])]);
							}
							let t586: R<1> = R([vandq_u32(t569[0], t580[0])]);
							if any(&t586) {
								t571 = R([vorrq_u32(t571[0], t586[0])]);
							}
							let t587: R<1> = R([vbicq_u32(vandq_u32(t569[0], live[0]), t571[0])]);
							if any(&t587) {
								let t588 = splat(1610612736u32);
								let t589: R<1> = R([vorrq_u32(t588[0], x70[0])]);
								let t590: R<1>;
								let t591 = bits(&t587);
								if t591.count_ones() <= 2 {
									let mut t592 = [0u32; 16];
									let mut t593 = t591;
									while t593 != 0 {
										let j = t593.trailing_zeros() as usize;
										t593 &= t593 - 1;
										let t594 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t592[j] = t594;
									}
									t590 = core::mem::transmute::<[u32; 16], R<1>>(t592);
								} else {
									let t595 = ida1ddee9d697f8f3(l, lid0, t587, x15, x71, 3u32);
									t590 = splat(t595);
								}
								let t596 = words1(t590);
								stj_u32(t587, t589, |j| (x15 as *mut u8).add(t596[j] as usize * 1));
								let t597 = splat(268435455u32);
								let t598: R<1> = R([vcneq_u32(x70[0], t597[0])]);
								let t599: R<1> = R([vandq_u32(t587[0], t598[0])]);
								{
									let t600 = x70;
									x70 = R([vsubq_u32(x70[0], t599[0])]);
									let t601 = x22 + splat64(1u64);
									let t602 = x22;
									x22 = R(core::array::from_fn(|r| vbslq_u32(t599[0], t601[r], x22[r])));
								}
							}
							let t603: R<1> = R([vandq_u32(t569[0], live[0])]);
							let t604 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t605: R<1> = R([vandq_u32(t530[0], live[0])]);
					let t606 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t607 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t608 = core::mem::transmute::<R<2>, [u32; 32]>(t607);
				let t609 = bits(&live);
				if t609 != 0 { let j = 31 - t609.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t608[16 + j] as u64) << 32 | t608[j] as u64); }
			}
		}
	}
}

/// `k0_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabea26b0a4f82307(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = i25b9200fcee4489d(l, lid0, live, x9);
	let t1 = iec67ed22902865fc(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(36u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i9cfba28390378804(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(248)) as *mut u8, 168); } }
	let t14 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words1(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t16[j] as usize * 248));
	let t17 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words1(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t18[j] as usize * 248));
	let t19 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words1(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t20[j] as usize * 248));
	let t21 = splat64(((x6.wrapping_add(396usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words1(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t22[j] as usize * 248));
	let t23 = splat64(((x6.wrapping_add(400usize) as *const u32).read_unaligned() as i64) as u64);
	let t24 = words1(t15);
	stj_u64(live, t23, |j| (x4b.wrapping_add(200u64 as usize) as *mut u8).add(t24[j] as usize * 248));
	let t25 = splat64(((x6.wrapping_add(404usize) as *const u32).read_unaligned() as i64) as u64);
	let t26 = words1(t15);
	stj_u64(live, t25, |j| (x4b.wrapping_add(208u64 as usize) as *mut u8).add(t26[j] as usize * 248));
	let t27 = splat64(((x6.wrapping_add(408usize) as *const u32).read_unaligned() as i64) as u64);
	let t28 = words1(t15);
	stj_u64(live, t27, |j| (x4b.wrapping_add(216u64 as usize) as *mut u8).add(t28[j] as usize * 248));
	let t29 = splat64(x6 as usize as u64);
	let t30 = words1(t15);
	stj_u64(live, t29, |j| (x4b.wrapping_add(224u64 as usize) as *mut u8).add(t30[j] as usize * 248));
	let t31 = splat(x9);
	let t32 = words1(t15);
	stj_u32(live, t31, |j| (x4b.wrapping_add(232u64 as usize) as *mut u8).add(t32[j] as usize * 248));
	let t33 = words1(t15);
	stj_u32(live, x3, |j| (x4b.wrapping_add(236u64 as usize) as *mut u8).add(t33[j] as usize * 248));
	let t34 = words1(t15);
	stj_u32(live, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0], |j| (x4b.wrapping_add(240u64 as usize) as *mut u8).add(t34[j] as usize * 248));
	let t35 = i25b9200fcee4489d(l, lid0, live, x9);
	let t36 = iec67ed22902865fc(l, lid0, live, x6, x9);
	let t37: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t38 = splat(1u32);
	let t39: R<1> = R([vaddq_u32(t37[0], t38[0])]);
	let t40: R<1> = R([vmulq_u32(t6[0], t39[0])]);
	let t41 = splat(t35.wrapping_add(36u32.wrapping_mul(t36)));
	let t42: R<1> = R([vaddq_u32(t41[0], t40[0])]);
	let t43 = ix_on(live, t42);
	res = ld_u32(x6 as *const u8, t43, 1);
	return res;
}

/// `wave_retract_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabf9c24c955fa955(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `src_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac3454dc8211c3f2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = i5ebcfb037262e0f8(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `state_count`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac62a02cc41ccba3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: R<2>, x4: &mut R<2>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i134db8613b1ab0de(l, lid0, t0, t3, x5);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<1> = R([vceqzq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		if any(&t9) {
			let t10 = t4.as_ptr() as *const u8;
			let t11 = i70182bbd39eccf8d(l, lid0, t9, t10, 0u32, x2, &mut x7, &mut x8);
			let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
			let mut t13: R<1> = t11;
			if any(&t12) {
				let t14 = ix_on(t12, t5);
				let t15 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t14, 80);
				let t16 = id84af425768c8bec(l, lid0, t12, t15, x7, x8, x3, &mut (*x4));
				t13 = R([vbslq_u32(t12[0], t16[0], t13[0])]);
			}
			res = R([vbslq_u32(t9[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t17) {
			let t18 = ix_on(t17, t5);
			x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		}
		let t19: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_px_chains`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac64aaa9ba7b8741(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(528usize) as *const u32).read_unaligned());
	return res;
}

/// `wv_xvalue`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac67e24ee3302269(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 112);
	let t5 = ix_on(live, t2);
	let t6 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t5, 112);
	let t7 = ix_on(live, t2);
	let t8 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t7, 112);
	let t9 = ix_on(live, t2);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 112);
	let t11 = Z1;
	let t12 = i5eb6b67aede8ef98(l, lid0, live, t8, t10, t11);
	let t13: R<1> = R([t12[0]]);
	let t14 = t6 + cat_w(t13, Z1);
	let t15 = lda_u32(t14, live);
	x4 = i21bfdb6cd051c4a6(l, lid0, live, t4, t15, x2);
	let t16 = ix_on(live, t2);
	let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 112);
	let t18 = ix_on(live, t2);
	let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 112);
	let t20 = i7c06c1558ed043dc(l, lid0, live, t19, x4);
	x5 = id498eff907f92423(l, lid0, live, t17, t20);
	let t21 = ix_on(live, t2);
	let t22 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t21, 112);
	let t23 = i4e7f85ed6c92bde8(l, lid0, live, t22, x4);
	let t24 = splat(2u32);
	let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
	let mut t26 = Z1;
	let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
	if any(&t27) {
		let t29 = ix_on(t27, t2);
		let t30 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t29, 112);
		let t31: R<1>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t30);
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t35 = [0u32; 16];
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t38 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t37, t34[j]);
				t35[j] = t38;
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t35);
		} else {
			t31 = i293d7a00d2d7d386(l, lid0, t27, t30, x0b.wrapping_add(40u64 as usize), x0i, x5);
		}
		t26 = R([vbslq_u32(t27[0], t31[0], t26[0])]);
	}
	{
		let t39 = splat(4294967295u32);
		t26 = R([vbslq_u32(t28[0], t39[0], t26[0])]);
	}
	x6 = t26;
	let t40 = splat(4294967295u32);
	let t41: R<1> = R([vcneq_u32(x6[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
	if any(&t42) {
		let t43 = ix_on(t42, t2);
		let t44 = ld_u64(x0b as *const u8, t43, 112);
		let t45: R<2>;
		let t46 = bits(&t42);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t49 = [0u32; 32];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t52 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t47[16 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t51, t48[j]);
				let t53: u64 = t52 as usize as u64;
				t49[j] = t53 as u32;
				t49[16 + j] = (t53 >> 32) as u32;
			}
			t45 = core::mem::transmute::<[u32; 32], R<2>>(t49);
		} else {
			t45 = i5b4c7d73de043efb(l, lid0, t42, t44, x0b.wrapping_add(40u64 as usize), x0i, x6);
		}
		let t54 = ix_on(t42, t2);
		let t55 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t54, 112);
		let t56 = ix_on(t42, t2);
		let t57 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t56, 112);
		let t58 = ix_on(t42, t2);
		let t59 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t58, 112);
		let t60 = splat(4u32);
		let t61: R<1> = R([vaddq_u32(t60[0], x2[0])]);
		let t62: R<1>;
		let t63 = bits(&t42);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t57);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(t61);
			let mut t67 = [0u32; 16];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 16], R<1>>(t67);
		} else {
			t62 = i5eb6b67aede8ef98(l, lid0, t42, t57, t59, t61);
		}
		let t70: R<1> = R([t62[0]]);
		let t71 = t55 + cat_w(t70, Z1);
		let t72 = lda_u32(t71, t42);
		let t73: R<2>;
		let t74 = bits(&t42);
		if t74.count_ones() <= 2 {
			let t75 = core::mem::transmute::<R<2>, [u32; 32]>(t45);
			let t76 = core::mem::transmute::<R<1>, [u32; 16]>(t72);
			let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t78 = [0u32; 32];
			let mut t79 = t74;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t75[16 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], t77[j]);
				let t81: u64 = t80 as u64;
				t78[j] = t81 as u32;
				t78[16 + j] = (t81 >> 32) as u32;
			}
			t73 = core::mem::transmute::<[u32; 32], R<2>>(t78);
		} else {
			t73 = ida10d64194e4ab8c(l, lid0, t42, t45, t72, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t42[0], t73[r], res[r])));
		live = R([vbicq_u32(live[0], t42[0])]);
	}
	if any(&live) {
		let t82 = ix_on(live, t2);
		let t83 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t82, 112);
		let t84 = ix_on(live, t2);
		let t85 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t84, 112);
		let t86 = ix_on(live, t2);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 112);
		let t88: R<1>;
		let t89 = bits(&live);
		if t89.count_ones() <= 2 {
			let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
			let t91 = core::mem::transmute::<R<1>, [u32; 16]>(t87);
			let mut t92 = [0u32; 16];
			let mut t93 = t89;
			while t93 != 0 {
				let j = t93.trailing_zeros() as usize;
				t93 &= t93 - 1;
				let t94 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t90[16 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, t91[j], 2u32);
				t92[j] = t94;
			}
			t88 = core::mem::transmute::<[u32; 16], R<1>>(t92);
		} else {
			t88 = i5eb6b67aede8ef98(l, lid0, live, t85, t87, t24);
		}
		let t95: R<1> = R([t88[0]]);
		let t96 = t83 + cat_w(t95, Z1);
		x7 = lda_u32(t96, live);
		let t97 = ix_on(live, t2);
		let t98 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t97, 112);
		let t99: R<1>;
		let t100 = bits(&live);
		if t100.count_ones() <= 2 {
			let t101 = core::mem::transmute::<R<2>, [u32; 32]>(t98);
			let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t103 = [0u32; 16];
			let mut t104 = t100;
			while t104 != 0 {
				let j = t104.trailing_zeros() as usize;
				t104 &= t104 - 1;
				let t105 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t101[16 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j]);
				t103[j] = t105;
			}
			t99 = core::mem::transmute::<[u32; 16], R<1>>(t103);
		} else {
			t99 = i4e7f85ed6c92bde8(l, lid0, live, t98, x4);
		}
		let t106: R<1> = R([vceqq_u32(t99[0], t24[0])]);
		let t107: R<1> = R([vandq_u32(live[0], t106[0])]);
		let mut t108: R<1> = t106;
		if any(&t107) {
			let t109 = ix_on(t107, t2);
			let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 112);
			let t111: R<1>;
			let t112 = bits(&t107);
			if t112.count_ones() <= 2 {
				let t113 = core::mem::transmute::<R<2>, [u32; 32]>(t110);
				let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t115 = [0u32; 16];
				let mut t116 = t112;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t113[16 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
					t115[j] = if t117 { u32::MAX } else { 0 };
				}
				t111 = core::mem::transmute::<[u32; 16], R<1>>(t115);
			} else {
				t111 = i9b718872bf565273(l, lid0, t107, t110, x4);
			}
			t108 = R([vbslq_u32(t107[0], t111[0], t108[0])]);
		}
		let t118: R<1> = R([vandq_u32(live[0], t108[0])]);
		{
			let t119: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
			x7 = R([vbslq_u32(t118[0], t119[0], x7[0])]);
		}
		let t120 = ix_on(live, t2);
		let t121 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t120, 112);
		let t122 = ix_on(live, t2);
		let t123 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t122, 112);
		let t124 = ix_on(live, t2);
		let t125 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t124, 112);
		let t126 = splat(4u32);
		let t127: R<1> = R([vaddq_u32(t126[0], x2[0])]);
		let t128: R<1>;
		let t129 = bits(&live);
		if t129.count_ones() <= 2 {
			let t130 = core::mem::transmute::<R<2>, [u32; 32]>(t123);
			let t131 = core::mem::transmute::<R<1>, [u32; 16]>(t125);
			let t132 = core::mem::transmute::<R<1>, [u32; 16]>(t127);
			let mut t133 = [0u32; 16];
			let mut t134 = t129;
			while t134 != 0 {
				let j = t134.trailing_zeros() as usize;
				t134 &= t134 - 1;
				let t135 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t130[16 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t131[j], t132[j]);
				t133[j] = t135;
			}
			t128 = core::mem::transmute::<[u32; 16], R<1>>(t133);
		} else {
			t128 = i5eb6b67aede8ef98(l, lid0, live, t123, t125, t127);
		}
		let t136: R<1> = R([t128[0]]);
		let t137 = t121 + cat_w(t136, Z1);
		x8 = lda_u32(t137, live);
		let t138 = ix_on(live, t2);
		let t139 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t138, 112);
		let t140: R<1>;
		let t141 = bits(&live);
		if t141.count_ones() <= 2 {
			let t142 = core::mem::transmute::<R<2>, [u32; 32]>(t139);
			let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t144 = [0u32; 16];
			let mut t145 = t141;
			while t145 != 0 {
				let j = t145.trailing_zeros() as usize;
				t145 &= t145 - 1;
				let t146: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t147 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t142[16 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8, t146, t143[j]);
				t144[j] = t147;
			}
			t140 = core::mem::transmute::<[u32; 16], R<1>>(t144);
		} else {
			t140 = i192e163e66e030c3(l, lid0, live, t139, x0b.wrapping_add(40u64 as usize), x0i, x5);
		}
		x9 = t140;
		let t148 = splat(2147483648u32);
		let t149: R<1> = R([vandq_u32(x8[0], t148[0])]);
		let t150: R<1> = R([vcneq_u32(t149[0], t11[0])]);
		let t151: R<1> = R([vcneq_u32(x9[0], t40[0])]);
		let t152: R<1> = R([vandq_u32(t150[0], t151[0])]);
		let t153: R<1> = R([vandq_u32(live[0], t152[0])]);
		if any(&t153) {
			let t154 = ix_on(t153, t2);
			let t155 = ld_u64(x0b as *const u8, t154, 112);
			let t156: R<2>;
			let t157 = bits(&t153);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<2>, [u32; 32]>(t155);
				let t159 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let t160 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t162 = [0u32; 32];
				let mut t163 = t157;
				while t163 != 0 {
					let j = t163.trailing_zeros() as usize;
					t163 &= t163 - 1;
					let t164: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t165 = iea292f12d708543b(l, lid0, splat(u32::MAX), ((t158[16 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t164, t159[j], t160[j], t161[j]);
					let t166: u64 = t165 as u64;
					t162[j] = t166 as u32;
					t162[16 + j] = (t166 >> 32) as u32;
				}
				t156 = core::mem::transmute::<[u32; 32], R<2>>(t162);
			} else {
				t156 = ie0016aef7cb113d9(l, lid0, t153, t155, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t153[0], t156[r], res[r])));
			live = R([vbicq_u32(live[0], t153[0])]);
		}
		if any(&live) {
			let t167 = ix_on(live, t2);
			let t168 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t167, 112);
			let t169: R<1>;
			let t170 = bits(&live);
			if t170.count_ones() <= 2 {
				let t171 = core::mem::transmute::<R<2>, [u32; 32]>(t168);
				let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t173 = [0u32; 16];
				let mut t174 = t170;
				while t174 != 0 {
					let j = t174.trailing_zeros() as usize;
					t174 &= t174 - 1;
					let t175 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t171[16 + j] as u64) << 32 | t171[j] as u64) as usize as *const u8, t172[j]);
					t173[j] = t175;
				}
				t169 = core::mem::transmute::<[u32; 16], R<1>>(t173);
			} else {
				t169 = i4e7f85ed6c92bde8(l, lid0, live, t168, x4);
			}
			let t176: R<1>;
			let t177 = bits(&live);
			if t177.count_ones() <= 2 {
				let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t179 = core::mem::transmute::<R<1>, [u32; 16]>(t169);
				let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t181 = [0u32; 16];
				let mut t182 = t177;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t178[j], t179[j], t180[j] as i32);
					t181[j] = t183;
				}
				t176 = core::mem::transmute::<[u32; 16], R<1>>(t181);
			} else {
				t176 = i5152a721f343c588(l, lid0, live, x0b, x0i, x5, t169, x7);
			}
			x10 = t176;
			let t184 = ix_on(live, t2);
			let t185 = ld_u64(x0b as *const u8, t184, 112);
			let t186 = ix_on(live, t2);
			let t187 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t186, 112);
			let t188 = ic6e3d9144be532e0(l, lid0, live, t185, t187, x5, x10, x8, x3);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t188[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `po_line`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac8bd84fe2df60ac(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: R<1>, x6: u64) {
	let mut x14: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x35, mut x36, mut x37, mut x39] = [Z1; 24];
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x34] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x5[0])]);
	let t2 = splat((x1.wrapping_add(488usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	x7 = ld_u32(x1 as *const u8, t4, 1);
	let t5 = splat(1704u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x5[0])]);
	let t7 = splat(336u32);
	x8 = R([vaddq_u32(t7[0], t6[0])]);
	let t8 = splat(16u32);
	let t9: R<1> = R([vaddq_u32(x7[0], t8[0])]);
	let t10 = ix_on(live, t9);
	x9 = ld_u32(x1 as *const u8, t10, 1);
	let t11 = splat(20u32);
	let t12: R<1> = R([vaddq_u32(x7[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x10 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(36u32);
	let t15: R<1> = R([vaddq_u32(x7[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x11 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(40u32);
	let t18: R<1> = R([vaddq_u32(x7[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x12 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(416u32);
	let t21: R<1> = R([vaddq_u32(x8[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x13 = ld_u32(x2 as *const u8, t22, 1);
	let t23: R<1> = R([vaddq_u32(x8[0], t20[0])]);
	let t24 = Z1;
	let t25 = words1(t23);
	stj_u32(live, t24, |j| (x2 as *mut u8).add(t25[j] as usize * 1));
	let t26: R<1> = R([vceqq_u32(x10[0], t24[0])]);
	let t27: R<1> = R([vmulq_u32(t8[0], x11[0])]);
	let t28 = splat(1200u32);
	let t29: R<1> = R([vaddq_u32(t28[0], t27[0])]);
	let t30 = splat(12u32);
	let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
	let t32 = ix_on(live, t31);
	let t33 = ld_u32(x1 as *const u8, t32, 1);
	let t34: R<1> = R([vcneq_u32(t33[0], t24[0])]);
	let t35: R<1> = R([vorrq_u32(t26[0], t34[0])]);
	let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
	if any(&t36) {
		let t37: R<1> = R([vaddq_u32(x8[0], t8[0])]);
		let t38 = words1(t37);
		stj_u32(t36, t24, |j| (x2 as *mut u8).add(t38[j] as usize * 1));
		live = R([vbicq_u32(live[0], t36[0])]);
	}
	if any(&live) {
		let t39 = i42b015dfcef32cfe(l, lid0, live, x0, x1, x3, x2, x5, x7);
		let t40 = splat(4294967295u32);
		let t41: R<1> = R([vceqq_u32(x9[0], t40[0])]);
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(live[0], t41[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], t41[0])]);
		{
			let t45 = splat64(0u64);
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		{
			let t46: R<1> = R([x9[0]]);
			let t47 = shlv64(splat64(1u64), t46);
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t47[r], t42[r])));
		}
		x15 = t42;
		let t48 = splat(420u32);
		let t49: R<1> = R([vaddq_u32(x8[0], t48[0])]);
		let t50 = ix_on(live, t49);
		let t51 = ld_u32(x2 as *const u8, t50, 1);
		x16 = cat_w(lo(t51), Z1);
		let t52 = eq64(x16, splat64(0u64));
		let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
		{
			let t54 = splat64(1u64);
			x16 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t54[r], x16[r])));
		}
		let t55 = splat64(0u64);
		x17 = t55;
		x18 = t55;
		x19 = t55;
		x20 = t55;
		x22 = t24;
		x23 = t24;
		x24 = t24;
		x25 = t24;
		x26 = t24;
		x27 = t24;
		x28 = t24;
		x29 = t24;
		if ((x6) != (0u64)) {
			i12e3a33a3a39847a(l, lid0, live, x2, x8, x6, x5);
			x21 = t0;
		} else {
			let t56 = t39.as_ptr() as *const u8;
			let t57 = 0i32 != 0;
			x30 = i804a3804cbb69c8c(l, lid0, live, x0, t56, 0u32, x15, t24, &mut x18, &mut x26, x2, t57, &mut x23);
			let t58: R<1> = R([vandq_u32(live[0], x30[0])]);
			let mut t59: R<1> = x30;
			if any(&t58) {
				let t60 = splat(1u32);
				let t61 = t39.as_ptr() as *const u8;
				let t62 = 0i32 != 0;
				let t63 = i804a3804cbb69c8c(l, lid0, t58, x0, t61, 0u32, x15, t60, &mut x19, &mut x27, x2, t62, &mut x24);
				t59 = R([vbslq_u32(t58[0], t63[0], t59[0])]);
			}
			x31 = t59;
			let t64: R<1> = R([vmvnq_u32(x30[0])]);
			let t65: R<1> = R([vmvnq_u32(x31[0])]);
			let t66: R<1> = R([vorrq_u32(t64[0], t65[0])]);
			let t67: R<1> = R([vandq_u32(live[0], t66[0])]);
			{
				let t68 = bits(&t67);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut t70 = t68;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						i36b8b2a33dc85f4b(l, lid0, splat(u32::MAX), x2, t69[j]);
					}
				} else {
					i552d74c646e1f3d0(l, lid0, t67, x2, x8);
				}
				x18 = R(core::array::from_fn(|r| vbslq_u32(t67[0], t55[r], x18[r])));
				let t71 = splat(3u32);
				x21 = R([vbslq_u32(t67[0], t71[0], x21[0])]);
			}
			let t72: R<1> = R([vbicq_u32(live[0], t66[0])]);
			if any(&t72) {
				let t73: R<1>;
				let t74 = bits(&t72);
				if t74.count_ones() <= 2 {
					let t75 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
					let t78 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
					let mut t79 = [0u32; 16];
					let mut t80 = t74;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = ie92512bdf004e97e(l, lid0, splat(u32::MAX), t75[j], (t76[16 + j] as u64) << 32 | t76[j] as u64, t77[j], (t78[16 + j] as u64) << 32 | t78[j] as u64);
						t79[j] = if t81 { u32::MAX } else { 0 };
					}
					t73 = core::mem::transmute::<[u32; 16], R<1>>(t79);
				} else {
					t73 = i47a8a42b160e4bc0(l, lid0, t72, x27, x19, x26, x18);
				}
				x32 = t73;
				let mut t82 = Z1;
				let t83: R<1> = R([vandq_u32(t72[0], x32[0])]);
				let t84: R<1> = R([vbicq_u32(t72[0], x32[0])]);
				{
					let t85 = splat(1u32);
					t82 = R([vbslq_u32(t83[0], t85[0], t82[0])]);
				}
				{
					t82 = R([vbslq_u32(t84[0], t24[0], t82[0])]);
				}
				x33 = t82;
				let mut t86 = Z2;
				let t87: R<1> = R([vandq_u32(t72[0], x32[0])]);
				let t88: R<1> = R([vbicq_u32(t72[0], x32[0])]);
				{
					t86 = R(core::array::from_fn(|r| vbslq_u32(t87[0], x19[r], t86[r])));
				}
				{
					t86 = R(core::array::from_fn(|r| vbslq_u32(t88[0], x18[r], t86[r])));
				}
				x34 = t86;
				let mut t89 = Z1;
				let t90: R<1> = R([vandq_u32(t72[0], x32[0])]);
				let t91: R<1> = R([vbicq_u32(t72[0], x32[0])]);
				{
					t89 = R([vbslq_u32(t90[0], x27[0], t89[0])]);
				}
				{
					t89 = R([vbslq_u32(t91[0], x26[0], t89[0])]);
				}
				x35 = t89;
				let mut t92 = Z1;
				let t93: R<1> = R([vandq_u32(t72[0], x32[0])]);
				let t94: R<1> = R([vbicq_u32(t72[0], x32[0])]);
				{
					let t95 = splat(2u32);
					t92 = R([vbslq_u32(t93[0], t95[0], t92[0])]);
				}
				{
					let t96 = splat(1u32);
					t92 = R([vbslq_u32(t94[0], t96[0], t92[0])]);
				}
				x21 = R([vbslq_u32(t72[0], t92[0], x21[0])]);
				let t97 = splat(2u32);
				let t98: R<1> = R([vceqq_u32(x13[0], t97[0])]);
				let t99: R<1> = R([vbicq_u32(t72[0], t98[0])]);
				let mut t100: R<1> = t98;
				if any(&t99) {
					let t101 = shr64(x19, 16u64 as u32);
					let t102: R<2>;
					let t103 = bits(&t99);
					if t103.count_ones() <= 2 {
						let t104 = core::mem::transmute::<R<2>, [u32; 32]>(t101);
						let t105 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
						let mut t106 = [0u32; 32];
						let mut t107 = t103;
						while t107 != 0 {
							let j = t107.trailing_zeros() as usize;
							t107 &= t107 - 1;
							let t108 = i8ec19df3097561e0(l, lid0, splat(u32::MAX), (t104[16 + j] as u64) << 32 | t104[j] as u64, (t105[16 + j] as u64) << 32 | t105[j] as u64);
							let t109: u64 = t108;
							t106[j] = t109 as u32;
							t106[16 + j] = (t109 >> 32) as u32;
						}
						t102 = core::mem::transmute::<[u32; 32], R<2>>(t106);
					} else {
						t102 = ie6fdfa013775a7e5(l, lid0, t99, t101, x16);
					}
					let t110 = ge64(t102, splat64(250u64));
					t100 = R([vbslq_u32(t99[0], t110[0], t100[0])]);
				}
				let t111: R<1> = R([vandq_u32(t72[0], t100[0])]);
				let mut t112: R<1> = t100;
				if any(&t111) {
					let t113 = splat(114704u32);
					let t114: R<1> = R([vmulq_u32(t113[0], x5[0])]);
					let t115 = splat(320u32);
					let t116: R<1> = R([vaddq_u32(t115[0], t114[0])]);
					let t117 = i8b5d82e7609c4b24(l, lid0, t111, x0, t39.as_ptr() as *const u8, 0u32, x15, x4, t116, x2);
					t112 = R([vbslq_u32(t111[0], t117[0], t112[0])]);
				}
				let t118: R<1> = R([vandq_u32(t72[0], t112[0])]);
				let mut t119: R<1> = t112;
				if any(&t118) {
					let t120 = t39.as_ptr() as *const u8;
					let t121 = 0i32 != 0;
					let t122 = i804a3804cbb69c8c(l, lid0, t118, x0, t120, 0u32, x15, t97, &mut x20, &mut x28, x2, t121, &mut x25);
					t119 = R([vbslq_u32(t118[0], t122[0], t119[0])]);
				}
				let t123: R<1> = R([vandq_u32(t72[0], t119[0])]);
				let mut t124: R<1> = t119;
				if any(&t123) {
					let t125: R<1>;
					let t126 = bits(&t123);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
						let t128 = core::mem::transmute::<R<2>, [u32; 32]>(x20);
						let t129 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
						let t130 = core::mem::transmute::<R<2>, [u32; 32]>(x34);
						let mut t131 = [0u32; 16];
						let mut t132 = t126;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = ie92512bdf004e97e(l, lid0, splat(u32::MAX), t127[j], (t128[16 + j] as u64) << 32 | t128[j] as u64, t129[j], (t130[16 + j] as u64) << 32 | t130[j] as u64);
							t131[j] = if t133 { u32::MAX } else { 0 };
						}
						t125 = core::mem::transmute::<[u32; 16], R<1>>(t131);
					} else {
						t125 = i47a8a42b160e4bc0(l, lid0, t123, x28, x20, x35, x34);
					}
					t124 = R([vbslq_u32(t123[0], t125[0], t124[0])]);
				}
				let t134: R<1> = R([vandq_u32(t72[0], t124[0])]);
				{
					x33 = R([vbslq_u32(t134[0], t97[0], x33[0])]);
					let t135 = splat(5u32);
					x21 = R([vbslq_u32(t134[0], t135[0], x21[0])]);
				}
				let t136 = t39.as_ptr() as *const u8;
				let t137 = 1i32 != 0;
				let t138 = i804a3804cbb69c8c(l, lid0, t72, x0, t136, 0u32, x15, x33, &mut x17, &mut x29, x2, t137, &mut x22);
			}
		}
		let t139 = shr64(x17, 16u64 as u32);
		let t140: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t141 = words1(t140);
		stj_u64(live, t139, |j| (x2 as *mut u8).add(t141[j] as usize * 1));
		let t142 = shr64(x18, 16u64 as u32);
		let t143 = splat(8u32);
		let t144: R<1> = R([vaddq_u32(x8[0], t143[0])]);
		let t145 = words1(t144);
		stj_u64(live, t142, |j| (x2 as *mut u8).add(t145[j] as usize * 1));
		let t146: R<1> = R([vaddq_u32(x8[0], t8[0])]);
		let t147 = words1(t146);
		stj_u32(live, x21, |j| (x2 as *mut u8).add(t147[j] as usize * 1));
		let t148: R<1> = R([vaddq_u32(x8[0], t11[0])]);
		let t149 = words1(t148);
		stj_u32(live, x22, |j| (x2 as *mut u8).add(t149[j] as usize * 1));
		let t150 = splat(44u32);
		let t151: R<1> = R([vaddq_u32(x7[0], t150[0])]);
		let t152 = ix_on(live, t151);
		x36 = ld_u32(x1 as *const u8, t152, 1);
		let t153 = splat(48u32);
		x37 = R([vaddq_u32(x7[0], t153[0])]);
		x38 = 0u32;
		let mut t154 = live;
		loop {
			let t155 = bits(&t154);
			if t155.count_ones() <= 2 {
				let mut t156 = t155;
				while t156 != 0 {
					let j = t156.trailing_zeros() as usize;
					t156 &= t156 - 1;
					let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut x7_j: u32 = t157[j];
					let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
					let mut x37_j: u32 = t158[j];
					let mut x38_j: u32 = x38;
					loop {
						if !(x38_j < (x1.wrapping_add((x7_j.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned()) { break; }
						x37_j = x37_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x1.wrapping_add((x37_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
						let t159 = x38_j;
						x38_j = x38_j.wrapping_add(1u32);
					}
					let mut t160 = words1(x37);
					t160[j] = x37_j as u32;
					x37 = regs1(t160);
				}
				break;
			}
			let t161 = splat(24u32);
			let t162: R<1> = R([vaddq_u32(x7[0], t161[0])]);
			let t163 = ix_on(t154, t162);
			let t164 = ld_u32(x1 as *const u8, t163, 1);
			let t165 = splat(x38);
			let t166: R<1> = R([vcltq_u32(t165[0], t164[0])]);
			t154 = R([vandq_u32(t154[0], t166[0])]);
			if !any(&t154) { break; }
			let t167: R<1> = R([vaddq_u32(x37[0], t143[0])]);
			let t168 = ix_on(t154, t167);
			let t169 = ld_u32(x1 as *const u8, t168, 1);
			let t170: R<1> = R([vmulq_u32(t0[0], t169[0])]);
			let t171: R<1> = R([vaddq_u32(t143[0], t170[0])]);
			let t172: R<1> = R([vmulq_u32(t0[0], t171[0])]);
			let t173: R<1> = R([vaddq_u32(x37[0], t172[0])]);
			x37 = R([vbslq_u32(t154[0], t173[0], x37[0])]);
			let t174: R<1> = R([vandq_u32(t154[0], live[0])]);
			let t175 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t176: R<1> = R([vaddq_u32(x37[0], t30[0])]);
		let t177 = ix_on(live, t176);
		let t178 = ld_u32(x1 as *const u8, t177, 1);
		let t179 = splat(16777216u32);
		x39 = R([vandq_u32(t178[0], t179[0])]);
		let t180 = splat(24u32);
		let t181: R<1> = R([vaddq_u32(x8[0], t180[0])]);
		let t182 = if6d6f1301c172f5f(l, lid0, live, x0, x1, x11, x12, x7, x2, t181, 1i32 != 0);
		let t183: R<1> = R([vcneq_u32(t182[0], t24[0])]);
		let t184: R<1> = R([vandq_u32(live[0], t183[0])]);
		if any(&t184) {
			let t185: R<1> = R([vaddq_u32(x8[0], t180[0])]);
			let t186 = if6d6f1301c172f5f(l, lid0, t184, x0, x1, x11, x12, x7, x2, t185, 0i32 != 0);
			let t187: R<1> = R([vaddq_u32(x8[0], t8[0])]);
			let t188 = splat(3u32);
			let t189 = words1(t187);
			stj_u32(t184, t188, |j| (x2 as *mut u8).add(t189[j] as usize * 1));
		}
		let t190: R<1> = R([vaddq_u32(x7[0], t150[0])]);
		let t191 = words1(t190);
		stj_u32(live, x36, |j| (x1 as *mut u8).add(t191[j] as usize * 1));
		let t192: R<1> = R([vaddq_u32(x37[0], t30[0])]);
		let t193 = ix_on(live, t192);
		let t194 = ld_u32(x1 as *const u8, t193, 1);
		let t195: R<1> = R([vorrq_u32(t194[0], x39[0])]);
		let t196 = words1(t192);
		stj_u32(live, t195, |j| (x1 as *mut u8).add(t196[j] as usize * 1));
	}
}

/// `wv_xval`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacace2fc89c4f443(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(a0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(a0 as *const u8, t9, 1);
		let t11 = i3ee50498ebd794f8(l, lid0, t5, x0, t10);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t4[r])));
	}
	if any(&t6) {
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t15 = [0u32; 32];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), a0, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[16 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			let t19 = splat64(a0 as usize as u64);
			t12 = i6b87902b078cd66c(l, lid0, t6, t19, x1);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], t4[r])));
	}
	res = t4;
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

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacfba33cefde65c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
					let mut t38 = [0u32; 16];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic09a807fc5542f37(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
				} else {
					t35 = i0231337b459376f0(l, lid0, t31, x0, t34, x1);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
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

/// `merge_rowsout_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad60479da8891f27(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t13 = i05d2dbd38ed457a9(l, lid0, live, t12);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad8f16fdb2e20327(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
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
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t8 = [0u32; 16];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as i64);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				t5 = iff4c754c44077276(l, lid0, live, x0, x1);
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
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t20 = [0u32; 16];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64);
					t20[j] = t22;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
			} else {
				t17 = iff4c754c44077276(l, lid0, live, x0, x1);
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
			let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t41);
			let t43 = bits(&live);
			if t43 != 0 { let j = 31 - t43.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t42[16 + j] as u64) << 32 | t42[j] as u64); }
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

/// `po_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad91f7f18cf544b0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x10] = [Z1; 3];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = Z1;
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t6, 64);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 64);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		x4 = i99e731213a8d11a0(l, lid0, t5, x0, t7, t9, t10, t11);
		x5 = 0u32;
		let mut t12 = t5;
		loop {
			let t13 = splat(x5);
			let t14: R<1> = R([vcltq_u32(t13[0], x4[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = ix_on(t12, t0);
			let t16 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t15, 64);
			let t17 = ix_on(t12, t0);
			let t18 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 64);
			let t19 = splat64(((-1i32) as i64) as u64);
			let t20 = splat64(((-1i32) as i64) as u64);
			let t21 = splat(x5);
			x6 = i1ac46c522e7e2786(l, lid0, t12, x0, t16, t18, t19, t20, t21);
			let t22 = splat(4294967295u32);
			let t23: R<1> = R([vcneq_u32(x6[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t12[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26 = ix_on(t24, t0);
				let t27 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t26, 64);
				let t28 = cat_w(lo(x6), Z1);
				let t29 = i8fd512b52c413f74(l, lid0, t24, x0, t27, t28, &mut x7);
				let t30 = splat(1u32);
				let t31: R<1> = R([vceqq_u32(t29[0], t30[0])]);
				t25 = R([vbslq_u32(t24[0], t31[0], t25[0])]);
			}
			let t32 = eq64(x7, x2);
			let t33: R<1> = R([vandq_u32(t25[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t12[0], t33[0])]);
			{
				let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t37 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
	}
	if any(&live) {
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t39, 64);
			let t41 = splat(x8);
			let t42: R<1> = R([vcltq_u32(t41[0], t40[0])]);
			t38 = R([vandq_u32(t38[0], t42[0])]);
			if !any(&t38) { break; }
			let mut t43 = Z1;
			let t44 = shr64(x3, (x8 as u64) as u32);
			let t45 = splat(1u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47 = eq64(cat_w(t46, Z1), splat64(0u64));
			let t48: R<1> = R([vandq_u32(t38[0], t47[0])]);
			if any(&t48) {
				t43 = R([vorrq_u32(t43[0], t48[0])]);
			}
			let t49: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t43[0])]);
			if any(&t49) {
				x9 = 0u32;
				let t50 = splat(x8);
				x10 = i94e684bc675db322(l, lid0, t49, x0, x1b, x1i, t50);
				let mut t51 = t49;
				loop {
					let t52 = splat(x9);
					let t53: R<1> = R([vcltq_u32(t52[0], x10[0])]);
					t51 = R([vandq_u32(t51[0], t53[0])]);
					if !any(&t51) { break; }
					let t54 = splat(x8);
					let t55 = i554bd7cfb84d2ea9(l, lid0, t51, x0, x1b, x1i, t54, x9, &mut x11);
					let t56: R<1> = R([vceqq_u32(t55[0], t45[0])]);
					let t57 = eq64(x11, x2);
					let t58: R<1> = R([vandq_u32(t56[0], t57[0])]);
					let t59: R<1> = R([vandq_u32(t51[0], t58[0])]);
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t59[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t59[0])]);
					}
					let t61: R<1> = R([vandq_u32(t51[0], live[0])]);
					let t62 = x9;
					x9 = x9.wrapping_add(1u32);
					t51 = R([vandq_u32(t51[0], live[0])]);
				}
			}
			let t63: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t64 = x8;
			x8 = x8.wrapping_add(1u32);
			t38 = R([vandq_u32(t38[0], live[0])]);
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t65[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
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

/// `chains_finish_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae4bda76f6d9fe42(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_print`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5623e79ae2db2a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i0f2e28f706a49eb1(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x4[r])));
		let t8: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = R([t10[0]]);
	return res;
}


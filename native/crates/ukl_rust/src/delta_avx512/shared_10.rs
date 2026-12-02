//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c2fd6a4e63a2fcc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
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
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = ifa0d24b2f422e795(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 40);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 40);
			let t24 = i35c2d45e0abb7129(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c8e8855414f1482(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i3587e9efd9ca59e9(l, lid0, live, t6, t5);
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t10 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `wave_head_size_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cc019015879edae(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cede4d3b72c3629(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<1>; 16], x4: u32, x5: u32, x6: u32) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i13aaad50c5777d28(l, lid0, live, arg5, x2, x7, 64u32);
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
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i9e8c38cba9212e07(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			let t31 = i9e8c38cba9212e07(l, lid0, live, x6);
			t26 = splat(t31);
		}
		ibf1e2447e4fb47e1(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33: R<1> = R([vaddq_u32(x8[0], t32[0])]);
		let t34: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
		let t37 = splat(6u32);
		ie91df85af503c493(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cand_id`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d0b83fcc211cfae(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], x2[0])]);
		res = R([vbslq_u32(t2[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = R([vsubq_u32(x2[0], t5[0])]);
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = R([vandq_u32(t6[0], t8[0])]);
			if !any(&t6) { break; }
			let t9 = iccf92246b536d40a(l, lid0, t6, arg0, x3);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 16];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 16], R<1>>(t12);
			} else {
				let t15 = ib1c631c7e82f2595(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t17: R<1> = R([vandq_u32(t6[0], t16[0])]);
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = i899c7030f1a7dc40(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20: R<1> = R([vcltq_u32(x6[0], t19[0])]);
				let mut t21 = Z1;
				let t22: R<1> = R([vandq_u32(t17[0], t20[0])]);
				let t23: R<1> = R([vbicq_u32(t17[0], t20[0])]);
				{
					t21 = R([vbslq_u32(t22[0], x6[0], t21[0])]);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
				}
				res = R([vbslq_u32(t17[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			let t25: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t25) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_view_node_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6e11819a6812e6(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `clif_rel_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d892b08e7df27b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u8 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u64 = 0;
	let mut x37: u64 = 0;
	let mut x38: u64 = 0;
	let mut x39: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3 as u32;
	x9 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x10 = (x9 as i32) as u32;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	x13 = x10.wrapping_mul(8u32);
	x14 = x12.wrapping_add(x13);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	x7 = x14.wrapping_add(x16);
	x17 = (x0.wrapping_add((x7.wrapping_add(36u32) as u64) as usize) as *const u32).read_unaligned();
	x18 = x17 as u64;
	x19 = (x18 == 0u64) as u8;
	if ((((x19) as i32)) != (0i32)) {
		x20 = 0u64;
		x21 = x20;
		x8 = x21;
	} else {
		x22 = (x0.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x23 = x6 & x22;
		x24 = (x0.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned();
		x25 = (x24 as i32) as u32;
		x26 = x7.wrapping_add(32u32);
		x27 = x26 & (18446744073709551612u64 as u32);
		x28 = x25.wrapping_mul(4u32);
		x29 = x27.wrapping_add(x28);
		let t0: u32;
		if ((2u32) < (32u32)) {
			t0 = x23.wrapping_shl(2u32 as u32);
		} else {
			t0 = 0u32;
		}
		x30 = t0;
		x31 = x29.wrapping_add(x30);
		x32 = (x0.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
		x33 = (x0.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x34 = x33.wrapping_sub(x32);
		x35 = x32 as u64;
		x36 = x35.wrapping_shl(32u64 as u32);
		x37 = x34 as u64;
		x38 = x36 | x37;
		x39 = x38;
		x8 = x39;
	}
	res = x8;
	return res;
}

/// `order_rank_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dcd1e24e39d4c1e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibb116806632ad0f2(l, lid0, live, t11.as_ptr());
		let t13 = i00f4e48e99fdaaa2(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(t12);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()));
		let t19 = words1(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `fx_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e0b48153e3edc2e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wave_source_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e368e89dbe64df4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = iaa87880ec7c1763d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iaa87880ec7c1763d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5aa0d5c66006d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 * splat64(11400714819323198485u64);
	let t1 = shr64(t0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	res = R([vandq_u32(t2[0], x1[0])]);
	return res;
}

/// `sha_rotr`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e781e8730a8d263(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((x1 & 31) as i32)))]);
	let t1: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32((32u32.wrapping_sub(x1) & 31) as i32))]);
	res = R([vorrq_u32(t0[0], t1[0])]);
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eb5ce835ddec95b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 184]; 16] {
	let mut x2 = [[0u8; 184]; 16];
	let mut live = k;
	let mut res: [[u8; 184]; 16] = [[0u8; 184]; 16];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 184));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t2[j] as usize * 184));
	let t3 = splat(4294967295u32);
	let t4 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(140u64 as usize) as *mut u8).add(t4[j] as usize * 184));
	let t5 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 184));
	let t6 = Z1;
	let t7 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t7[j] as usize * 184));
	let t8 = splat(2u32);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 184));
	let t10 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(152u64 as usize) as *mut u8).add(t10[j] as usize * 184));
	let t11 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(156u64 as usize) as *mut u8).add(t11[j] as usize * 184));
	let t12 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 184));
	let t13 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(164u64 as usize) as *mut u8).add(t13[j] as usize * 184));
	let t14 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(168u64 as usize) as *mut u8).add(t14[j] as usize * 184));
	let t15 = splat64(0u64);
	let t16 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 184));
	let t17 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t17[j] as usize * 184));
	let t18 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t18[j] as usize * 184));
	let t19 = splat64(0i64 as u64);
	let t20 = words1(t0);
	stj_u64(live, t19, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t20[j] as usize * 184));
	let t21 = words1(t0);
	stj_u64(live, t19, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t21[j] as usize * 184));
	let t22 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t22[j] as usize * 184));
	let t23 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t23[j] as usize * 184));
	for j in 0..16 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `wv_row_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ee5f4f97c14b467(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x10 = R([veorq_u32(t0[0], x9[0])]);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<1>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t5 = [0u32; 16];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 16], R<1>>(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = i6b371e870e33c626(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10: R<1> = R([vcltq_u32(t9[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x12 = if8e7f4912343c944(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<1> = R([x12[0]]);
		let t12: R<1> = R([veorq_u32(x10[0], t11[0])]);
		let t13 = splat(2246822519u32);
		let t14: R<1> = R([vmulq_u32(t12[0], t13[0])]);
		x10 = R([vbslq_u32(t1[0], t14[0], x10[0])]);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<1> = R([t15[0]]);
		let t17: R<1> = R([veorq_u32(x10[0], t16[0])]);
		let t18 = splat(3266489917u32);
		let t19: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		x10 = R([vbslq_u32(t1[0], t19[0], x10[0])]);
		let t20: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x10[0], t22[0])]);
	return res;
}

/// `rel_own_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f17f166ad8bc938(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u32(t5, live);
	return res;
}

/// `rr_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f48bb5b4428981e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8617aed69e46bb67(l, lid0, live, x0, x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i1648f6b4cd4c0abb(l, lid0, live, x0, x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t12: R<1> = R([x4[0]]);
		let t13 = x3_0 + cat_w(t12, Z1);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		x5 = R([vandq_u32(t11[0], t16[0])]);
		let t17: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t18: R<1> = R([x4[0]]);
		let t19 = x3_0 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		let t21: R<1> = R([vceqq_u32(t20[0], t15[0])]);
		let t22: R<1> = R([x4[0]]);
		let t23 = x3_0 + cat_w(t22, Z1);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t17[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			let t30 = x4;
			x4 = R([vsubq_u32(x4[0], t29[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z2;
			let t35: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t36: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([x4[0]]);
				let t42 = x3_0 + cat_w(t41, Z1);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = R([vsubq_u32(t43[0], t44[0])]);
				let t45 = splat(9u32);
				let t46: R<1> = R([vcgtq_u32(x8[0], t45[0])]);
				let t47: R<1> = R([x8[0]]);
				let t48 = x7 - cat_w(t47, Z1);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[1]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				for j in 0..16 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<1> = R([vld1q_u32(t50xl.as_ptr().add(0))]);
				let t52: R<1> = R([vld1q_u32(t50xh.as_ptr().add(0))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55: R<1> = R([vorrq_u32(t46[0], t54[0])]);
				let t56: R<1> = R([vandq_u32(t39[0], t55[0])]);
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t56[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], t56[0])]);
				}
				let t58: R<1> = R([vandq_u32(t39[0], live[0])]);
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<1> = R([x8[0]]);
					let t61 = t59 + cat_w(t60, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t61[r], x6[r])));
				}
				let t62: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t63 = splat(1u32);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = x4;
				x4 = t64;
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				let mut t66 = Z2;
				let t67: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t68: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t69 = splat64(0u64) - x6;
					t66 = R(core::array::from_fn(|r| vbslq_u32(t67[0], t69[r], t66[r])));
				}
				{
					t66 = R(core::array::from_fn(|r| vbslq_u32(t68[0], x6[r], t66[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f6cf31972c6f5ce(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5f0fe974c520be0a(l, lid0, live, x0, x1, x2);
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

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f926715c4274649(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = ibe52f8ac600b8d44(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x5[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9: R<1> = R([vcltq_u32(t8[0], x5[0])]);
			let t10: R<1> = R([vandq_u32(t9[0], t1[0])]);
			if !any(&t10) { break; }
			let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t12 = splat(255u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([t13[0]]);
			let t15 = shl64(cat_w(t14, Z1), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t16[r], x2[r])));
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<2>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t21 = [0u32; 32];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t19[16 + j] as u64) << 32 | t19[j] as u64, (t20[16 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[16 + j] = (t24 >> 32) as u32;
					}
					t17 = core::mem::transmute::<[u32; 32], R<2>>(t21);
				} else {
					t17 = i611fd4470fc4c518(l, lid0, t1, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t0[r], x2[r])));
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i611fd4470fc4c518(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i611fd4470fc4c518(l, lid0, live, x1, t27);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fa94271c3808dcf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 304);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 304);
	let t5 = i134db8613b1ab0de(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 16];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t14 = i80798cef8da89bec(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t22, 304);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
					let mut t39 = [0u32; 16];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
					let mut t48 = [0u32; 32];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[16 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 32], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = ifcc406ae282bdf4e(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			for j in 0..16 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 304);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i134db8613b1ab0de(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
			for j in 0..16 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fb7dcb080539139(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibdc4475d5a554697(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `packed_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc027e268e943d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(136u32);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	res = t3 + cat_w(t6, Z1);
	return res;
}

/// `ch_w64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408024fafb680a6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t0[0])]);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4098d356b0a3da14(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = i81ec57fa4bfb0930(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `wv_wave`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40d7fc972253f69e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ib46858e26e0899ab(l, lid0, live, x0, x1);
	res = (x0.wrapping_add((t0.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i410d9ceae7187312(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibdc4475d5a554697(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `house_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i414a32bad8c817f2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(16usize), 16u32);
		if ((((((arg2.wrapping_add(144usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(344usize) as *mut u32).write_unaligned(7u32);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(348usize) as *mut u32).write_unaligned(4294967295u32);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(376usize) as *mut u32).write_unaligned(16843009u32);
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(380usize) as *mut u32).write_unaligned(65792u32);
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(396usize) as *mut u32).write_unaligned(394500u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t34 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t40 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t44 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t45 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t44, (t45.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41718b607763db38(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x26: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x35: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x14, mut x15, mut x16, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x33, mut x34] = [Z1; 25];
	let mut x17 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = Z1;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		res = R([vbslq_u32(t9[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 88);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 88);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 88);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 88);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
				let mut t41 = [0u32; 16];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = i23753609bf7f5270(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t56: R<1> = R([vandq_u32(t21[0], t55[0])]);
			{
				res = R([vbslq_u32(t56[0], t6[0], res[0])]);
				live = R([vbicq_u32(live[0], t56[0])]);
			}
			let t57: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t57) {
				let t58 = ix_on(t57, t0);
				let t59 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t58, 88);
				let t60: R<1>;
				let t61 = bits(&t57);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t64 = [0u32; 16];
					let mut t65 = t61;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j]);
						t64[j] = t66;
					}
					t60 = core::mem::transmute::<[u32; 16], R<1>>(t64);
				} else {
					t60 = i4e7f85ed6c92bde8(l, lid0, t57, t59, x1);
				}
				let t67 = splat(4u32);
				x8 = R([vceqq_u32(t60[0], t67[0])]);
				let t68 = ix_on(t57, t0);
				let t69 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t68, 88);
				let t70: R<1>;
				let t71 = bits(&t57);
				if t71.count_ones() <= 2 {
					let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
					let t73 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t74 = [0u32; 16];
					let mut t75 = t71;
					while t75 != 0 {
						let j = t75.trailing_zeros() as usize;
						t75 &= t75 - 1;
						let t76 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t72[16 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], 2u32);
						t74[j] = t76;
					}
					t70 = core::mem::transmute::<[u32; 16], R<1>>(t74);
				} else {
					t70 = i5fc9e3d704c246fd(l, lid0, t57, t69, x5, 2u32);
				}
				x9 = t70;
				let t77: R<1> = R([vceqq_u32(x9[0], t7[0])]);
				let t78: R<1> = R([vandq_u32(x8[0], t77[0])]);
				let t79: R<1> = R([vandq_u32(t57[0], t78[0])]);
				{
					res = R([vbslq_u32(t79[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t79[0])]);
				}
				let t80: R<1> = R([vandq_u32(t57[0], live[0])]);
				if any(&t80) {
					let mut t81 = Z1;
					let t82: R<1> = R([vandq_u32(t80[0], x8[0])]);
					let t83: R<1> = R([vbicq_u32(t80[0], x8[0])]);
					if any(&t82) {
						let t84 = ix_on(t82, t0);
						let t85 = ld_u64(x0b as *const u8, t84, 88);
						let t86: R<1>;
						let t87 = bits(&t82);
						if t87.count_ones() <= 2 {
							let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
							let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let mut t90 = [0u32; 16];
							let mut t91 = t87;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j]);
								t90[j] = vgetq_lane_u32::<0>(t92[0]);
							}
							t86 = core::mem::transmute::<[u32; 16], R<1>>(t90);
						} else {
							t86 = i1076c85d08a18ff8(l, lid0, t82, t85, x9);
						}
						t81 = R([vbslq_u32(t82[0], t86[0], t81[0])]);
					}
					{
						t81 = R([vbslq_u32(t83[0], t6[0], t81[0])]);
					}
					x10 = t81;
					let t93 = ix_on(t80, t0);
					let t94 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t93, 88);
					let t95: R<1>;
					let t96 = bits(&t80);
					if t96.count_ones() <= 2 {
						let t97 = core::mem::transmute::<R<2>, [u32; 32]>(t94);
						let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t99 = [0u32; 16];
						let mut t100 = t96;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t102 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t97[16 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t101, t98[j]);
							t99[j] = t102;
						}
						t95 = core::mem::transmute::<[u32; 16], R<1>>(t99);
					} else {
						t95 = i633422854b9495ab(l, lid0, t80, t94, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x11 = t95;
					let t103 = i15e852446dc57311(l, lid0, t80, x0b, x0i, x1, x5, x7);
					x13 = i5605a1ae00724536(l, lid0, t80, t103.as_ptr() as *const u8, 0u32);
					let mut t104 = t80;
					loop {
						let t105: R<1> = R([vcneq_u32(x13[0], t7[0])]);
						t104 = R([vandq_u32(t104[0], t105[0])]);
						if !any(&t104) { break; }
						let mut t106 = Z1;
						let t107: R<1> = R([vandq_u32(t104[0], x8[0])]);
						let mut t108: R<1> = x8;
						if any(&t107) {
							let t109: R<1> = R([vcgeq_u32(x13[0], x10[0])]);
							let t110: R<1> = R([vbicq_u32(t107[0], t109[0])]);
							let mut t111: R<1> = t109;
							if any(&t110) {
								let t112 = ix_on(t110, t0);
								let t113 = ld_u64(x0b as *const u8, t112, 88);
								let t114 = i7bc7563cee853aa9(l, lid0, t110, t113, x9, x13);
								let t115: R<1> = R([vmvnq_u32(t114[0])]);
								t111 = R([vbslq_u32(t110[0], t115[0], t111[0])]);
							}
							t108 = R([vbslq_u32(t107[0], t111[0], t108[0])]);
						}
						let t116: R<1> = R([vandq_u32(t104[0], t108[0])]);
						if any(&t116) {
							t106 = R([vorrq_u32(t106[0], t116[0])]);
						}
						let t117: R<1> = R([vbicq_u32(vandq_u32(t104[0], live[0]), t106[0])]);
						if any(&t117) {
							let t118 = ieea6679302a50dfe(l, lid0, t117, x0b, x0i, x1, x5, x7, x13);
							let t119: R<1> = R([vmvnq_u32(t118[0])]);
							let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
							if any(&t120) {
								t106 = R([vorrq_u32(t106[0], t120[0])]);
							}
							let t121: R<1> = R([vbicq_u32(vandq_u32(t117[0], live[0]), t106[0])]);
							if any(&t121) {
								let t122: R<1> = R([vcneq_u32(x11[0], t7[0])]);
								let t123: R<1> = R([vandq_u32(t121[0], t122[0])]);
								let mut t124: R<1> = t122;
								if any(&t123) {
									let t125 = ix_on(t123, t0);
									let t126 = ld_u64(x0b as *const u8, t125, 88);
									let t127 = ix_on(t123, t0);
									let t128 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t127, 88);
									let t129 = i6ffff27b1040a31a(l, lid0, t123, t126, t128, x0b.wrapping_add(40u64 as usize), x0i, x5, x11, x7, x13);
									let t130: R<1> = R([vmvnq_u32(t129[0])]);
									t124 = R([vbslq_u32(t123[0], t130[0], t124[0])]);
								}
								let t131: R<1> = R([vandq_u32(t121[0], t124[0])]);
								if any(&t131) {
									t106 = R([vorrq_u32(t106[0], t131[0])]);
								}
								let t132: R<1> = R([vbicq_u32(vandq_u32(t121[0], live[0]), t106[0])]);
								if any(&t132) {
									let t133: R<1>;
									let t134 = bits(&t132);
									if t134.count_ones() <= 2 {
										let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
										let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t138 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t139 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t140 = [0u32; 16];
										let mut t141 = t134;
										while t141 != 0 {
											let j = t141.trailing_zeros() as usize;
											t141 &= t141 - 1;
											let t142 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t135[j], t136[j], 1i32, ((t137[16 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8, t138[j], t139[j]);
											t140[j] = t142;
										}
										t133 = core::mem::transmute::<[u32; 16], R<1>>(t140);
									} else {
										let t143 = splat(1i32 as u32);
										t133 = i019e4069699eb402(l, lid0, t132, x0b, x0i, x1, x13, t143, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t132[0], t133[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t132[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t132[0])]);
									}
								}
							}
						}
						let t144: R<1> = R([vandq_u32(t104[0], live[0])]);
						let t145 = i5605a1ae00724536(l, lid0, t144, t103.as_ptr() as *const u8, 0u32);
						x13 = R([vbslq_u32(t144[0], t145[0], x13[0])]);
						t104 = R([vandq_u32(t104[0], live[0])]);
					}
					let t146: R<1> = R([vandq_u32(t80[0], live[0])]);
					if any(&t146) {
						res = R([vbslq_u32(t146[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t146[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t147 = ix_on(live, t0);
			let t148 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t147, 88);
			let t149: R<1>;
			let t150 = bits(&live);
			if t150.count_ones() <= 2 {
				let t151 = core::mem::transmute::<R<2>, [u32; 32]>(t148);
				let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t153 = [0u32; 16];
				let mut t154 = t150;
				while t154 != 0 {
					let j = t154.trailing_zeros() as usize;
					t154 &= t154 - 1;
					let t155: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t156 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t151[16 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8, t155, t152[j]);
					t153[j] = t156;
				}
				t149 = core::mem::transmute::<[u32; 16], R<1>>(t153);
			} else {
				t149 = ie2eafda16d6e3230(l, lid0, live, t148, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x14 = t149;
			let t157: R<1> = R([vcneq_u32(x14[0], t7[0])]);
			let t158: R<1> = R([vandq_u32(live[0], t157[0])]);
			if any(&t158) {
				let t159: R<1>;
				let t160 = bits(&t158);
				if t160.count_ones() <= 2 {
					let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t162 = [0u32; 16];
					let mut t163 = t160;
					while t163 != 0 {
						let j = t163.trailing_zeros() as usize;
						t163 &= t163 - 1;
						let t164: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t165 = i652e6620f433241a(l, lid0, splat(u32::MAX), t164, t161[j]);
						t162[j] = t165;
					}
					t159 = core::mem::transmute::<[u32; 16], R<1>>(t162);
				} else {
					t159 = i9f7bdbe58f46332b(l, lid0, t158, x0b.wrapping_add(40u64 as usize), x0i, x14);
				}
				x15 = t159;
				let t166: R<1>;
				let t167 = bits(&t158);
				if t167.count_ones() <= 2 {
					let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t169 = [0u32; 16];
					let mut t170 = t167;
					while t170 != 0 {
						let j = t170.trailing_zeros() as usize;
						t170 &= t170 - 1;
						let t171: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t172 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t171, t168[j]);
						t169[j] = t172;
					}
					t166 = core::mem::transmute::<[u32; 16], R<1>>(t169);
				} else {
					t166 = i96b5d874534095ab(l, lid0, t158, x0b.wrapping_add(40u64 as usize), x0i, x14);
				}
				x16 = t166;
				let t173: R<1> = R([vcgeq_u32(x15[0], x16[0])]);
				let t174: R<1> = R([vandq_u32(t158[0], t173[0])]);
				{
					res = R([vbslq_u32(t174[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t174[0])]);
				}
				let t175: R<1> = R([vandq_u32(t158[0], live[0])]);
				if any(&t175) {
					let t176 = ix_on(t175, t0);
					let t177 = ld_u64(x0b as *const u8, t176, 88);
					let t178: R<2>;
					let t179 = bits(&t175);
					if t179.count_ones() <= 2 {
						let t180 = core::mem::transmute::<R<2>, [u32; 32]>(t177);
						let t181 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
						let mut t182 = [0u32; 32];
						let mut t183 = t179;
						while t183 != 0 {
							let j = t183.trailing_zeros() as usize;
							t183 &= t183 - 1;
							let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t185 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t180[16 + j] as u64) << 32 | t180[j] as u64) as usize as *const u8, t184, t181[j]);
							let t186: u64 = t185 as usize as u64;
							t182[j] = t186 as u32;
							t182[16 + j] = (t186 >> 32) as u32;
						}
						t178 = core::mem::transmute::<[u32; 32], R<2>>(t182);
					} else {
						t178 = i38b11d8700c3f011(l, lid0, t175, t177, x0b.wrapping_add(40u64 as usize), x0i, x14);
					}
					x17 = t178;
					let t187 = addrs_w(x17, t175);
					x18 = x15;
					let mut t188 = t175;
					loop {
						let t189: R<1> = R([vcltq_u32(x18[0], x16[0])]);
						t188 = R([vandq_u32(t188[0], t189[0])]);
						if !any(&t188) { break; }
						let mut t190 = Z1;
						let t191 = ieaae13b614197faa(l, lid0, t188, x0b, x0i, x1, x17, x18);
						let t192: R<1> = R([vmvnq_u32(t191[0])]);
						let t193: R<1> = R([vandq_u32(t188[0], t192[0])]);
						if any(&t193) {
							t190 = R([vorrq_u32(t190[0], t193[0])]);
						}
						let t194: R<1> = R([vbicq_u32(vandq_u32(t188[0], live[0]), t190[0])]);
						if any(&t194) {
							let t195: R<1>;
							let t196 = bits(&t194);
							if t196.count_ones() <= 2 {
								let t197 = core::mem::transmute::<R<2>, [u32; 32]>(x17);
								let t198 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
								let mut t199 = [0u32; 16];
								let mut t200 = t196;
								while t200 != 0 {
									let j = t200.trailing_zeros() as usize;
									t200 &= t200 - 1;
									let t201 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t197[16 + j] as u64) << 32 | t197[j] as u64) as usize as *const u8, t198[j]);
									t199[j] = t201 as u32;
								}
								t195 = core::mem::transmute::<[u32; 16], R<1>>(t199);
							} else {
								t195 = i1c16358baa90b734(l, lid0, t194, x17, x18);
							}
							let t202: R<1>;
							let t203 = bits(&t194);
							if t203.count_ones() <= 2 {
								let t204 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t205 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
								let t206 = core::mem::transmute::<R<1>, [u32; 16]>(t195);
								let t207 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t208 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t209 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t210 = [0u32; 16];
								let mut t211 = t203;
								while t211 != 0 {
									let j = t211.trailing_zeros() as usize;
									t211 &= t211 - 1;
									let t212 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t204[j], t205[j], t206[j] as i32, ((t207[16 + j] as u64) << 32 | t207[j] as u64) as usize as *const u8, t208[j], t209[j]);
									t210[j] = t212;
								}
								t202 = core::mem::transmute::<[u32; 16], R<1>>(t210);
							} else {
								t202 = i019e4069699eb402(l, lid0, t194, x0b, x0i, x1, x18, t195, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t194[0], t202[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t194[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t194[0])]);
							}
						}
						let t213: R<1> = R([vandq_u32(t188[0], live[0])]);
						let t214 = x18;
						x18 = R([vsubq_u32(x18[0], t213[0])]);
						t188 = R([vandq_u32(t188[0], live[0])]);
					}
					let t215: R<1> = R([vandq_u32(t175[0], live[0])]);
					if any(&t215) {
						res = R([vbslq_u32(t215[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t215[0])]);
					}
				}
			}
			if any(&live) {
				let t216: R<1>;
				let t217 = bits(&live);
				if t217.count_ones() <= 2 {
					let mut t218 = [0u32; 16];
					let mut t219 = t217;
					while t219 != 0 {
						let j = t219.trailing_zeros() as usize;
						t219 &= t219 - 1;
						let t220: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t221 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t220);
						t218[j] = if t221 { u32::MAX } else { 0 };
					}
					t216 = core::mem::transmute::<[u32; 16], R<1>>(t218);
				} else {
					t216 = i8e38b58981893d2e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t222: R<1> = R([vmvnq_u32(t216[0])]);
				let t223: R<1> = R([vandq_u32(live[0], t222[0])]);
				{
					res = R([vbslq_u32(t223[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t223[0])]);
				}
				if any(&live) {
					let t224 = ix_on(live, t0);
					let t225 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t224, 88);
					let t226: R<1>;
					let t227 = bits(&live);
					if t227.count_ones() <= 2 {
						let t228 = core::mem::transmute::<R<2>, [u32; 32]>(t225);
						let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t230 = [0u32; 16];
						let mut t231 = t227;
						while t231 != 0 {
							let j = t231.trailing_zeros() as usize;
							t231 &= t231 - 1;
							let t232 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t228[16 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, t229[j], 2u32);
							t230[j] = t232;
						}
						t226 = core::mem::transmute::<[u32; 16], R<1>>(t230);
					} else {
						t226 = i5fc9e3d704c246fd(l, lid0, live, t225, x5, 2u32);
					}
					x19 = R([vbslq_u32(live[0], t226[0], x19[0])]);
					let t233 = ix_on(live, t0);
					let t234 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t233, 88);
					let t235: R<1>;
					let t236 = bits(&live);
					if t236.count_ones() <= 2 {
						let t237 = core::mem::transmute::<R<2>, [u32; 32]>(t234);
						let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t239 = [0u32; 16];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t237[16 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t238[j], 3u32);
							t239[j] = t241;
						}
						t235 = core::mem::transmute::<[u32; 16], R<1>>(t239);
					} else {
						t235 = i5fc9e3d704c246fd(l, lid0, live, t234, x5, 3u32);
					}
					x20 = t235;
					let t242 = ix_on(live, t0);
					let t243 = ld_u64(x0b as *const u8, t242, 88);
					let t244: R<1>;
					let t245 = bits(&live);
					if t245.count_ones() <= 2 {
						let t246 = core::mem::transmute::<R<2>, [u32; 32]>(t243);
						let t247 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let mut t248 = [0u32; 16];
						let mut t249 = t245;
						while t249 != 0 {
							let j = t249.trailing_zeros() as usize;
							t249 &= t249 - 1;
							let t250 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t246[16 + j] as u64) << 32 | t246[j] as u64) as usize as *const u8, t247[j]);
							t248[j] = vgetq_lane_u32::<0>(t250[0]);
						}
						t244 = core::mem::transmute::<[u32; 16], R<1>>(t248);
					} else {
						t244 = i1076c85d08a18ff8(l, lid0, live, t243, x19);
					}
					x21 = t244;
					let t251 = ix_on(live, t0);
					let t252 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t251, 88);
					let t253: R<1>;
					let t254 = bits(&live);
					if t254.count_ones() <= 2 {
						let t255 = core::mem::transmute::<R<2>, [u32; 32]>(t252);
						let t256 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t257 = [0u32; 16];
						let mut t258 = t254;
						while t258 != 0 {
							let j = t258.trailing_zeros() as usize;
							t258 &= t258 - 1;
							let t259 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t255[16 + j] as u64) << 32 | t255[j] as u64) as usize as *const u8, t256[j]);
							t257[j] = if t259 { u32::MAX } else { 0 };
						}
						t253 = core::mem::transmute::<[u32; 16], R<1>>(t257);
					} else {
						t253 = i9b718872bf565273(l, lid0, live, t252, x1);
					}
					let mut t260 = Z1;
					let t261: R<1> = R([vandq_u32(live[0], t253[0])]);
					let t262: R<1> = R([vbicq_u32(live[0], t253[0])]);
					{
						let t263 = splat((-1i32) as u32);
						t260 = R([vbslq_u32(t261[0], t263[0], t260[0])]);
					}
					{
						let t264 = splat(1i32 as u32);
						t260 = R([vbslq_u32(t262[0], t264[0], t260[0])]);
					}
					x22 = t260;
					let t265: R<1>;
					let t266 = bits(&live);
					if t266.count_ones() <= 2 {
						let mut t267 = [0u32; 16];
						let mut t268 = t266;
						while t268 != 0 {
							let j = t268.trailing_zeros() as usize;
							t268 &= t268 - 1;
							let t269 = i01089102cb6f5ae7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t267[j] = vgetq_lane_u32::<0>(t269[0]);
						}
						t265 = core::mem::transmute::<[u32; 16], R<1>>(t267);
					} else {
						t265 = ib4d838bf73f2190d(l, lid0, live, x0b, x0i);
					}
					x23 = R([vbslq_u32(live[0], t265[0], x23[0])]);
					let t270: R<1>;
					let t271 = bits(&live);
					if t271.count_ones() <= 2 {
						let t272 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
						let t273 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t274 = [0u32; 16];
						let mut t275 = t271;
						while t275 != 0 {
							let j = t275.trailing_zeros() as usize;
							t275 &= t275 - 1;
							let t276: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t277 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t276, t272[j] as i32, t273[j] != 0);
							t274[j] = if t277 { u32::MAX } else { 0 };
						}
						t270 = core::mem::transmute::<[u32; 16], R<1>>(t274);
					} else {
						t270 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x22, x23);
					}
					x24 = t270;
					let t278: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
					let t279: R<1>;
					let t280 = bits(&live);
					if t280.count_ones() <= 2 {
						let t281 = core::mem::transmute::<R<1>, [u32; 16]>(t278);
						let t282 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t283 = [0u32; 16];
						let mut t284 = t280;
						while t284 != 0 {
							let j = t284.trailing_zeros() as usize;
							t284 &= t284 - 1;
							let t285: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t286 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t285, t281[j] as i32, t282[j] != 0);
							t283[j] = if t286 { u32::MAX } else { 0 };
						}
						t279 = core::mem::transmute::<[u32; 16], R<1>>(t283);
					} else {
						t279 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t278, x23);
					}
					x25 = t279;
					let t287: R<1> = R([vceqq_u32(x20[0], t7[0])]);
					let t288: R<1> = R([vandq_u32(live[0], t287[0])]);
					if any(&t288) {
						let t289: R<1> = R([vceqq_u32(x19[0], t7[0])]);
						let t290: R<1> = R([vmvnq_u32(x25[0])]);
						let t291: R<1> = R([vorrq_u32(t289[0], t290[0])]);
						let t292: R<1> = R([vandq_u32(t288[0], t291[0])]);
						{
							res = R([vbslq_u32(t292[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t292[0])]);
						}
						let t293: R<1> = R([vandq_u32(t288[0], live[0])]);
						if any(&t293) {
							let t294 = ix_on(t293, t0);
							let t295 = ld_u64(x0b as *const u8, t294, 88);
							let t296 = i3eb5ce835ddec95b(l, lid0, t293, t295, x19);
							x27 = i5605a1ae00724536(l, lid0, t293, t296.as_ptr() as *const u8, 0u32);
							let mut t297 = t293;
							loop {
								let t298: R<1> = R([vcneq_u32(x27[0], t7[0])]);
								t297 = R([vandq_u32(t297[0], t298[0])]);
								if !any(&t297) { break; }
								let mut t299 = Z1;
								let t300 = ieea6679302a50dfe(l, lid0, t297, x0b, x0i, x1, x5, x19, x27);
								let t301: R<1> = R([vmvnq_u32(t300[0])]);
								let t302: R<1> = R([vbicq_u32(t297[0], t301[0])]);
								let mut t303: R<1> = t301;
								if any(&t302) {
									let t304 = i8a5ef8573d8f9e52(l, lid0, t302, x0b, x0i, x1, x5, x27, -1i32);
									let t305: R<1> = R([vmvnq_u32(t304[0])]);
									t303 = R([vbslq_u32(t302[0], t305[0], t303[0])]);
								}
								let t306: R<1> = R([vandq_u32(t297[0], t303[0])]);
								if any(&t306) {
									t299 = R([vorrq_u32(t299[0], t306[0])]);
								}
								let t307: R<1> = R([vbicq_u32(vandq_u32(t297[0], live[0]), t299[0])]);
								if any(&t307) {
									let t308: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
									let t309: R<1>;
									let t310 = bits(&t307);
									if t310.count_ones() <= 2 {
										let t311 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t312 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
										let t313 = core::mem::transmute::<R<1>, [u32; 16]>(t308);
										let t314 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t315 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t316 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t317 = [0u32; 16];
										let mut t318 = t310;
										while t318 != 0 {
											let j = t318.trailing_zeros() as usize;
											t318 &= t318 - 1;
											let t319 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t311[j], t312[j], t313[j] as i32, ((t314[16 + j] as u64) << 32 | t314[j] as u64) as usize as *const u8, t315[j], t316[j]);
											t317[j] = t319;
										}
										t309 = core::mem::transmute::<[u32; 16], R<1>>(t317);
									} else {
										t309 = i019e4069699eb402(l, lid0, t307, x0b, x0i, x1, x27, t308, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t307[0], t309[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t307[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t307[0])]);
									}
								}
								let t320: R<1> = R([vandq_u32(t297[0], live[0])]);
								let t321 = i5605a1ae00724536(l, lid0, t320, t296.as_ptr() as *const u8, 0u32);
								x27 = R([vbslq_u32(t320[0], t321[0], x27[0])]);
								t297 = R([vandq_u32(t297[0], live[0])]);
							}
							let t322: R<1> = R([vandq_u32(t293[0], live[0])]);
							if any(&t322) {
								res = R([vbslq_u32(t322[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t322[0])]);
							}
						}
					}
					if any(&live) {
						x28 = R([vbslq_u32(live[0], x21[0], x28[0])]);
						let mut t323 = Z1;
						let t324: R<1> = R([vandq_u32(live[0], x24[0])]);
						let t325: R<1> = R([vbicq_u32(live[0], x24[0])]);
						if any(&t324) {
							let t326 = ix_on(t324, t0);
							let t327 = ld_u64(x0b as *const u8, t326, 88);
							let t328: R<1>;
							let t329 = bits(&t324);
							if t329.count_ones() <= 2 {
								let t330 = core::mem::transmute::<R<2>, [u32; 32]>(t327);
								let t331 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t332 = [0u32; 16];
								let mut t333 = t329;
								while t333 != 0 {
									let j = t333.trailing_zeros() as usize;
									t333 &= t333 - 1;
									let t334 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t330[16 + j] as u64) << 32 | t330[j] as u64) as usize as *const u8, t331[j]);
									t332[j] = vgetq_lane_u32::<0>(t334[0]);
								}
								t328 = core::mem::transmute::<[u32; 16], R<1>>(t332);
							} else {
								t328 = i1076c85d08a18ff8(l, lid0, t324, t327, x20);
							}
							t323 = R([vbslq_u32(t324[0], t328[0], t323[0])]);
						}
						{
							t323 = R([vbslq_u32(t325[0], x21[0], t323[0])]);
						}
						x29 = R([vbslq_u32(live[0], t323[0], x29[0])]);
						let mut t335 = live;
						loop {
							let t336: R<1> = R([vcltq_u32(x28[0], x29[0])]);
							t335 = R([vandq_u32(t335[0], t336[0])]);
							if !any(&t335) { break; }
							let mut t337 = Z1;
							let t338 = ix_on(t335, t0);
							let t339 = ld_u64(x0b as *const u8, t338, 88);
							let t340 = i7bc7563cee853aa9(l, lid0, t335, t339, x20, x28);
							let t341: R<1> = R([vmvnq_u32(t340[0])]);
							let t342: R<1> = R([vbicq_u32(t335[0], t341[0])]);
							let mut t343: R<1> = t341;
							if any(&t342) {
								let t344 = ieea6679302a50dfe(l, lid0, t342, x0b, x0i, x1, x5, x20, x28);
								let t345: R<1> = R([vmvnq_u32(t344[0])]);
								t343 = R([vbslq_u32(t342[0], t345[0], t343[0])]);
							}
							let t346: R<1> = R([vbicq_u32(t335[0], t343[0])]);
							let mut t347: R<1> = t343;
							if any(&t346) {
								let t348 = i8a5ef8573d8f9e52(l, lid0, t346, x0b, x0i, x1, x5, x28, 1i32);
								let t349: R<1> = R([vmvnq_u32(t348[0])]);
								t347 = R([vbslq_u32(t346[0], t349[0], t347[0])]);
							}
							let t350: R<1> = R([vandq_u32(t335[0], t347[0])]);
							if any(&t350) {
								t337 = R([vorrq_u32(t337[0], t350[0])]);
							}
							let t351: R<1> = R([vbicq_u32(vandq_u32(t335[0], live[0]), t337[0])]);
							if any(&t351) {
								let t352: R<1>;
								let t353 = bits(&t351);
								if t353.count_ones() <= 2 {
									let t354 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t355 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
									let t356 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
									let t357 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t358 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t359 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t360 = [0u32; 16];
									let mut t361 = t353;
									while t361 != 0 {
										let j = t361.trailing_zeros() as usize;
										t361 &= t361 - 1;
										let t362 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t354[j], t355[j], t356[j] as i32, ((t357[16 + j] as u64) << 32 | t357[j] as u64) as usize as *const u8, t358[j], t359[j]);
										t360[j] = t362;
									}
									t352 = core::mem::transmute::<[u32; 16], R<1>>(t360);
								} else {
									t352 = i019e4069699eb402(l, lid0, t351, x0b, x0i, x1, x28, x22, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t351[0], t352[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t351[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t351[0])]);
								}
							}
							let t363: R<1> = R([vandq_u32(t335[0], live[0])]);
							let t364 = x28;
							x28 = R([vsubq_u32(x28[0], t363[0])]);
							t335 = R([vandq_u32(t335[0], live[0])]);
						}
						if any(&live) {
							let t365: R<1> = R([vceqq_u32(x19[0], t7[0])]);
							let t366: R<1> = R([vmvnq_u32(x25[0])]);
							let t367: R<1> = R([vorrq_u32(t365[0], t366[0])]);
							let t368: R<1> = R([vandq_u32(live[0], t367[0])]);
							{
								res = R([vbslq_u32(t368[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t368[0])]);
							}
							if any(&live) {
								x30 = R([vbslq_u32(live[0], x20[0], x30[0])]);
								let mut t369 = live;
								loop {
									let t370: R<1> = R([vcneq_u32(x30[0], t7[0])]);
									let t371: R<1> = R([vcneq_u32(x30[0], x19[0])]);
									let t372: R<1> = R([vandq_u32(t370[0], t371[0])]);
									t369 = R([vandq_u32(t369[0], t372[0])]);
									if !any(&t369) { break; }
									let t373 = ix_on(t369, t0);
									let t374 = ld_u64(x0b as *const u8, t373, 88);
									let t375 = i134db8613b1ab0de(l, lid0, t369, t374, x30);
									let t376 = iota(0u32);
									let t377 = ix_on(t369, t376);
									let t378 = ld_u32((t375.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t377, 80);
									x30 = R([vbslq_u32(t369[0], t378[0], x30[0])]);
								}
								let t379: R<1> = R([vceqq_u32(x30[0], x19[0])]);
								let t380: R<1> = R([vandq_u32(live[0], t379[0])]);
								if any(&t380) {
									x30 = x20;
									let mut t381 = t380;
									loop {
										let t382: R<1> = R([vcneq_u32(x30[0], x19[0])]);
										t381 = R([vandq_u32(t381[0], t382[0])]);
										if !any(&t381) { break; }
										let mut t383 = Z1;
										let t384 = ix_on(t381, t0);
										let t385 = ld_u64(x0b as *const u8, t384, 88);
										let t386 = i134db8613b1ab0de(l, lid0, t381, t385, x30);
										x32 = 0u32;
										let t387: R<1>;
										let t388 = bits(&t381);
										if t388.count_ones() <= 2 {
											let mut t389 = [0u32; 16];
											let mut t390 = t388;
											while t390 != 0 {
												let j = t390.trailing_zeros() as usize;
												t390 &= t390 - 1;
												let t391: *const u8 = ((t386.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t392 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t391);
												t389[j] = t392;
											}
											t387 = core::mem::transmute::<[u32; 16], R<1>>(t389);
										} else {
											t387 = i042de1e4b481dca5(l, lid0, t381, t386.as_ptr() as *const u8, 0u32);
										}
										x33 = t387;
										let mut t393 = t381;
										loop {
											let t394 = splat(x32);
											let t395: R<1> = R([vcltq_u32(t394[0], x33[0])]);
											t393 = R([vandq_u32(t393[0], t395[0])]);
											if !any(&t393) { break; }
											let mut t396 = Z1;
											let t397 = ix_on(t393, t0);
											let t398 = ld_u64(x0b as *const u8, t397, 88);
											let t399 = splat(x32);
											x34 = i153c5dcbe3832841(l, lid0, t393, t398, t386.as_ptr() as *const u8, 0u32, t399);
											let t400: R<1> = R([vceqq_u32(x34[0], t7[0])]);
											let t401: R<1> = R([vcgeq_u32(x34[0], x21[0])]);
											let t402: R<1> = R([vorrq_u32(t400[0], t401[0])]);
											let t403: R<1> = R([vbicq_u32(t393[0], t402[0])]);
											let mut t404: R<1> = t402;
											if any(&t403) {
												let t405 = ix_on(t403, t0);
												let t406 = ld_u64(x0b as *const u8, t405, 88);
												let t407 = iota(0u32);
												let t408 = ix_on(t403, t407);
												let t409 = ld_u32((t386.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t408, 80);
												let t410 = i7bc7563cee853aa9(l, lid0, t403, t406, t409, x34);
												let t411: R<1> = R([vmvnq_u32(t410[0])]);
												t404 = R([vbslq_u32(t403[0], t411[0], t404[0])]);
											}
											let t412: R<1> = R([vbicq_u32(t393[0], t404[0])]);
											let mut t413: R<1> = t404;
											if any(&t412) {
												let t414 = ieea6679302a50dfe(l, lid0, t412, x0b, x0i, x1, x5, x19, x34);
												let t415: R<1> = R([vmvnq_u32(t414[0])]);
												t413 = R([vbslq_u32(t412[0], t415[0], t413[0])]);
											}
											let t416: R<1> = R([vbicq_u32(t393[0], t413[0])]);
											let mut t417: R<1> = t413;
											if any(&t416) {
												let t418 = i8a5ef8573d8f9e52(l, lid0, t416, x0b, x0i, x1, x5, x34, -1i32);
												let t419: R<1> = R([vmvnq_u32(t418[0])]);
												t417 = R([vbslq_u32(t416[0], t419[0], t417[0])]);
											}
											let t420: R<1> = R([vandq_u32(t393[0], t417[0])]);
											if any(&t420) {
												t396 = R([vorrq_u32(t396[0], t420[0])]);
											}
											let t421: R<1> = R([vbicq_u32(vandq_u32(t393[0], live[0]), t396[0])]);
											if any(&t421) {
												let t422: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
												let t423: R<1>;
												let t424 = bits(&t421);
												if t424.count_ones() <= 2 {
													let t425 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t426 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
													let t427 = core::mem::transmute::<R<1>, [u32; 16]>(t422);
													let t428 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t429 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t430 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t431 = [0u32; 16];
													let mut t432 = t424;
													while t432 != 0 {
														let j = t432.trailing_zeros() as usize;
														t432 &= t432 - 1;
														let t433 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t425[j], t426[j], t427[j] as i32, ((t428[16 + j] as u64) << 32 | t428[j] as u64) as usize as *const u8, t429[j], t430[j]);
														t431[j] = t433;
													}
													t423 = core::mem::transmute::<[u32; 16], R<1>>(t431);
												} else {
													t423 = i019e4069699eb402(l, lid0, t421, x0b, x0i, x1, x34, t422, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t421[0], t423[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t421[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t421[0])]);
												}
											}
											let t434: R<1> = R([vandq_u32(t393[0], live[0])]);
											let t435 = x32;
											x32 = x32.wrapping_add(1u32);
											t393 = R([vandq_u32(t393[0], live[0])]);
										}
										let t436: R<1> = R([vbicq_u32(vandq_u32(t381[0], live[0]), t383[0])]);
										if any(&t436) {
											let t437 = iota(0u32);
											let t438 = ix_on(t436, t437);
											let t439 = ld_u32((t386.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t438, 80);
											x30 = R([vbslq_u32(t436[0], t439[0], x30[0])]);
										}
										let t440: R<1> = R([vandq_u32(t381[0], live[0])]);
										t381 = R([vandq_u32(t381[0], live[0])]);
									}
									let t441: R<1> = R([vandq_u32(t380[0], live[0])]);
									if any(&t441) {
										res = R([vbslq_u32(t441[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t441[0])]);
									}
								}
								if any(&live) {
									x35 = 0u32;
									let mut t442 = live;
									loop {
										let t443 = splat(x35);
										let t444: R<1> = R([vcltq_u32(t443[0], x21[0])]);
										t442 = R([vandq_u32(t442[0], t444[0])]);
										if !any(&t442) { break; }
										let mut t445 = Z1;
										let t446 = ix_on(t442, t0);
										let t447 = ld_u64(x0b as *const u8, t446, 88);
										let t448 = splat(x35);
										let t449 = i7bc7563cee853aa9(l, lid0, t442, t447, x19, t448);
										let t450: R<1> = R([vmvnq_u32(t449[0])]);
										let t451: R<1> = R([vbicq_u32(t442[0], t450[0])]);
										let mut t452: R<1> = t450;
										if any(&t451) {
											let t453 = ix_on(t451, t0);
											let t454 = ld_u64(x0b as *const u8, t453, 88);
											let t455 = splat(x35);
											let t456 = i7bc7563cee853aa9(l, lid0, t451, t454, x20, t455);
											t452 = R([vbslq_u32(t451[0], t456[0], t452[0])]);
										}
										let t457: R<1> = R([vbicq_u32(t442[0], t452[0])]);
										let mut t458: R<1> = t452;
										if any(&t457) {
											let t459 = splat(x35);
											let t460 = ieea6679302a50dfe(l, lid0, t457, x0b, x0i, x1, x5, x19, t459);
											let t461: R<1> = R([vmvnq_u32(t460[0])]);
											t458 = R([vbslq_u32(t457[0], t461[0], t458[0])]);
										}
										let t462: R<1> = R([vbicq_u32(t442[0], t458[0])]);
										let mut t463: R<1> = t458;
										if any(&t462) {
											let t464 = splat(x35);
											let t465 = i8a5ef8573d8f9e52(l, lid0, t462, x0b, x0i, x1, x5, t464, -1i32);
											let t466: R<1> = R([vmvnq_u32(t465[0])]);
											t463 = R([vbslq_u32(t462[0], t466[0], t463[0])]);
										}
										let t467: R<1> = R([vandq_u32(t442[0], t463[0])]);
										if any(&t467) {
											t445 = R([vorrq_u32(t445[0], t467[0])]);
										}
										let t468: R<1> = R([vbicq_u32(vandq_u32(t442[0], live[0]), t445[0])]);
										if any(&t468) {
											let t469: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
											let t470: R<1>;
											let t471 = bits(&t468);
											if t471.count_ones() <= 2 {
												let t472 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t473 = core::mem::transmute::<R<1>, [u32; 16]>(t469);
												let t474 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t475 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t476 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t477 = [0u32; 16];
												let mut t478 = t471;
												while t478 != 0 {
													let j = t478.trailing_zeros() as usize;
													t478 &= t478 - 1;
													let t479 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t472[j], x35, t473[j] as i32, ((t474[16 + j] as u64) << 32 | t474[j] as u64) as usize as *const u8, t475[j], t476[j]);
													t477[j] = t479;
												}
												t470 = core::mem::transmute::<[u32; 16], R<1>>(t477);
											} else {
												let t480 = splat(x35);
												t470 = i019e4069699eb402(l, lid0, t468, x0b, x0i, x1, t480, t469, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t468[0], t470[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t468[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t468[0])]);
											}
										}
										let t481: R<1> = R([vandq_u32(t442[0], live[0])]);
										let t482 = x35;
										x35 = x35.wrapping_add(1u32);
										t442 = R([vandq_u32(t442[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], live[0])]);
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

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i417e6678c131dda1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `same_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41adb8247628e496(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = shr64(x1, (4u32.wrapping_mul(x5) as u64) as u32);
		let t4: R<1> = R([t3[0]]);
		let t5 = splat(15u32);
		x6 = R([vandq_u32(t4[0], t5[0])]);
		let t6 = i3c2fd6a4e63a2fcc(l, lid0, t0, x0b, x0i, x3, x6);
		let t7 = i3c2fd6a4e63a2fcc(l, lid0, t0, x0b, x0i, x4, x6);
		let t8 = ne64(t6, t7);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t11: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t12 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41ddf852e0570cd4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i43c26d38fba320c6(l, lid0, live, x0, x1);
	}
}

/// `fx_wants`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41f8e7476d06a35e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i420a7843375c0dc1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 184] {
	let mut x2 = [0u8; 184];
	let mut live = k;
	let mut res: [u8; 184] = [0u8; 184];
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = bits(&live);
	if t1 != 0 { let j = 31 - t1.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8); }
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(4294967295u32);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 184]).read_unaligned();
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i421b93e78ad0d1d4(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (x0.wrapping_shl(1i64 as u32) ^ x0.wrapping_shr(63i64 as u32)) as u64;
	return res;
}

/// `cache_open_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i428947b4fed15781(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = ie8b9bdb68e9147d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8b9bdb68e9147d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42a8a0378b59aa42(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = if8061a102af042cd(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if8061a102af042cd(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42f72f4e50dbb2c3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 112);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i27e78b1a7127ecbf(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 112);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 112);
			let t24 = i35c2d45e0abb7129(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i432ee795c44c84ee(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vceqq_u32(x0[0], t2[0])]);
	res = R([vorrq_u32(t1[0], t3[0])]);
	return res;
}


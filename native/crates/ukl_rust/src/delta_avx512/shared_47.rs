//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefdf52573971cc77(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i283942dd52ea3fda(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4: R<1>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = ie713fe6cb41d6eb5(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[16 + j] = vgetq_lane_u32::<0>(t15[1]);
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = ifcc406ae282bdf4e(l, lid0, live, t16, x3, t17);
		}
		let t18: R<1> = R([t10[0]]);
		x4 = R([vaddq_u32(t4[0], t18[0])]);
		let t19: R<2>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t22 = [0u32; 32];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[16 + j] = vgetq_lane_u32::<0>(t24[1]);
			}
			t19 = core::mem::transmute::<[u32; 32], R<2>>(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = ifcc406ae282bdf4e(l, lid0, live, t25, x3, t26);
		}
		x5 = R([t19[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			let t29: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			i41ddf852e0570cd4(l, lid0, t27, a2, 1u32);
			let t30: R<2>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t33 = [0u32; 32];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[16 + j] = vgetq_lane_u32::<0>(t35[1]);
				}
				t30 = core::mem::transmute::<[u32; 32], R<2>>(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = ifcc406ae282bdf4e(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<1> = R([t30[0]]);
			let t39: R<1> = R([vcltq_u32(t38[0], x2[0])]);
			let t40: R<1> = R([vandq_u32(t27[0], t39[0])]);
			{
				let t41 = splat(1u32);
				let t42: R<1> = R([vaddq_u32(x8[0], t41[0])]);
				x6 = R([vbslq_u32(t40[0], t42[0], x6[0])]);
			}
			let t43: R<1> = R([vbicq_u32(t27[0], t39[0])]);
			{
				x7 = R([vbslq_u32(t43[0], x8[0], x7[0])]);
			}
		}
		let t44: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t45: R<1> = R([vcltq_u32(x6[0], t44[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		let mut t47: R<1> = t45;
		if any(&t46) {
			let t48: R<2>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t51 = [0u32; 32];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[16 + j] = vgetq_lane_u32::<0>(t53[1]);
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = ifcc406ae282bdf4e(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<1> = R([t48[0]]);
			let t57: R<1> = R([vceqq_u32(t56[0], x2[0])]);
			t47 = R([vbslq_u32(t46[0], t57[0], t47[0])]);
		}
		res = R([vbslq_u32(live[0], t47[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_ranges`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if06b8ef10f4b7d90(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut x10: i64 = 0;
	let mut x11: i64 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = 0u32;
	x5 = x3;
	x6 = 0u32;
	loop {
		if !(x5 >= (x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x6 = x6.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		x5 = x5.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = x6.wrapping_add(x5.wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	x7 = 9223372036854775807i64;
	x8 = (-9223372036854775807i64).wrapping_sub(1i64);
	x9 = 0u32;
	loop {
		if !(x9 < (x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x10 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))) as u64) as usize) as *const i64).read_unaligned();
		x11 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		let t1: i64;
		if ((x10) < (x7)) {
			t1 = x10;
		} else {
			t1 = x7;
		}
		x7 = t1;
		let t2: i64;
		if ((x11) > (x8)) {
			t2 = x11;
		} else {
			t2 = x8;
		}
		x8 = t2;
		let t3 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t4: u32 = (x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(120u32);
	x12 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t4, 8u32);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)) as u64) as usize) as *mut i64).write_unaligned(x7);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(x8);
}

/// `wv_ours`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if080c8f993050596(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2 as *const u8, t4, 1);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		res = R([vbslq_u32(t8[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = splat64(x2 as usize as u64);
			t9 = i5eb6b67aede8ef98(l, lid0, live, t14, t1, t2);
		}
		let t15 = ix_on(live, t9);
		let t16 = ld_u32(x2 as *const u8, t15, 1);
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t16);
			let mut t20 = [0u32; 16];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefafc038501827ae(l, lid0, splat(u32::MAX), x0, t19[j], x4);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			let t23 = splat64(x0 as usize as u64);
			let t24 = splat(x4);
			t17 = iec8b658c75863f83(l, lid0, live, t23, t16, t24);
		}
		x6 = t17;
		let mut t25 = splat(if x5 == 6u32 { u32::MAX } else { 0 });
		if !(((x5) == (6u32))) {
			let t26: R<1>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t29 = [0u32; 16];
				let mut t30 = t27;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i5b939061065d5392(l, lid0, splat(u32::MAX), x0, t28[j]);
					t29[j] = t31;
				}
				t26 = core::mem::transmute::<[u32; 16], R<1>>(t29);
			} else {
				t26 = ic4560c54a33318fc(l, lid0, live, x0, x6);
			}
			let t32 = splat(x5);
			t25 = R([vcneq_u32(t26[0], t32[0])]);
		}
		let t33: R<1> = R([vbicq_u32(live[0], t25[0])]);
		let mut t34: R<1> = t25;
		if any(&t33) {
			let t35: R<1>;
			let t36 = bits(&t33);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 16];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
					t37[j] = t39;
				}
				t35 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat64(x2 as usize as u64);
				t35 = i5eb6b67aede8ef98(l, lid0, t33, t40, t1, t2);
			}
			let t41 = ix_on(t33, t35);
			let t42 = ld_u32(x2 as *const u8, t41, 1);
			let t43: R<1>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t42);
				let mut t46 = [0u32; 16];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i797dc91b32de96ef(l, lid0, splat(u32::MAX), x0, x1, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t43 = core::mem::transmute::<[u32; 16], R<1>>(t46);
			} else {
				t43 = i0a1c084d47459951(l, lid0, t33, x0, x1, t42);
			}
			let t49: R<1> = R([vmvnq_u32(t43[0])]);
			t34 = R([vbslq_u32(t33[0], t49[0], t34[0])]);
		}
		let t50: R<1> = R([vandq_u32(live[0], t34[0])]);
		{
			res = R([vbslq_u32(t50[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t50[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `enc_dict`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0995d2b912835fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x2_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = (t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned();
	x2_56 = (t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned();
	let mut t1: bool = a2;
	if !t1 {
		t1 = x1 < 2u32;
	}
	if t1 {
		let mut t2 = [0u8; 64];
		(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t2.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t2.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t2.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t2.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t2.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t2.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x3 = i8e8c8f05a0dfba13(l, lid0, live, x1.wrapping_sub(1u32) as u64);
	x4 = i0923fb02808295b1(l, lid0, live, a0 as u64, x3);
	x5 = i0923fb02808295b1(l, lid0, live, x1 as u64, a3);
	if (((x4).wrapping_add(x5)) >= (a4)) {
		let mut t3 = [0u8; 64];
		(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t3.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t3.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t4 = [0u8; 64];
	(t4.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t4.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t4.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t4.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t4.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t4.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t4.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t4.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t4.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t4.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t4.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t4.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t4.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t4.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0c59a35db68ce81(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 200);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 200);
		let t11 = i370ca26cb427336c(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `merge_enc_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0cb269cd30b4d3f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i07c9c1b771c1a842(l, lid0, arg0);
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
							let t24 = i1ae07010479e9f9d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1ae07010479e9f9d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `st_counted`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0ed75b927b07bcc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 16777216u32) != 0u32;
	return res;
}

/// `wv_list`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0fc942ef121545b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `xt_full`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if14af57041dc3450(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [[u8; 112]; 16] {
	let mut x12 = [[0u8; 112]; 16];
	let mut live = k;
	let mut res: [[u8; 112]; 16] = [[0u8; 112]; 16];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 112));
	let t2 = words1(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 112));
	let t3 = words1(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 112));
	let t4 = words1(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 112));
	let t5 = words1(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 112));
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 48); } }
	let t7 = words1(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t7[j] as usize * 112));
	let t8 = words1(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t8[j] as usize * 112));
	let t9 = words1(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t9[j] as usize * 112));
	let t10 = words1(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t10[j] as usize * 112));
	let t11 = words1(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t11[j] as usize * 112));
	let t12 = words1(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t12[j] as usize * 112));
	for j in 0..16 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `wv_mode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if15eec92dc387f5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: u32, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 5];
	let [mut x11, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	x6 = i1501218a68f73c85(l, lid0, live, t0, x5);
	x7 = i0b2a266bb5bf8137(l, lid0, live, x1);
	let t1 = Z1;
	x8 = i76407ef7fb0397e1(l, lid0, live, x5, t1);
	let t2 = splat64(x0 as usize as u64);
	let t3 = i8923314ba697ade8(l, lid0, live, t2, x8);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t11 = [0u32; 32];
			let mut t12 = t7;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ie47cbbb2a3fe10e8(l, lid0, splat(u32::MAX), x0, ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[16 + j] as u64) << 32 | t9[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[16 + j] = vgetq_lane_u32::<0>(t13[1]);
			}
			t6 = core::mem::transmute::<[u32; 32], R<2>>(t11);
		} else {
			let t14 = iota(x4);
			t6 = i884f2e91fec55859(l, lid0, t4, x0, x1, x2, x3, t14, x8);
		}
		let t15 = ne64(t6, x2);
		t5 = R([vbslq_u32(t4[0], t15[0], t5[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t17 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = R(core::array::from_fn(|r| vbslq_u32(t16[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t16[0])]);
	}
	if any(&live) {
		let t18 = splat(6u32);
		let t19: R<1> = R([vceqq_u32(x6[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			let t21 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = R(core::array::from_fn(|r| vbslq_u32(t20[0], t21[r], res[r])));
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t22 = splat(2u32);
			let t23: R<1> = R([vceqq_u32(x6[0], t22[0])]);
			let mut t24 = Z1;
			let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
			let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
			{
				let t27 = splat(3u32);
				t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
			}
			{
				let t28 = splat(3u32);
				let t29: R<1> = R([vceqq_u32(x6[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t26[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t26[0], t29[0])]);
				{
					t30 = R([vbslq_u32(t31[0], t22[0], t30[0])]);
				}
				{
					let t33 = splat(1u32);
					t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
				}
				t24 = R([vbslq_u32(t26[0], t30[0], t24[0])]);
			}
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let mut t38 = [0u32; 16];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				t34 = i76407ef7fb0397e1(l, lid0, live, x5, t24);
			}
			x9 = t34;
			let t41: R<1>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t44 = [0u32; 16];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t43[j], 1u32);
					t44[j] = t46;
				}
				t41 = core::mem::transmute::<[u32; 16], R<1>>(t44);
			} else {
				let t47 = splat(1u32);
				t41 = i76407ef7fb0397e1(l, lid0, live, x5, t47);
			}
			x10 = t41;
			let t48: R<1>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t50[j]);
					t51[j] = if t53 { u32::MAX } else { 0 };
				}
				t48 = core::mem::transmute::<[u32; 16], R<1>>(t51);
			} else {
				let t54 = splat64(x0 as usize as u64);
				t48 = i8923314ba697ade8(l, lid0, live, t54, x9);
			}
			let t55: R<1> = R([vandq_u32(live[0], t48[0])]);
			if any(&t55) {
				let t56: R<2>;
				let t57 = bits(&t55);
				if t57.count_ones() <= 2 {
					let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t61 = [0u32; 32];
					let mut t62 = t57;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = ie47cbbb2a3fe10e8(l, lid0, splat(u32::MAX), x0, ((t58[16 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, ((t59[16 + j] as u64) << 32 | t59[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t60[j]);
						t61[j] = vgetq_lane_u32::<0>(t63[0]);
						t61[16 + j] = vgetq_lane_u32::<0>(t63[1]);
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t61);
				} else {
					let t64 = iota(x4);
					t56 = i884f2e91fec55859(l, lid0, t55, x0, x1, x2, x3, t64, x9);
				}
				x11 = t56;
				let t65 = lt64s(x11, splat64(0i64 as u64));
				let t66: R<1> = R([x7[0]]);
				let t67 = ge64s(x11, cat_w(t66, Z1));
				let t68: R<1> = R([vorrq_u32(t65[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(t55[0], t68[0])]);
				{
					let t70 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = R(core::array::from_fn(|r| vbslq_u32(t69[0], t70[r], res[r])));
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				let t71: R<1> = R([vandq_u32(t55[0], live[0])]);
				if any(&t71) {
					let t72 = splat64(1u64.wrapping_shl(32u64 as u32)) | x11;
					res = R(core::array::from_fn(|r| vbslq_u32(t71[0], t72[r], res[r])));
					live = R([vbicq_u32(live[0], t71[0])]);
				}
			}
			if any(&live) {
				let t73: R<1> = R([vceqq_u32(x6[0], t22[0])]);
				let t74 = splat(3u32);
				let t75: R<1> = R([vceqq_u32(x6[0], t74[0])]);
				let t76: R<1> = R([vorrq_u32(t73[0], t75[0])]);
				let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
				let mut t78: R<1> = t76;
				if any(&t77) {
					let t79: R<1>;
					let t80 = bits(&t77);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t81[j]);
							t82[j] = if t84 { u32::MAX } else { 0 };
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						let t85 = splat64(x0 as usize as u64);
						t79 = i8923314ba697ade8(l, lid0, t77, t85, x10);
					}
					t78 = R([vbslq_u32(t77[0], t79[0], t78[0])]);
				}
				let t86: R<1> = R([vandq_u32(live[0], t78[0])]);
				if any(&t86) {
					let t87: R<2>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
						let t90 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
						let t91 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let mut t92 = [0u32; 32];
						let mut t93 = t88;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = ie47cbbb2a3fe10e8(l, lid0, splat(u32::MAX), x0, ((t89[16 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, ((t90[16 + j] as u64) << 32 | t90[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t91[j]);
							t92[j] = vgetq_lane_u32::<0>(t94[0]);
							t92[16 + j] = vgetq_lane_u32::<0>(t94[1]);
						}
						t87 = core::mem::transmute::<[u32; 32], R<2>>(t92);
					} else {
						let t95 = iota(x4);
						t87 = i884f2e91fec55859(l, lid0, t86, x0, x1, x2, x3, t95, x10);
					}
					x12 = t87;
					let t96 = lt64s(x12, splat64(0i64 as u64));
					let t97: R<1> = R([x7[0]]);
					let t98 = ge64s(x12, cat_w(t97, Z1));
					let t99: R<1> = R([vorrq_u32(t96[0], t98[0])]);
					let t100: R<1> = R([vandq_u32(t86[0], t99[0])]);
					{
						let t101 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = R(core::array::from_fn(|r| vbslq_u32(t100[0], t101[r], res[r])));
						live = R([vbicq_u32(live[0], t100[0])]);
					}
					let t102: R<1> = R([vandq_u32(t86[0], live[0])]);
					if any(&t102) {
						let t103 = splat64(2u64.wrapping_shl(32u64 as u32)) | x12;
						res = R(core::array::from_fn(|r| vbslq_u32(t102[0], t103[r], res[r])));
						live = R([vbicq_u32(live[0], t102[0])]);
					}
				}
				if any(&live) {
					let t104: R<1> = R([vceqq_u32(x7[0], t1[0])]);
					let mut t105 = Z1;
					let t106: R<1> = R([vandq_u32(live[0], t104[0])]);
					let t107: R<1> = R([vbicq_u32(live[0], t104[0])]);
					{
						t105 = R([vbslq_u32(t106[0], t1[0], t105[0])]);
					}
					{
						t105 = R([vbslq_u32(t107[0], t74[0], t105[0])]);
					}
					let t108: R<1> = R([t105[0]]);
					let t109 = shl64(cat_w(t108, Z1), 32u64 as u32);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t109[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `row_blob`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1666d1214a624e3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<1>, x4: u32, x5: &mut [R<1>; 3]) -> R<1> {
	let mut x6: [R<2>; 4] = [Z2; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = ida10d64194e4ab8c(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t2[r], x6[t3][r])));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat(x1);
	res = i56d08e83b156600e(l, lid0, live, t5, t6, &mut x6, &mut (*x5));
	return res;
}

/// `merge_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1bdf8d2ad7e0fe8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z1;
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = i869658fcd4733343(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 48);
		let t28 = i74984a7de449e320(l, lid0, live, t27);
		let t29 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vcltq_u32(t0[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		if any(&t32) {
			let t33 = i99f166f8ee1450ae(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			ie61d2b13833c175d(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35: R<1> = R([vcltq_u32(t0[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		if any(&t36) {
			i9948c5883f741b27(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43: R<1> = R([vaddq_u32(t39[0], t42[0])]);
		let t44 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45: R<1> = R([vmulq_u32(t43[0], t44[0])]);
		let t46: R<1> = R([vcltq_u32(t0[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48 = i99f166f8ee1450ae(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			i28cdb580463f4c79(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = i99f166f8ee1450ae(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 312);
		let t55 = splat(1u32);
		let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
		let t57: R<1> = R([vmulq_u32(t51[0], t56[0])]);
		let t58: R<1> = R([vcltq_u32(t0[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		if any(&t59) {
			let t60 = i99f166f8ee1450ae(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ie8b46ff15853b96b(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i1fd60d564db8228f(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `clif_f16_size`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if231fbe045eed7da(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = id3957cb2441e3f89(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x3[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<1> = R([t6[0]]);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic4e8f11043595ce3(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t8 = i1ffe33dbef75b232(l, lid0, t5, t7, t0);
		}
		t3 = R([vbslq_u32(t5[0], t8[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if23720b491c3b6c1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [u8; 80] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	let t0 = iccf92246b536d40a(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	't1: loop {
		if !true { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		x7 = iee711960cdf35c4e(l, lid0, live, x4.as_mut_ptr() as *const u8);
		let t2 = splat(x6.wrapping_add(x7));
		let t3: R<1> = R([vcltq_u32(x1[0], t2[0])]);
		let t4 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t6) {
			let t7 = splat(x6);
			let t8: R<1> = R([vcgeq_u32(x1[0], t7[0])]);
			(*x3) = t8;
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(live[0], (*x3)[0])]);
			let t11: R<1> = R([vbicq_u32(live[0], (*x3)[0])]);
			if any(&t10) {
				let t12: R<1>;
				let t13 = bits(&t10);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 16];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t17 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), t16);
						t14[j] = t17;
					}
					t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
				} else {
					let t18: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t19 = ie713fe6cb41d6eb5(l, lid0, t10, t18);
					t12 = splat(t19);
				}
				let t20: R<1> = R([vaddq_u32(t12[0], x1[0])]);
				let t21 = splat(x6);
				let t22: R<1> = R([vsubq_u32(t20[0], t21[0])]);
				let t23: R<2>;
				let t24 = bits(&t10);
				if t24.count_ones() <= 2 {
					let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
					let mut t26 = [0u32; 32];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t29 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), t28, t25[j], 1u32);
						t26[j] = vgetq_lane_u32::<0>(t29[0]);
						t26[16 + j] = vgetq_lane_u32::<0>(t29[1]);
					}
					t23 = core::mem::transmute::<[u32; 32], R<2>>(t26);
				} else {
					let t30: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t31 = splat64(t30 as usize as u64);
					let t32 = splat(1u32);
					t23 = ifcc406ae282bdf4e(l, lid0, t10, t31, t22, t32);
				}
				let t33: R<1> = R([t23[0]]);
				t9 = R([vbslq_u32(t10[0], t33[0], t9[0])]);
			}
			{
				let t34 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t35: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				t9 = R([vbslq_u32(t11[0], t35[0], t9[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
			return res;
		}
		let t36 = splat(x6.wrapping_add(x7));
		x1 = R([vsubq_u32(x1[0], t36[0])]);
		let t37 = iccf92246b536d40a(l, lid0, live, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		if any(&live) { core::ptr::copy(t37.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		let t38 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res
}

/// `text_hex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if26bc68000b767d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([x1[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t6[0], live[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
		let t10 = x1;
		x1 = t9;
	}
	let t11: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t12: R<1> = R([vandq_u32(t11[0], live[0])]);
	if any(&t12) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t13 = live;
	loop {
		let t14: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		t13 = R([vandq_u32(t13[0], t14[0])]);
		if !any(&t13) { break; }
		let t15: R<1> = R([x1[0]]);
		let t16 = x0 + cat_w(t15, Z1);
		x4 = lda_u8(t16, t13);
		let t17 = splat(48u32);
		let t18: R<1> = R([vsubq_u32(x4[0], t17[0])]);
		let t19 = splat(10u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vandq_u32(t13[0], t20[0])]);
		let t23: R<1> = R([vbicq_u32(t13[0], t20[0])]);
		{
			let t24: R<1> = R([vsubq_u32(x4[0], t17[0])]);
			t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
		}
		{
			let t25 = splat(32u32);
			let t26: R<1> = R([vorrq_u32(x4[0], t25[0])]);
			let t27 = splat(97u32);
			let t28: R<1> = R([vsubq_u32(t26[0], t27[0])]);
			let t29 = splat(6u32);
			let t30: R<1> = R([vcltq_u32(t28[0], t29[0])]);
			let mut t31 = Z1;
			let t32: R<1> = R([vandq_u32(t23[0], t30[0])]);
			let t33: R<1> = R([vbicq_u32(t23[0], t30[0])]);
			{
				let t34: R<1> = R([vorrq_u32(x4[0], t25[0])]);
				let t35: R<1> = R([vsubq_u32(t34[0], t27[0])]);
				let t36: R<1> = R([vaddq_u32(t35[0], t19[0])]);
				t31 = R([vbslq_u32(t32[0], t36[0], t31[0])]);
			}
			{
				let t37 = splat(16u32);
				t31 = R([vbslq_u32(t33[0], t37[0], t31[0])]);
			}
			t21 = R([vbslq_u32(t23[0], t31[0], t21[0])]);
		}
		x5 = t21;
		let t38 = splat(16u32);
		let t39: R<1> = R([vceqq_u32(x5[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t39[0], t13[0])]);
		if any(&t40) {
			let t41 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t41[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t42: R<1> = R([vandq_u32(t13[0], live[0])]);
		if any(&t42) {
			let t43 = x3 * splat64(16u64);
			let t44: R<1> = R([x5[0]]);
			let t45 = t43 + cat_w(t44, Z1);
			x3 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t45[r], x3[r])));
			let t46 = lt64(splat64(4294967295u64), x3);
			let t47: R<1> = R([vandq_u32(t46[0], t13[0])]);
			if any(&t47) {
				let t48 = splat(4294967295u32);
				res = R([vbslq_u32(t13[0], t48[0], res[0])]);
				live = R([vbicq_u32(live[0], t13[0])]);
			}
		}
		let t49: R<1> = R([vandq_u32(t13[0], live[0])]);
		let t50 = splat(1u32);
		let t51: R<1> = R([vaddq_u32(x1[0], t50[0])]);
		let t52 = x1;
		x1 = t51;
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t53: R<1> = R([x3[0]]);
		res = R([vbslq_u32(live[0], t53[0], res[0])]);
		return res;
	}
	res
}

/// `layer_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if298084b9426c423(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = x0.wrapping_add((x0.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x2 = (x0.wrapping_add(444usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(392usize) as *const u64).read_unaligned() == 0u64;
	}
	if t0 {
		res = i33913ec16f0e851f(l, lid0, live, x1);
		return res;
	}
	let t1 = ie713fe6cb41d6eb5(l, lid0, live, x1);
	let t2: u32;
	if ((x2) == (2u32)) {
		t2 = 4u32;
	} else {
		t2 = 4u32;
	}
	res = t1.wrapping_add((x0.wrapping_add((x0.wrapping_add(392usize) as *const u64).read_unaligned() as usize).wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned());
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2b148b56e0cd067(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = i1949ce74b563d1ed(l, lid0, live, x0, x1, 3u32);
	x4 = i232915115eac4db6(l, lid0, live, x0, x1, 4u32, x2.wrapping_shr(7u32 as u32));
	let t0 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, x4, (x2 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32)).wrapping_mul(x3), 8u32);
	let t1 = i23d466352d98c3fc(l, lid0, live, x3);
	res = t0 & t1;
	return res;
}

/// `state_reading`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2b18105624532a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: &mut [R<2>; 3]) {
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	(*x3)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*x3)[0][r])));
	(*x3)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*x3)[1][r])));
	(*x3)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*x3)[2][r])));
	x4 = x1;
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat64(x0 as usize as u64);
		let t5 = i134db8613b1ab0de(l, lid0, t1, t4, x4);
		let t6 = iota(0u32);
		let t7 = ix_on(t1, t6);
		let t8 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t7, 80);
		let t9: R<1> = R([vceqzq_u32(t8[0])]);
		let t10: R<1> = R([vandq_u32(t1[0], t9[0])]);
		if any(&t10) {
			let t11 = t5.as_ptr() as *const u8;
			let t12 = i8c278c9b936f6208(l, lid0, t10, t11, 0u32, x2, &mut (*x3));
			let t13: R<1> = R([vmvnq_u32(t12[0])]);
			let t14: R<1> = R([vandq_u32(t10[0], t13[0])]);
			{
				(*x3)[0] = R(core::array::from_fn(|r| vbslq_u32(t14[0], t0[r], (*x3)[0][r])));
				(*x3)[1] = R(core::array::from_fn(|r| vbslq_u32(t14[0], t0[r], (*x3)[1][r])));
				(*x3)[2] = R(core::array::from_fn(|r| vbslq_u32(t14[0], t0[r], (*x3)[2][r])));
			}
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t15: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t15) {
			let t16 = ix_on(t15, t6);
			x4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17: R<1> = R([vandq_u32(t1[0], live[0])]);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
}

/// `enc_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2bb1c37882e3a77(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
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

/// `sk_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if322c36acae7367f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(32u32);
	let t1: R<1> = R([vmulq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vcltq_u32(x1[0], t0[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], t0[0], t3[0])]);
	}
	let t6: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t7 = splat(1u32);
	res = R([vsubq_u32(t6[0], t7[0])]);
	return res;
}

/// `rel_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if34c62a603e7e2dc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iae1f517d99912b43(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3509b7582be36c7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i10ec3b94461d31fe(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = if0c59a35db68ce81(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = i728c7e7170ad0adc(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `wave_filter_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if352d85262c0d3d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `merge_seal_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if35e1a0d8dddc37a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_pscan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if382b2afcdb58f9f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11_0, mut x11_4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	x6 = i31094903b6b44f74(l, lid0, splat(u32::MAX), x0);
	let t0 = Z1;
	x7 = t0;
	x8 = 0u32;
	loop {
		if !(x8 < x6) { break; }
		x9 = x2.wrapping_add(x8);
		let t1 = iota(x9);
		let t2 = splat(x6);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let t6: R<1>;
			if (4u32) == 4u32 && ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(16 * r))));
			} else {
				let mut t8 = Z1;
				if ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t12 = ix_on(t3, t11);
					t8 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x10 = t4;
		let t13 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t14 = iota(0u32);
		x11_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x11_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x9) as u64 + 15) <= u32::MAX as u64 && ((x9) as u64) >= ((x6) as u64)) {
		} else if ((x9) as u64 + 15) < ((x6) as u64) {
			let t15: R<1> = R([vcneq_u32(x10[0], t0[0])]);
			{
				let t16: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
				let t17 = splat(4u32);
				let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
				let t19 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
				let t20: R<1> = R([vaddq_u32(t19[0], t18[0])]);
				let t21 = words1(t20);
				stj_u32(t15, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t21[j] as usize * 1));
			}
			let t22: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
			let t23: R<1> = R([vaddq_u32(t22[0], x10[0])]);
			let t24 = splat(1u32);
			let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t27 = words1(t26);
			stjf_u32(t25, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
		} else {
			let t28 = splat(x6);
			let t29: R<1> = R([vcltq_u32(t1[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
			{
				let t31: R<1> = R([vcneq_u32(x10[0], t0[0])]);
				let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
				{
					let t33: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
					let t34 = splat(4u32);
					let t35: R<1> = R([vmulq_u32(t34[0], t33[0])]);
					let t36 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
					let t37: R<1> = R([vaddq_u32(t36[0], t35[0])]);
					let t38 = words1(t37);
					stj_u32(t32, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t38[j] as usize * 1));
				}
				let t39: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
				let t40: R<1> = R([vaddq_u32(t39[0], x10[0])]);
				let t41 = splat(1u32);
				let t42: R<1> = R([vsubq_u32(t40[0], t41[0])]);
				let t43: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
				let t44 = words1(t43);
				stj_u32(t30, t42, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t44[j] as usize * 1));
			}
		}
		x7 = R([vaddq_u32(x7[0], x11_4[0])]);
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 15))) {
		return;
	} else {
		let t45 = iota(x2);
		let t46: R<1> = R([vcneq_u32(t45[0], t0[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		{
			live = R([vbicq_u32(live[0], t47[0])]);
		}
		if any(&live) {
			let t48 = splat(4u32);
			let t49: R<1> = R([vmulq_u32(t48[0], x7[0])]);
			let t50 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
			let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
			let t52 = splat(x6);
			let t53 = words1(t51);
			stj_u32(live, t52, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t53[j] as usize * 1));
			let t54 = bits(&live);
			if t54 != 0 {
			    let j = 31 - t54.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(20usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x7)[j]);
			}
			let t55: R<1>;
			let t56 = bits(&live);
			let mut t57 = [0u32; 16];
			let mut t58 = t56;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = ib8f6ffb1bfcd4b89(l, lid0, splat(u32::MAX), x1);
				t57[j] = t59;
			}
			t55 = core::mem::transmute::<[u32; 16], R<1>>(t57);
			let t60 = i02d7e72dc89d77a3(l, lid0, live, x1, arg5, 1u32, t55, x7);
		}
	}
}

/// `change_rows_change_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3b8eed2f82a5110(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ie049ce0256d0e44a(l, lid0, arg0, arg2, 0i32 != 0, t15, t16, 0u64 as u64 as usize as *const u8, x9, x10, arg8, arg8_x7);
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3c5ddb872824d98(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z1; 3];
	let mut x3 = Z2;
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
		let t7 = i034dcc8d62770ea2(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let mut t12 = [0u32; 32];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[16 + j] as u64) << 32 | t10[j] as u64, (t11[16 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 32], R<2>>(t12);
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
	x5 = i7c3f3de696de4968(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t21: R<1> = R([x3[0]]);
	let t22 = splat(x6);
	x7 = R([vandq_u32(t21[0], t22[0])]);
	let mut t23 = live;
	loop {
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = R([vandq_u32(t23[0], t24[0])]);
		if !any(&t23) { break; }
		let t25: R<1>;
		let t26 = bits(&t23);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t28 = [0u32; 16];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t27[j] as usize).wrapping_mul(4)));
				t28[j] = t30;
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
			let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
			let t33 = cat_w(t31, t32);
			let t34 = splat64(x5 as usize as u64) + t33;
			let t35 = cat_w(lo(t34), hi(t34));
			t25 = i37864869d0862691(l, lid0, t23, t35);
		}
		x8 = t25;
		let t36 = Z1;
		let t37: R<1> = R([vceqq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t23[0], t37[0])]);
		{
			let t39 = splat(0i32 as u32);
			res = R([vbslq_u32(t38[0], t39[0], res[0])]);
			live = R([vbicq_u32(live[0], t38[0])]);
		}
		let t40: R<1> = R([vandq_u32(t23[0], live[0])]);
		if any(&t40) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t41 = t40;
			loop {
				let t42 = iota(x1i);
				let t43 = ix_on(t41, t42);
				let t44 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t43, 80);
				let t45 = splat(x10);
				let t46: R<1> = R([vcltq_u32(t45[0], t44[0])]);
				let t47: R<1> = R([vandq_u32(t46[0], x9[0])]);
				t41 = R([vandq_u32(t41[0], t47[0])]);
				if !any(&t41) { break; }
				let t48 = splat(1u32);
				let t49: R<1> = R([vsubq_u32(x8[0], t48[0])]);
				let t50: R<2>;
				let t51 = bits(&t41);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t49);
					let mut t53 = [0u32; 32];
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a0, t52[j], x10);
						let t56: u64 = t55 as u64;
						t53[j] = t56 as u32;
						t53[16 + j] = (t56 >> 32) as u32;
					}
					t50 = core::mem::transmute::<[u32; 32], R<2>>(t53);
				} else {
					let t57 = splat64(a0 as usize as u64);
					let t58 = splat(x10);
					t50 = ida10d64194e4ab8c(l, lid0, t41, t57, t49, t58);
				}
				let t59 = splat(x10);
				let t60 = i034dcc8d62770ea2(l, lid0, t41, x1b, x1i, x2, t59);
				let t61 = eq64(t50, t60);
				x9 = R([vbslq_u32(t41[0], t61[0], x9[0])]);
				let t62: R<1> = R([vandq_u32(t41[0], live[0])]);
				let t63 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t64: R<1> = R([vandq_u32(t40[0], x9[0])]);
			if any(&t64) {
				let t65: R<1>;
				let t66 = bits(&t64);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t68 = [0u32; 16];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), a0, t67[j]);
						t68[j] = t70 as u32;
					}
					t65 = core::mem::transmute::<[u32; 16], R<1>>(t68);
				} else {
					let t71 = splat64(a0 as usize as u64);
					t65 = icf1759c879d72208(l, lid0, t64, t71, x7);
				}
				res = R([vbslq_u32(t64[0], t65[0], res[0])]);
				live = R([vbicq_u32(live[0], t64[0])]);
			}
		}
		let t72: R<1> = R([vandq_u32(t23[0], live[0])]);
		let t73 = splat(1u32);
		let t74: R<1> = R([vaddq_u32(x7[0], t73[0])]);
		let t75 = splat(x6);
		x7 = R([vandq_u32(t74[0], t75[0])]);
		t23 = R([vandq_u32(t23[0], live[0])]);
	}
	res
}

/// `sk_label_remove`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3cde0a637646725(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<2> = t0;
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t1 = ib7c24f594b631e17(l, lid0, live, x1);
	let t2: R<1> = R([vmvnq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x3 = iff4c754c44077276(l, lid0, live, x0, x1);
		let t4 = ix_on(live, x3);
		x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t4, 16);
		let t5 = lt64(x2_w, x4);
		let mut t6 = Z2;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x2_w[r], t6[r])));
		}
		{
			t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x4[r], t6[r])));
		}
		x2_w = t6;
		let t9 = ix_on(live, x3);
		let t10 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t9, 16);
		let t11 = ne64(t10, x1);
		let t12 = eq64(x2_w, splat64(0u64));
		let t13: R<1> = R([vorrq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(2u64) * x4;
			let t16 = t15 * x2_w;
			let t17 = x2_w * x2_w;
			let t18 = t16 - t17;
			let t19 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) - t18;
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t21 = bits(&live);
			if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t20[16 + j] as u64) << 32 | t20[j] as u64); }
			let t22 = ix_on(live, x3);
			let t23 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t22, 16);
			let t24 = t23 - x2_w;
			let t25 = words1(x3);
			stj_u64(live, t24, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t25[j] as usize * 16));
			let t26 = eq64(x4, x2_w);
			let t27: R<1> = R([vandq_u32(live[0], t26[0])]);
			{
				let t28 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
				if any(&t27) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
		}
	}
}

/// `runs_nets`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3dd915c981a8c52(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(624u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `wave_gate_gate_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4512939ee01dbb1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let [mut x19, mut x20, mut x21, mut x23, mut x24] = [Z1; 5];
	let [mut x13, mut x14, mut x18] = [Z2; 3];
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
		let mut t11 = live;
		let mut t12 = Z1;
		loop {
			let mut t13 = Z1;
			x11 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
			x12 = (arg2 as *const u32).read_unaligned();
			let mut t14: bool = x12 == 4u32;
			if !t14 {
				t14 = x12 == 3u32;
			}
			if t14 {
				let t15: R<2>;
				let t16 = bits(&t11);
				if t16.count_ones() <= 2 {
					let mut t17 = [0u32; 32];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t20: u64 = t19 as usize as u64;
						t17[j] = t20 as u32;
						t17[16 + j] = (t20 >> 32) as u32;
					}
					t15 = core::mem::transmute::<[u32; 32], R<2>>(t17);
				} else {
					let t21 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t15 = splat64(t21 as usize as u64);
				}
				let t22: R<1>;
				let t23 = bits(&t11);
				if t23.count_ones() <= 2 {
					let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
					let mut t25 = [0u32; 16];
					let mut t26 = t23;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = i95883d5f5c3defea(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
						t25[j] = t27;
					}
					t22 = core::mem::transmute::<[u32; 16], R<1>>(t25);
				} else {
					t22 = i48d9789a765007c4(l, lid0, t11, t15);
				}
				let t28 = splat(4u32);
				let t29: R<1> = R([vmulq_u32(t28[0], t22[0])]);
				let t30 = splat(384u32);
				let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
				let t32 = cat_w(lo(t31), Z1);
				let t33 = i74908a7f52f26a19(l, lid0, t11, arg5, 10u32, t32);
				if !(t33) {
					t12 = R([vorrq_u32(t12[0], t11[0])]);
				}
				let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
				if any(&t34) {
					let t35: R<2>;
					let t36 = bits(&t11);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 32];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[16 + j] = (t40 >> 32) as u32;
						}
						t35 = core::mem::transmute::<[u32; 32], R<2>>(t37);
					} else {
						let t41 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					let t42 = t35 + splat64(320u64);
					let t43 = Z1;
					sta_u32(t42, t11, t43);
					if ((x12) == (3u32)) {
						t12 = R([vorrq_u32(t12[0], t11[0])]);
					}
				}
			}
			let t44: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
			if any(&t44) {
				let t45: R<2>;
				let t46 = bits(&t11);
				if t46.count_ones() <= 2 {
					let mut t47 = [0u32; 32];
					let mut t48 = t46;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t50: u64 = t49 as usize as u64;
						t47[j] = t50 as u32;
						t47[16 + j] = (t50 >> 32) as u32;
					}
					t45 = core::mem::transmute::<[u32; 32], R<2>>(t47);
				} else {
					let t51 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t45 = splat64(t51 as usize as u64);
				}
				x13 = t45;
				let t52 = addrs_w(x13, t11);
				let t53: R<2>;
				let t54 = bits(&t11);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 32];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[16 + j] = (t58 >> 32) as u32;
					}
					t53 = core::mem::transmute::<[u32; 32], R<2>>(t55);
				} else {
					let t59 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t53 = splat64(t59 as usize as u64);
				}
				x14 = t53;
				let t60 = addrs_w(x14, t11);
				let t61 = x14 + splat64(352u64);
				let t62: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
				let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
				let t64 = Z1;
				let t65: R<1> = R([vceqq_u32(t63[0], t64[0])]);
				let t66 = x14 + splat64(356u64);
				let t67: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
				let t68 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
				let t69: R<1> = R([vcneq_u32(t68[0], t64[0])]);
				let t70: R<1> = R([vorrq_u32(t65[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(t70[0], t11[0])]);
				if any(&t71) {
					t12 = R([vorrq_u32(t12[0], t11[0])]);
				}
				let t72: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
				if any(&t72) {
					let t73 = x14 + splat64(324u64);
					let t74: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(324u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76: R<1> = R([vcneq_u32(t75[0], t64[0])]);
					let t77: R<1> = R([vandq_u32(t76[0], t11[0])]);
					if any(&t77) {
						let t78 = x14 + splat64(356u64);
						let t79: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
						let t80 = splat(1u32);
						sta_u32(t78, t11, t80);
						t12 = R([vorrq_u32(t12[0], t11[0])]);
					}
					let t81: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
					if any(&t81) {
						x15 = 0i32 != 0;
						x16 = 0i32 != 0;
						x17 = 0u32;
						't82: loop {
							if !(x17 < 8u32) { break; }
							't83: {
								let t84: R<1>;
								let t85 = bits(&t11);
								if t85.count_ones() <= 2 {
									let t86 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
									let mut t87 = [0u32; 16];
									let mut t88 = t85;
									while t88 != 0 {
										let j = t88.trailing_zeros() as usize;
										t88 &= t88 - 1;
										let t89 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, x11.wrapping_mul(8u32).wrapping_add(x17));
										t87[j] = if t89 { u32::MAX } else { 0 };
									}
									t84 = core::mem::transmute::<[u32; 16], R<1>>(t87);
								} else {
									let t90 = splat(x11.wrapping_mul(8u32).wrapping_add(x17));
									t84 = i34384edc517d1117(l, lid0, t11, x13, t90);
								}
								let t91: R<1> = R([vmvnq_u32(t84[0])]);
								let t92: R<1> = R([vandq_u32(t91[0], t11[0])]);
								if any(&t92) {
									break 't83;
								}
								let t93: R<2>;
								let t94 = bits(&t11);
								if t94.count_ones() <= 2 {
									let mut t95 = [0u32; 32];
									let mut t96 = t94;
									while t96 != 0 {
										let j = t96.trailing_zeros() as usize;
										t96 &= t96 - 1;
										let t97: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
										let t98 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t97);
										let t99: u64 = t98 as usize as u64;
										t95[j] = t99 as u32;
										t95[16 + j] = (t99 >> 32) as u32;
									}
									t93 = core::mem::transmute::<[u32; 32], R<2>>(t95);
								} else {
									let t100: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
									let t101 = i23fa898e87babca6(l, lid0, t11, arg0, t100);
									t93 = splat64(t101 as usize as u64);
								}
								x18 = t93;
								let t102 = addrs_w(x18, t11);
								let t103: R<1>;
								let t104 = bits(&t11);
								if t104.count_ones() <= 2 {
									let t105 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
									let mut t106 = [0u32; 16];
									let mut t107 = t104;
									while t107 != 0 {
										let j = t107.trailing_zeros() as usize;
										t107 &= t107 - 1;
										let t108 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t105[16 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
										t106[j] = if t108 { u32::MAX } else { 0 };
									}
									t103 = core::mem::transmute::<[u32; 16], R<1>>(t106);
								} else {
									t103 = i4b7806d9e7fd4f05(l, lid0, t11, x18);
								}
								x19 = t103;
								let mut t109 = Z1;
								let t110: R<1> = R([vandq_u32(t11[0], x19[0])]);
								let t111: R<1> = R([vbicq_u32(t11[0], x19[0])]);
								if any(&t110) {
									let t112: R<1>;
									let t113 = bits(&t110);
									if t113.count_ones() <= 2 {
										let t114 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
										let mut t115 = [0u32; 16];
										let mut t116 = t113;
										while t116 != 0 {
											let j = t116.trailing_zeros() as usize;
											t116 &= t116 - 1;
											let t117 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t114[16 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8);
											t115[j] = t117;
										}
										t112 = core::mem::transmute::<[u32; 16], R<1>>(t115);
									} else {
										t112 = ifffd04008e69d207(l, lid0, t110, x18);
									}
									t109 = R([vbslq_u32(t110[0], t112[0], t109[0])]);
								}
								{
									t109 = R([vbslq_u32(t111[0], t64[0], t109[0])]);
								}
								x20 = t109;
								let mut t118 = Z1;
								let t119: R<1> = R([vandq_u32(t11[0], x19[0])]);
								let t120: R<1> = R([vbicq_u32(t11[0], x19[0])]);
								{
									let t121 = x18 + splat64(340u64);
									let t122: [usize; 16] = core::array::from_fn(|j| t102[j].wrapping_add(340u64 as u64 as usize));
									let t123 = ldj_u32(|j| (t122[j] as *const u8) as *const u8);
									t118 = R([vbslq_u32(t119[0], t123[0], t118[0])]);
								}
								{
									t118 = R([vbslq_u32(t120[0], t64[0], t118[0])]);
								}
								x21 = t118;
								x22 = 384u32.wrapping_add(8u32.wrapping_mul(x17));
								let t124 = x14 + splat64(x22.wrapping_add(4u32) as u64);
								let t125: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
								x23 = ldj_u32(|j| (t125[j] as *const u8) as *const u8);
								let t126: R<1> = R([vcgtq_u32(x21[0], t64[0])]);
								let t127: R<1> = R([vandq_u32(t126[0], t11[0])]);
								if any(&t127) {
									x16 = 1i32 != 0;
								}
								let t128: R<1> = R([vcgtq_u32(x20[0], x23[0])]);
								let t129: R<1> = R([vandq_u32(t128[0], t11[0])]);
								if any(&t129) {
									x15 = 1i32 != 0;
								}
								if ((x12) == (2u32)) {
									let t130 = x14 + splat64(x22 as u64);
									let t131: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add((x22 as u64) as u64 as usize));
									sta_u32(t130, t11, x23);
									let t132 = x14 + splat64(x22.wrapping_add(4u32) as u64);
									let t133: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
									sta_u32(t132, t11, x20);
								}
							}
							let t134 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						if ((x12) == (2u32)) {
							t12 = R([vorrq_u32(t12[0], t11[0])]);
						}
						let t135: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
						if any(&t135) {
							if x16 {
								let t136 = x14 + splat64(356u64);
								let t137: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
								let t138 = splat(2u32);
								sta_u32(t136, t11, t138);
								t12 = R([vorrq_u32(t12[0], t11[0])]);
							}
							let t139: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
							if any(&t139) {
								let t140 = x14 + splat64(364u64);
								let t141: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
								let t142 = ldj_u32(|j| (t141[j] as *const u8) as *const u8);
								let t143 = splat(1u32);
								let t144: R<1> = R([vceqq_u32(t142[0], t143[0])]);
								let t145: R<1> = R([vandq_u32(t144[0], t11[0])]);
								if any(&t145) {
									let t146 = x14 + splat64(372u64);
									let t147: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									x24 = ldj_u32(|j| (t147[j] as *const u8) as *const u8);
									let t148 = x14 + splat64(372u64);
									let t149: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									sta_u32(t148, t11, t64);
									let t150: R<1> = R([vcneq_u32(x24[0], t64[0])]);
									let t151: R<1> = R([vandq_u32(t150[0], t11[0])]);
									if any(&t151) {
										let t152 = splat(4294967295u32);
										let t153: R<1> = R([vsubq_u32(t152[0], x24[0])]);
										let t154 = x14 + splat64(368u64);
										let t155: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(368u64 as u64 as usize));
										sta_u32(t154, t11, t153);
									} else {
										let t156 = x14 + splat64(364u64);
										let t157: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
										let t158 = splat(2u32);
										sta_u32(t156, t11, t158);
									}
								} else {
									let t159 = x14 + splat64(364u64);
									let t160: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
									sta_u32(t159, t11, t64);
									if !(x15) {
										let t161 = x14 + splat64(356u64);
										let t162: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t161, t11, t143);
										t12 = R([vorrq_u32(t12[0], t11[0])]);
									}
								}
								let t163: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
								if any(&t163) {
									let t164 = x14 + splat64(352u64);
									let t165: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
									let t166 = ldj_u32(|j| (t165[j] as *const u8) as *const u8);
									let t167 = splat(1024u32);
									let t168: R<1> = R([vcgeq_u32(t166[0], t167[0])]);
									let t169: R<1> = R([vandq_u32(t168[0], t11[0])]);
									if any(&t169) {
										let t170 = x14 + splat64(356u64);
										let t171: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t170, t11, t143);
										i0d994228bff00758(l, lid0, t11, x14, arg5, 6u32);
										t12 = R([vorrq_u32(t12[0], t11[0])]);
									}
									let t172: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
									if any(&t172) {
										let t173 = x14 + splat64(352u64);
										let t174: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										let t175 = ldj_u32(|j| (t174[j] as *const u8) as *const u8);
										let t176: R<1> = R([vaddq_u32(t175[0], t143[0])]);
										let t177 = x14 + splat64(352u64);
										let t178: [usize; 16] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										sta_u32(t177, t11, t176);
									}
								}
							}
						}
					}
				}
			}
			t11 = R([vbicq_u32(t11[0], t12[0])]);
			if any(&t11) {
				let t179 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t11 = R([vandq_u32(t11[0], t179[0])]);
			}
			if !any(&t11) { break; }
		}
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = 320u32.wrapping_add(4u32.wrapping_mul((arg2.wrapping_add(8usize) as *const u32).read_unaligned()));
		if (((x26).wrapping_add(4u32)) <= ((arg5.wrapping_add((11u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			let mut t180: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t180 {
				t180 = (x25.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
			}
			let t181: u32;
			if t180 {
				t181 = 1u32;
			} else {
				t181 = 0u32;
			}
			let t182 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add((x26 as u64) as usize) as *mut u32).write_unaligned(t181);
		}
	}
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if45aa58b351fc45f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 27], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i9a35193886ec4bef(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `ch_next_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4652bc4cf01f9f1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: bool, x4: R<2>, x5: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let [mut x6, mut x10] = [Z1; 2];
	let [mut x7, mut x8, mut x11, mut x12] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = splat(4294967295u32);
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	let t2 = i974fd6e1d832a64c(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	x10 = i7ecf56055cb2881c(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4: R<1> = R([vcneq_u32(x10[0], t0[0])]);
		t3 = R([vandq_u32(t3[0], t4[0])]);
		if !any(&t3) { break; }
		let mut t5 = Z1;
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a0);
		let t8 = splat(2u32);
		x11 = i35c2d45e0abb7129(l, lid0, t3, t6, t7, x10, t8);
		let t9 = splat(3u32);
		x12 = i35c2d45e0abb7129(l, lid0, t3, t6, t7, x10, t9);
		let mut t10 = splat(if !x3 { u32::MAX } else { 0 });
		if (!(x3)) {
			let t11: R<1>;
			let t12 = bits(&t3);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let mut t17 = [0u32; 16];
				let mut t18 = t12;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = id7d7f69100d8cba3(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as i64, ((t14[16 + j] as u64) << 32 | t14[j] as u64) as i64, ((t15[16 + j] as u64) << 32 | t15[j] as u64) as i64, ((t16[16 + j] as u64) << 32 | t16[j] as u64) as i64);
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t11 = core::mem::transmute::<[u32; 16], R<1>>(t17);
			} else {
				t11 = i5a57ff17ddeab67d(l, lid0, t3, x4, x5, x11, x12);
			}
			t10 = R([vmvnq_u32(t11[0])]);
		}
		let t20: R<1> = R([vandq_u32(t3[0], t10[0])]);
		if any(&t20) {
			t5 = R([vorrq_u32(t5[0], t20[0])]);
		}
		let t21: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t5[0])]);
		if any(&t21) {
			let t22: R<1> = R([vceqq_u32(x6[0], t0[0])]);
			let t23: R<1> = R([vbicq_u32(t21[0], t22[0])]);
			let mut t24: R<1> = t22;
			if any(&t23) {
				let t25: R<1>;
				let t26 = bits(&t23);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
					let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
					let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
					let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
					let mut t31 = [0u32; 16];
					let mut t32 = t26;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = id7d7f69100d8cba3(l, lid0, splat(u32::MAX), ((t27[16 + j] as u64) << 32 | t27[j] as u64) as i64, ((t28[16 + j] as u64) << 32 | t28[j] as u64) as i64, ((t29[16 + j] as u64) << 32 | t29[j] as u64) as i64, ((t30[16 + j] as u64) << 32 | t30[j] as u64) as i64);
						t31[j] = if t33 { u32::MAX } else { 0 };
					}
					t25 = core::mem::transmute::<[u32; 16], R<1>>(t31);
				} else {
					t25 = i5a57ff17ddeab67d(l, lid0, t23, x11, x12, x7, x8);
				}
				t24 = R([vbslq_u32(t23[0], t25[0], t24[0])]);
			}
			let t34: R<1> = R([vandq_u32(t21[0], t24[0])]);
			{
				x6 = R([vbslq_u32(t34[0], x10[0], x6[0])]);
				x7 = R(core::array::from_fn(|r| vbslq_u32(t34[0], x11[r], x7[r])));
				x8 = R(core::array::from_fn(|r| vbslq_u32(t34[0], x12[r], x8[r])));
			}
		}
		let t35: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t36 = i7ecf56055cb2881c(l, lid0, t35, t2.as_ptr() as *const u8, 0u32);
		x10 = R([vbslq_u32(t35[0], t36[0], x10[0])]);
	}
	res = x6;
	return res;
}

/// `ukl_reduce64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if46d1f2ab5c86547(l: &Launch, lid0: u32, x0: u32, x1: u64, x2: u64) -> u64 {
	let mut x3: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	if ((x0) == (0u32)) {
		res = x1.wrapping_add(x2);
		return res;
	}
	x3 = (x1 as i64) < (x2 as i64);
	let t0: u64;
	if ((x0) == (1u32)) {
		let t1: u64;
		if x3 {
			t1 = x1;
		} else {
			t1 = x2;
		}
		t0 = t1;
	} else {
		let t2: u64;
		if x3 {
			t2 = x2;
		} else {
			t2 = x1;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4a548d2324559dc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 1u32;
		return res;
	}
	let t3 = splat(2048u32);
	let t4: R<1> = R([vcltq_u32(x0[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		let t6: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t7 = splat(192u32);
		let t8: R<1> = R([vorrq_u32(t7[0], t6[0])]);
		let t9 = splat(63u32);
		let t10: R<1> = R([vandq_u32(x0[0], t9[0])]);
		let t11: R<1> = R([vorrq_u32(t0[0], t10[0])]);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t13: R<1> = R([vorrq_u32(t8[0], t12[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t13[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 2u32;
		return res;
	}
	let t14 = splat(65536u32);
	let t15: R<1> = R([vcltq_u32(x0[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(t15[0], live[0])]);
	if any(&t16) {
		let t17: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
		let t18 = splat(224u32);
		let t19: R<1> = R([vorrq_u32(t18[0], t17[0])]);
		let t20: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t21 = splat(63u32);
		let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vorrq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vshlq_u32(t23[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t25: R<1> = R([vorrq_u32(t19[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(x0[0], t21[0])]);
		let t27: R<1> = R([vorrq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vshlq_u32(t27[0], vdupq_n_s32((16u32 & 31) as i32))]);
		let t29: R<1> = R([vorrq_u32(t25[0], t28[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t29[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 3u32;
		return res;
	}
	let t30: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
	let t31 = splat(240u32);
	let t32: R<1> = R([vorrq_u32(t31[0], t30[0])]);
	let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t34 = splat(63u32);
	let t35: R<1> = R([vandq_u32(t33[0], t34[0])]);
	let t36: R<1> = R([vorrq_u32(t0[0], t35[0])]);
	let t37: R<1> = R([vshlq_u32(t36[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t38: R<1> = R([vorrq_u32(t32[0], t37[0])]);
	let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
	let t40: R<1> = R([vandq_u32(t39[0], t34[0])]);
	let t41: R<1> = R([vorrq_u32(t0[0], t40[0])]);
	let t42: R<1> = R([vshlq_u32(t41[0], vdupq_n_s32((16u32 & 31) as i32))]);
	let t43: R<1> = R([vorrq_u32(t38[0], t42[0])]);
	let t44: R<1> = R([vandq_u32(x0[0], t34[0])]);
	let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
	let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((24u32 & 31) as i32))]);
	let t47: R<1> = R([vorrq_u32(t43[0], t46[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	res = 4u32;
	return res;
}

/// `cache_open_open_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4ab17efadeb6c2f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u64 = 0;
	let mut x13: bool = false;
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
		x12 = (arg2 as *const u64).read_unaligned();
		let mut t11: bool = (x11.wrapping_add(336usize) as *const u64).read_unaligned() == 0u64;
		if t11 {
			t11 = (x11.wrapping_add(328usize) as *const u64).read_unaligned() == x12;
		}
		x13 = t11;
		(x11.wrapping_add(320usize) as *mut u64).write_unaligned(64u64);
		let t12: u32;
		if x13 {
			t12 = 1u32;
		} else {
			t12 = 0u32;
		}
		(x11.wrapping_add(344usize) as *mut u64).write_unaligned(t12 as u64);
		if !(x13) {
			(x11.wrapping_add(352usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(360usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
		}
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(1u64);
	}
}

/// `fx_checked_here`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4b93a533f233704(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = a1 == 4u32;
	if t0 {
		t0 = a2 == 1u32;
	}
	if t0 {
		let mut t1: bool = x2 == 1u32;
		if t1 {
			t1 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == a3;
		}
		res = t1;
		return res;
	}
	if ((a1) == (4u32)) {
		res = x2 == 3u32;
		return res;
	}
	res = x2 == 0u32;
	return res;
}

/// `house_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4d426973962cfca(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atoms_span`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4f8b1f886891105(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1);
	res = ((x3 & (!x2.wrapping_sub(1u32))) as i32).wrapping_add((a1.wrapping_add((x3 as u64) as usize) as *const i32).read_unaligned().wrapping_mul(x2 as i32)) as u32;
	return res;
}

/// `sk_few_remove`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4ff76c662f2ffb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		if any(&t4) {
			t2 = R([vorrq_u32(t2[0], t4[0])]);
		}
		let t5: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t6[r], res[r])));
				live = R([vbicq_u32(live[0], t5[0])]);
			}
			let t7: R<1> = R([vbicq_u32(vandq_u32(t5[0], live[0]), t2[0])]);
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], res[r])));
				live = R([vbicq_u32(live[0], t7[0])]);
			}
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5155aa0a9a14fc5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_max(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `uglycl_gate_run_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if521a75392605b94(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i07c9c1b771c1a842(l, lid0, arg0);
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
							let t24 = ic9d4602055362e9e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9d4602055362e9e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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


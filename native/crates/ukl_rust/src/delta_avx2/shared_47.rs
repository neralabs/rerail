//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd3ab8cc5059a592(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z1; 2];
	let mut x12_0 = Z2;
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
		let t11 = ifbbe90139f8bcd0b(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 48);
		i9eef4f932a467fae(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `wv_own_set_chain`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd44e0b624a00982(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(40usize).wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, a0, a1, 0u32);
	x1 = (a0.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = ib46858e26e0899ab(l, lid0, live, a2, x1);
	let t2: u32 = (a2.wrapping_add((t1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x2 = iefafc038501827ae(l, lid0, live, a2, x1, t2);
	let t3 = ic848a1b9e59e9e96(l, lid0, live, a2, x2);
	let mut t4: bool = t3 != 6u32;
	if !t4 {
		t4 = if0ed75b927b07bcc(l, lid0, live, a2, x2);
	}
	if t4 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t5 = i45f0b33370fd0a0b(l, lid0, live, a2, x2);
	x3 = i0eef5517b0747716(l, lid0, live, a3, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		t8 = R([vbslq_u32(t9[0], t6[0], t8[0])]);
	}
	if any(&t10) {
		let t11: R<1>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(40usize), t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			let t17 = splat64(a3 as usize as u64);
			t11 = i5c6150a3302bb63d(l, lid0, t10, t17, x0.wrapping_add(40usize), x3);
		}
		t8 = R([vbslq_u32(t10[0], t11[0], t8[0])]);
	}
	x4 = t8;
	let t18: R<1> = R([vcneq_u32(x4[0], t6[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	let mut t20: R<1> = t18;
	if any(&t19) {
		let t21 = splat(a4.wrapping_mul(8u32));
		let t22: R<1> = R([vaddq_u32(t21[0], x4[0])]);
		let t23: R<1>;
		let t24 = bits(&t19);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
			let mut t26 = [0u32; 8];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), a3, t25[j]);
				t26[j] = if t28 { u32::MAX } else { 0 };
			}
			t23 = core::mem::transmute::<[u32; 8], R<1>>(t26);
		} else {
			let t29 = splat64(a3 as usize as u64);
			t23 = i34384edc517d1117(l, lid0, t19, t29, t22);
		}
		t20 = R([vbslq_u32(t19[0], t23[0], t20[0])]);
	}
	res = t20;
	return res;
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd78f41517331159(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(336u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = words1(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `state_reading`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd8153662452cf2e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: &mut [R<2>; 3]) {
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
		let t5 = i6822bfd85dc4834e(l, lid0, t1, t4, x4);
		let t6 = iota(0u32);
		let t7 = ix_on(t1, t6);
		let t8 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t7, 80);
		let t9: R<1> = R([vceqzq_u32(t8[0])]);
		let t10: R<1> = R([vandq_u32(t1[0], t9[0])]);
		if any(&t10) {
			let t11 = t5.as_ptr() as *const u8;
			let t12 = i1e937a357e1f6b5d(l, lid0, t10, t11, 0u32, x2, &mut (*x3));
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

/// `wave_filter_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddaebe3e2d5d900a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide03f4a4ce2de1df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 80] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x2 = [0u8; 80];
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1.wrapping_add((t0 as u64) as usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t1 = i69f60da5feb217b2(l, lid0, live, x1, a0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned((t1.as_ptr().wrapping_add(60usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut bool).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32);
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u8, 48); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `ix_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide2c47bc9dc87c6e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x8, mut x9, mut x11, mut x14, mut x15] = [Z1; 8];
	let [mut x6, mut x7, mut x12, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t1, 120);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t4, 120);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 120);
		let t12: R<1> = R([vcgeq_u32(x3[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		if any(&t13) {
			let t14 = ix_on(t13, t0);
			let t15 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 120);
			let t16 = ix_on(t13, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t16, 120);
			let t18: R<1> = R([vsubq_u32(x3[0], t17[0])]);
			let t19: R<1>;
			let t20 = bits(&t13);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t15);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = t25;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				t19 = i501176d0a0a78123(l, lid0, t13, t15, t18);
			}
			x5 = t19;
			let t26 = ix_on(t13, t0);
			let t27 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t26, 120);
			let mut t28x = [0u32; 8];
			let mut t28y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t28x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t28y.as_mut_ptr().add(8 * r), t27[r]); }
			for j in 0..8 { t28x[j] = (t28x[j] as u32).checked_rem(t28y[j] as u32).unwrap_or(0) as u32; }
			let t29: R<1> = R([vld1q_u32(t28x.as_ptr().add(0))]);
			x6 = i4cd95ba07ee93992(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t29, x5);
			let t30 = ix_on(t13, t0);
			let t31 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t30, 120);
			let mut t32x = [0u32; 8];
			let mut t32y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t32x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t32y.as_mut_ptr().add(8 * r), t31[r]); }
			for j in 0..8 { t32x[j] = (t32x[j] as u32).checked_rem(t32y[j] as u32).unwrap_or(0) as u32; }
			let t33: R<1> = R([vld1q_u32(t32x.as_ptr().add(0))]);
			x7 = i4cd95ba07ee93992(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t33, x5);
			let t34 = ne64(x6, x7);
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t13[0], t34[0])]);
			let t37: R<1> = R([vbicq_u32(t13[0], t34[0])]);
			{
				let t38 = lt64s(x6, x7);
				let t39: R<1> = R([vshrq_n_u32::<31>(t38[0])]);
				t35 = R([vbslq_u32(t36[0], t39[0], t35[0])]);
			}
			{
				let t40: R<1> = R([vcltq_u32(x1[0], x2[0])]);
				let t41: R<1> = R([vshrq_n_u32::<31>(t40[0])]);
				t35 = R([vbslq_u32(t37[0], t41[0], t35[0])]);
			}
			let t42: R<1> = R([vtstq_u32(t35[0], t35[0])]);
			res = R([vbslq_u32(t13[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t43 = ix_on(live, t0);
			let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 120);
			let t45: R<1> = R([vcgeq_u32(x3[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			if any(&t46) {
				let t47 = ix_on(t46, t0);
				let t48 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t47, 120);
				let t49 = splat(120u32);
				let t50: R<1> = R([vmulq_u32(x3[0], t49[0])]);
				x8 = R([vaddq_u32(t48[0], t50[0])]);
				let t51 = ix_on(t46, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t51, 120);
				let t53 = Z1;
				let t54: R<1> = R([vaddq_u32(x8[0], t53[0])]);
				let t55: R<1> = R([t54[0]]);
				let t56 = t52 + cat_w(t55, Z1);
				x9 = lda_u32(t56, t46);
				x10 = 0u32;
				let mut t57 = t46;
				loop {
					let t58 = splat(x10);
					let t59: R<1> = R([vcltq_u32(t58[0], x9[0])]);
					t57 = R([vandq_u32(t57[0], t59[0])]);
					if !any(&t57) { break; }
					let t60 = ix_on(t57, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 120);
					let t62: R<1> = R([x8[0]]);
					let t63 = t61 + cat_w(t62, Z1);
					let t64 = t63 + splat64(8u64);
					let t65 = t64 + splat64(2u32.wrapping_mul(x10) as u64);
					x11 = lda_u16(t65, t57);
					let t66 = ix_on(t57, t0);
					let t67 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t66, 120);
					let mut t68x = [0u32; 8];
					let mut t68y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t68x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t68y.as_mut_ptr().add(8 * r), t67[r]); }
					for j in 0..8 { t68x[j] = (t68x[j] as u32).checked_rem(t68y[j] as u32).unwrap_or(0) as u32; }
					let t69: R<1> = R([vld1q_u32(t68x.as_ptr().add(0))]);
					x12 = i4cd95ba07ee93992(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t69, x11);
					let t70 = ix_on(t57, t0);
					let t71 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t70, 120);
					let mut t72x = [0u32; 8];
					let mut t72y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t72x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t72y.as_mut_ptr().add(8 * r), t71[r]); }
					for j in 0..8 { t72x[j] = (t72x[j] as u32).checked_rem(t72y[j] as u32).unwrap_or(0) as u32; }
					let t73: R<1> = R([vld1q_u32(t72x.as_ptr().add(0))]);
					x13 = i4cd95ba07ee93992(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t73, x11);
					let t74 = ne64(x12, x13);
					let t75: R<1> = R([vandq_u32(t57[0], t74[0])]);
					{
						let t76 = lt64s(x12, x13);
						res = R([vbslq_u32(t75[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t75[0])]);
					}
					let t77: R<1> = R([vandq_u32(t57[0], live[0])]);
					let t78 = x10;
					x10 = x10.wrapping_add(1u32);
					t57 = R([vandq_u32(t57[0], live[0])]);
				}
				let t79: R<1> = R([vandq_u32(t46[0], live[0])]);
				if any(&t79) {
					let t80: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(t79[0], t80[0], res[0])]);
					live = R([vbicq_u32(live[0], t79[0])]);
				}
			}
			if any(&live) {
				let t81 = ix_on(live, t0);
				let t82 = ld_u64(x0b as *const u8, t81, 120);
				let t83 = ix_on(live, t0);
				let t84 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 120);
				let t85 = splat(8u32);
				let t86: R<1> = R([vmulq_u32(t85[0], x1[0])]);
				let t87: R<1> = R([vaddq_u32(t84[0], t86[0])]);
				let t88: R<1> = R([t87[0]]);
				let t89 = t82 + cat_w(t88, Z1);
				let t90 = lda_u64(t89, live);
				let t91: R<1> = R([t90[0]]);
				let t92 = ix_on(live, t0);
				let t93 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t92, 120);
				x14 = R([vandq_u32(t91[0], t93[0])]);
				let t94 = ix_on(live, t0);
				let t95 = ld_u64(x0b as *const u8, t94, 120);
				let t96 = ix_on(live, t0);
				let t97 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t96, 120);
				let t98: R<1> = R([vmulq_u32(t85[0], x2[0])]);
				let t99: R<1> = R([vaddq_u32(t97[0], t98[0])]);
				let t100: R<1> = R([t99[0]]);
				let t101 = t95 + cat_w(t100, Z1);
				let t102 = lda_u64(t101, live);
				let t103: R<1> = R([t102[0]]);
				let t104 = ix_on(live, t0);
				let t105 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t104, 120);
				x15 = R([vandq_u32(t103[0], t105[0])]);
				let t106: R<1> = R([vcneq_u32(x14[0], x15[0])]);
				let t107: R<1> = R([vandq_u32(live[0], t106[0])]);
				{
					let t108: R<1> = R([vcltq_u32(x14[0], x15[0])]);
					res = R([vbslq_u32(t107[0], t108[0], res[0])]);
					live = R([vbicq_u32(live[0], t107[0])]);
				}
				if any(&live) {
					let t109: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(live[0], t109[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide9609e8fea1c079(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x3 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, 3u32);
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x4 = id5fca817e27ac488(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = id54357cdfcf8d192(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = i021962cfc8765814(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `ch_fn_state`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideae9293810efeb0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: R<1>, x8: &mut R<1>, x9: &mut R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let [mut x11, mut x13] = [Z1; 2];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
	(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
	x10 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x10);
		let t3: R<1> = R([vcltq_u32(t2[0], x7[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat64(x1 as usize as u64);
		let t5 = splat(x10);
		x11 = i0175418bf2e0ec54(l, lid0, t1, x0, t4, x4, x5, x6, t5);
		x12 = splat64(0i64 as u64);
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vceqq_u32(x11[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t1[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t1[0], t7[0])]);
		{
			t8 = R([vbslq_u32(t9[0], t0[0], t8[0])]);
		}
		if any(&t10) {
			let t11 = cat_w(lo(x11), Z1);
			let t12 = i4b76c1719a32b096(l, lid0, t10, x0, x4, t11, &mut x12);
			t8 = R([vbslq_u32(t10[0], t12[0], t8[0])]);
		}
		x13 = t8;
		let t13 = splat(4u32);
		let t14: R<1> = R([vceqq_u32(x13[0], t13[0])]);
		let t15 = splat(5u32);
		let t16: R<1> = R([vceqq_u32(x13[0], t15[0])]);
		let t17: R<1> = R([vorrq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t1[0], t17[0])]);
		if any(&t18) {
			let t19 = splat(1u32.wrapping_shl(x10 as u32));
			let t20: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t19[0])]);
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t18[0], t20[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
		}
		let t21: R<1> = R([vbicq_u32(t1[0], t17[0])]);
		if any(&t21) {
			let t22 = splat(1u32);
			let t23: R<1> = R([vceqq_u32(x13[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t21[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26: R<1>;
				let t27 = bits(&t24);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let mut t31 = [0u32; 8];
					let mut t32 = t27;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t28[j], t29[j], ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64);
						t31[j] = t33;
					}
					t26 = core::mem::transmute::<[u32; 8], R<1>>(t31);
				} else {
					t26 = i942dc814623c258a(l, lid0, t24, x1, x2, x3, x12);
				}
				let t34: R<1> = R([vcneq_u32(t26[0], t6[0])]);
				t25 = R([vbslq_u32(t24[0], t34[0], t25[0])]);
			}
			let t35: R<1> = R([vandq_u32(t21[0], t25[0])]);
			if any(&t35) {
				let t36 = splat(1u32.wrapping_shl(x10 as u32));
				let t37: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t36[0])]);
				(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t35[0], t37[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
			}
			let t38: R<1> = R([vbicq_u32(t21[0], t25[0])]);
			if any(&t38) {
				let t39 = splat(6u32);
				let t40: R<1> = R([vceqq_u32(x13[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(t38[0], t40[0])]);
				if any(&t41) {
					let t42 = splat(1u32.wrapping_shl(x10 as u32));
					let t43: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
					(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t41[0], t43[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
				}
				let t44: R<1> = R([vbicq_u32(t38[0], t40[0])]);
				if any(&t44) {
					let t45: R<1> = R([vceqq_u32(x13[0], t0[0])]);
					let t46 = splat(x10.wrapping_add(1u32));
					let t47: R<1> = R([vcltq_u32(t46[0], x7[0])]);
					let t48: R<1> = R([vandq_u32(t45[0], t47[0])]);
					let t49: R<1> = R([vandq_u32(t44[0], t48[0])]);
					{
						let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t49[0], t50[0], res[0])]);
						live = R([vbicq_u32(live[0], t49[0])]);
					}
				}
			}
		}
		let t51: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t52 = x10;
		x10 = x10.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t53 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t53[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `po_kf`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideb53d7c30006c60(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
    let a8: u64 = (x1.wrapping_add(64usize) as *const u64).read_unaligned();
	let mut x2_0: *const u8 = core::ptr::null();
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
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = if6753cef51633a2d(l, lid0, live, a0);
	x2_12 = if6753cef51633a2d(l, lid0, live, a1);
	x2_16 = if6753cef51633a2d(l, lid0, live, a2);
	x2_20 = if6753cef51633a2d(l, lid0, live, a3);
	x2_24 = if6753cef51633a2d(l, lid0, live, a4);
	x2_28 = if6753cef51633a2d(l, lid0, live, a5);
	x2_32 = if6753cef51633a2d(l, lid0, live, a6);
	x2_36 = if6753cef51633a2d(l, lid0, live, a7);
	x2_40 = if6753cef51633a2d(l, lid0, live, a8);
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `phase_dscan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idec5723a36beba07(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let t0 = i31094903b6b44f74(l, lid0, splat(u32::MAX), x0);
	x5 = t0.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	let t1 = splat64(0u64);
	x6 = t1;
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = x2.wrapping_add(x7);
		let t2 = iota(x8);
		let t3 = splat(x5);
		let t4: R<1> = R([vcltq_u32(t2[0], t3[0])]);
		let mut t5 = Z2;
		let t6: R<1> = R([vmvnq_u32(t4[0])]);
		if any(&t4) {
			let t7: R<2>;
			if (8u32) == 8u32 && ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
				let t8 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
				let t9 = vld2q_u32((t8 as *const u32).add(0));
				t7 = R([t9.0, t9.1]);
			} else {
				let mut t10 = Z2;
				if ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
					let t11 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
					let t12 = (8u32 as usize) * 1;
					t10 = ldj_u64(|j| t11.add(j * t12) as *const u8);
				} else {
					let t13: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
					let t14 = ix_on(t4, t13);
					t10 = ld_u64((x1 as *const *const u8).read_unaligned() as *const u8, t14, 1);
				}
				t7 = t10;
			}
			t5 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t5[r])));
		}
		{
			t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t1[r], t5[r])));
		}
		x9 = t5;
		let t15 = i39744ced93c9e87a(l, lid0, x9, x2, x3, arg8_x4);
		let t16 = iota(0u32);
		x10_0 = ld_u64((t15.as_ptr() as *const u8) as *const u8, t16, 16);
		x10_8 = ld_u64((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 16);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x5) as u64)) {
		} else if ((x8) as u64 + 7) < ((x5) as u64) {
			let t17 = x6 + x10_0;
			let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t19 = words1(t18);
			stjf_u64(t17, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t19[j] as usize * 1));
		} else {
			let t20 = splat(x5);
			let t21: R<1> = R([vcltq_u32(t2[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				let t23 = x6 + x10_0;
				let t24: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
				let t25 = words1(t24);
				stj_u64(t22, t23, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t25[j] as usize * 1));
			}
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t26 = iota(x2);
		let t27 = Z1;
		let t28: R<1> = R([vcneq_u32(t26[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			live = R([vbicq_u32(live[0], t29[0])]);
		}
		if any(&live) {
			let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
			let t31 = bits(&live);
			if t31 != 0 { let j = 31 - t31.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned((t30[8 + j] as u64) << 32 | t30[j] as u64); }
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
			let t33 = bits(&live);
			if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add(40usize) as *mut u64).write_unaligned((t32[8 + j] as u64) << 32 | t32[j] as u64); }
		}
	}
}

/// `wv_up`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idec9c905c7ea2213(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 7u32;
	}
	res = t0;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idef97bed62a3b2ea(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i50cdba0299d59b78(l, lid0, live, x0, x1, x2);
	let t1 = ib9484c2bb8693485(l, lid0, live, x0, t0);
	res = ic3ca8016af313954(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `wave_gate_lowest_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf0c3122fb3f3a04(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11: R<1>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(8 * r))));
		} else {
			let mut t13 = Z1;
			if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x11 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		let t18 = splat(1u32);
		let t19: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		if any(&t20) {
			let t21: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
				let t22 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t21 = R(core::array::from_fn(|r| vld1q_u32((t22 as *const u32).add(8 * r))));
			} else {
				let mut t23 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
					let t24 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t25 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t23 = ldj_u32(|j| t24.add(j * t25) as *const u8);
				} else {
					let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t27 = ix_on(t20, t26);
					t23 = ld_u32(x11 as *const u8, t27, 1);
				}
				t21 = t23;
			}
			let t28 = splat(4294967295u32);
			let t29: R<1> = R([vsubq_u32(t28[0], t21[0])]);
			let t30 = splat64(x11.wrapping_add(372usize) as usize as u64);
			let t31 = i44b6f6fa60418a4c(l, lid0, t20, t30, t29);
		}
	}
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf11481dc9cc4bc3(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie1995a3baf1b8460(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `phase_enckeys`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf2c20ffcb6351a4(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z1; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z2; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x3 = R([vandq_u32(t8[0], vdupq_n_u32(1u32))]);
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 192);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(8 * r), t10[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	x4 = R([vshlq_u32(t12[0], vdupq_n_s32(-1))]);
	let t13 = idc2914815d225fed(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = R([vmulq_u32(x2[0], t14[0])]);
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	x7 = i64966da535ac2d9c(l, lid0, live, t17, t18);
	let t19: R<1> = R([vcgeq_u32(x6[0], x7[0])]);
	let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
	{
		live = R([vbicq_u32(live[0], t20[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		x8 = iad16421a90c3c03b(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
		let t26 = iad16421a90c3c03b(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = i8173a8c2b63de0e2(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29: R<1> = R([vcgtq_u32(x6[0], t21[0])]);
		let mut t30 = Z2;
		let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
		let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
		if any(&t31) {
			let t33: R<1> = R([vsubq_u32(x6[0], t24[0])]);
			let t34 = iad16421a90c3c03b(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t34[r], t30[r])));
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t35[r], t30[r])));
		}
		x12 = t30;
		let t36 = i657546445d0f8f16(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i80c55c8148687ae7(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39: R<1> = R([vcltq_u32(x16[0], x7[0])]);
			t38 = R([vandq_u32(t38[0], t39[0])]);
			if !any(&t38) { break; }
			x17 = iad16421a90c3c03b(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z2;
			let t42: R<1> = R([vandq_u32(t38[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(t38[0], t40[0])]);
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t42[0], x17[r], t41[r])));
			}
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t43[0], x10[r], t41[r])));
			}
			x10 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t41[r], x10[r])));
			let t44 = lt64s(x11, x17);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t38[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t38[0], t44[0])]);
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], x17[r], t45[r])));
			}
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], x11[r], t45[r])));
			}
			x11 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t45[r], x11[r])));
			let t48: R<1> = R([vceqq_u32(x16[0], t21[0])]);
			let t49 = ne64(x17, x12);
			let t50: R<1> = R([vorrq_u32(t48[0], t49[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(t38[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(t38[0], t50[0])]);
			{
				t51 = R([vbslq_u32(t52[0], t24[0], t51[0])]);
			}
			{
				t51 = R([vbslq_u32(t53[0], t21[0], t51[0])]);
			}
			let t54: R<1> = R([vaddq_u32(x15[0], t51[0])]);
			x15 = R([vbslq_u32(t38[0], t54[0], x15[0])]);
			x12 = x17;
			let t55 = i07eca2b3f0d3f7ef(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 8];
			let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x13_0);
			let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x13_8);
			for j in 0..8 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = ie5f5838863ebcebd(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t61[r], x13_0[r])));
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t63[r], x13_8[r])));
			let mut t64 = [[0u8; 16]; 8];
			let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x14_0);
			let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x14_8);
			for j in 0..8 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[8 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i4f997f839de025cb(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t69[r], x14_0[r])));
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t71[r], x14_8[r])));
			let t72: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t73: R<1> = R([vaddq_u32(x16[0], t24[0])]);
			let t74 = x16;
			x16 = t73;
		}
		x19 = ibb7674d75d83d8a0(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t75, 192);
		let t77: R<1> = R([x19[0]]);
		let t78 = t76 + cat_w(t77, Z1);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t79, 192);
		let t81 = splat(8u32);
		let t82: R<1> = R([vaddq_u32(x19[0], t81[0])]);
		let t83: R<1> = R([t82[0]]);
		let t84 = t80 + cat_w(t83, Z1);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t85, 192);
		let t87 = splat(16u32);
		let t88: R<1> = R([vaddq_u32(x19[0], t87[0])]);
		let t89: R<1> = R([t88[0]]);
		let t90 = t86 + cat_w(t89, Z1);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t91, 192);
		let t93 = splat(24u32);
		let t94: R<1> = R([vaddq_u32(x19[0], t93[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96 = t92 + cat_w(t95, Z1);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t97, 192);
		let t99 = splat(32u32);
		let t100: R<1> = R([vaddq_u32(x19[0], t99[0])]);
		let t101: R<1> = R([t100[0]]);
		let t102 = t98 + cat_w(t101, Z1);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t103, 192);
		let t105 = splat(40u32);
		let t106: R<1> = R([vaddq_u32(x19[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t104 + cat_w(t107, Z1);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t109, 192);
		let t111 = splat(56u32);
		let t112: R<1> = R([vaddq_u32(x19[0], t111[0])]);
		let t113: R<1> = R([t112[0]]);
		let t114 = t110 + cat_w(t113, Z1);
		sta_u32(t114, live, x15);
	}
}

/// `ukl_atomic_cas`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf5b6583818d6bfe(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfc4a587615c9eb8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i5ed71a725af5884e(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = ib450a0b110bca58b(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `house_probe_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfdbaeec18779609(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z1; 6];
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
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = id6cb6480bc2e3961(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	let t15 = Z1;
	x20 = t15;
	x21 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i019acdb48b6fd670(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z1;
		let t21: R<1> = R([vmvnq_u32(t19[0])]);
		{
			let t22 = splat(1u32);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t21[0], t15[0], t20[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27 = i019acdb48b6fd670(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t23[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t23[0], t27[0])]);
		{
			let t31 = splat(1u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			t28 = R([vbslq_u32(t30[0], t15[0], t28[0])]);
		}
		let t32: R<1> = R([vaddq_u32(x20[0], t28[0])]);
		x20 = R([vbslq_u32(t23[0], t32[0], x20[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = i5e3ec8b09dba24e5(l, lid0, t37, t38, x20);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44: R<1> = t43;
		if any(&t43) {
			let t45 = i019acdb48b6fd670(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = R([vbslq_u32(t43[0], t45[0], t44[0])]);
		}
		let mut t46 = Z1;
		let t47: R<1> = R([vmvnq_u32(t44[0])]);
		{
			let t48 = splat(1u32);
			t46 = R([vbslq_u32(t44[0], t48[0], t46[0])]);
		}
		{
			t46 = R([vbslq_u32(t47[0], t15[0], t46[0])]);
		}
		x27 = t46;
		let t49 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
		if any(&t53) {
			let t54 = splat(x23);
			let t55: R<1> = R([vaddq_u32(t54[0], x24[0])]);
			x29 = R([vaddq_u32(t55[0], x28_0[0])]);
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<2>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
				} else {
					t56 = i762bee3b00dd7ed0(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
					let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					let t67 = splat(x30);
					ieada0311f9031904(l, lid0, t53, t66, x29, t67, t56);
				}
				let t68 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t69: R<2>;
				let t70 = bits(&t53);
				if t70.count_ones() <= 2 {
					let mut t71 = [0u32; 16];
					let mut t72 = t70;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[8 + j] = (t74 >> 32) as u32;
					}
					t69 = core::mem::transmute::<[u32; 16], R<2>>(t71);
				} else {
					let t75 = splat64(x16 as usize as u64);
					let t76 = splat(x31);
					t69 = ida10d64194e4ab8c(l, lid0, t53, t75, t41, t76);
				}
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
					let t79 = core::mem::transmute::<R<2>, [u32; 16]>(t69);
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t78[j], 4u32.wrapping_add(x31), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64);
					}
				} else {
					let t81 = splat64(x18 as usize as u64);
					let t82 = splat(4u32.wrapping_add(x31));
					ieada0311f9031904(l, lid0, t53, t81, x29, t82, t69);
				}
				let t83 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t84 = splat64(x18 as usize as u64);
			let t85 = splat(1i32 as u32);
			i1795bd3a2d78c4bf(l, lid0, t53, t84, x29, t85);
		}
		if (((x26) as u64 + 7) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 7) < ((x19) as u64) {
			let t86: R<1> = R([vcneq_u32(x27[0], t15[0])]);
			let t87 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t88: R<1> = R([vandq_u32(t86[0], t87[0])]);
			let mut t89 = Z1;
			let t90: R<1> = R([vmvnq_u32(t88[0])]);
			{
				let t91 = splat(1u32);
				t89 = R([vbslq_u32(t88[0], t91[0], t89[0])]);
			}
			{
				t89 = R([vbslq_u32(t90[0], t15[0], t89[0])]);
			}
			let t92: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t93 = words1(t92);
			stjf_u32(t89, |j| (x17 as *mut u8).add(t93[j] as usize * 1));
		} else {
			let t94 = splat(x19);
			let t95: R<1> = R([vcltq_u32(t41[0], t94[0])]);
			let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
			{
				let t97: R<1> = R([vcneq_u32(x27[0], t15[0])]);
				let t98 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
				let mut t100 = Z1;
				let t101: R<1> = R([vandq_u32(t96[0], t99[0])]);
				let t102: R<1> = R([vbicq_u32(t96[0], t99[0])]);
				{
					let t103 = splat(1u32);
					t100 = R([vbslq_u32(t101[0], t103[0], t100[0])]);
				}
				{
					t100 = R([vbslq_u32(t102[0], t15[0], t100[0])]);
				}
				let t104: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t105 = words1(t104);
				stj_u32(t96, t100, |j| (x17 as *mut u8).add(t105[j] as usize * 1));
			}
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `intern_made_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfff1eee344f3085(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16 = [0u8; 24];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i2854445ffed4a333(l, lid0, live, t11);
		x13 = (x11.wrapping_add(320usize) as *const u32).read_unaligned();
		x14 = (x11.wrapping_add(324usize) as *const u32).read_unaligned();
		't13: loop {
			if !(x14 < x13) { break; }
			't14: {
				x15 = 384u32.wrapping_add(16u32.wrapping_mul(x14));
				let mut t15: bool = (x11.wrapping_add((x15 as u64) as usize) as *const u64).read_unaligned() != 18446744073709551615u64;
				if !t15 {
					let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t17 = ifa4348aa083c0079(l, lid0, live, x11, t16, x14, x16.as_mut_ptr() as *const u8);
					t15 = !t17;
				}
				if t15 {
					break 't14;
				}
				let t18 = id501e3f612268da6(l, lid0, live, t12.as_ptr(), x16.as_mut_ptr() as *const u8);
				let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
				let t20 = bits(&live);
				if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x11.wrapping_add((x15 as u64) as usize) as *mut u64).write_unaligned((t19[j] as usize).wrapping_mul(1) as u64); }
			}
			let t21 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		(x11.wrapping_add(324usize) as *mut u32).write_unaligned(x13);
	}
}

/// `consolidate_encruns_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie00cd28cbe8013c3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ifbbe90139f8bcd0b(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafca8c0ebc765a3d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i477e4a880154bc6a(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `probe_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0a18a9e35a63ef1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32, x3: R<2>) -> [[u8; 200]; 8] {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i834f346c3d6670a6(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64(x2 as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `docs_seal`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `phase_encplan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0d31b64b0546340(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, arg5: *const u8) {
	let mut x18 = [0u8; 64];
	let mut x19 = [0u8; 64];
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let [mut x9, mut x29] = [Z1; 2];
	let [mut x25, mut x26, mut x24_0, mut x24_8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(32usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
	((x0.wrapping_add(80usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(80usize).wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(0u32);
	((x0.wrapping_add(80usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(80usize).wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < (x0.wrapping_add(80usize).wrapping_add(76usize) as *const u32).read_unaligned()) { break; }
		x5 = 0u32;
		loop {
			if !(x5 < 2u32) { break; }
			let t0 = i5bbb94840f076e1b(l, lid0, live, x0.wrapping_add(80usize), x4, x5);
			let t1 = i99c9e386671eeeeb(l, lid0, live, x0.wrapping_add(80usize), x4, x5);
			ib1c3f76b22b891c5(l, lid0, live, x0, t0.as_ptr(), t1);
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = (x1.wrapping_add(392usize) as *const u64).read_unaligned() as u32;
	if (((x0.wrapping_add(80usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		x7 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(8u32), 4u32);
		x8 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(if x8 < (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
					t8[j] = t10;
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				let t11 = idbd574e8f70b9cd0(l, lid0, t4, x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
				t6 = splat(t11);
			}
			x9 = t6;
			x10 = 0u32;
			let mut t12 = t4;
			loop {
				let t13 = splat(if x10 < (x0.wrapping_add(80usize).wrapping_add(96usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t12 = R([vandq_u32(t12[0], t13[0])]);
				if !any(&t12) { break; }
				let t14 = splat(x10.wrapping_mul(64u32));
				let t15: R<1> = R([vaddq_u32(x9[0], t14[0])]);
				let t16: R<1>;
				let t17 = bits(&t12);
				if t17.count_ones() <= 2 {
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x8, x10, 0u32);
						t18[j] = t20;
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
				} else {
					let t21 = ie943971df8d11813(l, lid0, t12, x0.wrapping_add(80usize), x8, x10, 0u32);
					t16 = splat(t21);
				}
				let t22 = i612216985ae4b04f(l, lid0, t12, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t16);
				let t23 = Z1;
				let t24 = if8019d6e66fbc845(l, lid0, t12, x1, x0.wrapping_add(80usize), t15, t22.as_ptr(), t23, x8, t23, x10, arg5);
				let t25: R<1> = R([vmvnq_u32(t24[0])]);
				let t26: R<1> = R([vandq_u32(t12[0], t25[0])]);
				{
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				let t27: R<1> = R([vandq_u32(t12[0], live[0])]);
				let t28 = x10;
				x10 = x10.wrapping_add(1u32);
				t12 = R([vandq_u32(t12[0], live[0])]);
			}
			let t29: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t30 = x8;
			x8 = x8.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			return;
		}
	}
	if any(&live) {
		x11 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(32u32), 8u32);
		x12 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(40u32), 8u32);
		x13 = 0u32;
		let mut t31 = live;
		loop {
			let t32 = splat(if x13 < (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t31 = R([vandq_u32(t31[0], t32[0])]);
			if !any(&t31) { break; }
			let mut t33 = Z1;
			x14 = x11.wrapping_add(x13.wrapping_mul(136u32));
			if (((x0.wrapping_add(80usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (3u32)) {
				x15 = (x0.wrapping_add(80usize).wrapping_add(76usize) as *const u32).read_unaligned().wrapping_add(x13);
				let t34: R<1>;
				let t35 = bits(&t31);
				if t35.count_ones() <= 2 {
					let mut t36 = [0u32; 8];
					let mut t37 = t35;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
						t36[j] = t38;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
				} else {
					let t39 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(80usize), x13, 0u32, 0u32);
					t34 = splat(t39);
				}
				let t40 = i6ce02311172e468e(l, lid0, t31, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t34);
				let t41: R<1>;
				let t42 = bits(&t31);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 8];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
						let t46 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), t45, 0u32, 0u32);
						t43[j] = t46;
					}
					t41 = core::mem::transmute::<[u32; 8], R<1>>(t43);
				} else {
					let t47: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
					let t48 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(80usize), t47, 0u32, 0u32);
					t41 = splat(t48);
				}
				let t49 = splat(56u32);
				let t50: R<1> = R([vaddq_u32(t41[0], t49[0])]);
				let t51 = ix_on(t31, t50);
				let t52 = ld_u32((x0.wrapping_add(80usize) as *const *const u8).read_unaligned() as *const u8, t51, 1);
				let t53 = i5adaee2aacec7037(l, lid0, t31, t40.as_ptr(), t52);
				let t54 = iota(0u32);
				let t55 = ix_on(t31, t54);
				let t56 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t55, 64);
				let t57 = splat(5u32);
				let t58: R<1> = R([vceqq_u32(t56[0], t57[0])]);
				let mut t59 = Z1;
				let t60: R<1> = R([vandq_u32(t31[0], t58[0])]);
				let t61: R<1> = R([vbicq_u32(t31[0], t58[0])]);
				{
					let t62 = splat(2u32);
					t59 = R([vbslq_u32(t60[0], t62[0], t59[0])]);
				}
				{
					let t63 = Z1;
					t59 = R([vbslq_u32(t61[0], t63[0], t59[0])]);
				}
				let t64 = ix_on(t31, t54);
				let t65 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t64, 64);
				let t66: R<1> = R([vceqq_u32(t65[0], t57[0])]);
				let mut t67 = Z1;
				let t68: R<1> = R([vandq_u32(t31[0], t66[0])]);
				let t69: R<1> = R([vbicq_u32(t31[0], t66[0])]);
				{
					let t70 = splat(x15);
					t67 = R([vbslq_u32(t68[0], t70[0], t67[0])]);
				}
				{
					let t71 = Z1;
					t67 = R([vbslq_u32(t69[0], t71[0], t67[0])]);
				}
				let t72 = splat(x14.wrapping_add(8u32));
				let t73 = ieaedb899d4ed0fe0(l, lid0, t31, x1, x0.wrapping_add(80usize), t72, t53.as_ptr() as *const u8, 0u32, t59, x13, t67, 0u32, arg5);
				let t74: R<1> = R([vmvnq_u32(t73[0])]);
				let t75: R<1> = R([vandq_u32(t31[0], t74[0])]);
				{
					live = R([vbicq_u32(live[0], t75[0])]);
				}
				let t76: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t33[0])]);
				if any(&t76) {
					t33 = R([vorrq_u32(t33[0], t76[0])]);
				}
			}
			let t77: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t33[0])]);
			if any(&t77) {
				let t78: R<1>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 8], R<1>>(t80);
				} else {
					let t83 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 0u32);
					t78 = splat(t83);
				}
				let t84 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t78);
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
				x20 = 0u32;
				x21 = 0u32;
				x22 = 0u32;
				x23 = 0u32;
				let t85: R<1>;
				let t86 = bits(&t77);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
						t87[j] = t89;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t87);
				} else {
					let t90 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 0u32);
					t85 = splat(t90);
				}
				let t91 = i6ce02311172e468e(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t85);
				let t92 = splat64((t91.as_ptr() as *const i64).read_unaligned() as u64);
				x24_0 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t92[r], x24_0[r])));
				let t93 = splat64((t91.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
				x24_8 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t93[r], x24_8[r])));
				x25 = x24_8 - x24_0;
				let mut t94 = splat(if (x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned() >= 2u32 { u32::MAX } else { 0 });
				if ((((x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned()) >= (2u32))) {
					let t95 = lt64s(x24_8, x24_0);
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t77[0], t95[0])]);
					let t98: R<1> = R([vbicq_u32(t77[0], t95[0])]);
					{
						let t99 = splat(0i32 as u32);
						t96 = R([vbslq_u32(t97[0], t99[0], t96[0])]);
					}
					{
						let t100 = ge64(x25, splat64(1u64.wrapping_shl(18u64 as u32)));
						let t101: R<1> = R([vshrq_n_u32::<31>(t100[0])]);
						t96 = R([vbslq_u32(t98[0], t101[0], t96[0])]);
					}
					t94 = R([vtstq_u32(t96[0], t96[0])]);
				}
				let t102: R<1> = R([vandq_u32(t94[0], t77[0])]);
				if any(&t102) {
					let t103: R<2>;
					let t104 = bits(&t77);
					if t104.count_ones() <= 2 {
						let mut t105 = [0u32; 16];
						let mut t106 = t104;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
							let t108: u64 = t107;
							t105[j] = t108 as u32;
							t105[8 + j] = (t108 >> 32) as u32;
						}
						t103 = core::mem::transmute::<[u32; 16], R<2>>(t105);
					} else {
						let t109 = ie9c6e8adeb442da2(l, lid0, t77, t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
						t103 = splat64(t109);
					}
					x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t103[r], x26[r])));
					let t110: R<1>;
					let t111 = bits(&t77);
					if t111.count_ones() <= 2 {
						let mut t112 = [0u32; 8];
						let mut t113 = t111;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 1u32);
							t112[j] = t114;
						}
						t110 = core::mem::transmute::<[u32; 8], R<1>>(t112);
					} else {
						let t115 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 1u32);
						t110 = splat(t115);
					}
					let t116 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t110);
					let t117: R<1>;
					let t118 = bits(&t77);
					if t118.count_ones() <= 2 {
						let mut t119 = [0u32; 8];
						let mut t120 = t118;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 2u32);
							t119[j] = t121;
						}
						t117 = core::mem::transmute::<[u32; 8], R<1>>(t119);
					} else {
						let t122 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 2u32);
						t117 = splat(t122);
					}
					let t123 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t117);
					let t124: R<2>;
					let t125 = bits(&t77);
					if t125.count_ones() <= 2 {
						let mut t126 = [0u32; 16];
						let mut t127 = t125;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							let t129: u64 = t128;
							t126[j] = t129 as u32;
							t126[8 + j] = (t129 >> 32) as u32;
						}
						t124 = core::mem::transmute::<[u32; 16], R<2>>(t126);
					} else {
						let t130 = ie9c6e8adeb442da2(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
						t124 = splat64(t130);
					}
					let t131 = lt64(t124, x26);
					let t132: R<1> = R([vandq_u32(t131[0], t77[0])]);
					if any(&t132) {
						let t133: R<2>;
						let t134 = bits(&t77);
						if t134.count_ones() <= 2 {
							let mut t135 = [0u32; 16];
							let mut t136 = t134;
							while t136 != 0 {
								let j = t136.trailing_zeros() as usize;
								t136 &= t136 - 1;
								let t137 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
								let t138: u64 = t137;
								t135[j] = t138 as u32;
								t135[8 + j] = (t138 >> 32) as u32;
							}
							t133 = core::mem::transmute::<[u32; 16], R<2>>(t135);
						} else {
							let t139 = ie9c6e8adeb442da2(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							t133 = splat64(t139);
						}
						x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t133[r], x26[r])));
						if any(&t77) { core::ptr::copy(t116.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
						if any(&t77) { core::ptr::copy(t123.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
						x20 = 18u32;
						x22 = 1u32;
						x23 = 2u32;
					}
					let t140: R<1>;
					let t141 = bits(&t77);
					if t141.count_ones() <= 2 {
						let mut t142 = [0u32; 8];
						let mut t143 = t141;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144 = i59c15114f03ac938(l, lid0, splat(u32::MAX), x3, (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
							t142[j] = t144;
						}
						t140 = core::mem::transmute::<[u32; 8], R<1>>(t142);
					} else {
						let t145 = i59c15114f03ac938(l, lid0, t77, x3, (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
						t140 = splat(t145);
					}
					x29 = t140;
					let t146 = Z1;
					let t147: R<1> = R([vcneq_u32(x29[0], t146[0])]);
					let t148: R<1> = R([vandq_u32(t147[0], t77[0])]);
					if any(&t148) {
						let t149 = splat(2u32);
						let t150: R<1> = R([vceqq_u32(x29[0], t149[0])]);
						let t151: R<1> = R([vbicq_u32(t77[0], t150[0])]);
						let mut t152: R<1> = t150;
						if any(&t151) {
							let t153: R<1>;
							let t154 = bits(&t151);
							if t154.count_ones() <= 2 {
								let mut t155 = [0u32; 8];
								let mut t156 = t154;
								while t156 != 0 {
									let j = t156.trailing_zeros() as usize;
									t156 &= t156 - 1;
									let t157 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
									t155[j] = t157;
								}
								t153 = core::mem::transmute::<[u32; 8], R<1>>(t155);
							} else {
								let t158 = ie943971df8d11813(l, lid0, t151, x0.wrapping_add(80usize), x13, 0u32, 0u32);
								t153 = splat(t158);
							}
							let t159 = splat(88u32);
							let t160: R<1> = R([vaddq_u32(t153[0], t159[0])]);
							let t161 = ix_on(t151, t160);
							let t162 = ld_u32((x0.wrapping_add(80usize) as *const *const u8).read_unaligned() as *const u8, t161, 1);
							let t163: R<1> = R([vceqq_u32(t162[0], t146[0])]);
							t152 = R([vbslq_u32(t151[0], t163[0], t152[0])]);
						}
						let t164: R<1> = R([vandq_u32(t152[0], t77[0])]);
						if any(&t164) {
							let t165: R<1>;
							let t166 = bits(&t77);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 3u32);
									t167[j] = t169;
								}
								t165 = core::mem::transmute::<[u32; 8], R<1>>(t167);
							} else {
								let t170 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 3u32);
								t165 = splat(t170);
							}
							let t171 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t165);
							let t172: R<2>;
							let t173 = bits(&t77);
							if t173.count_ones() <= 2 {
								let mut t174 = [0u32; 16];
								let mut t175 = t173;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									let t177: u64 = t176;
									t174[j] = t177 as u32;
									t174[8 + j] = (t177 >> 32) as u32;
								}
								t172 = core::mem::transmute::<[u32; 16], R<2>>(t174);
							} else {
								let t178 = ie9c6e8adeb442da2(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
								t172 = splat64(t178);
							}
							let t179 = lt64(t172, x26);
							let t180: R<1> = R([vandq_u32(t179[0], t77[0])]);
							if any(&t180) {
								let t181: R<2>;
								let t182 = bits(&t77);
								if t182.count_ones() <= 2 {
									let mut t183 = [0u32; 16];
									let mut t184 = t182;
									while t184 != 0 {
										let j = t184.trailing_zeros() as usize;
										t184 &= t184 - 1;
										let t185 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
										let t186: u64 = t185;
										t183[j] = t186 as u32;
										t183[8 + j] = (t186 >> 32) as u32;
									}
									t181 = core::mem::transmute::<[u32; 16], R<2>>(t183);
								} else {
									let t187 = ie9c6e8adeb442da2(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									t181 = splat64(t187);
								}
								x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t181[r], x26[r])));
								if any(&t77) { core::ptr::copy(t171.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
								x20 = 0u32;
								x21 = 1u32;
								x22 = 3u32;
							}
						}
						let t188: R<1>;
						let t189 = bits(&t77);
						if t189.count_ones() <= 2 {
							let mut t190 = [0u32; 8];
							let mut t191 = t189;
							while t191 != 0 {
								let j = t191.trailing_zeros() as usize;
								t191 &= t191 - 1;
								let t192 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 4u32);
								t190[j] = t192;
							}
							t188 = core::mem::transmute::<[u32; 8], R<1>>(t190);
						} else {
							let t193 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 4u32);
							t188 = splat(t193);
						}
						let t194 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t188);
						let t195: R<1>;
						let t196 = bits(&t77);
						if t196.count_ones() <= 2 {
							let mut t197 = [0u32; 8];
							let mut t198 = t196;
							while t198 != 0 {
								let j = t198.trailing_zeros() as usize;
								t198 &= t198 - 1;
								let t199 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 5u32);
								t197[j] = t199;
							}
							t195 = core::mem::transmute::<[u32; 8], R<1>>(t197);
						} else {
							let t200 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 5u32);
							t195 = splat(t200);
						}
						let t201 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t195);
						let t202: R<2>;
						let t203 = bits(&t77);
						if t203.count_ones() <= 2 {
							let mut t204 = [0u32; 16];
							let mut t205 = t203;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
								let t207: u64 = t206;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t202 = core::mem::transmute::<[u32; 16], R<2>>(t204);
						} else {
							let t208 = ie9c6e8adeb442da2(l, lid0, t77, t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
							t202 = splat64(t208);
						}
						let t209 = lt64(t202, x26);
						let t210: R<1> = R([vandq_u32(t209[0], t77[0])]);
						if any(&t210) {
							if any(&t77) { core::ptr::copy(t194.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
							if any(&t77) { core::ptr::copy(t201.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
							x20 = 18u32;
							x21 = 1u32;
							x22 = 4u32;
							x23 = 5u32;
						}
					}
				}
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(x20); }
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x21); }
				let t211 = icb7c57d74bbd43cb(l, lid0, t77, x1, x0.wrapping_add(80usize), x14.wrapping_add(8u32), x18.as_mut_ptr() as *const u8, 0u32, x13, x22, 0u32, arg5);
				let t212: R<1> = R([vmvnq_u32(t211[0])]);
				let t213: R<1> = R([vandq_u32(t77[0], t212[0])]);
				{
					live = R([vbicq_u32(live[0], t213[0])]);
				}
				let t214: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t33[0])]);
				if any(&t214) {
					let mut t215 = splat(if x20 != 0u32 { u32::MAX } else { 0 });
					if (((x20) != (0u32))) {
						let t216 = icb7c57d74bbd43cb(l, lid0, t214, x1, x0.wrapping_add(80usize), x14.wrapping_add(72u32), x19.as_mut_ptr() as *const u8, 0u32, x13, x23, 0u32, arg5);
						t215 = R([vmvnq_u32(t216[0])]);
					}
					let t217: R<1> = R([vandq_u32(t214[0], t215[0])]);
					{
						live = R([vbicq_u32(live[0], t217[0])]);
					}
				}
			}
			let t218: R<1> = R([vandq_u32(t31[0], live[0])]);
			let t219 = x13;
			x13 = x13.wrapping_add(1u32);
			t31 = R([vandq_u32(t31[0], live[0])]);
		}
		if any(&live) {
			x33 = 0u32;
			let mut t220 = live;
			loop {
				let t221 = splat(if x33 < (x0.wrapping_add(80usize).wrapping_add(76usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t220 = R([vandq_u32(t220[0], t221[0])]);
				if !any(&t220) { break; }
				x34 = x12.wrapping_add(x33.wrapping_mul(200u32));
				let t222: R<1>;
				let t223 = bits(&t220);
				if t223.count_ones() <= 2 {
					let mut t224 = [0u32; 8];
					let mut t225 = t223;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x33, 0u32);
						t224[j] = t226;
					}
					t222 = core::mem::transmute::<[u32; 8], R<1>>(t224);
				} else {
					let t227 = i99c9e386671eeeeb(l, lid0, t220, x0.wrapping_add(80usize), x33, 0u32);
					t222 = splat(t227);
				}
				let t228 = i612216985ae4b04f(l, lid0, t220, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t222);
				let t229 = icb7c57d74bbd43cb(l, lid0, t220, x1, x0.wrapping_add(80usize), x34.wrapping_add(8u32), t228.as_ptr(), 1u32, x33, 0u32, 0u32, arg5);
				let t230: R<1> = R([vmvnq_u32(t229[0])]);
				let t231: R<1> = R([vandq_u32(t220[0], t230[0])]);
				{
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vandq_u32(t220[0], live[0])]);
				if any(&t232) {
					let t233: R<1>;
					let t234 = bits(&t232);
					if t234.count_ones() <= 2 {
						let mut t235 = [0u32; 8];
						let mut t236 = t234;
						while t236 != 0 {
							let j = t236.trailing_zeros() as usize;
							t236 &= t236 - 1;
							let t237 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x33, 1u32);
							t235[j] = t237;
						}
						t233 = core::mem::transmute::<[u32; 8], R<1>>(t235);
					} else {
						let t238 = i99c9e386671eeeeb(l, lid0, t232, x0.wrapping_add(80usize), x33, 1u32);
						t233 = splat(t238);
					}
					let t239 = i612216985ae4b04f(l, lid0, t232, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t233);
					let t240 = icb7c57d74bbd43cb(l, lid0, t232, x1, x0.wrapping_add(80usize), x34.wrapping_add(72u32), t239.as_ptr(), 1u32, x33, 1u32, 0u32, arg5);
					let t241: R<1> = R([vmvnq_u32(t240[0])]);
					let t242: R<1> = R([vandq_u32(t232[0], t241[0])]);
					{
						live = R([vbicq_u32(live[0], t242[0])]);
					}
					let t243: R<1> = R([vandq_u32(t232[0], live[0])]);
					if any(&t243) {
						let t244: R<1>;
						let t245 = bits(&t243);
						if t245.count_ones() <= 2 {
							let mut t246 = [0u32; 8];
							let mut t247 = t245;
							while t247 != 0 {
								let j = t247.trailing_zeros() as usize;
								t247 &= t247 - 1;
								let t248: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(80usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
								let t249 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), t248, 0u32, 0u32);
								t246[j] = t249;
							}
							t244 = core::mem::transmute::<[u32; 8], R<1>>(t246);
						} else {
							let t250: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(80usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
							let t251 = ie943971df8d11813(l, lid0, t243, x0.wrapping_add(80usize), t250, 0u32, 0u32);
							t244 = splat(t251);
						}
						let t252 = i612216985ae4b04f(l, lid0, t243, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t244);
						let t253: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(80usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
						let t254 = icb7c57d74bbd43cb(l, lid0, t243, x1, x0.wrapping_add(80usize), x34.wrapping_add(136u32), t252.as_ptr(), 0u32, t253, 0u32, 0u32, arg5);
						let t255: R<1> = R([vmvnq_u32(t254[0])]);
						let t256: R<1> = R([vandq_u32(t243[0], t255[0])]);
						{
							live = R([vbicq_u32(live[0], t256[0])]);
						}
					}
				}
				let t257: R<1> = R([vandq_u32(t220[0], live[0])]);
				let t258 = x33;
				x33 = x33.wrapping_add(1u32);
				t220 = R([vandq_u32(t220[0], live[0])]);
			}
		}
	}
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0e411c4b1aa7bce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i05cd7360683f46b1(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i6822bfd85dc4834e(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i40203ab05b57a920(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `due_to_merge`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1516f91b8819a19(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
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
		let t2 = iccf92246b536d40a(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x4;
	return res;
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1995a3baf1b8460(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(328u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	res = cat_w(lo(t3), Z1);
	return res;
}

/// `consolidate_encplan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1fec8637276fbaf(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie26c776c012e6ba3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ifb99fe858f995d33(l, lid0, live, x0, x1, x2);
	let t1 = i6822bfd85dc4834e(l, lid0, live, x0, t0);
	res = ie6dfbb56dc12d7be(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a2cba7e0a1fbb0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ifc18ab832c9fc59e(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = id93b383fcb895123(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t4 = id93b383fcb895123(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a841375ec19d2b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = ice8caa1ae42aa2e5(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	ic652fa61e81613c7(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	idec5723a36beba07(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ce9d5c0b08a4d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `probe_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2d5c66669933e80(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let mut t3 = t0;
		loop {
			let mut t4: bool = (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 3u32;
			if t4 {
				t4 = (x0.wrapping_add(160usize) as *const u32).read_unaligned() != 0u32;
			}
			let t5 = splat(if t4 { u32::MAX } else { 0 });
			t3 = R([vandq_u32(t3[0], t5[0])]);
			if !any(&t3) { break; }
			let mut t6 = Z1;
			x1 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_sub(1u32));
			let t7 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
			x2 = R([vaddq_u32(t7[0], x1[0])]);
			let t8 = splat(4u32);
			let t9: R<1> = R([vmulq_u32(t8[0], x1[0])]);
			let t10 = ix_on(t3, t9);
			let t11 = ld_u32((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(176usize) as *const u64).read_unaligned() as usize as *const u8) as usize) as *const u8, t10, 1);
			let t12 = bits(&t3);
			if t12 != 0 {
			    let j = 31 - t12.leading_zeros() as usize;
			    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
			let t13 = splat64(x0 as usize as u64);
			let t14 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t15 = idfc4a587615c9eb8(l, lid0, t3, t13, x0.wrapping_add(16usize), x2, t14);
			let t16 = splat(0i32 as u32);
			let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vbicq_u32(t3[0], t17[0])]);
			let mut t19: R<1> = t17;
			if any(&t18) {
				let t20 = splat64(x0 as usize as u64);
				let t21 = ifffe04c621789f51(l, lid0, t18, t20, x0.wrapping_add(16usize), x2);
				t19 = R([vbslq_u32(t18[0], t21[0], t19[0])]);
			}
			let t22: R<1> = R([vandq_u32(t3[0], t19[0])]);
			if any(&t22) {
				t6 = R([vorrq_u32(t6[0], t22[0])]);
			}
			let t23: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
			if any(&t23) {
				let t24 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
				let t26 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
				let t27 = iee8b13e2a87eb47a(l, lid0, t23, t24, t25, t26, x0.wrapping_add(16usize), x2);
				let t28: R<1> = R([vandq_u32(t23[0], t27[0])]);
				if any(&t28) {
					let t29: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					id89a55d56a59255f(l, lid0, t28, t29, 1u32);
					res = R([vbslq_u32(t28[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t28[0])]);
				}
				let t30: R<1> = R([vbicq_u32(vandq_u32(t23[0], live[0]), t6[0])]);
				if any(&t30) {
					let t31: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					i79a4f6a8f7e73c5f(l, lid0, t30, t31, 1u32);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t32) {
			let mut t33 = t32;
			loop {
				let t34 = splat(if (x0.wrapping_add(160usize) as *const u32).read_unaligned() < (x0.wrapping_add(164usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t33 = R([vandq_u32(t33[0], t34[0])]);
				if !any(&t33) { break; }
				let mut t35 = Z1;
				let t36: R<1>;
				if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (1u32)) {
					let t37: R<1>;
					let t38 = bits(&t33);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 8];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t39[j] = t41;
						}
						t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
					} else {
						let t42 = i865fa900732b7e2f(l, lid0, t33, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
						t37 = splat(t42);
					}
					t36 = t37;
				} else {
					let t43: R<1>;
					if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (4u32)) {
						let t44: R<1>;
						let t45 = bits(&t33);
						if t45.count_ones() <= 2 {
							let mut t46 = [0u32; 8];
							let mut t47 = t45;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t46[j] = t48;
							}
							t44 = core::mem::transmute::<[u32; 8], R<1>>(t46);
						} else {
							let t49 = i46bbd718f10b34e1(l, lid0, t33, x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t44 = splat(t49);
						}
						t43 = t44;
					} else {
						let t50: R<1>;
						if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (5u32)) {
							let t51: R<2>;
							let t52 = bits(&t33);
							if t52.count_ones() <= 2 {
								let mut t53 = [0u32; 16];
								let mut t54 = t52;
								while t54 != 0 {
									let j = t54.trailing_zeros() as usize;
									t54 &= t54 - 1;
									let t55: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
									let t56 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), t55, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
									let t57: u64 = t56 as u64;
									t53[j] = t57 as u32;
									t53[8 + j] = (t57 >> 32) as u32;
								}
								t51 = core::mem::transmute::<[u32; 16], R<2>>(t53);
							} else {
								let t58: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
								let t59 = i69b7e33750a67faf(l, lid0, t33, t58, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t51 = splat64(t59 as u64);
							}
							let t60: R<1> = R([t51[0]]);
							let t61 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
							t50 = R([vaddq_u32(t61[0], t60[0])]);
						} else {
							t50 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
						}
						t43 = t50;
					}
					t36 = t43;
				}
				x3 = t36;
				let t62 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
				if any(&t33) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_add(1u32)); }
				let t63 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
				let t64: R<1> = R([vcltq_u32(x3[0], t63[0])]);
				let t65: R<1> = R([vbicq_u32(t33[0], t64[0])]);
				let mut t66: R<1> = t64;
				if any(&t65) {
					let t67 = splat((x0.wrapping_add(16usize).wrapping_add(48usize) as *const u32).read_unaligned());
					let t68: R<1> = R([vcgeq_u32(x3[0], t67[0])]);
					t66 = R([vbslq_u32(t65[0], t68[0], t66[0])]);
				}
				let t69: R<1> = R([vandq_u32(t33[0], t66[0])]);
				if any(&t69) {
					t35 = R([vorrq_u32(t35[0], t69[0])]);
				}
				let t70: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t35[0])]);
				if any(&t70) {
					let mut t71 = splat(if (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if ((((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (0u32))) {
						let t72 = splat64(x0 as usize as u64);
						let t73 = splat((x0.wrapping_add(168usize) as *const u32).read_unaligned());
						let t74 = idfc4a587615c9eb8(l, lid0, t70, t72, x0.wrapping_add(16usize), x3, t73);
						let t75 = splat(0i32 as u32);
						t71 = R([vcneq_u32(t74[0], t75[0])]);
					}
					let t76: R<1> = R([vandq_u32(t70[0], t71[0])]);
					if any(&t76) {
						if any(&t76) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(164usize) as *const u32).read_unaligned()); }
						t35 = R([vorrq_u32(t35[0], t76[0])]);
					}
					let t77: R<1> = R([vbicq_u32(vandq_u32(t70[0], live[0]), t35[0])]);
					if any(&t77) {
						let t78 = splat64(x0 as usize as u64);
						let t79 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t80 = idfc4a587615c9eb8(l, lid0, t77, t78, x0.wrapping_add(16usize), x3, t79);
						let t81 = splat(0i32 as u32);
						let t82: R<1> = R([vcneq_u32(t80[0], t81[0])]);
						let t83: R<1> = R([vbicq_u32(t77[0], t82[0])]);
						let mut t84: R<1> = t82;
						if any(&t83) {
							let t85 = splat64(x0 as usize as u64);
							let t86 = ifffe04c621789f51(l, lid0, t83, t85, x0.wrapping_add(16usize), x3);
							t84 = R([vbslq_u32(t83[0], t86[0], t84[0])]);
						}
						let t87: R<1> = R([vandq_u32(t77[0], t84[0])]);
						if any(&t87) {
							let t88: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
							id89a55d56a59255f(l, lid0, t87, t88, 1u32);
							t35 = R([vorrq_u32(t35[0], t87[0])]);
						}
						let t89: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t35[0])]);
						if any(&t89) {
							let t90 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
							let t91 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
							let t92 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
							let t93 = iee8b13e2a87eb47a(l, lid0, t89, t90, t91, t92, x0.wrapping_add(16usize), x3);
							let t94: R<1> = R([vandq_u32(t89[0], t93[0])]);
							if any(&t94) {
								let t95: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								id89a55d56a59255f(l, lid0, t94, t95, 1u32);
								res = R([vbslq_u32(t94[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t94[0])]);
							}
							let t96: R<1> = R([vbicq_u32(vandq_u32(t89[0], live[0]), t35[0])]);
							if any(&t96) {
								let t97: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								i79a4f6a8f7e73c5f(l, lid0, t96, t97, 1u32);
							}
						}
					}
				}
				t33 = R([vandq_u32(t33[0], live[0])]);
			}
			let t98: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t2[0])]);
			if any(&t98) {
				if (((x0.wrapping_add(148usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					let t99 = splat(4294967295u32);
					res = R([vbslq_u32(t98[0], t99[0], res[0])]);
					live = R([vbicq_u32(live[0], t98[0])]);
				}
				let t100: R<1> = R([vbicq_u32(vandq_u32(t98[0], live[0]), t2[0])]);
				if any(&t100) {
					i136bf9fbf1000693(l, lid0, t100, x0, (x0.wrapping_add(148usize) as *const u32).read_unaligned());
				}
			}
		}
		let t101: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}


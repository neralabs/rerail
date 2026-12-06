//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_place_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0732959915e0085c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 296]; 8];
	let mut x19 = [[0u8; 152]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x12, mut x13, mut x14] = [Z1; 3];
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
		x13 = splat(4294967295u32);
		let t11 = x11.as_mut_ptr() as *const u8;
		x14 = i7b06c93143a69309(l, lid0, live, arg0, arg1, arg2, t0, t11, 0u32, &mut x12);
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = iedeb8262966b3b5c(l, lid0, live, x16);
		let t12 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t12[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
		let t13 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t13[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t14 = Z1;
		let t15 = iota(0u32);
		let t16 = words1(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 152));
		let t17 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t17[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t18 = words1(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t18[j] as usize * 152));
		let t19 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
		let t20 = splat64(0u64);
		let t21 = words1(t15);
		stj_u64(live, t20, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t21[j] as usize * 152));
		let t22 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t23 = words1(t15);
		stj_u8(live, t22, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t23[j] as usize * 152));
		let t24 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t25 = words1(t15);
		stj_u32(live, t24, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t25[j] as usize * 152));
		x20 = 0u32;
		loop {
			if !(x20 < 9u32) { break; }
			let t26 = i794954fa85863b28(l, lid0, live, x18);
			let t27: R<1>;
			if (9u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((9u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t28 = (x15 as *const u8).add((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(8 * r))));
			} else {
				let mut t29 = Z1;
				if ((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((9u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t30 = (x15 as *const u8).add((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
					let t31 = (9u32.wrapping_mul(4u32) as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t33 = ix_on(live, t32);
					t29 = ld_u32(x15 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			let t34 = words1(t15);
			stj_u32(live, t27, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t34[j] as usize * 152));
			let t35: u32 = (arg1.wrapping_add((4u32.wrapping_add(x20) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, t35);
			let t37 = splat64(t36 as usize as u64);
			let t38 = words1(t15);
			stj_u64(live, t37, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize).wrapping_add((x20 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t38[j] as usize * 152));
			let t39 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t40 = x11.as_mut_ptr() as *const u8;
		let t41 = x19.as_mut_ptr() as *const u8;
		let t42 = ic90256632755691b(l, lid0, live, t40, 0u32, t41, 0u32, x14, &mut x13);
	}
}

/// `docs_module`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i075147a08bfd61a8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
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
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	res = lda_u64(t8, live);
	return res;
}

/// `names_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i077d8389579c4f4a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z1;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = ib8c1577fa9db923f(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i01b5b5a4d0b40936(l, lid0, live, t1, x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t4 = splat(41u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = splat(42u32);
	let t7: R<1> = R([vceqq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([vorrq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vshrq_n_u32::<31>(t8[0])]);
	let t10 = iota(0u32);
	let t11 = words1(t10);
	stj_u8(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t11[j] as usize * 56));
	let t12 = ix_on(live, t10);
	let t13 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t12, 56);
	let t14: R<1> = R([vtstq_u32(t13[0], t13[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t14[0])]);
	let mut t16: R<1> = t14;
	if any(&t15) {
		let t17 = splat(51u32);
		let t18: R<1> = R([vcgeq_u32(x2[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i59dfd4df3af7f5fc(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				t21 = id01c6d661c00544e(l, lid0, t19, x0, x1);
			}
			t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
		}
		t16 = R([vbslq_u32(t15[0], t20[0], t16[0])]);
	}
	let t27: R<1> = R([vshrq_n_u32::<31>(t16[0])]);
	let t28 = words1(t10);
	stj_u8(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 56));
	let t29 = splat64(x0 as usize as u64);
	let t30: R<1> = R([vmulq_u32(t10[0], vdupq_n_u32(56))]);
	let t31: R<1> = R([vmulhiq_u32(t10[0], vdupq_n_u32(56))]);
	let t32 = cat_w(lo(t30), lo(t31));
	let t33 = splat64((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
	let t34 = cat_w(lo(t33), hi(t33));
	let t35 = i8539913614091c3f(l, lid0, live, t29, x1, t34);
	let t36: R<1> = R([vshrq_n_u32::<31>(t35[0])]);
	let t37 = words1(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `po_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07c39c69c45d8acd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(x2);
	let t1 = i0b6bf67059440238(l, lid0, live, x0, x1b, x1i, t0, &mut x3, &mut x4);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t5[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		let mut t7 = Z1;
		let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
		let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
		{
			t7 = R([vbslq_u32(t8[0], x4[0], t7[0])]);
		}
		{
			t7 = R([vbslq_u32(t9[0], x3[0], t7[0])]);
		}
		x5 = t7;
		let t10: R<1> = R([vceqq_u32(x5[0], t2[0])]);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat64(0u64);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t14[r], t11[r])));
		}
		if any(&t13) {
			let t15: R<2>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t18 = [0u32; 16];
				let mut t19 = t16;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i43acdb5b2247bc1d(l, lid0, splat(u32::MAX), a0, t17[j], 0u64, 0u32);
					t18[j] = vgetq_lane_u32::<0>(t20[0]);
					t18[8 + j] = vgetq_lane_u32::<0>(t20[1]);
				}
				t15 = core::mem::transmute::<[u32; 16], R<2>>(t18);
			} else {
				let t21 = splat64(0u64);
				let t22 = Z1;
				t15 = i7aa0b079c2ec8d87(l, lid0, t13, a0, x5, t21, t22);
			}
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t15[r], t11[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_work_reset`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07c9c1b771c1a842(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `enc_resid`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07eca2b3f0d3f7ef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<2>) -> [[u8; 16]; 8] {
	let [mut x4_0, mut x5_0, mut x6_0, mut x4_8, mut x5_8, mut x6_8] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = i26eb9fbcfa37d8df(l, lid0, live, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x4_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 16);
	let t3 = ix_on(live, t1);
	x4_8 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t3, 16);
	let t4 = i641311186bea05e9(l, lid0, live, x2, x3);
	let t5 = ix_on(live, t1);
	x5_0 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t5, 16);
	let t6 = ix_on(live, t1);
	x5_8 = ld_u64((t4.as_ptr() as *const u8).wrapping_add(8) as *const u8, t6, 16);
	x6_0 = x4_0 + x5_0;
	let t7 = x4_8 + x5_8;
	let t8 = lt64(x6_0, x4_0);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		let t13 = Z1;
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	let t14: R<1> = R([t9[0]]);
	x6_8 = t7 + cat_w(t14, Z1);
	let t15 = i26eb9fbcfa37d8df(l, lid0, live, x0);
	let mut t16 = [[0u8; 16]; 8];
	let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x6_0);
	let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x6_8);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t17[8 + j] as u64) << 32 | t17[j] as u64); (t16[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64); }
	let t19 = iea16b1e97f0ac810(l, lid0, live, t15.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32);
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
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

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08091ebc6283c1e4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 32], x2: R<1>) -> R<1> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x3 = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x4 = i7ae94c7bfb39b0eb(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = R([vmulq_u32(x3[0], t0[0])]);
	x6 = R([vsubq_u32(x2[0], x5[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x6[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x4[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i4ddf1d0b29509232(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t10 = i96485fd35a9b4ee0(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12: R<1> = R([vandq_u32(x5[0], t11[0])]);
			x7 = i7de911ca8cf700d8(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14: R<1> = R([vsubq_u32(t13[0], x6[0])]);
			let t15: R<1> = R([vmulq_u32(t14[0], t0[0])]);
			let t16: R<1> = R([t15[0]]);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24: R<1> = R([vandq_u32(t8[0], t23[0])]);
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t28[r], x7[r])));
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t32[r], x7[r])));
				let t33 = splat(4294967295u32);
				let t34: R<1> = R([vandq_u32(x7[0], t33[0])]);
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z1) + t35;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t36[r], x7[r])));
				let t37 = x4 + x7;
				let t38: R<1> = R([t37[0]]);
				res = R([vbslq_u32(t24[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = R([vaddq_u32(x5[0], t6[0])]);
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcleq_u32(x12[0], x2[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41 = ia4865ab136a1e33a(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t42[r], x11[r])));
				let t43: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t44: R<1> = R([vaddq_u32(x12[0], t6[0])]);
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<1> = R([x11[0]]);
			res = R([vbslq_u32(live[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_pass_stmts_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i080a13a4bcc8e309(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ibd1c7d6b42273292(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibd1c7d6b42273292(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08122297cd4b3b1b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i1f5086f597907bbb(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = i4f183bad7316eb74(l, lid0, live, a2, x1.wrapping_sub(a3), x2);
		res = splat64(t0 as u64);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		res = i3a417d984f1399d3(l, lid0, live, a2, x1, x2);
		return res;
	}
	let t1: i64;
	if ((a5) == (2u32)) {
		t1 = i24e2a540df547c1d(l, lid0, live, a4, x1.wrapping_sub(a3), x2);
	} else {
		t1 = i9eed04bc3e56aedf(l, lid0, live, a4, x1.wrapping_sub(a3), x2);
	}
	res = splat64(t1 as u64);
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

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i086b432f25f1b3e0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
		x5 = ie6dfbb56dc12d7be(l, lid0, t0, x1b, x1i, x2, t3);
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

/// `runs_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08907385b38ebd81(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i7c3f3de696de4968(l, lid0, live, x0);
	let t1 = i21437ad219764e5f(l, lid0, live, x0, x1);
	let t2 = ic6a60a85d1b7b2a5(l, lid0, live, t0.wrapping_add((t1 as u64).wrapping_mul(4u64) as usize));
	res = t2 == x1.wrapping_add(1u32);
	return res;
}

/// `own_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i089732c819d78a5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = (a1.wrapping_add(4usize) as *const u32).read_unaligned();
	} else {
		t0 = iae1f517d99912b43(l, lid0, live, a2, a3);
	}
	res = t0;
	return res;
}

/// `wv_proposer`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08a190369a65240f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x9] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iec69745759c829f8(l, lid0, live, x0b, x0i, x1);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = splat(12u32);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t4 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10 = splat(33423360u32);
	let t11: R<1> = R([vandq_u32(t9[0], t10[0])]);
	x4 = R([vshlq_u32(t11[0], vnegq_s32(vdupq_n_s32((17u32 & 31) as i32)))]);
	let t12 = splat(4294967295u32);
	x5 = t12;
	x6 = x1;
	let t13 = ix_on(live, t2);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 120);
	let t15 = ie3f59bb709e17b41(l, lid0, live, t14, x1);
	let t16 = splat(2u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vceqq_u32(x4[0], t1[0])]);
	let t19: R<1> = R([vorrq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vbicq_u32(live[0], t19[0])]);
	let mut t21: R<1> = t19;
	if any(&t20) {
		let t22: R<1>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i1235668c851651b1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t24[j]);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t22 = id0c9d755cae0e6e2(l, lid0, t20, x0b, x0i, x1);
		}
		t21 = R([vbslq_u32(t20[0], t22[0], t21[0])]);
	}
	let t28: R<1> = R([vandq_u32(live[0], t21[0])]);
	{
		res = R([vbslq_u32(t28[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		let t29 = ix_on(live, t2);
		let t30 = ld_u64(x0b as *const u8, t29, 120);
		let t31 = ix_on(live, t2);
		let t32 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t31, 120);
		let t33 = ix_on(live, t2);
		let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 120);
		let t35 = ix_on(live, t2);
		let t36 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t35, 120);
		let t37 = ix_on(live, t2);
		let t38 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t37, 120);
		let t39 = ix_on(live, t2);
		let t40 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t39, 120);
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
		} else {
			t41 = iad5df55d7c5124bd(l, lid0, live, t40, x1);
		}
		let t48 = i1a56240d19f65836(l, lid0, live, t30, t32, t34, t36, t38, x0b.wrapping_add(40u64 as usize), x0i, t41, t12, t1, t1, t1, t12);
		x8 = 0u32;
		let mut t49 = live;
		loop {
			let t50: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))]);
			let t51: R<1> = R([vcneq_u32(t50[0], t1[0])]);
			let t52: R<1> = R([vandq_u32(vdupq_n_u32(if x8 < 8u32 { u32::MAX } else { 0 }), t51[0])]);
			t49 = R([vandq_u32(t49[0], t52[0])]);
			if !any(&t49) { break; }
			let mut t53 = Z1;
			let t54 = ix_on(t49, t2);
			let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 120);
			let t56: R<1>;
			let t57 = bits(&t49);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t55);
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t60 = [0u32; 8];
				let mut t61 = t57;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
					t60[j] = t62;
				}
				t56 = core::mem::transmute::<[u32; 8], R<1>>(t60);
			} else {
				t56 = i6b371e870e33c626(l, lid0, t49, t55, x6);
			}
			let t63 = splat(4u32);
			let t64: R<1> = R([vmulq_u32(t63[0], t56[0])]);
			let t65 = splat(8u32);
			let t66: R<1> = R([vaddq_u32(t65[0], t64[0])]);
			let t67: R<1> = R([vmulq_u32(t63[0], t66[0])]);
			let t68: R<1> = R([vaddq_u32(x6[0], t67[0])]);
			x6 = R([vbslq_u32(t49[0], t68[0], x6[0])]);
			let t69: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))]);
			let t70 = splat(1u32);
			let t71: R<1> = R([vandq_u32(t69[0], t70[0])]);
			let t72: R<1> = R([vceqq_u32(t71[0], t1[0])]);
			let t73: R<1> = R([vbicq_u32(t49[0], t72[0])]);
			let mut t74: R<1> = t72;
			if any(&t73) {
				let t75: R<1>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i1235668c851651b1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t77[j]);
						t78[j] = vgetq_lane_u32::<0>(t80[0]);
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t75 = id0c9d755cae0e6e2(l, lid0, t73, x0b, x0i, x6);
				}
				t74 = R([vbslq_u32(t73[0], t75[0], t74[0])]);
			}
			let t81: R<1> = R([vandq_u32(t49[0], t74[0])]);
			if any(&t81) {
				t53 = R([vorrq_u32(t53[0], t81[0])]);
			}
			let t82: R<1> = R([vbicq_u32(vandq_u32(t49[0], live[0]), t53[0])]);
			if any(&t82) {
				let t83: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0], t70[0])]);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t82[0], t83[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				x9 = iec69745759c829f8(l, lid0, t82, t48.as_ptr() as *const u8, 0u32, x6);
				let t84: R<1> = R([vcltq_u32(x9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t85: R<1> = R([vandq_u32(t82[0], t84[0])]);
				{
					(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t85[0], x9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
					x5 = R([vbslq_u32(t85[0], x6[0], x5[0])]);
				}
			}
			let t86: R<1> = R([vandq_u32(t49[0], live[0])]);
			let t87 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		res = R([vbslq_u32(live[0], x5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_sort_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08b033a091d115f4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i3e18cb46573c3566(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3e18cb46573c3566(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `house_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0921e30f8d4a3b1e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = if4d426973962cfca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if4d426973962cfca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `ic_words`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0923fb02808295b1(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094ffa6fb960e195(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 8u32;
	}
	res = t0;
	return res;
}

/// `rl`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096e30986a79374c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `plan_order_order_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i097f2d09fd6e76af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ic5b2a7800ead58d5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic5b2a7800ead58d5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `cache_index_room`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09bfa32b7b3a4511(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i12904d9fceec0513(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09e6d6b96ead2137(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = ix_on(t2, x2);
		let t5 = ld_u8(a1 as *const u8, t4, 1);
		let t6 = splat(123i32 as u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		t3 = R([vbslq_u32(t2[0], t7[0], t3[0])]);
	}
	let t8: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t8) {
		let t9 = splat(1u32);
		x3 = R([vaddq_u32(x2[0], t9[0])]);
		x4 = x3;
		loop {
			let t10: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
			let mut t12: R<1> = t10;
			if any(&t11) {
				let t13 = ix_on(t11, x4);
				let t14 = ld_u8(a1 as *const u8, t13, 1);
				let t15 = splat(125i32 as u32);
				let t16: R<1> = R([vcneq_u32(t14[0], t15[0])]);
				t12 = R([vbslq_u32(t11[0], t16[0], t12[0])]);
			}
			let t17: R<1> = R([vandq_u32(t12[0], live[0])]);
			if !any(&t17) { break; }
			let t18: R<1> = R([vaddq_u32(x4[0], t9[0])]);
			let t19 = x4;
			x4 = t18;
		}
		let t20: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vandq_u32(live[0], t20[0])]);
		let t23: R<1> = R([vbicq_u32(live[0], t20[0])]);
		{
			let t24: R<1> = R([vaddq_u32(x4[0], t9[0])]);
			t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
		}
		{
			t21 = R([vbslq_u32(t23[0], x4[0], t21[0])]);
		}
		x5 = t21;
	} else {
		x3 = x2;
		let t25 = splat64(a1 as usize as u64);
		let t26 = ia20f4848a2810d42(l, lid0, live, t25, x2, t0, 4u32);
		x5 = t26;
		x4 = t26;
		let t27 = splat(4294967295u32);
		let t28: R<1> = R([vceqq_u32(x4[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(t28[0], live[0])]);
		if any(&t29) {
			res = t27;
			return res;
		}
	}
	let t30 = splat64(a1 as usize as u64);
	x6 = i0afeaf46552c1f3a(l, lid0, live, t30, x3, x4);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t31 = splat(4294967295u32);
	let t32: R<1> = R([vceqq_u32(x6[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(t32[0], live[0])]);
	if any(&t33) {
		res = t31;
		return res;
	}
	let t34 = splat(55296u32);
	let t35: R<1> = R([vcgeq_u32(x6[0], t34[0])]);
	let t36 = splat(56320u32);
	let t37: R<1> = R([vcltq_u32(x6[0], t36[0])]);
	let t38: R<1> = R([vandq_u32(t35[0], t37[0])]);
	let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
	let mut t40: R<1> = t38;
	if any(&t39) {
		let t41 = splat(1u32);
		let t42: R<1> = R([vaddq_u32(x5[0], t41[0])]);
		let t43: R<1> = R([vcltq_u32(t42[0], t0[0])]);
		t40 = R([vbslq_u32(t39[0], t43[0], t40[0])]);
	}
	let t44: R<1> = R([vandq_u32(live[0], t40[0])]);
	let mut t45: R<1> = t40;
	if any(&t44) {
		let t46 = ix_on(t44, x5);
		let t47 = ld_u8(a1 as *const u8, t46, 1);
		let t48 = splat(92i32 as u32);
		let t49: R<1> = R([vceqq_u32(t47[0], t48[0])]);
		t45 = R([vbslq_u32(t44[0], t49[0], t45[0])]);
	}
	let t50: R<1> = R([vandq_u32(live[0], t45[0])]);
	let mut t51: R<1> = t45;
	if any(&t50) {
		let t52 = splat(1u32);
		let t53: R<1> = R([vaddq_u32(x5[0], t52[0])]);
		let t54 = ix_on(t50, t53);
		let t55 = ld_u8(a1 as *const u8, t54, 1);
		let t56 = splat(117i32 as u32);
		let t57: R<1> = R([vceqq_u32(t55[0], t56[0])]);
		t51 = R([vbslq_u32(t50[0], t57[0], t51[0])]);
	}
	let t58: R<1> = R([vandq_u32(t51[0], live[0])]);
	if any(&t58) {
		let t59 = splat(2u32);
		let t60: R<1> = R([vaddq_u32(x5[0], t59[0])]);
		x7 = ia20f4848a2810d42(l, lid0, live, t30, t60, t0, 4u32);
		let t61: R<1> = R([vceqq_u32(x7[0], t31[0])]);
		let mut t62 = Z1;
		let t63: R<1> = R([vandq_u32(live[0], t61[0])]);
		let t64: R<1> = R([vbicq_u32(live[0], t61[0])]);
		{
			t62 = R([vbslq_u32(t63[0], t31[0], t62[0])]);
		}
		if any(&t64) {
			let t65: R<1> = R([vaddq_u32(x5[0], t59[0])]);
			let t66: R<1>;
			let t67 = bits(&t64);
			if t67.count_ones() <= 2 {
				let t68 = core::mem::transmute::<R<1>, [u32; 8]>(t65);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t70 = [0u32; 8];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t68[j], t69[j]);
					t70[j] = t72;
				}
				t66 = core::mem::transmute::<[u32; 8], R<1>>(t70);
			} else {
				t66 = i0afeaf46552c1f3a(l, lid0, t64, t30, t65, x7);
			}
			t62 = R([vbslq_u32(t64[0], t66[0], t62[0])]);
		}
		x8 = t62;
		let t73: R<1> = R([vcgeq_u32(x8[0], t36[0])]);
		let t74 = splat(57344u32);
		let t75: R<1> = R([vcltq_u32(x8[0], t74[0])]);
		let t76: R<1> = R([vandq_u32(t73[0], t75[0])]);
		let t77: R<1> = R([vandq_u32(t76[0], live[0])]);
		if any(&t77) {
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t78: R<1> = R([vsubq_u32(x6[0], t34[0])]);
			let t79: R<1> = R([vshlq_u32(t78[0], vdupq_n_s32((10u32 & 31) as i32))]);
			let t80 = splat(65536u32);
			let t81: R<1> = R([vaddq_u32(t80[0], t79[0])]);
			let t82: R<1> = R([vsubq_u32(x8[0], t36[0])]);
			res = R([vaddq_u32(t81[0], t82[0])]);
			return res;
		}
	}
	let t83 = i917c19a67cad7346(l, lid0, live, x6);
	let mut t84 = Z1;
	let t85: R<1> = R([vandq_u32(live[0], t83[0])]);
	let t86: R<1> = R([vbicq_u32(live[0], t83[0])]);
	{
		t84 = R([vbslq_u32(t85[0], x6[0], t84[0])]);
	}
	{
		t84 = R([vbslq_u32(t86[0], t31[0], t84[0])]);
	}
	res = t84;
	return res;
}

/// `k0_is_shape`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ab18af2c3fe31c4(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(224u64 as usize) as *const u8, t1, 296);
	let t3 = eq64(t2, splat64(0i64 as u64));
	let t4: R<1> = R([vbicq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = id93b383fcb895123(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
			let t13: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
			let t14 = cat_w(lo(t12), lo(t13));
			let t15 = splat64(x0b as usize as u64) + t14;
			let t16 = cat_w(lo(t15), hi(t15));
			t6 = ib8c1577fa9db923f(l, lid0, t4, t16, x1);
		}
		let t17 = splat(18u32);
		let t18: R<1> = R([vcneq_u32(t6[0], t17[0])]);
		t5 = R([vbslq_u32(t4[0], t18[0], t5[0])]);
	}
	let t19: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21: R<1>;
		let t22 = bits(&live);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t23[j], 2u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			let t27: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
			let t28: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
			let t29 = cat_w(lo(t27), lo(t28));
			let t30 = splat64(x0b as usize as u64) + t29;
			let t31 = cat_w(lo(t30), hi(t30));
			t21 = i37e09437ae8703eb(l, lid0, live, t31, x1, 2u32);
		}
		x2 = t21;
		let t32 = splat(4294967295u32);
		let t33: R<1> = R([vcneq_u32(x2[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		let mut t35: R<1> = t33;
		if any(&t34) {
			let t36: R<2>;
			let t37 = bits(&t34);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t39 = [0u32; 16];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t38[j]);
					let t42: u64 = t41 as u64;
					t39[j] = t42 as u32;
					t39[8 + j] = (t42 >> 32) as u32;
				}
				t36 = core::mem::transmute::<[u32; 16], R<2>>(t39);
			} else {
				let t43: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
				let t44: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				t36 = i2e36442fbb214c05(l, lid0, t34, t47, x2);
			}
			let t48 = ix_on(t34, t0);
			let t49 = ld_u64(x0b.wrapping_add(224u64 as usize) as *const u8, t48, 296);
			let t50 = eq64(t36, t49);
			t35 = R([vbslq_u32(t34[0], t50[0], t35[0])]);
		}
		res = R([vbslq_u32(live[0], t35[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_dict_limit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ad452a6699a07a1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u64 {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if a0 {
		res = 0u64;
		return res;
	}
	x1 = 0u64;
	x2 = 1u32;
	't0: loop {
		let t1: u32;
		if ((a1) < (32u32)) {
			t1 = a1;
		} else {
			t1 = 32u32;
		}
		if !(x2 < t1) { break; }
		't2: {
			x3 = i0923fb02808295b1(l, lid0, live, a2 as u64, x2);
			if ((x3) >= (a3)) {
				break 't2;
			}
			x4 = a3.wrapping_sub(x3).wrapping_sub(1u64).wrapping_mul(64u64).checked_div(a1 as u64).unwrap_or(0);
			x5 = 1u64.wrapping_shl((x2 as u64) as u32);
			let t3: u64;
			if ((x5) < (x4)) {
				t3 = x5;
			} else {
				t3 = x4;
			}
			x4 = t3;
			let t4: u64;
			if ((x4) > (x1)) {
				t4 = x4;
			} else {
				t4 = x1;
			}
			x1 = t4;
		}
		let t5 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `ch_w64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0adfd6447a528047(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `delta_sort_again`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ae9de9c8bf4cb17(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(16u32.wrapping_mul(x3));
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() ^ 1u32);
	res = 16u32.wrapping_mul(x3) < x2;
	return res;
}

/// `text_hex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0afeaf46552c1f3a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3: R<1> = R([x1[0]]);
		let t4 = x0 + cat_w(t3, Z1);
		let t5 = lda_u8(t4, t1);
		let t6 = splat(43i32 as u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		t2 = R([vbslq_u32(t1[0], t7[0], t2[0])]);
	}
	let t8: R<1> = R([vandq_u32(t2[0], live[0])]);
	if any(&t8) {
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32(x1[0], t9[0])]);
		let t11 = x1;
		x1 = t10;
	}
	let t12: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t14 = live;
	loop {
		let t15: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		t14 = R([vandq_u32(t14[0], t15[0])]);
		if !any(&t14) { break; }
		let t16: R<1> = R([x1[0]]);
		let t17 = x0 + cat_w(t16, Z1);
		x4 = lda_u8(t17, t14);
		let t18 = splat(48u32);
		let t19: R<1> = R([vsubq_u32(x4[0], t18[0])]);
		let t20 = splat(10u32);
		let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
		let mut t22 = Z1;
		let t23: R<1> = R([vandq_u32(t14[0], t21[0])]);
		let t24: R<1> = R([vbicq_u32(t14[0], t21[0])]);
		{
			let t25: R<1> = R([vsubq_u32(x4[0], t18[0])]);
			t22 = R([vbslq_u32(t23[0], t25[0], t22[0])]);
		}
		{
			let t26 = splat(32u32);
			let t27: R<1> = R([vorrq_u32(x4[0], t26[0])]);
			let t28 = splat(97u32);
			let t29: R<1> = R([vsubq_u32(t27[0], t28[0])]);
			let t30 = splat(6u32);
			let t31: R<1> = R([vcltq_u32(t29[0], t30[0])]);
			let mut t32 = Z1;
			let t33: R<1> = R([vandq_u32(t24[0], t31[0])]);
			let t34: R<1> = R([vbicq_u32(t24[0], t31[0])]);
			{
				let t35: R<1> = R([vorrq_u32(x4[0], t26[0])]);
				let t36: R<1> = R([vsubq_u32(t35[0], t28[0])]);
				let t37: R<1> = R([vaddq_u32(t36[0], t20[0])]);
				t32 = R([vbslq_u32(t33[0], t37[0], t32[0])]);
			}
			{
				let t38 = splat(16u32);
				t32 = R([vbslq_u32(t34[0], t38[0], t32[0])]);
			}
			t22 = R([vbslq_u32(t24[0], t32[0], t22[0])]);
		}
		x5 = t22;
		let t39 = splat(16u32);
		let t40: R<1> = R([vceqq_u32(x5[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(t40[0], t14[0])]);
		if any(&t41) {
			let t42 = splat(4294967295u32);
			res = R([vbslq_u32(t14[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t43: R<1> = R([vandq_u32(t14[0], live[0])]);
		if any(&t43) {
			let t44 = x3 * splat64(16u64);
			let t45: R<1> = R([x5[0]]);
			let t46 = t44 + cat_w(t45, Z1);
			x3 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t46[r], x3[r])));
			let t47 = lt64(splat64(4294967295u64), x3);
			let t48: R<1> = R([vandq_u32(t47[0], t14[0])]);
			if any(&t48) {
				let t49 = splat(4294967295u32);
				res = R([vbslq_u32(t14[0], t49[0], res[0])]);
				live = R([vbicq_u32(live[0], t14[0])]);
			}
		}
		let t50: R<1> = R([vandq_u32(t14[0], live[0])]);
		let t51 = splat(1u32);
		let t52: R<1> = R([vaddq_u32(x1[0], t51[0])]);
		let t53 = x1;
		x1 = t52;
		t14 = R([vandq_u32(t14[0], live[0])]);
	}
	if any(&live) {
		let t54: R<1> = R([x3[0]]);
		res = R([vbslq_u32(live[0], t54[0], res[0])]);
		return res;
	}
	res
}

/// `ch_mark_groups`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b2abb4c495a2a9c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = x1.wrapping_add(48u32);
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = i5b5ab549180cda2f(l, lid0, live, x0, x3);
		if (((x0.wrapping_add(((x3) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
			x6 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
			x7 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
			x9 = 0u32;
			x10 = 0u32;
			x11 = 0u32;
			x12 = 0u32;
			loop {
				if !(x12 < x6) { break; }
				x13 = (x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x12)))) as u64) as usize) as *const u32).read_unaligned();
				if ((x13) == (6u32)) {
					x9 = 1u32;
				}
				if ((x13) == (1u32)) {
					x10 = x10 | 1u32.wrapping_shl(x12 as u32);
				}
				let t1 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let mut t2: bool = (x7 & 255u32) == 255u32;
			if t2 {
				t2 = x9 == 0u32;
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x10 != 0u32;
			}
			let mut t4: bool = t3;
			if t4 {
				t4 = x8 != 4294967295u32;
			}
			if t4 {
				x14 = x5;
				let t5: u32;
				if ((((x2).wrapping_sub(1u32)).wrapping_sub(x4)) < (8u32)) {
					t5 = x2.wrapping_sub(1u32).wrapping_sub(x4);
				} else {
					t5 = 8u32;
				}
				x15 = t5;
				x16 = 1u32;
				't6: loop {
					if !(x16 <= x15) { break; }
					x17 = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned();
					x18 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					let mut t7: bool = x17 != 3u32;
					if t7 {
						t7 = x17 != 4u32;
					}
					let mut t8: bool = t7;
					if t8 {
						t8 = x17 != 5u32;
					}
					if t8 {
						break 't6;
					}
					let t9 = id9dd9710a31bb56e(l, lid0, live, x0, x14, x8, 1u32);
					x19 = (x0.wrapping_add((x14.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
					let mut t10: bool = x17 == 3u32;
					if t10 {
						t10 = (x18.wrapping_shr(16u32 as u32) & 1u32) == 0u32;
					}
					let mut t11: bool = t10;
					if t11 {
						t11 = (x18 & 255u32) == 255u32;
					}
					let mut t12: bool = t11;
					if t12 {
						let t13 = i58156637776396cc(l, lid0, live, x0, x14);
						t12 = !t13;
					}
					let mut t14: bool = t12;
					if t14 {
						t14 = x19 != 0u32;
					}
					let mut t15: bool = t14;
					if t15 {
						let t16 = id9dd9710a31bb56e(l, lid0, live, x0, x14, x8, 0u32);
						t15 = (t16 & x10) == x10;
					}
					if t15 {
						x11 = x11 | 1u32.wrapping_shl(x16.wrapping_sub(1u32) as u32);
					}
					x14 = i5b5ab549180cda2f(l, lid0, live, x0, x14);
					let t17 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x7 & (!33423360u32)) | x11.wrapping_shl(17u32 as u32));
		}
		x3 = x5;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b6b8c2d38821fa9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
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
		let t2 = i3f6fd0a92e38e31c(l, lid0, t1, x0, &mut x3, &mut x4);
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
					let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t21 = [0u32; 16];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t19[8 + j] as u64) << 32 | t19[j] as u64, (t20[8 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[8 + j] = (t24 >> 32) as u32;
					}
					t17 = core::mem::transmute::<[u32; 16], R<2>>(t21);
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

/// `po_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b6bf67059440238(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>, x4: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7, mut x9] = [Z1; 3];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = i8f6355b96b825c8d(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = iota(x1i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x1b as *const u8, t2, 64);
	let t4 = i66d6ec71e709a1d5(l, lid0, live, x0, x1b, x1i, x2);
	let t5 = if1a36b5535dd44a3(l, lid0, live, t3, x5, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t0[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		res = R([vbslq_u32(t7[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		x6 = t0;
		x7 = R([x5[0]]);
		x8 = 0u32;
		let t8 = ix_on(live, t1);
		let t9 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = t9 + splat64(320u64);
		x9 = lda_u32(t10, live);
		let mut t11 = live;
		loop {
			let t12 = bits(&t11);
			if t12.count_ones() <= 2 {
				let mut t13 = t12;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut x6_j: u32 = t14[j];
					let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut x7_j: u32 = t15[j];
					let mut x8_j: u32 = x8;
					let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut x9_j: u32 = t16[j];
					loop {
						let mut t17: bool = x8_j < x9_j;
						if t17 {
							t17 = x6_j == 4294967295u32;
						}
						if !t17 { break; }
						let mut t18: bool = x7_j != 0u32;
						if t18 {
							t18 = (((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)) as usize as u64) as u64).wrapping_add(8u64) as *const *const u8).read_unaligned().wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x8_j).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned() == x7_j;
						}
						if t18 {
							x6_j = x8_j;
						}
						let t19 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t20 = words1(x6);
					t20[j] = x6_j as u32;
					x6 = regs1(t20);
				}
				break;
			}
			let t21 = splat(x8);
			let t22: R<1> = R([vcltq_u32(t21[0], x9[0])]);
			let t23: R<1> = R([vceqq_u32(x6[0], t0[0])]);
			let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
			t11 = R([vandq_u32(t11[0], t24[0])]);
			if !any(&t11) { break; }
			let t25 = Z1;
			let t26: R<1> = R([vcneq_u32(x7[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t11[0], t26[0])]);
			let mut t28: R<1> = t26;
			if any(&t27) {
				let t29 = ix_on(t27, t1);
				let t30 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t29, 64);
				let t31 = t30 + splat64(384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x8).wrapping_add(0u32))) as u64);
				let t32 = lda_u32(t31, t27);
				let t33: R<1> = R([vceqq_u32(t32[0], x7[0])]);
				t28 = R([vbslq_u32(t27[0], t33[0], t28[0])]);
			}
			let t34: R<1> = R([vandq_u32(t11[0], t28[0])]);
			{
				let t35 = splat(x8);
				x6 = R([vbslq_u32(t34[0], t35[0], x6[0])]);
			}
			let t36: R<1> = R([vandq_u32(t11[0], live[0])]);
			let t37 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t38: R<1> = R([vceqq_u32(x6[0], t0[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		{
			res = R([vbslq_u32(t39[0], t0[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
		if any(&live) {
			let t40 = ix_on(live, t1);
			let t41 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t40, 64);
			let t42 = splat(8u32);
			let t43: R<1> = R([vmulq_u32(t42[0], x6[0])]);
			let t44 = splat(3u32);
			let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
			let t46 = splat(4u32);
			let t47: R<1> = R([vmulq_u32(t46[0], t45[0])]);
			let t48 = splat(384u32);
			let t49: R<1> = R([vaddq_u32(t48[0], t47[0])]);
			let t50: R<1> = R([t49[0]]);
			let t51 = t41 + cat_w(t50, Z1);
			let t52 = lda_u32(t51, live);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t52[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let t53 = ix_on(live, t1);
			let t54 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t53, 64);
			let t55: R<1> = R([vmulq_u32(t42[0], x6[0])]);
			let t56 = splat(2u32);
			let t57: R<1> = R([vaddq_u32(t55[0], t56[0])]);
			let t58: R<1> = R([vmulq_u32(t46[0], t57[0])]);
			let t59: R<1> = R([vaddq_u32(t48[0], t58[0])]);
			let t60: R<1> = R([t59[0]]);
			let t61 = t54 + cat_w(t60, Z1);
			let t62 = lda_u32(t61, live);
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t62[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			res = R([vbslq_u32(live[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_side`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b8281fed599b1b8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 32], x2: u32, x3: R<1>) -> R<2> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z1; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = i4c38b4c45e6147e9(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = i4c38b4c45e6147e9(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t4 = i7de911ca8cf700d8(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = R([t4[0]]);
	let t5: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], t2[0])]);
	let t7 = i7de911ca8cf700d8(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = R([t7[0]]);
	let t8 = i4c38b4c45e6147e9(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	x9 = R([vshlq_u32(t10[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t11: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t12: R<1> = R([vsubq_u32(x9[0], t11[0])]);
	x10 = idac1e0f63776b4cc(l, lid0, live, t2, t12);
	let t13: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t14 = splat(3u32);
	x11 = R([vandq_u32(t13[0], t14[0])]);
	let t15 = Z1;
	let t16: R<1> = R([vceqq_u32(x11[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		t17 = R([vbslq_u32(t18[0], t15[0], t17[0])]);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21: R<1> = R([vsubq_u32(x11[0], t20[0])]);
		let t22 = splat(2u32);
		let t23: R<1> = R([vmulq_u32(t22[0], t21[0])]);
		let t24: R<1> = R([vaddq_u32(x7[0], t23[0])]);
		let t25: R<1>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
			let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t27[j], t28[j]);
				t29[j] = t31;
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			t25 = idac1e0f63776b4cc(l, lid0, t19, t24, x8);
		}
		let t32 = i7de911ca8cf700d8(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<1> = R([t32[0]]);
		t17 = R([vbslq_u32(t19[0], t33[0], t17[0])]);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35: R<1> = R([vmulq_u32(t34[0], x11[0])]);
	let t36: R<1> = R([vaddq_u32(x7[0], t35[0])]);
	let t37 = idac1e0f63776b4cc(l, lid0, live, t36, x8);
	let t38 = i7de911ca8cf700d8(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
	x13 = R([t38[0]]);
	let t39: R<1> = R([vmulq_u32(t34[0], x10[0])]);
	x14 = R([vaddq_u32(x7[0], t39[0])]);
	x15 = R([vandq_u32(x3[0], t9[0])]);
	x16 = 9259542123273814144u64;
	let t40: R<1> = R([x15[0]]);
	x17 = cat_w(t40, Z1) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t41 = live;
	loop {
		let t42: R<1> = R([vcltq_u32(x19[0], x13[0])]);
		t41 = R([vandq_u32(t41[0], t42[0])]);
		if !any(&t41) { break; }
		let t43: R<1> = R([vaddq_u32(x14[0], x19[0])]);
		let t44: R<1>;
		let t45 = bits(&t41);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t48 = [0u32; 8];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t46[j], t47[j]);
				t48[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
		} else {
			t44 = idac1e0f63776b4cc(l, lid0, t41, t43, x8);
		}
		x20 = i7de911ca8cf700d8(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
		let t51 = x20 | splat64(x16);
		let t52 = x17 & splat64(!x16);
		x21 = t51 - t52;
		let t53: R<2> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t54 = t53 & x17;
		let t55 = x20 ^ x17;
		let t56 = !t55;
		let t57 = !x21;
		let t58 = t56 & t57;
		let t59 = t54 | t58;
		x22 = splat64(x16) & t59;
		x23 = R([vsubq_u32(x13[0], x19[0])]);
		let t60 = splat(8u32);
		let t61: R<1> = R([vcgeq_u32(x23[0], t60[0])]);
		let mut t62 = Z2;
		let t63: R<1> = R([vandq_u32(t41[0], t61[0])]);
		let t64: R<1> = R([vbicq_u32(t41[0], t61[0])]);
		{
			t62 = R(core::array::from_fn(|r| vbslq_u32(t63[0], x22[r], t62[r])));
		}
		{
			let t65: R<1> = R([vmulq_u32(t60[0], x23[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = shlv64(splat64(1u64), t66);
			let t68 = t67 - splat64(1u64);
			let t69 = x22 & t68;
			t62 = R(core::array::from_fn(|r| vbslq_u32(t64[0], t69[r], t62[r])));
		}
		let t70: R<1>;
		let t71 = bits(&t41);
		if t71.count_ones() <= 2 {
			let t72 = core::mem::transmute::<R<2>, [u32; 16]>(t62);
			let mut t73 = [0u32; 8];
			let mut t74 = t71;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i810d938260f55650(l, lid0, splat(u32::MAX), (t72[8 + j] as u64) << 32 | t72[j] as u64);
				t73[j] = t75;
			}
			t70 = core::mem::transmute::<[u32; 8], R<1>>(t73);
		} else {
			t70 = i20c3911fd564d54f(l, lid0, t41, t62);
		}
		let t76: R<1> = R([vaddq_u32(x18[0], t70[0])]);
		x18 = R([vbslq_u32(t41[0], t76[0], x18[0])]);
		let t77: R<1> = R([vandq_u32(t41[0], live[0])]);
		x19 = R([vaddq_u32(x19[0], t60[0])]);
	}
	x12 = x18;
	let t78 = i4c38b4c45e6147e9(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<1> = R([vshlq_u32(t78[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t80 = splat(15u32);
	x24 = R([vandq_u32(t79[0], t80[0])]);
	let t81 = splat(1u32);
	let t82: R<1> = R([vsubq_u32(x10[0], t81[0])]);
	let t83: R<1> = R([vmulq_u32(t34[0], t82[0])]);
	let t84: R<1> = R([vaddq_u32(x7[0], t83[0])]);
	let t85 = idac1e0f63776b4cc(l, lid0, live, t84, x8);
	let t86 = i7de911ca8cf700d8(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = R([t86[0]]);
	let t87: R<1> = R([vaddq_u32(x14[0], x25[0])]);
	let t88: R<1> = R([vmulq_u32(x12[0], x24[0])]);
	let t89: R<1> = R([vaddq_u32(t87[0], t88[0])]);
	x26 = idac1e0f63776b4cc(l, lid0, live, t89, x8);
	let t90 = i7de911ca8cf700d8(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = i021962cfc8765814(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `rl_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b93bd43c346be7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `probe_of2`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bb36eb2c6e11139(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<2>, x4: u32, x5: R<2>) -> [[u8; 200]; 8] {
	let mut x6 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i4f31f119f8080060(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = splat(2u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64((x2 as u64) | (x4 as u64).wrapping_shl(4u64 as u32));
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	let t8 = words1(t3);
	stj_u64(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `wv_xvalue`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bcfe14bcf167490(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = splat(253u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = iota(x0i);
		let t8 = ix_on(t6, t7);
		let t9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t8, 120);
		let t10 = ix_on(t6, t7);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t6, t7);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t6, t7);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16 = splat(4u32);
		let t17: R<1> = R([vaddq_u32(t16[0], x2[0])]);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t17);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t18 = i5eb6b67aede8ef98(l, lid0, t6, t13, t15, t17);
		}
		let t26: R<1> = R([t18[0]]);
		let t27 = t11 + cat_w(t26, Z1);
		let t28 = lda_u32(t27, t6);
		let t29: R<1> = R([vaddq_u32(t28[0], x3[0])]);
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
			let mut t34 = [0u32; 16];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i358eb926e38b5413(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
				let t37: u64 = t36 as u64;
				t34[j] = t37 as u32;
				t34[8 + j] = (t37 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 16], R<2>>(t34);
		} else {
			t30 = i161679ae21517bdb(l, lid0, t6, t9, t29);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t30[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t38 = iota(x0i);
		let t39 = ix_on(live, t38);
		let t40 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t39, 120);
		let t41 = ix_on(live, t38);
		let t42 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t41, 120);
		let t43 = ix_on(live, t38);
		let t44 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t43, 120);
		let t45 = ix_on(live, t38);
		let t46 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t45, 120);
		let t47: R<1>;
		let t48 = bits(&live);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
			let mut t51 = [0u32; 8];
			let mut t52 = t48;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				let t53 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], 0u32);
				t51[j] = t53;
			}
			t47 = core::mem::transmute::<[u32; 8], R<1>>(t51);
		} else {
			let t54 = Z1;
			t47 = i5eb6b67aede8ef98(l, lid0, live, t44, t46, t54);
		}
		let t55: R<1> = R([t47[0]]);
		let t56 = t42 + cat_w(t55, Z1);
		let t57 = lda_u32(t56, live);
		let t58: R<1>;
		let t59 = bits(&live);
		if t59.count_ones() <= 2 {
			let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
			let t61 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
			let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t63 = [0u32; 8];
			let mut t64 = t59;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i9dffd2ab33210322(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j], t62[j]);
				t63[j] = t65;
			}
			t58 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t58 = i374348aecf310442(l, lid0, live, t40, t57, x2);
		}
		x4 = t58;
		let t66 = ix_on(live, t38);
		let t67 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t66, 120);
		let t68 = ix_on(live, t38);
		let t69 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t68, 120);
		let t70: R<1>;
		let t71 = bits(&live);
		if t71.count_ones() <= 2 {
			let t72 = core::mem::transmute::<R<2>, [u32; 16]>(t69);
			let t73 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t74 = [0u32; 8];
			let mut t75 = t71;
			while t75 != 0 {
				let j = t75.trailing_zeros() as usize;
				t75 &= t75 - 1;
				let t76 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j]);
				t74[j] = t76;
			}
			t70 = core::mem::transmute::<[u32; 8], R<1>>(t74);
		} else {
			t70 = i7c06c1558ed043dc(l, lid0, live, t69, x4);
		}
		let t77: R<1>;
		let t78 = bits(&live);
		if t78.count_ones() <= 2 {
			let t79 = core::mem::transmute::<R<2>, [u32; 16]>(t67);
			let t80 = core::mem::transmute::<R<1>, [u32; 8]>(t70);
			let mut t81 = [0u32; 8];
			let mut t82 = t78;
			while t82 != 0 {
				let j = t82.trailing_zeros() as usize;
				t82 &= t82 - 1;
				let t83 = i0eef5517b0747716(l, lid0, splat(u32::MAX), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as usize as *const u8, t80[j]);
				t81[j] = vgetq_lane_u32::<0>(t83[0]);
			}
			t77 = core::mem::transmute::<[u32; 8], R<1>>(t81);
		} else {
			t77 = id5731f759ce68c43(l, lid0, live, t67, t70);
		}
		x5 = t77;
		let t84 = ix_on(live, t38);
		let t85 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t84, 120);
		let t86: R<1>;
		let t87 = bits(&live);
		if t87.count_ones() <= 2 {
			let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
			let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t90 = [0u32; 8];
			let mut t91 = t87;
			while t91 != 0 {
				let j = t91.trailing_zeros() as usize;
				t91 &= t91 - 1;
				let t92 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j]);
				t90[j] = t92;
			}
			t86 = core::mem::transmute::<[u32; 8], R<1>>(t90);
		} else {
			t86 = i4e7f85ed6c92bde8(l, lid0, live, t85, x4);
		}
		let t93 = splat(2u32);
		let t94: R<1> = R([vceqq_u32(t86[0], t93[0])]);
		let mut t95 = Z1;
		let t96: R<1> = R([vandq_u32(live[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(live[0], t94[0])]);
		if any(&t96) {
			let t98 = ix_on(t96, t38);
			let t99 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t98, 120);
			let t100: R<1>;
			let t101 = bits(&t96);
			if t101.count_ones() <= 2 {
				let t102 = core::mem::transmute::<R<2>, [u32; 16]>(t99);
				let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t104 = [0u32; 8];
				let mut t105 = t101;
				while t105 != 0 {
					let j = t105.trailing_zeros() as usize;
					t105 &= t105 - 1;
					let t106: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t107 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t102[8 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t106, t103[j]);
					t104[j] = t107;
				}
				t100 = core::mem::transmute::<[u32; 8], R<1>>(t104);
			} else {
				t100 = ia4ee76a0e62a3888(l, lid0, t96, t99, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			t95 = R([vbslq_u32(t96[0], t100[0], t95[0])]);
		}
		{
			let t108 = splat(4294967295u32);
			t95 = R([vbslq_u32(t97[0], t108[0], t95[0])]);
		}
		x6 = t95;
		let t109 = splat(4294967295u32);
		let t110: R<1> = R([vcneq_u32(x6[0], t109[0])]);
		let t111: R<1> = R([vandq_u32(live[0], t110[0])]);
		if any(&t111) {
			let t112 = ix_on(t111, t38);
			let t113 = ld_u64(x0b as *const u8, t112, 120);
			let t114: R<2>;
			let t115 = bits(&t111);
			if t115.count_ones() <= 2 {
				let t116 = core::mem::transmute::<R<2>, [u32; 16]>(t113);
				let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t118 = [0u32; 16];
				let mut t119 = t115;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t121 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t120, t117[j]);
					let t122: u64 = t121 as usize as u64;
					t118[j] = t122 as u32;
					t118[8 + j] = (t122 >> 32) as u32;
				}
				t114 = core::mem::transmute::<[u32; 16], R<2>>(t118);
			} else {
				t114 = ic53d5b3159084c5f(l, lid0, t111, t113, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			let t123 = ix_on(t111, t38);
			let t124 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t123, 120);
			let t125 = ix_on(t111, t38);
			let t126 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t125, 120);
			let t127 = ix_on(t111, t38);
			let t128 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t127, 120);
			let t129 = splat(4u32);
			let t130: R<1> = R([vaddq_u32(t129[0], x2[0])]);
			let t131: R<1>;
			let t132 = bits(&t111);
			if t132.count_ones() <= 2 {
				let t133 = core::mem::transmute::<R<2>, [u32; 16]>(t126);
				let t134 = core::mem::transmute::<R<1>, [u32; 8]>(t128);
				let t135 = core::mem::transmute::<R<1>, [u32; 8]>(t130);
				let mut t136 = [0u32; 8];
				let mut t137 = t132;
				while t137 != 0 {
					let j = t137.trailing_zeros() as usize;
					t137 &= t137 - 1;
					let t138 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j], t135[j]);
					t136[j] = t138;
				}
				t131 = core::mem::transmute::<[u32; 8], R<1>>(t136);
			} else {
				t131 = i5eb6b67aede8ef98(l, lid0, t111, t126, t128, t130);
			}
			let t139: R<1> = R([t131[0]]);
			let t140 = t124 + cat_w(t139, Z1);
			let t141 = lda_u32(t140, t111);
			let t142: R<2>;
			let t143 = bits(&t111);
			if t143.count_ones() <= 2 {
				let t144 = core::mem::transmute::<R<2>, [u32; 16]>(t114);
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(t141);
				let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t147 = [0u32; 16];
				let mut t148 = t143;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], t146[j]);
					let t150: u64 = t149 as u64;
					t147[j] = t150 as u32;
					t147[8 + j] = (t150 >> 32) as u32;
				}
				t142 = core::mem::transmute::<[u32; 16], R<2>>(t147);
			} else {
				t142 = ida10d64194e4ab8c(l, lid0, t111, t114, t141, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t111[0], t142[r], res[r])));
			live = R([vbicq_u32(live[0], t111[0])]);
		}
		if any(&live) {
			let t151 = ix_on(live, t38);
			let t152 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t151, 120);
			let t153 = ix_on(live, t38);
			let t154 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t153, 120);
			let t155 = ix_on(live, t38);
			let t156 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t155, 120);
			let t157: R<1>;
			let t158 = bits(&live);
			if t158.count_ones() <= 2 {
				let t159 = core::mem::transmute::<R<2>, [u32; 16]>(t154);
				let t160 = core::mem::transmute::<R<1>, [u32; 8]>(t156);
				let mut t161 = [0u32; 8];
				let mut t162 = t158;
				while t162 != 0 {
					let j = t162.trailing_zeros() as usize;
					t162 &= t162 - 1;
					let t163 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t159[8 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8, t160[j], 2u32);
					t161[j] = t163;
				}
				t157 = core::mem::transmute::<[u32; 8], R<1>>(t161);
			} else {
				t157 = i5eb6b67aede8ef98(l, lid0, live, t154, t156, t93);
			}
			let t164: R<1> = R([t157[0]]);
			let t165 = t152 + cat_w(t164, Z1);
			x7 = lda_u32(t165, live);
			let t166 = ix_on(live, t38);
			let t167 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t166, 120);
			let t168: R<1>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<2>, [u32; 16]>(t167);
				let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t172 = [0u32; 8];
				let mut t173 = t169;
				while t173 != 0 {
					let j = t173.trailing_zeros() as usize;
					t173 &= t173 - 1;
					let t174 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t170[8 + j] as u64) << 32 | t170[j] as u64) as usize as *const u8, t171[j]);
					t172[j] = t174;
				}
				t168 = core::mem::transmute::<[u32; 8], R<1>>(t172);
			} else {
				t168 = i4e7f85ed6c92bde8(l, lid0, live, t167, x4);
			}
			let t175: R<1> = R([vceqq_u32(t168[0], t93[0])]);
			let t176: R<1> = R([vandq_u32(live[0], t175[0])]);
			let mut t177: R<1> = t175;
			if any(&t176) {
				let t178 = ix_on(t176, t38);
				let t179 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t178, 120);
				let t180: R<1>;
				let t181 = bits(&t176);
				if t181.count_ones() <= 2 {
					let t182 = core::mem::transmute::<R<2>, [u32; 16]>(t179);
					let t183 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t184 = [0u32; 8];
					let mut t185 = t181;
					while t185 != 0 {
						let j = t185.trailing_zeros() as usize;
						t185 &= t185 - 1;
						let t186 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t182[8 + j] as u64) << 32 | t182[j] as u64) as usize as *const u8, t183[j]);
						t184[j] = if t186 { u32::MAX } else { 0 };
					}
					t180 = core::mem::transmute::<[u32; 8], R<1>>(t184);
				} else {
					t180 = i9b718872bf565273(l, lid0, t176, t179, x4);
				}
				t177 = R([vbslq_u32(t176[0], t180[0], t177[0])]);
			}
			let t187: R<1> = R([vandq_u32(live[0], t177[0])]);
			{
				let t188: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
				x7 = R([vbslq_u32(t187[0], t188[0], x7[0])]);
			}
			let t189 = ix_on(live, t38);
			let t190 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t189, 120);
			let t191 = ix_on(live, t38);
			let t192 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t191, 120);
			let t193 = ix_on(live, t38);
			let t194 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t193, 120);
			let t195 = splat(4u32);
			let t196: R<1> = R([vaddq_u32(t195[0], x2[0])]);
			let t197: R<1>;
			let t198 = bits(&live);
			if t198.count_ones() <= 2 {
				let t199 = core::mem::transmute::<R<2>, [u32; 16]>(t192);
				let t200 = core::mem::transmute::<R<1>, [u32; 8]>(t194);
				let t201 = core::mem::transmute::<R<1>, [u32; 8]>(t196);
				let mut t202 = [0u32; 8];
				let mut t203 = t198;
				while t203 != 0 {
					let j = t203.trailing_zeros() as usize;
					t203 &= t203 - 1;
					let t204 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t199[8 + j] as u64) << 32 | t199[j] as u64) as usize as *const u8, t200[j], t201[j]);
					t202[j] = t204;
				}
				t197 = core::mem::transmute::<[u32; 8], R<1>>(t202);
			} else {
				t197 = i5eb6b67aede8ef98(l, lid0, live, t192, t194, t196);
			}
			let t205: R<1> = R([t197[0]]);
			let t206 = t190 + cat_w(t205, Z1);
			x8 = lda_u32(t206, live);
			let t207 = ix_on(live, t38);
			let t208 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t207, 120);
			let t209: R<1>;
			let t210 = bits(&live);
			if t210.count_ones() <= 2 {
				let t211 = core::mem::transmute::<R<2>, [u32; 16]>(t208);
				let t212 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t213 = [0u32; 8];
				let mut t214 = t210;
				while t214 != 0 {
					let j = t214.trailing_zeros() as usize;
					t214 &= t214 - 1;
					let t215: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t216 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t211[8 + j] as u64) << 32 | t211[j] as u64) as usize as *const u8, t215, t212[j]);
					t213[j] = t216;
				}
				t209 = core::mem::transmute::<[u32; 8], R<1>>(t213);
			} else {
				t209 = i94906cee77530d09(l, lid0, live, t208, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x9 = t209;
			let t217 = splat(2147483648u32);
			let t218: R<1> = R([vandq_u32(x8[0], t217[0])]);
			let t219 = Z1;
			let t220: R<1> = R([vcneq_u32(t218[0], t219[0])]);
			let t221: R<1> = R([vcneq_u32(x9[0], t109[0])]);
			let t222: R<1> = R([vandq_u32(t220[0], t221[0])]);
			let t223: R<1> = R([vandq_u32(live[0], t222[0])]);
			if any(&t223) {
				let t224 = ix_on(t223, t38);
				let t225 = ld_u64(x0b as *const u8, t224, 120);
				let t226: R<2>;
				let t227 = bits(&t223);
				if t227.count_ones() <= 2 {
					let t228 = core::mem::transmute::<R<2>, [u32; 16]>(t225);
					let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let t231 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t232 = [0u32; 16];
					let mut t233 = t227;
					while t233 != 0 {
						let j = t233.trailing_zeros() as usize;
						t233 &= t233 - 1;
						let t234: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t235 = i303338d114a2f49b(l, lid0, splat(u32::MAX), ((t228[8 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, t234, t229[j], t230[j], t231[j]);
						let t236: u64 = t235 as u64;
						t232[j] = t236 as u32;
						t232[8 + j] = (t236 >> 32) as u32;
					}
					t226 = core::mem::transmute::<[u32; 16], R<2>>(t232);
				} else {
					t226 = ibef5d0136a2caeb5(l, lid0, t223, t225, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t223[0], t226[r], res[r])));
				live = R([vbicq_u32(live[0], t223[0])]);
			}
			if any(&live) {
				let t237 = ix_on(live, t38);
				let t238 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t237, 120);
				let t239: R<1>;
				let t240 = bits(&live);
				if t240.count_ones() <= 2 {
					let t241 = core::mem::transmute::<R<2>, [u32; 16]>(t238);
					let t242 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t243 = [0u32; 8];
					let mut t244 = t240;
					while t244 != 0 {
						let j = t244.trailing_zeros() as usize;
						t244 &= t244 - 1;
						let t245 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t241[8 + j] as u64) << 32 | t241[j] as u64) as usize as *const u8, t242[j]);
						t243[j] = t245;
					}
					t239 = core::mem::transmute::<[u32; 8], R<1>>(t243);
				} else {
					t239 = i4e7f85ed6c92bde8(l, lid0, live, t238, x4);
				}
				let t246: R<1>;
				let t247 = bits(&live);
				if t247.count_ones() <= 2 {
					let t248 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let t249 = core::mem::transmute::<R<1>, [u32; 8]>(t239);
					let t250 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t251 = [0u32; 8];
					let mut t252 = t247;
					while t252 != 0 {
						let j = t252.trailing_zeros() as usize;
						t252 &= t252 - 1;
						let t253 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t248[j], t249[j], t250[j] as i32);
						t251[j] = t253;
					}
					t246 = core::mem::transmute::<[u32; 8], R<1>>(t251);
				} else {
					t246 = i7a9abf01ebb4155a(l, lid0, live, x0b, x0i, x5, t239, x7);
				}
				x10 = t246;
				let t254 = ix_on(live, t38);
				let t255 = ld_u64(x0b as *const u8, t254, 120);
				let t256 = ix_on(live, t38);
				let t257 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t256, 120);
				let t258 = i3bd8a1c2c134cf02(l, lid0, live, t255, t257, x5, x10, x8, x3);
				res = R(core::array::from_fn(|r| vbslq_u32(live[0], t258[r], res[r])));
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `px_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd1cdfa0cb3bdb2(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 328u32.wrapping_add(4u32.wrapping_mul(x0));
	return res;
}

/// `tr_pop`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd5379b4be2d611(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < 32u32) { break; }
		x1 = x1.wrapping_add(x0.wrapping_shr(x2 as u32) & 1u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `i128_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c3af27f6c67a55e(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> [u8; 16] {
	let mut x1_0: u64 = 0;
	let mut x1_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = x0 as u64;
	x1_8 = x0.wrapping_shr(63i64 as u32);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x1_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `ukl_reduce64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c8f0abfc36d3c6c(l: &Launch, lid0: u32, x0: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z1;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<2>;
	if ((x0) == (1u32)) {
		let mut t1 = Z2;
		let t2: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x1[r], t1[r])));
		}
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(t2[0], x2[r], t1[r])));
		}
		t0 = t1;
	} else {
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x2[r], t3[r])));
		}
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], x1[r], t3[r])));
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `chains_names_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cb83e65e8470f11(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ib8ff27fd109c0e5d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib8ff27fd109c0e5d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `src_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cb93759d5b3583c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 48);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = i4dd560d257a0a1c8(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i4dd560d257a0a1c8(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t8[0], t9[0])]);
			let t12: R<1> = R([vbicq_u32(t8[0], t9[0])]);
			{
				let t13 = splat((-1i32) as u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = R([vbslq_u32(t12[0], t14[0], t10[0])]);
			}
			res = R([vbslq_u32(t8[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}


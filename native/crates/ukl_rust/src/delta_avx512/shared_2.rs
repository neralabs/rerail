//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_within`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i067df76ed15508c4(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let [mut x9, mut x10] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x4[0], t0[0])]);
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
				let t8: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t9 = i007c3db79376a3eb(l, lid0, splat(u32::MAX), t8);
				t6[j] = if t9 { u32::MAX } else { 0 };
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = ib2e134314fc8d6d6(l, lid0, t2, x0b.wrapping_add(40u64 as usize), x0i);
		}
		t3 = R([vbslq_u32(t2[0], t4[0], t3[0])]);
	}
	let t10: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t10) {
		let t11 = iota(x0i);
		let t12 = ix_on(t10, t11);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
		let t14: R<1>;
		let t15 = bits(&t10);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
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
			t14 = i5fc9e3d704c246fd(l, lid0, t10, t13, x3, 1u32);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(t14[0], t21[0])]);
		let t23 = ix_on(t10, t11);
		let t24 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(48u64 as usize) as *const u8, t23, 120);
		let t25 = bits(&t10);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				i8c62707096ea8a73(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t26[j], 9223372036854775808u64 as i64, ((t27[j] as usize).wrapping_mul(1) as u64) as i64);
			}
		} else {
			let t29 = splat64((9223372036854775808u64 as i64) as u64);
			let t30 = cat_w(lo(t24), Z1);
			ia45b7671c8a4e10f(l, lid0, t10, x1b, x1i, t22, t29, t30);
		}
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t31 = iota(x0i);
		let t32 = ix_on(live, t31);
		let t33 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t32, 120);
		let t34 = ie57d447be6cd1457(l, lid0, live, t33, x2, &mut x5, &mut x6, &mut x7);
		let t35: R<1> = R([vmvnq_u32(t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		{
			live = R([vbicq_u32(live[0], t36[0])]);
		}
		if any(&live) {
			let t37 = ix_on(live, t31);
			let t38 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t37, 120);
			x8 = i7c5854f00846a4b7(l, lid0, live, t38, x3, x7);
			let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
			let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
			{
				live = R([vbicq_u32(live[0], t40[0])]);
			}
			if any(&live) {
				let t41 = ix_on(live, t31);
				let t42 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t41, 120);
				let t43 = splat(12u32);
				let t44: R<1> = R([vaddq_u32(x5[0], t43[0])]);
				let t45: R<1> = R([t44[0]]);
				let t46 = t42 + cat_w(t45, Z1);
				let t47 = lda_u32(t46, live);
				let t48 = splat(255u32);
				let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
				let t50 = Z1;
				let t51: R<1> = R([vceqq_u32(x6[0], t50[0])]);
				let t52 = splat(1u32);
				let t53: R<1> = R([vsubq_u32(t52[0], x6[0])]);
				let t54 = i76407ef7fb0397e1(l, lid0, live, x5, t53);
				let t55 = i67078d79da4380e0(l, lid0, live, x0b, x0i, t54);
				i3ad7537c39e82121(l, lid0, live, t49, t51, t55, &mut x9, &mut x10);
				ia45b7671c8a4e10f(l, lid0, live, x1b, x1i, x8, x9, x10);
			}
		}
	}
}

/// `phase_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0695b21d57337786(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = ide03f4a4ce2de1df(l, lid0, live, x0, x2);
		x5 = i089732c819d78a5d(l, lid0, live, t0.as_ptr());
		let t1 = i5f24ed675e925d7d(l, lid0, live, x2);
		x6 = iae1f517d99912b43(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x2);
		let t3 = iae1f517d99912b43(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		let t4: u64;
		if ((a1) != (4294967295u32)) {
			let t5 = i23fa898e87babca6(l, lid0, live, a2, a1);
			t4 = (t5.wrapping_add(384usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		(x2.wrapping_add(384usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(t4));
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(56u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t6 = i31094903b6b44f74(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t6 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t7: u32;
	if ((x4) == (0u32)) {
		t7 = ie1516f91b8819a19(l, lid0, live, a2, a1, x5.wrapping_add(x6));
	} else {
		t7 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t7 as u64);
	let t8 = idb16c44b2d552bb4(l, lid0, live, a3);
	(x3.wrapping_add(368usize) as *mut u64).write_unaligned(t8 as u64);
}

/// `i128_sub`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06f9887af9339b8b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x1 as *const u64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x2_0: u64 = 0;
	let mut x2_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x2_0 = a0.wrapping_sub(a1);
	let t0: u32;
	if ((a0) < (a1)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	x2_8 = (a2 as u64).wrapping_sub(a3 as u64).wrapping_sub(t0 as u64) as i64;
	let mut t1 = [0u8; 16];
	(t1.as_mut_ptr().add(0) as *mut u64).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut i64).write_unaligned(x2_8);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i070243eebdaf57ee(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 192);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 192);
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
		let t16 = id0c0c804dbd9f7db(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 192);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 192);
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

/// `ukl_fence_device`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072aa7279677628a(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0753fbe25baac0cb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	let t0 = ia093cc804de6ba16(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = i04fd684fac7dfa1c(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `delta_work_reset`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `rr_tape_u32`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0802e85d949ee57f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u64) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1);
	res = lda_u32(t0, live);
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08049516ad3b5730(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z1; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R([vshrq_n_u32::<31>(t3[0])]);
	let t4 = splat(0i32 as u32);
	let t5: R<1> = R([vcneq_u32(x15[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = t6;
		let mut t8 = Z1;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R([vandq_u32(vbicq_u32(t7[0], t8[0]), t9[0])]);
			if !any(&t7) { break; }
			let mut t10 = Z1;
			let t11 = splat(8u32);
			let t12: R<1> = R([vaddq_u32(x10[0], t11[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = x0 + cat_w(t13, Z1);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16: R<1> = R([vaddq_u32(x10[0], t15[0])]);
			let t17: R<1> = R([t16[0]]);
			let t18 = x0 + cat_w(t17, Z1);
			x13 = lda_u64(t18, t7);
			let t19: R<1> = R([vcltq_u32(x6[0], x17[0])]);
			x18 = R([vshrq_n_u32::<31>(t19[0])]);
			let t20 = ne64(x13, splat64(0u64));
			x19 = R([vshrq_n_u32::<31>(t20[0])]);
			let t21: R<1> = R([vandq_u32(x18[0], x19[0])]);
			x20 = R([vandq_u32(t21[0], vdupq_n_u32(255))]);
			let t22: R<1> = R([vcneq_u32(x20[0], t4[0])]);
			let t23: R<1> = R([vandq_u32(t7[0], t22[0])]);
			if any(&t23) {
				let t24 = splat(4u32);
				let t25: R<1> = R([vaddq_u32(x10[0], t24[0])]);
				let t26: R<1> = R([t25[0]]);
				let t27 = x0 + cat_w(t26, Z1);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = R([vandq_u32(x21[0], t28[0])]);
				let t29: R<1> = R([vcneq_u32(x22[0], t0[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t23[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t23[0], t29[0])]);
				{
					let t33 = splat(x8);
					t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
				}
				{
					t30 = R([vbslq_u32(t32[0], x10[0], t30[0])]);
				}
				x23 = t30;
				let t34: R<1> = R([x13[0]]);
				x24 = R([vaddq_u32(x23[0], t34[0])]);
				let t35 = splat(152u32);
				let t36: R<1> = R([vaddq_u32(x10[0], t35[0])]);
				let t37: R<1> = R([t36[0]]);
				let t38 = x0 + cat_w(t37, Z1);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40: R<1> = R([vaddq_u32(x10[0], t39[0])]);
				let t41: R<1> = R([t40[0]]);
				let t42 = x0 + cat_w(t41, Z1);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R([vshrq_n_u32::<31>(t43[0])]);
				let t44: R<1> = R([vcltq_u32(x6[0], x26[0])]);
				x28 = R([vshrq_n_u32::<31>(t44[0])]);
				let t45: R<1> = R([vandq_u32(x27[0], x28[0])]);
				x29 = R([vandq_u32(t45[0], vdupq_n_u32(255))]);
				let t46: R<1> = R([x25[0]]);
				x30 = R([vaddq_u32(x10[0], t46[0])]);
				let t47: R<1> = R([vcneq_u32(x29[0], t4[0])]);
				let mut t48 = Z1;
				let t49: R<1> = R([vandq_u32(t23[0], t47[0])]);
				let t50: R<1> = R([vbicq_u32(t23[0], t47[0])]);
				{
					t48 = R([vbslq_u32(t49[0], x30[0], t48[0])]);
				}
				{
					t48 = R([vbslq_u32(t50[0], x24[0], t48[0])]);
				}
				x31 = t48;
				x32 = x31;
				x10 = R([vbslq_u32(t23[0], x32[0], x10[0])]);
				t10 = R([vorrq_u32(t10[0], t23[0])]);
			}
			let t51: R<1> = R([vbicq_u32(t7[0], t22[0])]);
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = R([vbslq_u32(t51[0], x33[0], x11[0])]);
				x12 = R([vbslq_u32(t51[0], x34[0], x12[0])]);
				t8 = R([vorrq_u32(t8[0], t51[0])]);
			}
		}
		x35 = R([vsubq_u32(x6[0], x12[0])]);
		let t52 = splat(40u32);
		x36 = R([vaddq_u32(x11[0], t52[0])]);
		let t53: R<2>;
		let t54 = bits(&t6);
		if t54.count_ones() <= 2 {
			let t55 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
			let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
			let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t59 = [0u32; 32];
			let mut t60 = t54;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = i5dc4dbab765c1694(l, lid0, splat(u32::MAX), ((t55[16 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], t57[j], t58[j]);
				t59[j] = vgetq_lane_u32::<0>(t61[0]);
				t59[16 + j] = vgetq_lane_u32::<0>(t61[1]);
			}
			t53 = core::mem::transmute::<[u32; 32], R<2>>(t59);
		} else {
			t53 = if8d8ed746820873a(l, lid0, t6, x0, x36, x35, x7);
		}
		x37 = t53;
		x38 = x37;
		x9 = R(core::array::from_fn(|r| vbslq_u32(t6[0], x38[r], x9[r])));
	}
	let t62: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t62) {
		let t63 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t63, t62);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t64: R<2>;
		let t65 = bits(&t62);
		if t65.count_ones() <= 2 {
			let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x40);
			let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t69 = [0u32; 32];
			let mut t70 = t65;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i5dc4dbab765c1694(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, x41, t67[j], t68[j]);
				t69[j] = vgetq_lane_u32::<0>(t71[0]);
				t69[16 + j] = vgetq_lane_u32::<0>(t71[1]);
			}
			t64 = core::mem::transmute::<[u32; 32], R<2>>(t69);
		} else {
			let t72 = splat(x41);
			t64 = if8d8ed746820873a(l, lid0, t62, x0, t72, x40, x7);
		}
		x42 = t64;
		x43 = x42;
		x9 = R(core::array::from_fn(|r| vbslq_u32(t62[0], x43[r], x9[r])));
	}
	res = x9;
	return res;
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `text_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i085f0e582c3bc668(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> [[u8; 24]; 16] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	x3_0 = 0usize as *const u8;
	let t0 = Z1;
	x3_8 = t0;
	x3_12 = t0;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 16];
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x3_8);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x3_12);
	for j in 0..16 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `wv_parent`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i087a041398aa1958(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(40u64);
	x2 = i110fa4169e3edb82(l, lid0, live, t1, t2, x1);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(x2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		t5 = R([vbslq_u32(t6[0], t3[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x2[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08818d2f910c9924(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = ice8caa1ae42aa2e5(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	if382b2afcdb58f9f(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	icf8b5fb81314175e(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `runs_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `phase_encplan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08a9be1e85633c93(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, arg5: *const u8) {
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
			id3ec1919cf2b71a3(l, lid0, live, x0, t0.as_ptr(), t1);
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
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
					t8[j] = t10;
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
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
					let mut t18 = [0u32; 16];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x8, x10, 0u32);
						t18[j] = t20;
					}
					t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
				} else {
					let t21 = ie943971df8d11813(l, lid0, t12, x0.wrapping_add(80usize), x8, x10, 0u32);
					t16 = splat(t21);
				}
				let t22 = ic2c16e48e902922f(l, lid0, t12, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t16);
				let t23 = Z1;
				let t24 = i0a0f64b086e4ab5f(l, lid0, t12, x1, x0.wrapping_add(80usize), t15, t22.as_ptr(), t23, x8, t23, x10, arg5);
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
					let mut t36 = [0u32; 16];
					let mut t37 = t35;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
						t36[j] = t38;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
				} else {
					let t39 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(80usize), x13, 0u32, 0u32);
					t34 = splat(t39);
				}
				let t40 = ib58a6508ce371302(l, lid0, t31, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t34);
				let t41: R<1>;
				let t42 = bits(&t31);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 16];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
						let t46 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), t45, 0u32, 0u32);
						t43[j] = t46;
					}
					t41 = core::mem::transmute::<[u32; 16], R<1>>(t43);
				} else {
					let t47: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
					let t48 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(80usize), t47, 0u32, 0u32);
					t41 = splat(t48);
				}
				let t49 = splat(56u32);
				let t50: R<1> = R([vaddq_u32(t41[0], t49[0])]);
				let t51 = ix_on(t31, t50);
				let t52 = ld_u32((x0.wrapping_add(80usize) as *const *const u8).read_unaligned() as *const u8, t51, 1);
				let t53 = ice4fd4076bf65f80(l, lid0, t31, t40.as_ptr(), t52);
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
				let t73 = ib8a92c807cc63848(l, lid0, t31, x1, x0.wrapping_add(80usize), t72, t53.as_ptr() as *const u8, 0u32, t59, x13, t67, 0u32, arg5);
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
					let mut t80 = [0u32; 16];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					let t83 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 0u32);
					t78 = splat(t83);
				}
				let t84 = ic2c16e48e902922f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t78);
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
				x20 = 0u32;
				x21 = 0u32;
				x22 = 0u32;
				x23 = 0u32;
				let t85: R<1>;
				let t86 = bits(&t77);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 16];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
						t87[j] = t89;
					}
					t85 = core::mem::transmute::<[u32; 16], R<1>>(t87);
				} else {
					let t90 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 0u32);
					t85 = splat(t90);
				}
				let t91 = ib58a6508ce371302(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t85);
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
						let mut t105 = [0u32; 32];
						let mut t106 = t104;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
							let t108: u64 = t107;
							t105[j] = t108 as u32;
							t105[16 + j] = (t108 >> 32) as u32;
						}
						t103 = core::mem::transmute::<[u32; 32], R<2>>(t105);
					} else {
						let t109 = ie9c6e8adeb442da2(l, lid0, t77, t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
						t103 = splat64(t109);
					}
					x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t103[r], x26[r])));
					let t110: R<1>;
					let t111 = bits(&t77);
					if t111.count_ones() <= 2 {
						let mut t112 = [0u32; 16];
						let mut t113 = t111;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 1u32);
							t112[j] = t114;
						}
						t110 = core::mem::transmute::<[u32; 16], R<1>>(t112);
					} else {
						let t115 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 1u32);
						t110 = splat(t115);
					}
					let t116 = ic2c16e48e902922f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t110);
					let t117: R<1>;
					let t118 = bits(&t77);
					if t118.count_ones() <= 2 {
						let mut t119 = [0u32; 16];
						let mut t120 = t118;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 2u32);
							t119[j] = t121;
						}
						t117 = core::mem::transmute::<[u32; 16], R<1>>(t119);
					} else {
						let t122 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 2u32);
						t117 = splat(t122);
					}
					let t123 = ic2c16e48e902922f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t117);
					let t124: R<2>;
					let t125 = bits(&t77);
					if t125.count_ones() <= 2 {
						let mut t126 = [0u32; 32];
						let mut t127 = t125;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							let t129: u64 = t128;
							t126[j] = t129 as u32;
							t126[16 + j] = (t129 >> 32) as u32;
						}
						t124 = core::mem::transmute::<[u32; 32], R<2>>(t126);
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
							let mut t135 = [0u32; 32];
							let mut t136 = t134;
							while t136 != 0 {
								let j = t136.trailing_zeros() as usize;
								t136 &= t136 - 1;
								let t137 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
								let t138: u64 = t137;
								t135[j] = t138 as u32;
								t135[16 + j] = (t138 >> 32) as u32;
							}
							t133 = core::mem::transmute::<[u32; 32], R<2>>(t135);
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
						let mut t142 = [0u32; 16];
						let mut t143 = t141;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144 = i59c15114f03ac938(l, lid0, splat(u32::MAX), x3, (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
							t142[j] = t144;
						}
						t140 = core::mem::transmute::<[u32; 16], R<1>>(t142);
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
								let mut t155 = [0u32; 16];
								let mut t156 = t154;
								while t156 != 0 {
									let j = t156.trailing_zeros() as usize;
									t156 &= t156 - 1;
									let t157 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 0u32);
									t155[j] = t157;
								}
								t153 = core::mem::transmute::<[u32; 16], R<1>>(t155);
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
								let mut t167 = [0u32; 16];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 3u32);
									t167[j] = t169;
								}
								t165 = core::mem::transmute::<[u32; 16], R<1>>(t167);
							} else {
								let t170 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 3u32);
								t165 = splat(t170);
							}
							let t171 = ic2c16e48e902922f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t165);
							let t172: R<2>;
							let t173 = bits(&t77);
							if t173.count_ones() <= 2 {
								let mut t174 = [0u32; 32];
								let mut t175 = t173;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									let t177: u64 = t176;
									t174[j] = t177 as u32;
									t174[16 + j] = (t177 >> 32) as u32;
								}
								t172 = core::mem::transmute::<[u32; 32], R<2>>(t174);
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
									let mut t183 = [0u32; 32];
									let mut t184 = t182;
									while t184 != 0 {
										let j = t184.trailing_zeros() as usize;
										t184 &= t184 - 1;
										let t185 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
										let t186: u64 = t185;
										t183[j] = t186 as u32;
										t183[16 + j] = (t186 >> 32) as u32;
									}
									t181 = core::mem::transmute::<[u32; 32], R<2>>(t183);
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
							let mut t190 = [0u32; 16];
							let mut t191 = t189;
							while t191 != 0 {
								let j = t191.trailing_zeros() as usize;
								t191 &= t191 - 1;
								let t192 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 4u32);
								t190[j] = t192;
							}
							t188 = core::mem::transmute::<[u32; 16], R<1>>(t190);
						} else {
							let t193 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 4u32);
							t188 = splat(t193);
						}
						let t194 = ic2c16e48e902922f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t188);
						let t195: R<1>;
						let t196 = bits(&t77);
						if t196.count_ones() <= 2 {
							let mut t197 = [0u32; 16];
							let mut t198 = t196;
							while t198 != 0 {
								let j = t198.trailing_zeros() as usize;
								t198 &= t198 - 1;
								let t199 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x13, 0u32, 5u32);
								t197[j] = t199;
							}
							t195 = core::mem::transmute::<[u32; 16], R<1>>(t197);
						} else {
							let t200 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(80usize), x13, 0u32, 5u32);
							t195 = splat(t200);
						}
						let t201 = ic2c16e48e902922f(l, lid0, t77, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t195);
						let t202: R<2>;
						let t203 = bits(&t77);
						if t203.count_ones() <= 2 {
							let mut t204 = [0u32; 32];
							let mut t205 = t203;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
								let t207: u64 = t206;
								t204[j] = t207 as u32;
								t204[16 + j] = (t207 >> 32) as u32;
							}
							t202 = core::mem::transmute::<[u32; 32], R<2>>(t204);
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
				let t211 = i56cefe4ec52e3a1f(l, lid0, t77, x1, x0.wrapping_add(80usize), x14.wrapping_add(8u32), x18.as_mut_ptr() as *const u8, 0u32, x13, x22, 0u32, arg5);
				let t212: R<1> = R([vmvnq_u32(t211[0])]);
				let t213: R<1> = R([vandq_u32(t77[0], t212[0])]);
				{
					live = R([vbicq_u32(live[0], t213[0])]);
				}
				let t214: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t33[0])]);
				if any(&t214) {
					let mut t215 = splat(if x20 != 0u32 { u32::MAX } else { 0 });
					if (((x20) != (0u32))) {
						let t216 = i56cefe4ec52e3a1f(l, lid0, t214, x1, x0.wrapping_add(80usize), x14.wrapping_add(72u32), x19.as_mut_ptr() as *const u8, 0u32, x13, x23, 0u32, arg5);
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
					let mut t224 = [0u32; 16];
					let mut t225 = t223;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x33, 0u32);
						t224[j] = t226;
					}
					t222 = core::mem::transmute::<[u32; 16], R<1>>(t224);
				} else {
					let t227 = i99c9e386671eeeeb(l, lid0, t220, x0.wrapping_add(80usize), x33, 0u32);
					t222 = splat(t227);
				}
				let t228 = ic2c16e48e902922f(l, lid0, t220, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t222);
				let t229 = i56cefe4ec52e3a1f(l, lid0, t220, x1, x0.wrapping_add(80usize), x34.wrapping_add(8u32), t228.as_ptr(), 1u32, x33, 0u32, 0u32, arg5);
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
						let mut t235 = [0u32; 16];
						let mut t236 = t234;
						while t236 != 0 {
							let j = t236.trailing_zeros() as usize;
							t236 &= t236 - 1;
							let t237 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), x33, 1u32);
							t235[j] = t237;
						}
						t233 = core::mem::transmute::<[u32; 16], R<1>>(t235);
					} else {
						let t238 = i99c9e386671eeeeb(l, lid0, t232, x0.wrapping_add(80usize), x33, 1u32);
						t233 = splat(t238);
					}
					let t239 = ic2c16e48e902922f(l, lid0, t232, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t233);
					let t240 = i56cefe4ec52e3a1f(l, lid0, t232, x1, x0.wrapping_add(80usize), x34.wrapping_add(72u32), t239.as_ptr(), 1u32, x33, 1u32, 0u32, arg5);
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
							let mut t246 = [0u32; 16];
							let mut t247 = t245;
							while t247 != 0 {
								let j = t247.trailing_zeros() as usize;
								t247 &= t247 - 1;
								let t248: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(80usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
								let t249 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(80usize), t248, 0u32, 0u32);
								t246[j] = t249;
							}
							t244 = core::mem::transmute::<[u32; 16], R<1>>(t246);
						} else {
							let t250: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(80usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
							let t251 = ie943971df8d11813(l, lid0, t243, x0.wrapping_add(80usize), t250, 0u32, 0u32);
							t244 = splat(t251);
						}
						let t252 = ic2c16e48e902922f(l, lid0, t243, (x0.wrapping_add(80usize) as *const *const u8).read_unaligned(), t244);
						let t253: u32 = (x0.wrapping_add(80usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(80usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
						let t254 = i56cefe4ec52e3a1f(l, lid0, t243, x1, x0.wrapping_add(80usize), x34.wrapping_add(136u32), t252.as_ptr(), 0u32, t253, 0u32, 0u32, arg5);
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

/// `pl_fold`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08ee839a51ea123f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x26, mut x27, mut x28, mut x29, mut x30, mut x37] = [Z1; 15];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x23, mut x24, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 15];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(1704u32))]);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(16 * r))));
	} else {
		let mut t2 = Z1;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	let t9 = Z1;
	let t10 = words1(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12: R<1> = R([vaddq_u32(x6[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18: R<1> = R([vaddq_u32(x6[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21: R<1> = R([vaddq_u32(x6[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23: R<1> = R([vceqq_u32(x8[0], t9[0])]);
	let t24 = splat(5u32);
	let t25: R<1> = R([vceqq_u32(x8[0], t24[0])]);
	let t26: R<1> = R([vorrq_u32(t23[0], t25[0])]);
	let t27 = splat(6u32);
	let t28: R<1> = R([vceqq_u32(x8[0], t27[0])]);
	let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
	let t30: R<1> = R([vmulq_u32(t20[0], x9[0])]);
	let t31 = splat(2560u32);
	let t32: R<1> = R([vaddq_u32(t31[0], t30[0])]);
	let t33 = splat(12u32);
	let t34: R<1> = R([vaddq_u32(t32[0], t33[0])]);
	let t35 = ix_on(live, t34);
	let t36 = ld_u32(x1 as *const u8, t35, 1);
	let t37: R<1> = R([vcneq_u32(t36[0], t9[0])]);
	let t38: R<1> = R([vorrq_u32(t29[0], t37[0])]);
	let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
	{
		live = R([vbicq_u32(live[0], t39[0])]);
	}
	if any(&live) {
		let t40 = iota(x4);
		let t41 = i7200d638baaeb69e(l, lid0, live, x0, x1, x2, x3, t40, x6);
		let t42 = iota(0u32);
		let t43 = ix_on(live, t42);
		let t44 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t43, 128);
		let t45: R<1> = R([vceqq_u32(t44[0], t9[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		{
			live = R([vbicq_u32(live[0], t46[0])]);
		}
		if any(&live) {
			let t47 = i7891e1f8175390e0(l, lid0, live, x3, x5, 0u32);
			x12 = ne64(t47, splat64(0u64));
			x13 = i7891e1f8175390e0(l, lid0, live, x3, x5, 1u32);
			x14 = splat64(0u64);
			let t48 = splat(48u32);
			x15 = R([vaddq_u32(x6[0], t48[0])]);
			x16 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x16);
				let t51: R<1> = R([vcltq_u32(t50[0], x10[0])]);
				let t52 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
				let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
				t49 = R([vandq_u32(t49[0], t53[0])]);
				if !any(&t49) { break; }
				let t54: R<2>;
				let t55 = bits(&t49);
				if t55.count_ones() <= 2 {
					let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t57 = [0u32; 32];
					let mut t58 = t55;
					while t58 != 0 {
						let j = t58.trailing_zeros() as usize;
						t58 &= t58 - 1;
						let t59 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t56[j], x16);
						let t60: u64 = t59;
						t57[j] = t60 as u32;
						t57[16 + j] = (t60 >> 32) as u32;
					}
					t54 = core::mem::transmute::<[u32; 32], R<2>>(t57);
				} else {
					t54 = i7891e1f8175390e0(l, lid0, t49, x3, x5, x16);
				}
				x17 = t54;
				let t61 = splat(680u32);
				let t62: R<1> = R([vaddq_u32(x5[0], t61[0])]);
				let t63 = splat(4u32.wrapping_mul(x16));
				let t64: R<1> = R([vaddq_u32(t62[0], t63[0])]);
				let t65 = ix_on(t49, t64);
				let t66 = ld_u32(x3 as *const u8, t65, 1);
				x18 = cat_w(lo(t66), Z1);
				let t67 = lt64(splat64(0u64), x17);
				let t68: R<1> = R([vandq_u32(t49[0], t67[0])]);
				if any(&t68) {
					let t69 = x17 + x18;
					let t70: R<2>;
					let t71 = bits(&t68);
					if t71.count_ones() <= 2 {
						let t72 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t73 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
						let mut t74 = [0u32; 32];
						let mut t75 = t71;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t72[16 + j] as u64) << 32 | t72[j] as u64, (t73[16 + j] as u64) << 32 | t73[j] as u64);
							let t77: u64 = t76;
							t74[j] = t77 as u32;
							t74[16 + j] = (t77 >> 32) as u32;
						}
						t70 = core::mem::transmute::<[u32; 32], R<2>>(t74);
					} else {
						t70 = ifb0ed58d024ed8fa(l, lid0, t68, x14, t69);
					}
					x14 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t70[r], x14[r])));
					let t78: R<1> = R([vaddq_u32(x15[0], t11[0])]);
					let t79 = ix_on(t68, t78);
					let t80 = ld_u32(x1 as *const u8, t79, 1);
					x19 = sx64(t80);
					let t81: R<1> = R([vaddq_u32(x15[0], t14[0])]);
					let t82 = ix_on(t68, t81);
					let t83 = ld_u32(x1 as *const u8, t82, 1);
					x20 = sx64(t83);
					let t84 = splat(4294967295u32);
					x21 = t84;
					x22 = 0u32;
					let mut t85 = t68;
					loop {
						let t86 = ix_on(t85, t42);
						let t87 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t86, 128);
						let t88 = splat(x22);
						let t89: R<1> = R([vcltq_u32(t88[0], t87[0])]);
						let t90: R<1> = R([vceqq_u32(x21[0], t84[0])]);
						let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
						t85 = R([vandq_u32(t85[0], t91[0])]);
						if !any(&t85) { break; }
						let t92 = splat64(x1 as usize as u64);
						let t93 = splat(x22);
						let t94 = ic3406835ba700319(l, lid0, t85, x0, t92, (t41.as_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32, t93);
						let t95 = splat64(x1 as usize as u64);
						let t96 = (t41.as_ptr() as *const u8).wrapping_add(72u64 as usize);
						i6362f46329d0855e(l, lid0, t85, x0, t95, t96, 0u32, t94, &mut x23, &mut x24);
						let t97 = eq64(x23, x19);
						let t98 = eq64(x24, x20);
						let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
						let t100: R<1> = R([vandq_u32(t85[0], t99[0])]);
						{
							let t101 = splat(x22);
							x21 = R([vbslq_u32(t100[0], t101[0], x21[0])]);
						}
						let t102: R<1> = R([vandq_u32(t85[0], live[0])]);
						let t103 = x22;
						x22 = x22.wrapping_add(1u32);
					}
					let t104: R<1> = R([vcneq_u32(x21[0], t84[0])]);
					let t105: R<1> = R([vandq_u32(t68[0], t104[0])]);
					if any(&t105) {
						let t106: R<2>;
						let t107 = bits(&t105);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let mut t109 = [0u32; 32];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t108[j], x16.wrapping_add(1u32));
								let t112: u64 = t111;
								t109[j] = t112 as u32;
								t109[16 + j] = (t112 >> 32) as u32;
							}
							t106 = core::mem::transmute::<[u32; 32], R<2>>(t109);
						} else {
							t106 = i7891e1f8175390e0(l, lid0, t105, x3, x5, x16.wrapping_add(1u32));
						}
						let t113: R<2>;
						let t114 = bits(&t105);
						if t114.count_ones() <= 2 {
							let t115 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
							let mut t116 = [0u32; 32];
							let mut t117 = t114;
							while t117 != 0 {
								let j = t117.trailing_zeros() as usize;
								t117 &= t117 - 1;
								let t118 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t115[16 + j] as u64) << 32 | t115[j] as u64, 65536u64);
								let t119: u64 = t118;
								t116[j] = t119 as u32;
								t116[16 + j] = (t119 >> 32) as u32;
							}
							t113 = core::mem::transmute::<[u32; 32], R<2>>(t116);
						} else {
							let t120 = splat64(65536u64);
							t113 = i10d091c8a05d7d02(l, lid0, t105, t106, t120);
						}
						let (mut t121xl, mut t121xh, mut t121yl, mut t121yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t121xl.as_mut_ptr().add(0), t113[0]); vst1q_u32(t121xh.as_mut_ptr().add(0), t113[1]); vst1q_u32(t121yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t121yh.as_mut_ptr().add(0), x17[1]);
						for j in 0..16 { let q = (((t121xh[j] as u64) << 32 | t121xl[j] as u64) as u64).checked_div(((t121yh[j] as u64) << 32 | t121yl[j] as u64) as u64).unwrap_or(0) as u64; t121xl[j] = q as u32; t121xh[j] = (q >> 32) as u32; }
						let t122: R<1> = R([vld1q_u32(t121xl.as_ptr().add(0))]);
						let t123: R<1> = R([vld1q_u32(t121xh.as_ptr().add(0))]);
						let t124 = cat_w(t122, t123);
						let t125 = splat(936u32);
						let t126: R<1> = R([vaddq_u32(x5[0], t125[0])]);
						let t127 = splat(8u32);
						let t128: R<1> = R([vmulq_u32(t127[0], x21[0])]);
						let t129: R<1> = R([vaddq_u32(t126[0], t128[0])]);
						let t130 = words1(t129);
						stj_u64(t105, t124, |j| (x3 as *mut u8).add(t130[j] as usize * 1));
						let t131 = splat(28u32);
						let t132: R<1> = R([vaddq_u32(x15[0], t131[0])]);
						let t133 = ix_on(t105, t132);
						let t134 = ld_u32(x1 as *const u8, t133, 1);
						let t135: R<1> = R([vaddq_u32(x15[0], t33[0])]);
						let t136 = ix_on(t105, t135);
						let t137 = ld_u32(x1 as *const u8, t136, 1);
						let t138 = splat(234881024u32);
						let t139: R<1> = R([vandq_u32(t137[0], t138[0])]);
						let t140: R<1> = R([vcneq_u32(t139[0], t9[0])]);
						let mut t141 = Z1;
						let t142: R<1> = R([vandq_u32(t105[0], t140[0])]);
						let t143: R<1> = R([vbicq_u32(t105[0], t140[0])]);
						{
							let t144 = splat(2147483648u32);
							t141 = R([vbslq_u32(t142[0], t144[0], t141[0])]);
						}
						{
							t141 = R([vbslq_u32(t143[0], t9[0], t141[0])]);
						}
						let t145: R<1> = R([vorrq_u32(t134[0], t141[0])]);
						let t146 = splat(1448u32);
						let t147: R<1> = R([vaddq_u32(x5[0], t146[0])]);
						let t148 = splat(4u32);
						let t149: R<1> = R([vmulq_u32(t148[0], x21[0])]);
						let t150: R<1> = R([vaddq_u32(t147[0], t149[0])]);
						let t151 = words1(t150);
						stj_u32(t105, t145, |j| (x3 as *mut u8).add(t151[j] as usize * 1));
					}
				}
				let t152 = splat(8u32);
				let t153: R<1> = R([vaddq_u32(x15[0], t152[0])]);
				let t154 = ix_on(t49, t153);
				let t155 = ld_u32(x1 as *const u8, t154, 1);
				let t156 = splat(4u32);
				let t157: R<1> = R([vmulq_u32(t156[0], t155[0])]);
				let t158: R<1> = R([vaddq_u32(t152[0], t157[0])]);
				let t159: R<1> = R([vmulq_u32(t156[0], t158[0])]);
				x15 = R([vaddq_u32(x15[0], t159[0])]);
				let t160: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t161 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			x25 = 0u32;
			let mut t162 = live;
			loop {
				let t163 = splat(1u32);
				let t164: R<1> = R([vaddq_u32(x10[0], t163[0])]);
				let t165 = splat(x25);
				let t166: R<1> = R([vcltq_u32(t165[0], t164[0])]);
				let t167 = splat(if x25 < 64u32 { u32::MAX } else { 0 });
				let t168: R<1> = R([vandq_u32(t166[0], t167[0])]);
				t162 = R([vandq_u32(t162[0], t168[0])]);
				if !any(&t162) { break; }
				let t169 = splat(424u32);
				let t170: R<1> = R([vaddq_u32(x5[0], t169[0])]);
				let t171 = splat(4u32.wrapping_mul(x25));
				let t172: R<1> = R([vaddq_u32(t170[0], t171[0])]);
				let t173 = words1(t172);
				stj_u32(t162, t9, |j| (x3 as *mut u8).add(t173[j] as usize * 1));
				let t174 = splat(680u32);
				let t175: R<1> = R([vaddq_u32(x5[0], t174[0])]);
				let t176 = splat(4u32.wrapping_mul(x25));
				let t177: R<1> = R([vaddq_u32(t175[0], t176[0])]);
				let t178 = words1(t177);
				stj_u32(t162, t9, |j| (x3 as *mut u8).add(t178[j] as usize * 1));
				let t179: R<1> = R([vandq_u32(t162[0], live[0])]);
				let t180 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			let t181: R<1> = R([vandq_u32(live[0], x12[0])]);
			{
				let t182: R<1> = R([x13[0]]);
				let t183 = splat(420u32);
				let t184: R<1> = R([vaddq_u32(x5[0], t183[0])]);
				let t185 = words1(t184);
				stj_u32(t181, t182, |j| (x3 as *mut u8).add(t185[j] as usize * 1));
				let t186 = splat(408u32);
				let t187: R<1> = R([vaddq_u32(x5[0], t186[0])]);
				let t188 = words1(t187);
				stj_u64(t181, x14, |j| (x3 as *mut u8).add(t188[j] as usize * 1));
			}
			let t189: R<1> = R([vaddq_u32(x5[0], t11[0])]);
			let t190 = ix_on(live, t189);
			x26 = ld_u32(x3 as *const u8, t190, 1);
			x27 = t9;
			let t191: R<1> = R([vceqq_u32(x26[0], t9[0])]);
			let t192: R<1> = R([vandq_u32(live[0], t191[0])]);
			if any(&t192) {
				x28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				let t193 = splat(4294967295u32);
				let t194: R<1> = R([vcneq_u32(x7[0], t193[0])]);
				let t195: R<1> = R([vandq_u32(t192[0], t194[0])]);
				if any(&t195) {
					let t196 = t41.as_ptr() as *const u8;
					let t197 = i1f59d7920fc72f9e(l, lid0, t195, x0, t196, 0u32, x7, &mut x29, &mut x30);
					let t198: R<1> = R([vcneq_u32(t197[0], t193[0])]);
					let t199: R<1> = R([vcneq_u32(x30[0], t193[0])]);
					let t200: R<1> = R([vandq_u32(t198[0], t199[0])]);
					let t201: R<1> = R([vcneq_u32(x30[0], x29[0])]);
					let t202: R<1> = R([vandq_u32(t200[0], t201[0])]);
					x28 = R([vbslq_u32(t195[0], t202[0], x28[0])]);
				}
				x31 = 0u32;
				let mut t203 = t192;
				loop {
					let t204 = ix_on(t203, t42);
					let t205 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t204, 128);
					let t206 = splat(x31);
					let t207: R<1> = R([vcltq_u32(t206[0], t205[0])]);
					let t208: R<1> = R([vmvnq_u32(x28[0])]);
					let t209: R<1> = R([vandq_u32(t207[0], t208[0])]);
					t203 = R([vandq_u32(t203[0], t209[0])]);
					if !any(&t203) { break; }
					let t210 = splat(x31);
					let t211: R<1> = R([vcneq_u32(t210[0], x7[0])]);
					let t212: R<1> = R([vandq_u32(t203[0], t211[0])]);
					let mut t213: R<1> = t211;
					if any(&t212) {
						let t214 = splat(x31);
						let t215 = ic3bcbd9097c69576(l, lid0, t212, x0, t41.as_ptr() as *const u8, 0u32, t214);
						t213 = R([vbslq_u32(t212[0], t215[0], t213[0])]);
					}
					let t216: R<1> = R([vandq_u32(t203[0], t213[0])]);
					let mut t217: R<1> = t213;
					if any(&t216) {
						let t218 = ib0b0aa6b2f52a746(l, lid0, t216, x0, t41.as_ptr() as *const u8, 0u32, x31);
						let t219 = lt64(splat64(0u64), t218);
						t217 = R([vbslq_u32(t216[0], t219[0], t217[0])]);
					}
					x28 = R([vbslq_u32(t203[0], t217[0], x28[0])]);
					let t220: R<1> = R([vandq_u32(t203[0], live[0])]);
					let t221 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				let t222: R<1> = R([vandq_u32(t192[0], x28[0])]);
				{
					let t223 = splat(1u32);
					x27 = R([vbslq_u32(t222[0], t223[0], x27[0])]);
				}
			}
			let t224: R<1> = R([vbicq_u32(live[0], t191[0])]);
			if any(&t224) {
				let t225 = splat(4u32);
				let t226: R<1> = R([vcneq_u32(x26[0], t225[0])]);
				let t227: R<1> = R([vandq_u32(t224[0], t226[0])]);
				if any(&t227) {
					let t228 = splat(408u32);
					let t229: R<1> = R([vaddq_u32(x5[0], t228[0])]);
					let t230 = ix_on(t227, t229);
					x32 = ld_u64(x3 as *const u8, t230, 1);
					let t231: R<1> = R([vaddq_u32(x5[0], t9[0])]);
					let t232 = ix_on(t227, t231);
					x33 = ld_u64(x3 as *const u8, t232, 1);
					let t233 = splat(420u32);
					let t234: R<1> = R([vaddq_u32(x5[0], t233[0])]);
					let t235 = ix_on(t227, t234);
					let t236 = ld_u32(x3 as *const u8, t235, 1);
					x34 = cat_w(lo(t236), Z1);
					let t237 = lt64(splat64(1u64), x34);
					let mut t238 = Z2;
					let t239: R<1> = R([vandq_u32(t227[0], t237[0])]);
					let t240: R<1> = R([vbicq_u32(t227[0], t237[0])]);
					{
						t238 = R(core::array::from_fn(|r| vbslq_u32(t239[0], x34[r], t238[r])));
					}
					{
						let t241 = splat64(1u64);
						t238 = R(core::array::from_fn(|r| vbslq_u32(t240[0], t241[r], t238[r])));
					}
					let t242: R<2>;
					let t243 = bits(&t227);
					if t243.count_ones() <= 2 {
						let t244 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
						let t245 = core::mem::transmute::<R<2>, [u32; 32]>(t238);
						let mut t246 = [0u32; 32];
						let mut t247 = t243;
						while t247 != 0 {
							let j = t247.trailing_zeros() as usize;
							t247 &= t247 - 1;
							let t248 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t244[16 + j] as u64) << 32 | t244[j] as u64, (t245[16 + j] as u64) << 32 | t245[j] as u64);
							let t249: u64 = t248;
							t246[j] = t249 as u32;
							t246[16 + j] = (t249 >> 32) as u32;
						}
						t242 = core::mem::transmute::<[u32; 32], R<2>>(t246);
					} else {
						t242 = i10d091c8a05d7d02(l, lid0, t227, x33, t238);
					}
					x35 = t242;
					let t250 = lt64(splat64(1u64), x32);
					let mut t251 = Z2;
					let t252: R<1> = R([vandq_u32(t227[0], t250[0])]);
					let t253: R<1> = R([vbicq_u32(t227[0], t250[0])]);
					{
						t251 = R(core::array::from_fn(|r| vbslq_u32(t252[0], x32[r], t251[r])));
					}
					{
						let t254 = splat64(1u64);
						t251 = R(core::array::from_fn(|r| vbslq_u32(t253[0], t254[r], t251[r])));
					}
					x36 = t251;
					x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x38 = 0u32;
					let mut t255 = t227;
					loop {
						let t256 = ix_on(t255, t42);
						let t257 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t256, 128);
						let t258 = splat(x38);
						let t259: R<1> = R([vcltq_u32(t258[0], t257[0])]);
						t255 = R([vandq_u32(t255[0], t259[0])]);
						if !any(&t255) { break; }
						let mut t260 = Z1;
						let t261 = splat(x38);
						let t262 = ic3bcbd9097c69576(l, lid0, t255, x0, t41.as_ptr() as *const u8, 0u32, t261);
						let t263: R<1> = R([vmvnq_u32(t262[0])]);
						let t264: R<1> = R([vandq_u32(t255[0], t263[0])]);
						if any(&t264) {
							t260 = R([vorrq_u32(t260[0], t264[0])]);
						}
						let t265: R<1> = R([vbicq_u32(vandq_u32(t255[0], live[0]), t260[0])]);
						if any(&t265) {
							let t266 = splat(152u32);
							let t267: R<1> = R([vaddq_u32(x5[0], t266[0])]);
							let t268 = splat(4u32.wrapping_mul(x38));
							let t269: R<1> = R([vaddq_u32(t267[0], t268[0])]);
							let t270 = ix_on(t265, t269);
							let t271 = ld_u32(x3 as *const u8, t270, 1);
							x39 = cat_w(lo(t271), Z1);
							x40 = ib0b0aa6b2f52a746(l, lid0, t265, x0, t41.as_ptr() as *const u8, 0u32, x38);
							let t272 = lt64(splat64(0u64), x39);
							let t273 = lt64(x39, x40);
							let t274: R<1> = R([vandq_u32(t272[0], t273[0])]);
							let t275: R<1> = R([vandq_u32(t265[0], t274[0])]);
							{
								let t276: R<2>;
								let t277 = bits(&t275);
								if t277.count_ones() <= 2 {
									let t278 = core::mem::transmute::<R<2>, [u32; 32]>(x36);
									let t279 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
									let mut t280 = [0u32; 32];
									let mut t281 = t277;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t278[16 + j] as u64) << 32 | t278[j] as u64, (t279[16 + j] as u64) << 32 | t279[j] as u64);
										let t283: u64 = t282;
										t280[j] = t283 as u32;
										t280[16 + j] = (t283 >> 32) as u32;
									}
									t276 = core::mem::transmute::<[u32; 32], R<2>>(t280);
								} else {
									t276 = i10d091c8a05d7d02(l, lid0, t275, x36, x40);
								}
								let (mut t284xl, mut t284xh, mut t284yl, mut t284yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
								vst1q_u32(t284xl.as_mut_ptr().add(0), t276[0]); vst1q_u32(t284xh.as_mut_ptr().add(0), t276[1]); vst1q_u32(t284yl.as_mut_ptr().add(0), x39[0]); vst1q_u32(t284yh.as_mut_ptr().add(0), x39[1]);
								for j in 0..16 { let q = (((t284xh[j] as u64) << 32 | t284xl[j] as u64) as u64).checked_div(((t284yh[j] as u64) << 32 | t284yl[j] as u64) as u64).unwrap_or(0) as u64; t284xl[j] = q as u32; t284xh[j] = (q >> 32) as u32; }
								let t285: R<1> = R([vld1q_u32(t284xl.as_ptr().add(0))]);
								let t286: R<1> = R([vld1q_u32(t284xh.as_ptr().add(0))]);
								let t287 = cat_w(t285, t286);
								x36 = R(core::array::from_fn(|r| vbslq_u32(t275[0], t287[r], x36[r])));
							}
							let t288 = eq64(x32, splat64(0u64));
							let t289 = splat(88u32);
							let t290: R<1> = R([vaddq_u32(x5[0], t289[0])]);
							let t291 = splat(x38);
							let t292: R<1> = R([vaddq_u32(t290[0], t291[0])]);
							let t293 = ix_on(t265, t292);
							let t294 = ld_u8(x3 as *const u8, t293, 1);
							let t295: R<1> = R([vcneq_u32(t294[0], t9[0])]);
							let t296: R<1> = R([vandq_u32(t288[0], t295[0])]);
							let t297 = lt64(splat64(1u64), x39);
							let mut t298 = Z2;
							let t299: R<1> = R([vandq_u32(t265[0], t297[0])]);
							let t300: R<1> = R([vbicq_u32(t265[0], t297[0])]);
							{
								t298 = R(core::array::from_fn(|r| vbslq_u32(t299[0], x39[r], t298[r])));
							}
							{
								let t301 = splat64(1u64);
								t298 = R(core::array::from_fn(|r| vbslq_u32(t300[0], t301[r], t298[r])));
							}
							let t302 = splat64(2u64) * t298;
							let t303 = ge64(x40, t302);
							let t304: R<1> = R([vandq_u32(t296[0], t303[0])]);
							let t305: R<1> = R([vandq_u32(t265[0], t304[0])]);
							{
								let t306 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x37 = R([vbslq_u32(t305[0], t306[0], x37[0])]);
							}
						}
						let t307: R<1> = R([vandq_u32(t255[0], live[0])]);
						let t308 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t309: R<1> = R([vandq_u32(t227[0], x12[0])]);
					let mut t310: R<1> = x12;
					if any(&t309) {
						let t311 = lt64(x35, splat64(250u64));
						let t312 = ge64(x32, splat64(250u64));
						let t313: R<1> = R([vandq_u32(t311[0], t312[0])]);
						let t314: R<1> = R([vbicq_u32(t309[0], t313[0])]);
						let mut t315: R<1> = t313;
						if any(&t314) {
							let t316: R<2>;
							let t317 = bits(&t314);
							if t317.count_ones() <= 2 {
								let t318 = core::mem::transmute::<R<2>, [u32; 32]>(x35);
								let mut t319 = [0u32; 32];
								let mut t320 = t317;
								while t320 != 0 {
									let j = t320.trailing_zeros() as usize;
									t320 &= t320 - 1;
									let t321 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), 8u64, (t318[16 + j] as u64) << 32 | t318[j] as u64);
									let t322: u64 = t321;
									t319[j] = t322 as u32;
									t319[16 + j] = (t322 >> 32) as u32;
								}
								t316 = core::mem::transmute::<[u32; 32], R<2>>(t319);
							} else {
								let t323 = splat64(8u64);
								t316 = i10d091c8a05d7d02(l, lid0, t314, t323, x35);
							}
							let t324 = lt64(t316, x32);
							t315 = R([vbslq_u32(t314[0], t324[0], t315[0])]);
						}
						t310 = R([vbslq_u32(t309[0], t315[0], t310[0])]);
					}
					let t325: R<1> = R([vandq_u32(t227[0], t310[0])]);
					{
						let t326 = splat(2u32);
						x27 = R([vbslq_u32(t325[0], t326[0], x27[0])]);
					}
					let t327: R<1> = R([vbicq_u32(t227[0], t310[0])]);
					{
						let t328 = ge64(x36, splat64(250u64));
						let t329: R<1> = R([vorrq_u32(t328[0], x37[0])]);
						let t330: R<1> = R([vandq_u32(t327[0], t329[0])]);
						{
							let t331 = splat(1u32);
							x27 = R([vbslq_u32(t330[0], t331[0], x27[0])]);
						}
					}
				}
			}
			let t332: R<1> = R([vaddq_u32(x5[0], t7[0])]);
			let t333 = words1(t332);
			stj_u32(live, x27, |j| (x3 as *mut u8).add(t333[j] as usize * 1));
		}
	}
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08f10f040bc01b3c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = i0ea53484ad1218db(l, lid0, t1, x0, t2);
	}
}

/// `runs_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08f29643d6b14a44(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	i7fa3c6c48fa6423a(l, lid0, live, x0, x1, x2);
}

/// `ic_words`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0923fb02808295b1(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `po_waits_on`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i093a3862e6701da1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: bool, x5: R<1>, x6: R<2>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = Z1;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t2, 128);
		let t4 = splat(x7);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let mut t6 = Z1;
		let t7 = splat(x7);
		let t8: R<1> = R([vceqq_u32(t7[0], x2[0])]);
		let t9 = shr64(x3, (x7 as u64) as u32);
		let t10 = splat(1u32);
		let t11: R<1> = R([vandq_u32(t9[0], t10[0])]);
		let t12 = eq64(cat_w(t11, Z1), splat64(0u64));
		let t13: R<1> = R([vandq_u32(vdupq_n_u32(if x4 { u32::MAX } else { 0 }), t12[0])]);
		let t14: R<1> = R([vorrq_u32(t8[0], t13[0])]);
		let t15: R<1> = R([vbicq_u32(t0[0], t14[0])]);
		let mut t16: R<1> = t14;
		if any(&t15) {
			let t17 = splat(x7);
			let t18 = ic3bcbd9097c69576(l, lid0, t15, x0, x1b, x1i, t17);
			let t19: R<1> = R([vmvnq_u32(t18[0])]);
			t16 = R([vbslq_u32(t15[0], t19[0], t16[0])]);
		}
		let t20: R<1> = R([vandq_u32(t0[0], t16[0])]);
		if any(&t20) {
			t6 = R([vorrq_u32(t6[0], t20[0])]);
		}
		let t21: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t6[0])]);
		if any(&t21) {
			let t22: R<1> = R([vandq_u32(t21[0], x5[0])]);
			if any(&t22) {
				let t23 = splat(x7);
				let t24 = i2577407b685cb8c1(l, lid0, t22, x0, x1b, x1i, t23);
				let t25 = eq64(t24, x6);
				let t26: R<1> = R([vandq_u32(t22[0], t25[0])]);
				{
					let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t26[0], t27[0], res[0])]);
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				let t28: R<1> = R([vbicq_u32(vandq_u32(t22[0], live[0]), t6[0])]);
				if any(&t28) {
					t6 = R([vorrq_u32(t6[0], t28[0])]);
				}
			}
			let t29: R<1> = R([vbicq_u32(vandq_u32(t21[0], live[0]), t6[0])]);
			if any(&t29) {
				x8 = 0u32;
				let t30 = splat(x7);
				x9 = iee54da74047c4734(l, lid0, t29, x0, x1b, x1i, t30);
				let mut t31 = t29;
				loop {
					let t32 = splat(x8);
					let t33: R<1> = R([vcltq_u32(t32[0], x9[0])]);
					t31 = R([vandq_u32(t31[0], t33[0])]);
					if !any(&t31) { break; }
					let t34 = splat(x7);
					let t35 = ieb980c010e312d26(l, lid0, t31, x0, x1b, x1i, t34, x8, &mut x10);
					let t36: R<1> = R([vceqq_u32(t35[0], t10[0])]);
					let t37 = eq64(x10, x6);
					let t38: R<1> = R([vandq_u32(t36[0], t37[0])]);
					let t39: R<1> = R([vandq_u32(t31[0], t38[0])]);
					{
						let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t39[0], t40[0], res[0])]);
						live = R([vbicq_u32(live[0], t39[0])]);
					}
					let t41: R<1> = R([vandq_u32(t31[0], live[0])]);
					let t42 = x8;
					x8 = x8.wrapping_add(1u32);
					t31 = R([vandq_u32(t31[0], live[0])]);
				}
			}
		}
		let t43: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t44 = x7;
		x7 = x7.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t45[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `delta_below`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096028717b329210(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(809911634u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4 = x0 + splat64(68u64);
	let t5 = lda_u32(t4, live);
	let t6 = Z1;
	let t7: R<1> = R([vcgtq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t3[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = x0 + splat64(72u64);
		let t13 = lda_u32(t12, t10);
		t9 = R([vbslq_u32(t10[0], t13[0], t9[0])]);
	}
	{
		let t14 = splat(4294967295u32);
		t9 = R([vbslq_u32(t11[0], t14[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `probe_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096bc9f7df4d6733(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t5, 208);
			let t7 = splat(3u32);
			let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t9, 208);
			let t11 = Z1;
			let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t8[0], t12[0])]);
			t3 = R([vandq_u32(t3[0], t13[0])]);
			if !any(&t3) { break; }
			let mut t14 = Z1;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t15, 208);
			let t17 = splat(1u32);
			x1 = R([vsubq_u32(t16[0], t17[0])]);
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 208);
			x2 = R([vaddq_u32(t19[0], x1[0])]);
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 208);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 208);
			let t24 = splat(4u32);
			let t25: R<1> = R([vmulq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([t25[0]]);
			let t27 = t23 + cat_w(t26, Z1);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words1(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t30[j] as usize * 208));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t31, 208);
			let t33: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(208))]);
			let t34: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(208))]);
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = ie4b196a2e445eda3(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
			let t41: R<1> = R([vbicq_u32(t3[0], t40[0])]);
			let mut t42: R<1> = t40;
			if any(&t41) {
				let t43: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(208))]);
				let t44: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(208))]);
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				let t48 = i24e11b2b563d94b1(l, lid0, t41, t47, x0b.wrapping_add(16u64 as usize), x0i, x2);
				t42 = R([vbslq_u32(t41[0], t48[0], t42[0])]);
			}
			let t49: R<1> = R([vandq_u32(t3[0], t42[0])]);
			if any(&t49) {
				t14 = R([vorrq_u32(t14[0], t49[0])]);
			}
			let t50: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t14[0])]);
			if any(&t50) {
				let t51 = ix_on(t50, t4);
				let t52 = ld_u64(x0b as *const u8, t51, 208);
				let t53 = ix_on(t50, t4);
				let t54 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t53, 208);
				let t55 = ix_on(t50, t4);
				let t56 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t55, 208);
				let t57 = i3de21cbadb65ab48(l, lid0, t50, t52, t54, t56, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t58: R<1> = R([vandq_u32(t50[0], t57[0])]);
				if any(&t58) {
					let t59 = ix_on(t58, t4);
					let t60 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t59, 208);
					i17ff651b8f259c45(l, lid0, t58, t60, 1u32);
					res = R([vbslq_u32(t58[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t58[0])]);
				}
				let t61: R<1> = R([vbicq_u32(vandq_u32(t50[0], live[0]), t14[0])]);
				if any(&t61) {
					let t62 = ix_on(t61, t4);
					let t63 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t62, 208);
					id54911228c41f58f(l, lid0, t61, t63, 1u32);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t64: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t64) {
			let mut t65 = t64;
			loop {
				let t66 = iota(x0i);
				let t67 = ix_on(t65, t66);
				let t68 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t67, 208);
				let t69 = ix_on(t65, t66);
				let t70 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t69, 208);
				let t71: R<1> = R([vcltq_u32(t68[0], t70[0])]);
				t65 = R([vandq_u32(t65[0], t71[0])]);
				if !any(&t65) { break; }
				let mut t72 = Z1;
				let t73 = ix_on(t65, t66);
				let t74 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t73, 208);
				let t75 = splat(1u32);
				let t76: R<1> = R([vceqq_u32(t74[0], t75[0])]);
				let mut t77 = Z1;
				let t78: R<1> = R([vandq_u32(t65[0], t76[0])]);
				let t79: R<1> = R([vbicq_u32(t65[0], t76[0])]);
				if any(&t78) {
					let t80 = ix_on(t78, t66);
					let t81 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t80, 208);
					let t82 = ix_on(t78, t66);
					let t83 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t82, 208);
					let t84 = ix_on(t78, t66);
					let t85 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t84, 208);
					let t86: R<1>;
					let t87 = bits(&t78);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t81);
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(t83);
						let t90 = core::mem::transmute::<R<1>, [u32; 16]>(t85);
						let mut t91 = [0u32; 16];
						let mut t92 = t87;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, 0u32, t89[j], t90[j]);
							t91[j] = t93;
						}
						t86 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						t86 = ibaa008ab1e0cd56f(l, lid0, t78, t81, 0u32, t83, t85);
					}
					t77 = R([vbslq_u32(t78[0], t86[0], t77[0])]);
				}
				if any(&t79) {
					let t94 = ix_on(t79, t66);
					let t95 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t94, 208);
					let t96 = splat(4u32);
					let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
					let mut t98 = Z1;
					let t99: R<1> = R([vandq_u32(t79[0], t97[0])]);
					let t100: R<1> = R([vbicq_u32(t79[0], t97[0])]);
					if any(&t99) {
						let t101 = ix_on(t99, t66);
						let t102 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t101, 208);
						let t103: R<1>;
						let t104 = bits(&t99);
						if t104.count_ones() <= 2 {
							let t105 = core::mem::transmute::<R<1>, [u32; 16]>(t102);
							let mut t106 = [0u32; 16];
							let mut t107 = t104;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t105[j]);
								t106[j] = t108;
							}
							t103 = core::mem::transmute::<[u32; 16], R<1>>(t106);
						} else {
							let t109: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
							let t110: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
							let t111 = cat_w(lo(t109), lo(t110));
							let t112 = splat64(x0b as usize as u64) + t111;
							let t113 = cat_w(lo(t112), hi(t112));
							t103 = i6f93f05bd9060bb2(l, lid0, t99, t113, t102);
						}
						t98 = R([vbslq_u32(t99[0], t103[0], t98[0])]);
					}
					if any(&t100) {
						let t114 = ix_on(t100, t66);
						let t115 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t114, 208);
						let t116 = splat(5u32);
						let t117: R<1> = R([vceqq_u32(t115[0], t116[0])]);
						let mut t118 = Z1;
						let t119: R<1> = R([vandq_u32(t100[0], t117[0])]);
						let t120: R<1> = R([vbicq_u32(t100[0], t117[0])]);
						if any(&t119) {
							let t121 = ix_on(t119, t66);
							let t122 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t121, 208);
							let t123 = ix_on(t119, t66);
							let t124 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t123, 208);
							let t125 = ix_on(t119, t66);
							let t126 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t125, 208);
							let t127: R<1> = R([t126[0]]);
							let t128 = t124 + cat_w(t127, Z1);
							let t129 = ix_on(t119, t66);
							let t130 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t129, 208);
							let t131: R<2>;
							let t132 = bits(&t119);
							if t132.count_ones() <= 2 {
								let t133 = core::mem::transmute::<R<2>, [u32; 32]>(t128);
								let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t130);
								let mut t135 = [0u32; 32];
								let mut t136 = t132;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t133[16 + j] as u64) << 32 | t133[j] as u64) as u64 as usize as *const u8, t134[j]);
									let t138: u64 = t137 as u64;
									t135[j] = t138 as u32;
									t135[16 + j] = (t138 >> 32) as u32;
								}
								t131 = core::mem::transmute::<[u32; 32], R<2>>(t135);
							} else {
								t131 = icfc42eae69312c46(l, lid0, t119, t128, t130);
							}
							let t139: R<1> = R([t131[0]]);
							let t140: R<1> = R([vaddq_u32(t122[0], t139[0])]);
							t118 = R([vbslq_u32(t119[0], t140[0], t118[0])]);
						}
						if any(&t120) {
							let t141 = ix_on(t120, t66);
							let t142 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t141, 208);
							t118 = R([vbslq_u32(t120[0], t142[0], t118[0])]);
						}
						t98 = R([vbslq_u32(t100[0], t118[0], t98[0])]);
					}
					t77 = R([vbslq_u32(t79[0], t98[0], t77[0])]);
				}
				x3 = t77;
				let t143 = ix_on(t65, t66);
				let t144 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t143, 208);
				let t145 = t144;
				let t146: R<1> = R([vaddq_u32(t144[0], t75[0])]);
				let t147 = words1(t66);
				stj_u32(t65, t146, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t147[j] as usize * 208));
				let t148 = ix_on(t65, t66);
				let t149 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t148, 208);
				let t150: R<1> = R([vcltq_u32(x3[0], t149[0])]);
				let t151 = ix_on(t65, t66);
				let t152 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t151, 208);
				let t153: R<1> = R([vcgeq_u32(x3[0], t152[0])]);
				let t154: R<1> = R([vorrq_u32(t150[0], t153[0])]);
				let t155: R<1> = R([vandq_u32(t65[0], t154[0])]);
				if any(&t155) {
					t72 = R([vorrq_u32(t72[0], t155[0])]);
				}
				let t156: R<1> = R([vbicq_u32(vandq_u32(t65[0], live[0]), t72[0])]);
				if any(&t156) {
					let t157 = ix_on(t156, t66);
					let t158 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t157, 208);
					let t159 = Z1;
					let t160: R<1> = R([vceqq_u32(t158[0], t159[0])]);
					let t161: R<1> = R([vandq_u32(t156[0], t160[0])]);
					let mut t162: R<1> = t160;
					if any(&t161) {
						let t163 = ix_on(t161, t66);
						let t164 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t163, 208);
						let t165: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
						let t166: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64(x0b as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						let t170 = ie4b196a2e445eda3(l, lid0, t161, t169, x0b.wrapping_add(16u64 as usize), x0i, x3, t164);
						let t171 = splat(0i32 as u32);
						let t172: R<1> = R([vcneq_u32(t170[0], t171[0])]);
						t162 = R([vbslq_u32(t161[0], t172[0], t162[0])]);
					}
					let t173: R<1> = R([vandq_u32(t156[0], t162[0])]);
					if any(&t173) {
						let t174 = ix_on(t173, t66);
						let t175 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t174, 208);
						let t176 = words1(t66);
						stj_u32(t173, t175, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t176[j] as usize * 208));
						t72 = R([vorrq_u32(t72[0], t173[0])]);
					}
					let t177: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t72[0])]);
					if any(&t177) {
						let t178 = ix_on(t177, t66);
						let t179 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t178, 208);
						let t180: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
						let t181: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						let t185 = ie4b196a2e445eda3(l, lid0, t177, t184, x0b.wrapping_add(16u64 as usize), x0i, x3, t179);
						let t186 = splat(0i32 as u32);
						let t187: R<1> = R([vcneq_u32(t185[0], t186[0])]);
						let t188: R<1> = R([vbicq_u32(t177[0], t187[0])]);
						let mut t189: R<1> = t187;
						if any(&t188) {
							let t190: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
							let t191: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64(x0b as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							let t195 = i24e11b2b563d94b1(l, lid0, t188, t194, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t189 = R([vbslq_u32(t188[0], t195[0], t189[0])]);
						}
						let t196: R<1> = R([vandq_u32(t177[0], t189[0])]);
						if any(&t196) {
							let t197 = ix_on(t196, t66);
							let t198 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t197, 208);
							i17ff651b8f259c45(l, lid0, t196, t198, 1u32);
							t72 = R([vorrq_u32(t72[0], t196[0])]);
						}
						let t199: R<1> = R([vbicq_u32(vandq_u32(t177[0], live[0]), t72[0])]);
						if any(&t199) {
							let t200 = ix_on(t199, t66);
							let t201 = ld_u64(x0b as *const u8, t200, 208);
							let t202 = ix_on(t199, t66);
							let t203 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t202, 208);
							let t204 = ix_on(t199, t66);
							let t205 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t204, 208);
							let t206 = i3de21cbadb65ab48(l, lid0, t199, t201, t203, t205, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t207: R<1> = R([vandq_u32(t199[0], t206[0])]);
							if any(&t207) {
								let t208 = ix_on(t207, t66);
								let t209 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t208, 208);
								i17ff651b8f259c45(l, lid0, t207, t209, 1u32);
								res = R([vbslq_u32(t207[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t207[0])]);
							}
							let t210: R<1> = R([vbicq_u32(vandq_u32(t199[0], live[0]), t72[0])]);
							if any(&t210) {
								let t211 = ix_on(t210, t66);
								let t212 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t211, 208);
								id54911228c41f58f(l, lid0, t210, t212, 1u32);
							}
						}
					}
				}
				t65 = R([vandq_u32(t65[0], live[0])]);
			}
			let t213: R<1> = R([vbicq_u32(vandq_u32(t64[0], live[0]), t2[0])]);
			if any(&t213) {
				let t214 = iota(x0i);
				let t215 = ix_on(t213, t214);
				let t216 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t215, 208);
				let t217 = splat(4294967295u32);
				let t218: R<1> = R([vceqq_u32(t216[0], t217[0])]);
				let t219: R<1> = R([vandq_u32(t213[0], t218[0])]);
				{
					res = R([vbslq_u32(t219[0], t217[0], res[0])]);
					live = R([vbicq_u32(live[0], t219[0])]);
				}
				let t220: R<1> = R([vbicq_u32(vandq_u32(t213[0], live[0]), t2[0])]);
				if any(&t220) {
					let t221 = ix_on(t220, t214);
					let t222 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t221, 208);
					i77198ffb282118ed(l, lid0, t220, x0b, x0i, t222);
				}
			}
		}
		let t223: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `rl`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096e30986a79374c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `cache_index_room`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `wave_filter_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09c514df226c84e6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z1; 8];
	let mut x18 = Z2;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(5u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = ie913de6356173402(l, lid0, live, x11, t19, x12, x10, x14, 5u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vceqq_u32(x15[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ie9b6294900e29a40(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = i2acb8f294f42495f(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z2;
				let t28: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t29: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t28) {
					let t30: R<2>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 32];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[16 + j] = (t35 >> 32) as u32;
						}
						t30 = core::mem::transmute::<[u32; 32], R<2>>(t32);
					} else {
						let t36 = i23fa898e87babca6(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
				}
				if any(&t29) {
					let t37: R<2>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 32];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[16 + j] = (t42 >> 32) as u32;
						}
						t37 = core::mem::transmute::<[u32; 32], R<2>>(t39);
					} else {
						let t43 = i23fa898e87babca6(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t37[r], t27[r])));
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t45[0])]);
				let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = i5facf2bbb3e0ef98(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 5u32);
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i55168a720ef4b2ba(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 5u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t54 = live;
				loop {
					let t55: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t56: R<1> = R([vcltq_u32(x22[0], t55[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
						let t59 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t58[16 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t54, x18, x22);
					}
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62 = splat(1u32);
					let t63: R<1> = R([vaddq_u32(x22[0], t62[0])]);
					let t64 = x22;
					x22 = t63;
				}
				let mut t65: bool = 5u32 == 1u32;
				if !t65 {
					t65 = 5u32 == 2u32;
				}
				let t66: R<1> = R([vmvnq_u32(x17[0])]);
				let t67: R<1> = R([vandq_u32(vdupq_n_u32(if t65 { u32::MAX } else { 0 }), t66[0])]);
				let t68 = Z1;
				let t69: R<1> = R([vcneq_u32(x21[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				{
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 32];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t77: u64 = t76 as usize as u64;
							t74[j] = t77 as u32;
							t74[16 + j] = (t77 >> 32) as u32;
						}
						t72 = core::mem::transmute::<[u32; 32], R<2>>(t74);
					} else {
						let t78 = i23fa898e87babca6(l, lid0, t71, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t72 = splat64(t78 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t71, t72, 328u32, x21);
				}
				let mut t79: bool = 5u32 == 1u32;
				if !t79 {
					t79 = 5u32 == 2u32;
				}
				let t80: R<1> = R([vmvnq_u32(x17[0])]);
				let t81: R<1> = R([vandq_u32(vdupq_n_u32(if t79 { u32::MAX } else { 0 }), t80[0])]);
				let t82: R<1> = R([vcneq_u32(x21[0], t68[0])]);
				let t83: R<1> = R([vandq_u32(t81[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				let mut t85: R<1> = t83;
				if any(&t84) {
					let t86: R<1>;
					let t87 = bits(&t84);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
						let mut t89 = [0u32; 16];
						let mut t90 = t87;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = ice186aa41091bec4(l, lid0, splat(u32::MAX), x11, t88[j]);
							t89[j] = if t91 { u32::MAX } else { 0 };
						}
						t86 = core::mem::transmute::<[u32; 16], R<1>>(t89);
					} else {
						t86 = if83438c425ead4a2(l, lid0, t84, x11, x15);
					}
					t85 = R([vbslq_u32(t84[0], t86[0], t85[0])]);
				}
				let t92: R<1> = R([vandq_u32(live[0], t85[0])]);
				{
					let t93: R<2>;
					let t94 = bits(&t92);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 32];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t98: u64 = t97 as usize as u64;
							t95[j] = t98 as u32;
							t95[16 + j] = (t98 >> 32) as u32;
						}
						t93 = core::mem::transmute::<[u32; 32], R<2>>(t95);
					} else {
						let t99 = i23fa898e87babca6(l, lid0, t92, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t93 = splat64(t99 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t92, t93, 376u32, x21);
				}
				let t100: R<1> = R([vmvnq_u32(x17[0])]);
				let t101: R<1> = R([vandq_u32(vdupq_n_u32(if 5u32 == 2u32 { u32::MAX } else { 0 }), t100[0])]);
				let mut t102 = Z1;
				let t103: R<1> = R([vandq_u32(live[0], t101[0])]);
				let t104: R<1> = R([vbicq_u32(live[0], t101[0])]);
				if any(&t103) {
					let t105: R<2>;
					let t106 = bits(&t103);
					if t106.count_ones() <= 2 {
						let mut t107 = [0u32; 32];
						let mut t108 = t106;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t110: u64 = t109 as usize as u64;
							t107[j] = t110 as u32;
							t107[16 + j] = (t110 >> 32) as u32;
						}
						t105 = core::mem::transmute::<[u32; 32], R<2>>(t107);
					} else {
						let t111 = i23fa898e87babca6(l, lid0, t103, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t105 = splat64(t111 as usize as u64);
					}
					let t112 = i5444dfcf592f3874(l, lid0, t103, arg0, x11, t105, t26.as_ptr(), x12, x10, x15);
					t102 = R([vbslq_u32(t103[0], t112[0], t102[0])]);
				}
				{
					t102 = R([vbslq_u32(t104[0], t68[0], t102[0])]);
				}
				x23 = t102;
				let t113: R<1> = R([vcneq_u32(x23[0], t68[0])]);
				let t114: R<1> = R([vandq_u32(live[0], t113[0])]);
				{
					let t115: R<2>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let mut t117 = [0u32; 32];
						let mut t118 = t116;
						while t118 != 0 {
							let j = t118.trailing_zeros() as usize;
							t118 &= t118 - 1;
							let t119 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t120: u64 = t119 as usize as u64;
							t117[j] = t120 as u32;
							t117[16 + j] = (t120 >> 32) as u32;
						}
						t115 = core::mem::transmute::<[u32; 32], R<2>>(t117);
					} else {
						let t121 = i23fa898e87babca6(l, lid0, t114, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t115 = splat64(t121 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t114, t115, 336u32, x23);
				}
			}
		}
	}
}

/// `wv_xany`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09cc372a8750ed97(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let mut x5 = [[0u8; 208]; 16];
	let [mut x3, mut x4, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x3 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(live, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(live, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			let t23 = splat(2u32);
			t16 = i5eb6b67aede8ef98(l, lid0, live, t13, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		let t25 = t11 + cat_w(t24, Z1);
		let t26 = lda_u32(t25, live);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
			let mut t31 = [0u32; 16];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t29[j], x2, t30[j] as i32);
				t31[j] = t33;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t31);
		} else {
			let t34 = splat(x2);
			t27 = ib7942784f7b0431c(l, lid0, live, x0b, x0i, x3, t34, t26);
		}
		x4 = t27;
		let t35: R<1> = R([vceqq_u32(x4[0], t6[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		{
			let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t36[0], t37[0], res[0])]);
			live = R([vbicq_u32(live[0], t36[0])]);
		}
		if any(&live) {
			let t38 = i92deb87be45d8b16(l, lid0, live, x0b, x0i, x1, x3, x4);
			let t39 = core::mem::transmute::<R<1>, [u32; 16]>(live);
			for j in 0..16 { if t39[j] != 0 { core::ptr::copy(((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x6 = i096bc9f7df4d6733(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let mut t40 = live;
			loop {
				let t41: R<1> = R([vcneq_u32(x6[0], t6[0])]);
				t40 = R([vandq_u32(t40[0], t41[0])]);
				if !any(&t40) { break; }
				let t42 = idcea9400387bc94d(l, lid0, t40, x0b, x0i, x1, x3, x4, x6);
				let t43: R<1> = R([vandq_u32(t40[0], t42[0])]);
				{
					let t44 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t43[0], t44[0], res[0])]);
					live = R([vbicq_u32(live[0], t43[0])]);
				}
				let t45: R<1> = R([vandq_u32(t40[0], live[0])]);
				x6 = i096bc9f7df4d6733(l, lid0, t45, x5.as_mut_ptr() as *const u8, 0u32);
				t40 = R([vandq_u32(t40[0], live[0])]);
			}
			if any(&live) {
				let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t46[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}


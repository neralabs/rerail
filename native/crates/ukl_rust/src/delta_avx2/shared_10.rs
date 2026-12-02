//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `house_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i611ba8f650014b99(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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

/// `atom_mix`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i611fd4470fc4c518(l: &Launch, lid0: u32, k: R<1>, mut x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 ^ x1;
	x0 = t0 * splat64(11400714819323198485u64);
	let t1 = shr64(x0, 29u64 as u32);
	res = x0 ^ t1;
	return res;
}

/// `ukl_clz64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61797481f6227663(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = R([vbslq_u32(vceqzq_u32(x0[1]), vaddq_u32(vclzq_u32(x0[0]), vdupq_n_u32(32)), vclzq_u32(x0[1]))]);
	return res;
}

/// `ukl_stc_window`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61a0e71d612ff442(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, mut x2: u64, x3: u32) {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x5 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x6 = iff8cac079a8055fb(l, lid0, live, x3);
	x2 = x2 & x6;
	(x4 as *mut u64).write_unaligned(((x4 as *const u64).read_unaligned() & (!x6.wrapping_shl((x5 as u64) as u32))) | x2.wrapping_shl((x5 as u64) as u32));
	let mut t0: bool = x5 != 0u32;
	if t0 {
		t0 = x5.wrapping_add(x3) > 64u32;
	}
	if t0 {
		x7 = 64u32.wrapping_sub(x5);
		(x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u64).write_unaligned(((x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned() & (!x6.wrapping_shr((x7 as u64) as u32))) | x2.wrapping_shr((x7 as u64) as u32));
	}
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61ac4058412499c8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = id29635c653196f5d(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = ic4cea1b766a37e5c(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `xctx`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61b193a3c14e1a91(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [[u8; 40]; 8] {
	let mut x3_8: *const u8 = core::ptr::null();
	let [mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32, mut x3_36] = [Z1; 6];
	let mut x3_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3_0 = ld_u64(x0b as *const u8, t1, 40);
	let t2 = addrs_w(x3_0, live);
	x3_8 = x2;
	let t3 = ix_on(live, t0);
	x3_16 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t3, 40);
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	x3_20 = ld_u32(x1b.wrapping_add(212u64 as usize) as *const u8, t5, 224);
	let t6 = ix_on(live, t4);
	let t7 = ld_u32(x1b.wrapping_add(220u64 as usize) as *const u8, t6, 224);
	let t8 = splat(1u32);
	x3_24 = R([vsubq_u32(t7[0], t8[0])]);
	let t9 = ix_on(live, t4);
	x3_28 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t9, 224);
	let t10 = ix_on(live, t4);
	x3_32 = ld_u32(x1b.wrapping_add(208u64 as usize) as *const u8, t10, 224);
	let t11 = ix_on(live, t4);
	let t12 = ld_u32(x1b.wrapping_add(208u64 as usize) as *const u8, t11, 224);
	let t13 = splat(112u32);
	let t14: R<1> = R([vaddq_u32(t12[0], t13[0])]);
	let t15 = splat64(x2 as usize as u64);
	x3_36 = i9b1c3f4b861184ea(l, lid0, live, t15, t14, 8u32);
	let mut t16 = [[0u8; 40]; 8];
	let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
	let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3_16);
	let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x3_20);
	let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x3_24);
	let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x3_28);
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x3_32);
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x3_36);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8); (t16[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x3_8); (t16[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t18[j]); (t16[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t19[j]); (t16[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t20[j]); (t16[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t21[j]); (t16[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t22[j]); (t16[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t23[j]); }
	for j in 0..8 { { res[j] = (((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `ukl_tg_sum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6223205258cc3a4b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i82364be371bf28a3(l, lid0, live, x0);
		return res;
	}
	x7 = i82364be371bf28a3(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t8 = words1(x8);
				t8[j] = x8_j as u32;
				x8 = regs1(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
		t4 = R([vandq_u32(t4[0], t11[0])]);
		if !any(&t4) { break; }
		let mut t12: R<1>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z1;
			let t17 = words1(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18: R<1> = R([vaddq_u32(x8[0], t12[0])]);
		x8 = R([vbslq_u32(t4[0], t18[0], x8[0])]);
		let t19: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i82364be371bf28a3(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6254dc6f3fd1a3f8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `anti_rows_anti_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6258f4a1f7ab4bbe(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i361983a813197899(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i361983a813197899(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_below`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62d8bbccd25488cd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(64usize) as *const u32).read_unaligned() == 809911634u32;
	if t0 {
		t0 = (x0.wrapping_add(68usize) as *const u32).read_unaligned() > 0u32;
	}
	let t1: u32;
	if t0 {
		t1 = (x0.wrapping_add(72usize) as *const u32).read_unaligned();
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `merge_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6399917cc34b4fba(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `src_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i642f0db603b17387(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	let t1 = iota(x5);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(8 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(8 * r), x6[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	x7 = R([vmulq_u32(t3[0], x6[0])]);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), x4[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<1> = R([vld1q_u32(t4x.as_ptr().add(0))]);
	x8 = R([vmulq_u32(t5[0], x4[0])]);
	let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x1 + cat_w(t8, Z1);
	x9 = lda_u32(t9, live);
	let t10: R<1> = R([vsubq_u32(t1[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t10[0])]);
	let t11: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t12: R<1> = R([vcltq_u32(t11[0], x6[0])]);
	let mut t13 = Z1;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		t13 = R([vbslq_u32(t14[0], x3[0], t13[0])]);
	}
	{
		let t16: R<1> = R([vaddq_u32(x7[0], x6[0])]);
		t13 = R([vbslq_u32(t15[0], t16[0], t13[0])]);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t17 = R([vandq_u32(t17[0], t18[0])]);
		if !any(&t17) { break; }
		let mut t19 = Z1;
		let t20: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t21: R<1> = R([vandq_u32(t17[0], t20[0])]);
		if any(&t21) {
			t19 = R([vorrq_u32(t19[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t19[0])]);
		if any(&t22) {
			x13 = x12;
			let t23: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t24: R<1> = R([vcltq_u32(t23[0], x4[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], x11[0], t25[0])]);
			}
			{
				let t28: R<1> = R([vaddq_u32(x12[0], x4[0])]);
				t25 = R([vbslq_u32(t27[0], t28[0], t25[0])]);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t29 = R([vandq_u32(t29[0], t30[0])]);
				if !any(&t29) { break; }
				let t31: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t31[0], vdupq_n_s32(-1))]);
				let t32 = splat(4u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x15[0])]);
				let t34: R<1> = R([vaddq_u32(x2[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x1 + cat_w(t35, Z1);
				let t37 = lda_u32(t36, t29);
				let t38 = i127a4f2231451f81(l, lid0, t29, x0b, x0i, t37, x9);
				let t39: R<1> = R([vandq_u32(t29[0], t38[0])]);
				{
					let t40 = splat(1u32);
					let t41: R<1> = R([vaddq_u32(x15[0], t40[0])]);
					x13 = R([vbslq_u32(t39[0], t41[0], x13[0])]);
				}
				let t42: R<1> = R([vbicq_u32(t29[0], t38[0])]);
				{
					x14 = R([vbslq_u32(t42[0], x15[0], x14[0])]);
				}
			}
			let t43: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t44: R<1> = R([vaddq_u32(x10[0], t43[0])]);
			x10 = R([vbslq_u32(t22[0], t44[0], x10[0])]);
		}
		let t45: R<1> = R([vandq_u32(t17[0], live[0])]);
		let t46: R<1> = R([vaddq_u32(x12[0], x4[0])]);
		x12 = R([vbslq_u32(t45[0], t46[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `consolidate_segments_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6443ee4e75c4dbf5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if852cbb7871e00d3(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if852cbb7871e00d3(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `keys_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i647152ebd7df0d75(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 208]; 8] {
	let mut x1 = [[0u8; 208]; 8];
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x11] = [Z1; 6];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 208));
	x2 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
	let t6 = t5 + splat64(24u64);
	x3 = lda_u32(t6, live);
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(x5);
		let t9: R<1> = R([vcltq_u32(t8[0], x3[0])]);
		t7 = R([vandq_u32(t7[0], t9[0])]);
		if !any(&t7) { break; }
		let mut t10 = Z1;
		let t11 = ix_on(t7, t3);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13: R<1>;
		let t14 = bits(&t7);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 16]>(t12);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x5);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t13 = ib506404988dba191(l, lid0, t7, t12, x5);
		}
		let t19 = splat(8u32);
		let t20: R<1> = R([vcneq_u32(t13[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t7[0], t20[0])]);
		if any(&t21) {
			t10 = R([vorrq_u32(t10[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t7[0], live[0]), t10[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t3);
			let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 40);
			let t25 = ix_on(t22, t1);
			let t26 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t25, 208);
			let t27: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
			let t28: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
			let t29 = cat_w(lo(t27), lo(t28));
			let t30 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as usize as u64) + t29;
			let t31 = cat_w(lo(t30), hi(t30));
			let t32: R<1> = R([vshlq_n_u32::<5>(t26[0])]);
			let t33: R<1> = R([vshrq_n_u32::<27>(t26[0])]);
			let t34 = cat_w(t32, t33);
			let t35 = t31 + t34;
			let t36: R<1>;
			let t37 = bits(&t22);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t24);
				let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
				let mut t40 = [0u32; 8];
				let mut t41 = t37;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i3b4fe6801cb6dab9(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, x5, ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8);
					t40[j] = t42;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t40);
			} else {
				t36 = i4b513513f7fb3c00(l, lid0, t22, t24, x5, t35);
			}
			x6 = t36;
			x7 = R([vceqq_u32(x6[0], x2[0])]);
			x8 = 0u32;
			let mut t43 = t22;
			loop {
				let t44 = splat(x8);
				let t45: R<1> = R([vcltq_u32(t44[0], x6[0])]);
				let t46: R<1> = R([vandq_u32(t45[0], x7[0])]);
				t43 = R([vandq_u32(t43[0], t46[0])]);
				if !any(&t43) { break; }
				let t47 = ix_on(t43, t1);
				let t48 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t47, 208);
				let t49: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
				let t50: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
				let t51 = cat_w(lo(t49), lo(t50));
				let t52 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as usize as u64) + t51;
				let t53 = cat_w(lo(t52), hi(t52));
				let t54: R<1> = R([vshlq_n_u32::<5>(t48[0])]);
				let t55: R<1> = R([vshrq_n_u32::<27>(t48[0])]);
				let t56 = cat_w(t54, t55);
				let t57 = t53 + t56;
				let t58 = t57 + splat64((x8 as u64).wrapping_mul(4u64));
				let t59 = lda_u32(t58, t43);
				let t60 = splat(x8);
				let t61: R<1> = R([vceqq_u32(t59[0], t60[0])]);
				x7 = R([vbslq_u32(t43[0], t61[0], x7[0])]);
				let t62: R<1> = R([vandq_u32(t43[0], live[0])]);
				let t63 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t64: R<1> = R([vorrq_u32(x4[0], x7[0])]);
			x4 = R([vbslq_u32(t22[0], t64[0], x4[0])]);
			let t65 = ix_on(t22, t1);
			let t66 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t65, 208);
			let t67: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
			let t68: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
			let t69 = cat_w(lo(t67), lo(t68));
			let t70 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as usize as u64) + t69;
			let t71 = cat_w(lo(t70), hi(t70));
			let t72: R<1> = R([vshlq_n_u32::<2>(t66[0])]);
			let t73: R<1> = R([vshrq_n_u32::<30>(t66[0])]);
			let t74 = cat_w(t72, t73);
			let t75 = t71 + t74;
			sta_u32(t75, t22, t19);
			let t76 = ix_on(t22, t1);
			let t77 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t76, 208);
			let t78 = t77;
			let t79 = splat(1u32);
			let t80: R<1> = R([vaddq_u32(t77[0], t79[0])]);
			let t81 = words1(t1);
			stj_u32(t22, t80, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 208));
			let t82: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
			let t83: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
			let t84 = cat_w(lo(t82), lo(t83));
			let t85 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as usize as u64) + t84;
			let t86 = cat_w(lo(t85), hi(t85));
			let t87: R<1> = R([vshlq_n_u32::<2>(t78[0])]);
			let t88: R<1> = R([vshrq_n_u32::<30>(t78[0])]);
			let t89 = cat_w(t87, t88);
			let t90 = t86 + t89;
			sta_u32(t90, t22, x6);
		}
		let t91: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t92 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t93 = splat(8u32);
	let t94: R<1> = R([vcleq_u32(x2[0], t93[0])]);
	let t95: R<1> = R([vmvnq_u32(x4[0])]);
	let t96: R<1> = R([vandq_u32(t94[0], t95[0])]);
	let t97: R<1> = R([vandq_u32(live[0], t96[0])]);
	if any(&t97) {
		x9 = 0u32;
		let mut t98 = t97;
		loop {
			let t99 = splat(x9);
			let t100: R<1> = R([vcltq_u32(t99[0], x2[0])]);
			t98 = R([vandq_u32(t98[0], t100[0])]);
			if !any(&t98) { break; }
			let t101 = ix_on(t98, t1);
			let t102 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t101, 208);
			let t103: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
			let t104: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
			let t105 = cat_w(lo(t103), lo(t104));
			let t106 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as usize as u64) + t105;
			let t107 = cat_w(lo(t106), hi(t106));
			let t108: R<1> = R([vshlq_n_u32::<5>(t102[0])]);
			let t109: R<1> = R([vshrq_n_u32::<27>(t102[0])]);
			let t110 = cat_w(t108, t109);
			let t111 = t107 + t110;
			let t112 = t111 + splat64((x9 as u64).wrapping_mul(4u64));
			let t113 = splat(x9);
			sta_u32(t112, t98, t113);
			let t114: R<1> = R([vandq_u32(t98[0], live[0])]);
			let t115 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t116 = ix_on(t97, t1);
		let t117 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t116, 208);
		let t118: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
		let t119: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
		let t120 = cat_w(lo(t118), lo(t119));
		let t121 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as usize as u64) + t120;
		let t122 = cat_w(lo(t121), hi(t121));
		let t123: R<1> = R([vshlq_n_u32::<2>(t117[0])]);
		let t124: R<1> = R([vshrq_n_u32::<30>(t117[0])]);
		let t125 = cat_w(t123, t124);
		let t126 = t122 + t125;
		sta_u32(t126, t97, t93);
		let t127 = ix_on(t97, t1);
		let t128 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t127, 208);
		let t129 = t128;
		let t130 = splat(1u32);
		let t131: R<1> = R([vaddq_u32(t128[0], t130[0])]);
		let t132 = words1(t1);
		stj_u32(t97, t131, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t132[j] as usize * 208));
		let t133: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
		let t134: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
		let t135 = cat_w(lo(t133), lo(t134));
		let t136 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as usize as u64) + t135;
		let t137 = cat_w(lo(t136), hi(t136));
		let t138: R<1> = R([vshlq_n_u32::<2>(t129[0])]);
		let t139: R<1> = R([vshrq_n_u32::<30>(t129[0])]);
		let t140 = cat_w(t138, t139);
		let t141 = t137 + t140;
		sta_u32(t141, t97, x2);
	}
	let t142 = ix_on(live, t1);
	let t143 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t142, 208);
	let t144 = words1(t1);
	stj_u32(live, t143, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as *mut u8).add(t144[j] as usize * 208));
	x10 = 0u32;
	let mut t145 = live;
	loop {
		let t146 = splat(x10);
		let t147: R<1> = R([vcltq_u32(t146[0], x3[0])]);
		t145 = R([vandq_u32(t145[0], t147[0])]);
		if !any(&t145) { break; }
		let mut t148 = Z1;
		let t149 = ix_on(t145, t3);
		let t150 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t149, 40);
		let t151: R<1>;
		let t152 = bits(&t145);
		if t152.count_ones() <= 2 {
			let t153 = core::mem::transmute::<R<2>, [u32; 16]>(t150);
			let mut t154 = [0u32; 8];
			let mut t155 = t152;
			while t155 != 0 {
				let j = t155.trailing_zeros() as usize;
				t155 &= t155 - 1;
				let t156 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, x10);
				t154[j] = t156;
			}
			t151 = core::mem::transmute::<[u32; 8], R<1>>(t154);
		} else {
			t151 = ib506404988dba191(l, lid0, t145, t150, x10);
		}
		x11 = t151;
		let t157 = splat(1u32);
		let t158: R<1> = R([vandq_u32(x11[0], t157[0])]);
		let t159: R<1> = R([vceqq_u32(t158[0], t0[0])]);
		let t160: R<1> = R([vandq_u32(t145[0], t159[0])]);
		if any(&t160) {
			t148 = R([vorrq_u32(t148[0], t160[0])]);
		}
		let t161: R<1> = R([vbicq_u32(vandq_u32(t145[0], live[0]), t148[0])]);
		if any(&t161) {
			let t162 = ix_on(t161, t1);
			let t163 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t162, 208);
			let t164: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
			let t165: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
			let t166 = cat_w(lo(t164), lo(t165));
			let t167 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as usize as u64) + t166;
			let t168 = cat_w(lo(t167), hi(t167));
			let t169: R<1> = R([vshlq_n_u32::<2>(t163[0])]);
			let t170: R<1> = R([vshrq_n_u32::<30>(t163[0])]);
			let t171 = cat_w(t169, t170);
			let t172 = t168 + t171;
			sta_u32(t172, t161, x11);
			let t173 = ix_on(t161, t3);
			let t174 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t173, 40);
			let t175 = ix_on(t161, t1);
			let t176 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t175, 208);
			let t177: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
			let t178: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
			let t179 = cat_w(lo(t177), lo(t178));
			let t180 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as usize as u64) + t179;
			let t181 = cat_w(lo(t180), hi(t180));
			let t182: R<1> = R([vshlq_n_u32::<5>(t176[0])]);
			let t183: R<1> = R([vshrq_n_u32::<27>(t176[0])]);
			let t184 = cat_w(t182, t183);
			let t185 = t181 + t184;
			let t186: R<1>;
			let t187 = bits(&t161);
			if t187.count_ones() <= 2 {
				let t188 = core::mem::transmute::<R<2>, [u32; 16]>(t174);
				let t189 = core::mem::transmute::<R<2>, [u32; 16]>(t185);
				let mut t190 = [0u32; 8];
				let mut t191 = t187;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = i3b4fe6801cb6dab9(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as usize as *const u8, x10, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t186 = core::mem::transmute::<[u32; 8], R<1>>(t190);
			} else {
				t186 = i4b513513f7fb3c00(l, lid0, t161, t174, x10, t185);
			}
			let t193 = ix_on(t161, t1);
			let t194 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t193, 208);
			let t195: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
			let t196: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
			let t197 = cat_w(lo(t195), lo(t196));
			let t198 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as usize as u64) + t197;
			let t199 = cat_w(lo(t198), hi(t198));
			let t200: R<1> = R([vshlq_n_u32::<2>(t194[0])]);
			let t201: R<1> = R([vshrq_n_u32::<30>(t194[0])]);
			let t202 = cat_w(t200, t201);
			let t203 = t199 + t202;
			sta_u32(t203, t161, t186);
			let t204 = ix_on(t161, t1);
			let t205 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t204, 208);
			let t206 = t205;
			let t207: R<1> = R([vaddq_u32(t205[0], t157[0])]);
			let t208 = words1(t1);
			stj_u32(t161, t207, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t208[j] as usize * 208));
		}
		let t209: R<1> = R([vandq_u32(t145[0], live[0])]);
		let t210 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6505a531d6a20eb7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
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
		let t11 = i908b94819085412c(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i651eefa97f099607(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z1;
	x5 = x2;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t7[j];
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let mut x3_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t9[j];
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t10[j];
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t11[j];
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((x6_j) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u32);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t12 = words1(x4);
				t12[j] = x4_j as u32;
				x4 = regs1(t12);
				let mut t13 = words1(x5);
				t13[j] = x5_j as u32;
				x5 = regs1(t13);
				let mut t14 = words1(x6);
				t14[j] = x6_j as u32;
				x6 = regs1(t14);
			}
			break;
		}
		let t15: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		t4 = R([vandq_u32(t4[0], t15[0])]);
		if !any(&t4) { break; }
		let t16: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t16[0], vdupq_n_s32(-1))]);
		let t17: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t18: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t19 = cat_w(t17, t18);
		let t20 = x3 + t19;
		let t21 = lda_u32(t20, t4);
		let t22: R<1> = R([vcltq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([vandq_u32(t4[0], t22[0])]);
		{
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
			x4 = R([vbslq_u32(t23[0], t25[0], x4[0])]);
		}
		let t26: R<1> = R([vbicq_u32(t4[0], t22[0])]);
		{
			x5 = R([vbslq_u32(t26[0], x6[0], x5[0])]);
		}
	}
	let t27: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t28: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
	let t29: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
	let t30 = cat_w(t28, t29);
	let t31 = x3 + t30;
	let t32 = lda_u32(t31, live);
	let t33: R<1> = R([vceqq_u32(t32[0], x1[0])]);
	let t34: R<1> = R([vandq_u32(t27[0], t33[0])]);
	let mut t35 = Z2;
	let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
	let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
	{
		let t38: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = x3 + t40;
		t35 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t41[r], t35[r])));
	}
	{
		let t42 = splat64(0u64);
		t35 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t42[r], t35[r])));
	}
	res = t35;
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65225fd7f82dc69b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i88e5986025fa4661(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], t0[0])]);
	let t3 = splat(336u32);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `sk_label_slot`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6530994c99f3902c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t1: R<1> = R([t0[0]]);
	let t2 = splat(x2);
	x3 = R([vandq_u32(t1[0], t2[0])]);
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: i64 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words1(x3);
				t9[j] = x3_j as u32;
				x3 = regs1(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13 = ix_on(t3, x3);
		let t14 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t13, 16);
		let t15 = ne64(t14, x1);
		let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
		t3 = R([vandq_u32(t3[0], t16[0])]);
		if !any(&t3) { break; }
		let t17 = splat(1u32);
		let t18: R<1> = R([vaddq_u32(x3[0], t17[0])]);
		let t19 = splat(x2);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		x3 = R([vbslq_u32(t3[0], t20[0], x3[0])]);
	}
	res = x3;
	return res;
}

/// `k0_args`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6582874b5c81b09b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = i2089b3824962714d(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x7[0], t7[0])]);
		t6 = R([vandq_u32(t6[0], t8[0])]);
		if !any(&t6) { break; }
		let mut t9 = Z1;
		let t10: R<1>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i158451c689b16b66(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
			let t17: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = ib7b113c1d8f6cff5(l, lid0, t6, t20, x7);
		}
		let t21: R<1> = R([vmvnq_u32(t10[0])]);
		let t22: R<1> = R([vandq_u32(t6[0], t21[0])]);
		if any(&t22) {
			t9 = R([vorrq_u32(t9[0], t22[0])]);
		}
		let t23: R<1> = R([vbicq_u32(vandq_u32(t6[0], live[0]), t9[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t24, 200);
			let t26 = sx64(x3);
			let t27 = x6;
			x6 = R([vsubq_u32(x6[0], t23[0])]);
			let t28 = sx64(t27);
			let t29 = cat_w(lo(x2), Z1);
			let t30 = cat_w(lo(x7), Z1);
			i92e0c9e468d6c446(l, lid0, t23, x1b, x1i, 2u32, t25, t29, t26, (-1i32) as i64, t28, t30);
			let mut t31 = t23;
			loop {
				x8 = id3f5c633f9817943(l, lid0, t31, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t32: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let t33: R<1> = R([vandq_u32(t31[0], t32[0])]);
				{
					res = R([vbslq_u32(t33[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t33[0])]);
				}
				t31 = R([vandq_u32(t31[0], live[0])]);
				if any(&t31) {
					let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t31 = R([vandq_u32(t31[0], t34[0])]);
				}
				if !any(&t31) { break; }
			}
		}
		let t35: R<1> = R([vandq_u32(t6[0], live[0])]);
		let t36: R<1>;
		let t37 = bits(&t35);
		if t37.count_ones() <= 2 {
			let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t40 = [0u32; 8];
			let mut t41 = t37;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42 = i8ebc453f0db6e1bb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t38[j], t39[j]);
				t40[j] = vgetq_lane_u32::<0>(t42[0]);
			}
			t36 = core::mem::transmute::<[u32; 8], R<1>>(t40);
		} else {
			let t43: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
			let t44: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
			let t45 = cat_w(lo(t43), lo(t44));
			let t46 = splat64(x0b as usize as u64) + t45;
			let t47 = cat_w(lo(t46), hi(t46));
			t36 = i3ebe48fc856acef7(l, lid0, t35, t47, x4, x7);
		}
		x7 = R([vbslq_u32(t35[0], t36[0], x7[0])]);
		t6 = R([vandq_u32(t6[0], live[0])]);
	}
	if any(&live) {
		let t48 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t48[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `house_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6592b0ea30517a95(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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

/// `delta_key_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67207689baed5b99(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6754608daadf64a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `ix_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67e67ec057dc7eec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a5: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a6: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a7: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x9, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1.checked_div(a0).unwrap_or(0);
	x4 = x2.checked_div(a0).unwrap_or(0);
	if ((x3) != (x4)) {
		res = splat(if x3 < x4 { u32::MAX } else { 0 });
		return res;
	}
	if ((x3) >= (a1)) {
		x5 = a2.wrapping_add(x3.wrapping_mul(120u32));
		x6 = (a3.wrapping_add((x5.wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned();
		x7 = 0u32;
		let mut t0 = live;
		loop {
			let t1 = splat(if x7 < x6 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t1[0])]);
			if !any(&t0) { break; }
			x8 = (a3.wrapping_add((x5 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x7) as u64) as usize) as *const u16).read_unaligned() as u32;
			let t2: R<2>;
			let t3 = bits(&t0);
			if t3.count_ones() <= 2 {
				let mut t4 = [0u32; 16];
				let mut t5 = t3;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					let t6 = i7a883994139c7412(l, lid0, splat(u32::MAX), a3, a4, x1.checked_rem(a0).unwrap_or(0), x8);
					t4[j] = vgetq_lane_u32::<0>(t6[0]);
					t4[8 + j] = vgetq_lane_u32::<0>(t6[1]);
				}
				t2 = core::mem::transmute::<[u32; 16], R<2>>(t4);
			} else {
				t2 = i7a883994139c7412(l, lid0, t0, a3, a4, x1.checked_rem(a0).unwrap_or(0), x8);
			}
			x9 = t2;
			let t7: R<2>;
			let t8 = bits(&t0);
			if t8.count_ones() <= 2 {
				let mut t9 = [0u32; 16];
				let mut t10 = t8;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = i7a883994139c7412(l, lid0, splat(u32::MAX), a3, a4, x2.checked_rem(a0).unwrap_or(0), x8);
					t9[j] = vgetq_lane_u32::<0>(t11[0]);
					t9[8 + j] = vgetq_lane_u32::<0>(t11[1]);
				}
				t7 = core::mem::transmute::<[u32; 16], R<2>>(t9);
			} else {
				t7 = i7a883994139c7412(l, lid0, t0, a3, a4, x2.checked_rem(a0).unwrap_or(0), x8);
			}
			x10 = t7;
			let t12 = ne64(x9, x10);
			let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
			{
				let t14 = lt64s(x9, x10);
				res = R([vbslq_u32(t13[0], t14[0], res[0])]);
				live = R([vbicq_u32(live[0], t13[0])]);
			}
			let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
			let t16 = x7;
			x7 = x7.wrapping_add(1u32);
			t0 = R([vandq_u32(t0[0], live[0])]);
		}
		if any(&live) {
			let t17 = splat(if x1 < x2 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t17[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		x11 = ((a5.wrapping_add((a6.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u64).read_unaligned() as u32) & a7;
		x12 = ((a5.wrapping_add((a6.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned() as u32) & a7;
		if ((x11) != (x12)) {
			let t18 = splat(if x11 < x12 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t18[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t19 = splat(if x1 < x2 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_total`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6874341529fc457a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `runs_index`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i697a1fbef7f4797d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i1c5d84544a6fd7f4(l, lid0, live, x0, x1);
	i072aa7279677628a(l, lid0, live);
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
		let t11: R<1>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i37864869d0862691(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z1;
		let t18: R<1> = R([vceqq_u32(x8[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t21: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x1[0], t24[0])]);
			let t26 = ifa235788f3a6c942(l, lid0, t19, t23, t17, t25);
			x8 = R([vbslq_u32(t19[0], t26[0], x8[0])]);
			let t27: R<1> = R([vceqq_u32(x8[0], t17[0])]);
			let t28: R<1> = R([vandq_u32(t19[0], t27[0])]);
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t28[0], t29[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t28[0])]);
			}
			let t30: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t19[0], live[0]), t4[0]), t6[0])]);
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32: R<1> = R([vceqq_u32(x8[0], t31[0])]);
				let t33: R<1> = R([vandq_u32(t30[0], t32[0])]);
				if any(&t33) {
					t6 = R([vorrq_u32(t6[0], t33[0])]);
				}
			}
		}
		let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i072aa7279677628a(l, lid0, splat(u32::MAX));
				}
			} else {
				i072aa7279677628a(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(x8[0], t37[0])]);
			let t39: R<1>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				t39 = i39d22d4a3cbc8516(l, lid0, t34, x0, t38, x1);
			}
			let t47: R<1> = R([vandq_u32(t34[0], t39[0])]);
			if any(&t47) {
				t4 = R([vorrq_u32(t4[0], t47[0])]);
			}
			let t48: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t34[0], live[0]), t4[0]), t6[0])]);
			if any(&t48) {
				let t49: R<1> = R([vaddq_u32(x6[0], t37[0])]);
				let t50: R<1> = R([vandq_u32(t49[0], x5[0])]);
				x6 = R([vbslq_u32(t48[0], t50[0], x6[0])]);
			}
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55: R<1> = R([vmulq_u32(t54[0], x1[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t53 + cat_w(t56, Z1);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t59) {
		x9 = 0u32;
		let t60: R<1>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i6cd760f636978dbc(l, lid0, t59, x0);
		}
		x10 = t60;
		loop {
			let t66 = splat(x9);
			let t67: R<1> = R([vcltq_u32(t66[0], x10[0])]);
			let t68: R<1> = R([vandq_u32(t67[0], t59[0])]);
			if !any(&t68) { break; }
			let mut t69 = Z1;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t59);
			let t71 = eq64(x11, splat64(0u64));
			let t72: R<1> = R([vandq_u32(t71[0], t59[0])]);
			if any(&t72) {
				t69 = R([vorrq_u32(t69[0], t59[0])]);
			}
			let t73: R<1> = R([vbicq_u32(vandq_u32(t59[0], live[0]), t69[0])]);
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 16], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = ie38ad06321b9039b(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 16], R<2>>(t101);
				} else {
					t97 = i37f75ddbc29308b4(l, lid0, t73, x11, x5);
				}
				let t105: R<1> = R([vmulq_u32(t54[0], x1[0])]);
				let t106: R<1> = R([t105[0]]);
				let t107 = t97 + cat_w(t106, Z1);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t110 = splat(0i32 as u32);
	let t111: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t110[0]))]);
	let t112: R<1> = R([vandq_u32(live[0], t111[0])]);
	{
		x13 = 0u32;
		let t113: R<1>;
		let t114 = bits(&t112);
		if t114.count_ones() <= 2 {
			let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t116 = [0u32; 8];
			let mut t117 = t114;
			while t117 != 0 {
				let j = t117.trailing_zeros() as usize;
				t117 &= t117 - 1;
				let t118 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
				t116[j] = t118;
			}
			t113 = core::mem::transmute::<[u32; 8], R<1>>(t116);
		} else {
			t113 = i6cd760f636978dbc(l, lid0, t112, x0);
		}
		x14 = t113;
		loop {
			let t119 = splat(x13);
			let t120: R<1> = R([vcltq_u32(t119[0], x14[0])]);
			let t121: R<1> = R([vandq_u32(t120[0], t112[0])]);
			if !any(&t121) { break; }
			let t122: R<2>;
			let t123 = bits(&t112);
			if t123.count_ones() <= 2 {
				let t124 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t126 = [0u32; 16];
				let mut t127 = t123;
				while t127 != 0 {
					let j = t127.trailing_zeros() as usize;
					t127 &= t127 - 1;
					let t128 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j], x13);
					let t129: u64 = t128 as u64;
					t126[j] = t129 as u32;
					t126[8 + j] = (t129 >> 32) as u32;
				}
				t122 = core::mem::transmute::<[u32; 16], R<2>>(t126);
			} else {
				let t130 = splat(x13);
				t122 = ida10d64194e4ab8c(l, lid0, t112, x0, x1, t130);
			}
			x15 = t122;
			let t131 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t132 = lda_u8(t131, t112);
			let t133 = splat(1u32);
			x16 = R([vceqq_u32(t132[0], t133[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t134 = Z1;
			let t135: R<1> = R([vandq_u32(t112[0], x16[0])]);
			let t136: R<1> = R([vbicq_u32(t112[0], x16[0])]);
			{
				let t137: R<1> = R([x17[0]]);
				t134 = R([vbslq_u32(t135[0], t137[0], t134[0])]);
			}
			{
				let t138: R<1> = R([x15[0]]);
				let t139 = splat(2147483648u32);
				let t140: R<1> = R([veorq_u32(t138[0], t139[0])]);
				t134 = R([vbslq_u32(t136[0], t140[0], t134[0])]);
			}
			x18 = t134;
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t112[0], x16[0])]);
			let t143: R<1> = R([vbicq_u32(t112[0], x16[0])]);
			{
				let t144 = shr64(x17, 32u64 as u32);
				let t145: R<1> = R([t144[0]]);
				t141 = R([vbslq_u32(t142[0], t145[0], t141[0])]);
			}
			{
				let t146 = Z1;
				t141 = R([vbslq_u32(t143[0], t146[0], t141[0])]);
			}
			x19 = t141;
			let t147 = x0 + splat64(776u64);
			x20 = t147 + splat64(16u32.wrapping_mul(x13) as u64);
			let t148 = addrs_w(x20, t112);
			let t149: R<1>;
			let t150 = bits(&t112);
			if t150.count_ones() <= 2 {
				let t151 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
				let mut t152 = [0u32; 8];
				let mut t153 = t150;
				while t153 != 0 {
					let j = t153.trailing_zeros() as usize;
					t153 &= t153 - 1;
					let t154 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t151[8 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8);
					t152[j] = t154;
				}
				t149 = core::mem::transmute::<[u32; 8], R<1>>(t152);
			} else {
				t149 = i37864869d0862691(l, lid0, t112, x20);
			}
			let t155: R<1> = R([vcltq_u32(x18[0], t149[0])]);
			let t156: R<1> = R([vandq_u32(t112[0], t155[0])]);
			{
				let t157 = ief8cf77f0f135748(l, lid0, t156, x20, x18);
			}
			let t158 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t159: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t160: R<1>;
			let t161 = bits(&t112);
			if t161.count_ones() <= 2 {
				let t162 = core::mem::transmute::<R<2>, [u32; 16]>(t158);
				let mut t163 = [0u32; 8];
				let mut t164 = t161;
				while t164 != 0 {
					let j = t164.trailing_zeros() as usize;
					t164 &= t164 - 1;
					let t165 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t162[8 + j] as u64) << 32 | t162[j] as u64) as u64 as usize as *const u8);
					t163[j] = t165;
				}
				t160 = core::mem::transmute::<[u32; 8], R<1>>(t163);
			} else {
				t160 = i37864869d0862691(l, lid0, t112, t158);
			}
			let t166: R<1> = R([vcgtq_u32(x18[0], t160[0])]);
			let t167: R<1> = R([vandq_u32(t112[0], t166[0])]);
			{
				let t168 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t169: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t170 = i44b6f6fa60418a4c(l, lid0, t167, t168, x18);
			}
			let t171 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t172: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t173: R<1>;
			let t174 = bits(&t112);
			if t174.count_ones() <= 2 {
				let t175 = core::mem::transmute::<R<2>, [u32; 16]>(t171);
				let mut t176 = [0u32; 8];
				let mut t177 = t174;
				while t177 != 0 {
					let j = t177.trailing_zeros() as usize;
					t177 &= t177 - 1;
					let t178 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as u64 as usize as *const u8);
					t176[j] = t178;
				}
				t173 = core::mem::transmute::<[u32; 8], R<1>>(t176);
			} else {
				t173 = i37864869d0862691(l, lid0, t112, t171);
			}
			let t179: R<1> = R([vcltq_u32(x19[0], t173[0])]);
			let t180: R<1> = R([vandq_u32(t112[0], t179[0])]);
			{
				let t181 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t182: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t183 = ief8cf77f0f135748(l, lid0, t180, t181, x19);
			}
			let t184 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t185: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t186: R<1>;
			let t187 = bits(&t112);
			if t187.count_ones() <= 2 {
				let t188 = core::mem::transmute::<R<2>, [u32; 16]>(t184);
				let mut t189 = [0u32; 8];
				let mut t190 = t187;
				while t190 != 0 {
					let j = t190.trailing_zeros() as usize;
					t190 &= t190 - 1;
					let t191 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as u64 as usize as *const u8);
					t189[j] = t191;
				}
				t186 = core::mem::transmute::<[u32; 8], R<1>>(t189);
			} else {
				t186 = i37864869d0862691(l, lid0, t112, t184);
			}
			let t192: R<1> = R([vcgtq_u32(x19[0], t186[0])]);
			let t193: R<1> = R([vandq_u32(t112[0], t192[0])]);
			{
				let t194 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t195: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t196 = i44b6f6fa60418a4c(l, lid0, t193, t194, x19);
			}
			let t197 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t198 = if3dd915c981a8c52(l, lid0, live, x0);
	let t199: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t200: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t201 = cat_w(t199, t200);
	let t202 = t198 + t201;
	x21 = i71bb1b75f391f696(l, lid0, live, t202, x2);
	let t203: R<1> = R([vceqq_u32(x21[0], t110[0])]);
	let t204: R<1> = R([vcneq_u32(x2[0], t110[0])]);
	let t205: R<1> = R([vandq_u32(t203[0], t204[0])]);
	let mut t206 = Z1;
	let t207: R<1> = R([vandq_u32(live[0], t205[0])]);
	let t208: R<1> = R([vbicq_u32(live[0], t205[0])]);
	{
		let t209 = splat(1i32 as u32);
		t206 = R([vbslq_u32(t207[0], t209[0], t206[0])]);
	}
	{
		t206 = R([vbslq_u32(t208[0], t110[0], t206[0])]);
	}
	let t210: R<1> = R([vcneq_u32(x21[0], t110[0])]);
	let t211: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t212: R<1> = R([vceqq_u32(t211[0], t110[0])]);
	let t213: R<1> = R([vandq_u32(t210[0], t212[0])]);
	let mut t214 = Z1;
	let t215: R<1> = R([vandq_u32(live[0], t213[0])]);
	let t216: R<1> = R([vbicq_u32(live[0], t213[0])]);
	{
		let t217 = splat(1i32 as u32);
		t214 = R([vbslq_u32(t215[0], t217[0], t214[0])]);
	}
	{
		t214 = R([vbslq_u32(t216[0], t110[0], t214[0])]);
	}
	x22 = R([vsubq_u32(t206[0], t214[0])]);
	let t218: R<1> = R([vcneq_u32(x22[0], t110[0])]);
	let t219: R<1> = R([vandq_u32(live[0], t218[0])]);
	{
		let t220 = x0 + splat64(644u64);
		let t221 = i71bb1b75f391f696(l, lid0, t219, t220, x22);
	}
	let t222 = sx64(x2);
	x23 = x3 * t222;
	let t223 = x0 + splat64(636u64);
	let t224: R<1> = R([x23[0]]);
	x24 = i71bb1b75f391f696(l, lid0, live, t223, t224);
	let t225: R<1> = R([x23[0]]);
	let t226: R<1> = R([vaddq_u32(x24[0], t225[0])]);
	let t227: R<1> = R([vcltq_u32(t226[0], x24[0])]);
	let mut t228 = Z1;
	let t229: R<1> = R([vandq_u32(live[0], t227[0])]);
	let t230: R<1> = R([vbicq_u32(live[0], t227[0])]);
	{
		let t231 = splat(1u32);
		t228 = R([vbslq_u32(t229[0], t231[0], t228[0])]);
	}
	{
		let t232 = Z1;
		t228 = R([vbslq_u32(t230[0], t232[0], t228[0])]);
	}
	x25 = t228;
	let t233 = x0 + splat64(640u64);
	let t234 = shr64(x23, 32u64 as u32);
	let t235: R<1> = R([t234[0]]);
	let t236: R<1> = R([vaddq_u32(t235[0], x25[0])]);
	let t237 = i71bb1b75f391f696(l, lid0, live, t233, t236);
}

/// `order_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69a0d59cfc76dad6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [0u8; 144];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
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
		if any(&live) { core::ptr::copy(t11.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i09bfa32b7b3a4511(l, lid0, live, x12);
		let t13: u64 = ((x11.as_mut_ptr() as *const u8).wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned())).wrapping_add(t12) as u64;
		let t14 = ia847df80af381a4b(l, lid0, live, arg5, 1u32, t13);
		if !(t14) {
			return;
		}
		i82f4f665ae52fb72(l, lid0, live, x12);
		let t15 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		if any(&live) { core::ptr::copy(t15.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(104usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		x13 = 0u32;
		loop {
			if !(x13 < 4u32) { break; }
			(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x13) as u64) as usize) as *mut u16).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t16 = x13;
			x13 = x13.wrapping_add(1u32);
		}
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
		i15b47feaab53df79(l, lid0, live, x12, ((x11.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned());
	}
}

/// `ic_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69b7e33750a67faf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if ((x2) == (0u32)) {
		res = x5;
		return res;
	}
	if ((x2) == (1u32)) {
		let t0 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t1 = i889334a4d0167dda(l, lid0, live, x3);
		let t2 = i8c3f977d400ef2df(l, lid0, live, t0, (x1 as u64).wrapping_mul(x3 as u64), t1);
		res = x5.wrapping_add(t2 as i64);
		return res;
	}
	if ((x2) == (2u32)) {
		x6 = 0u32;
		x7 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
		loop {
			if !(x7.wrapping_sub(x6) > 1u32) { break; }
			x8 = x6.wrapping_add(x7).checked_div(2u32).unwrap_or(0);
			let t3 = i17b04bd68410dd2f(l, lid0, live, x0, x8);
			if ((t3) <= (x1)) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t4 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t5 = i889334a4d0167dda(l, lid0, live, x3);
		let t6 = i8c3f977d400ef2df(l, lid0, live, t4, (x6 as u64).wrapping_mul(x3 as u64), t5);
		res = x5.wrapping_add(t6 as i64);
		return res;
	}
	if ((x2) == (3u32)) {
		let t7: u64;
		if ((x3) == (0u32)) {
			t7 = 0u64;
		} else {
			let t8 = i9f64ced9b7cb9384(l, lid0, live, x0);
			let t9 = i889334a4d0167dda(l, lid0, live, x3);
			t7 = i8c3f977d400ef2df(l, lid0, live, t8, (x1 as u64).wrapping_mul(x3 as u64), t9);
		}
		x9 = t7;
		let t10 = ib8e16e74bc527b71(l, lid0, live, x1, (x0.wrapping_add(32usize) as *const i64).read_unaligned());
		res = x5.wrapping_add(t10).wrapping_add((x0.wrapping_add(40usize) as *const i64).read_unaligned()).wrapping_add(x9 as i64);
		return res;
	}
	if ((x2) == (4u32)) {
		x10 = ibe3b12774145c74b(l, lid0, live, x0);
		x11 = x1.wrapping_shr(7u32 as u32);
		let t11 = i0923fb02808295b1(l, lid0, live, (x0.wrapping_add(16usize) as *const u32).read_unaligned() as u64, x3);
		x12 = t11.wrapping_mul(64u64);
		let t12 = i889334a4d0167dda(l, lid0, live, x3);
		x13 = i8c3f977d400ef2df(l, lid0, live, x10, (x11 as u64).wrapping_mul(x3 as u64), t12);
		let t13 = i889334a4d0167dda(l, lid0, live, x4);
		x14 = i8c3f977d400ef2df(l, lid0, live, x10, x12.wrapping_add((x11 as u64).wrapping_mul(x4 as u64)), t13);
		x15 = (x14 & 127u64) as u32;
		let t14 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t15 = i889334a4d0167dda(l, lid0, live, x15);
		let t16: u64 = x14.wrapping_shr(7u64 as u32).wrapping_add(((x1 & 127u32) as u64).wrapping_mul(x15 as u64));
		x16 = i8c3f977d400ef2df(l, lid0, live, t14, t16, t15);
		res = x5.wrapping_add(x13 as i64).wrapping_add(x16 as i64);
		return res;
	}
	let t17 = i9f64ced9b7cb9384(l, lid0, live, x0);
	let t18 = i889334a4d0167dda(l, lid0, live, x4);
	x17 = i8c3f977d400ef2df(l, lid0, live, t17, (x1 as u64).wrapping_mul(x4 as u64), t18);
	let t19 = ibe3b12774145c74b(l, lid0, live, x0);
	let t20 = i889334a4d0167dda(l, lid0, live, x3);
	let t21 = i8c3f977d400ef2df(l, lid0, live, t19, x17.wrapping_mul(x3 as u64), t20);
	res = x5.wrapping_add(t21 as i64);
	return res;
}

/// `delta_work`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69fd804c4ed87f4a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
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
	let t9: R<1> = R([vceqq_u32(t7[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(t6[0], t9[0])]);
	let mut t11 = Z2;
	let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
	let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], t11[r])));
	}
	{
		let t18 = splat64(0u64);
		t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t18[r], t11[r])));
	}
	res = t11;
	return res;
}

/// `work_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69fdee24a7623b26(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [Z1; 14];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	let t1 = splat(64u32);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = splat(1u32);
	let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
	x2_12 = R([vshlq_u32(t4[0], vdupq_n_s32(-6))]);
	x3 = t1;
	x2_16 = x3;
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(x3[0], t6[0])]);
	x3 = icf62698554079511(l, lid0, live, t7);
	x2_20 = x3;
	let t8: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t9: R<1> = R([vaddq_u32(x3[0], t8[0])]);
	x3 = icf62698554079511(l, lid0, live, t9);
	x2_24 = x3;
	let t10: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x3 = icf62698554079511(l, lid0, live, t11);
	x2_28 = x3;
	let t12: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t13: R<1> = R([vmulq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vaddq_u32(x3[0], t13[0])]);
	x3 = icf62698554079511(l, lid0, live, t14);
	x2_32 = x3;
	let t15: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t16: R<1> = R([vmulq_u32(t5[0], t15[0])]);
	let t17: R<1> = R([vaddq_u32(x3[0], t16[0])]);
	x3 = icf62698554079511(l, lid0, live, t17);
	x2_36 = x3;
	let t18: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t19: R<1> = R([vaddq_u32(x3[0], t18[0])]);
	x3 = icf62698554079511(l, lid0, live, t19);
	x2_40 = x3;
	let t20: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t21: R<1> = R([vaddq_u32(x3[0], t20[0])]);
	x3 = icf62698554079511(l, lid0, live, t21);
	x2_44 = x3;
	let t22: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t23: R<1> = R([vaddq_u32(x3[0], t22[0])]);
	x3 = icf62698554079511(l, lid0, live, t23);
	x2_48 = x3;
	let t24: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t25: R<1> = R([vmulq_u32(t5[0], t24[0])]);
	let t26: R<1> = R([vaddq_u32(x3[0], t25[0])]);
	x3 = icf62698554079511(l, lid0, live, t26);
	x2_52 = x3;
	let t27: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t28: R<1> = R([vaddq_u32(x3[0], t27[0])]);
	x3 = icf62698554079511(l, lid0, live, t28);
	x2_56 = x3;
	let mut t29 = [[0u8; 64]; 8];
	let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x2_16);
	let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2_20);
	let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x2_24);
	let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x2_28);
	let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x2_32);
	let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x2_36);
	let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x2_40);
	let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x2_44);
	let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x2_48);
	let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x2_52);
	let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x2_56);
	for j in 0..8 { (t29[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t29[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t30[j]); (t29[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t31[j]); (t29[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t32[j]); (t29[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t33[j]); (t29[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t34[j]); (t29[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t35[j]); (t29[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t36[j]); (t29[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t37[j]); (t29[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t38[j]); (t29[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t39[j]); (t29[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t40[j]); (t29[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t41[j]); (t29[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t42[j]); (t29[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..8 { { res[j] = (((t29.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `k0_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a103a4328dcae84(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = i5f4830cc04e63d03(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x2[0], t0[0])]);
	let t2 = splat(24u32);
	let t3: R<1> = R([vaddq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0 as *const u8, t4, 1);
	let t6 = splat(8u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t1[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		t9 = R([vbslq_u32(t10[0], x2[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t0[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `cache_slots_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a300a9cb5326aca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}

/// `phase_ixplace`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a4ee96e493912da(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(212usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x2.wrapping_add(4usize) as *const u32).read_unaligned();
    let a3: u32 = (x2.wrapping_add(216usize) as *const u32).read_unaligned();
    let a4: u32 = (x2.wrapping_add(208usize) as *const u32).read_unaligned();
    let a5: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0).unwrap_or(0);
	x6 = x4.checked_rem(a0).unwrap_or(0);
	x7 = i5636de7399881a06(l, lid0, splat(u32::MAX), x0, x2, x5);
	x8 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) >= (a2)) {
		x9 = x8.checked_rem(a0).unwrap_or(0);
		let t0 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(40u32), 4u32);
		(x0.wrapping_add((t0.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(a3.wrapping_add(x9));
		let t1 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(72u32));
		if ((t1) != (0u32)) {
			let t2: u32 = (x2.wrapping_add(8usize).wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t3 = idab9157a2ed0d3f0(l, lid0, splat(u32::MAX), x0, a4, x9, x2.wrapping_add(48usize).wrapping_add((x5 as u64).wrapping_mul(32u64) as usize), t2);
			let t4: R<1> = R([vandq_u32(t3[0], vdupq_n_u32(255))]);
			let t5 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(72u32), 1u32);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(t4);
			{ let j = 7; (x0.wrapping_add((t5 as u64) as usize).wrapping_add((x6 as u64) as usize) as *mut u8).write_unaligned(t6[j] as u8); }
		}
		let t7 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(56u32));
		let mut t8: bool = t7 != 0u32;
		if t8 {
			t8 = x6.checked_rem(64u32).unwrap_or(0) == 0u32;
		}
		if t8 {
			let t9: u32 = (x2.wrapping_add(48usize).wrapping_add((x5 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t10 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, a4, x9, t9);
			let t11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(56u32), 8u32);
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
			{ let j = 7; (x0.wrapping_add((t11.wrapping_add(8u32.wrapping_mul(x6.checked_div(64u32).unwrap_or(0))) as u64) as usize) as *mut i64).write_unaligned(((t12[8 + j] as u64) << 32 | t12[j] as u64) as i64); }
		}
		return;
	}
	let t13 = i46309ce9bbe91818(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t13 {
		return;
	}
	let t14 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(40u32), 4u32);
	(x0.wrapping_add((t14.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(a3.wrapping_add(x8.checked_rem(a0).unwrap_or(0)));
	let t15 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(48u32), 4u32);
	(x0.wrapping_add((t15.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(((a1.wrapping_add((a5.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u64).read_unaligned().wrapping_shr(32u64 as u32) as u32) & (!1u32));
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a517830a1071330(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i0941ee83db8c0822(l, lid0, live, &mut (*x0), x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = ie25ff1a8c290d453(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6: R<1> = R([vcltq_u32(t4[0], t5[0])]);
		t3 = R([vbslq_u32(t2[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a6172a756aa72c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut R<1>, x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2: R<1> = R([vandq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t0].0[0], t1[0])]);
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
		let t5 = Z1;
		let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
		let t7 = words1(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10: R<1> = R([vceqq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t8].0[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(4u32);
		let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
		let t20 = words1(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = words1(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26: R<1> = R([vaddq_u32(x1[0], t25[0])]);
	let t27 = splat(x4);
	let t28 = words1(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30: R<1> = R([vaddq_u32(x1[0], t29[0])]);
	let t31 = splat(x4);
	i2fda202160dbcb07(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a6547aab2c30cf9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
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
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = iff84610868c66a6c(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = i8c716e62dc65c87f(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = if16d5251cac7bee7(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `merge_sketch_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b5790f6338b6b5a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6e1951aef24e7dbd(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6e1951aef24e7dbd(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b7952e3b9cebad1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
				let t8 = iff5fe1d8b9a07930(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = ie3cdc65197096a87(l, lid0, t0, x0, t9);
		}
		x5 = i908b94819085412c(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i479000efa22ebcc5(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = id8c744f60e131b4a(l, lid0, t0, x0, x4);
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

/// `ukl_tg_min`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bb0a54df7032608(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i5f5b605a7e82c285(l, lid0, live, x0);
		return res;
	}
	x7 = i5f5b605a7e82c285(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t8: u32;
					if (((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t8 = (arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t8 = x8_j;
					}
					x8_j = t8;
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t9 = words1(x8);
				t9[j] = x8_j as u32;
				x8 = regs1(t9);
			}
			break;
		}
		let t10 = iota(x9);
		let t11 = splat(x6);
		let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
		t4 = R([vandq_u32(t4[0], t12[0])]);
		if !any(&t4) { break; }
		let mut t13: R<1>;
		if all(&t4) {
			let t14 = (arg8 as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0))]);
		} else {
			let t15 = ix_on(t4, t10);
			let t16 = arg8 as *const u32;
			let mut t17 = Z1;
			let t18 = words1(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19: R<1> = R([vcltq_u32(t13[0], x8[0])]);
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t4[0], t19[0])]);
		let t22: R<1> = R([vbicq_u32(t4[0], t19[0])]);
		if any(&t21) {
			let mut t23: R<1>;
			if all(&t21) {
				let t24 = (arg8 as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0))]);
			} else {
				let t25 = ix_on(t21, t10);
				let t26 = arg8 as *const u32;
				let mut t27 = Z1;
				let t28 = words1(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t22[0], x8[0], t20[0])]);
		}
		x8 = R([vbslq_u32(t4[0], t20[0], x8[0])]);
		let t29: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i5f5b605a7e82c285(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

